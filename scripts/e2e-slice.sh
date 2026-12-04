#!/usr/bin/env bash
# Backend E2E for the UI slice (M2-T16b): daemon <-> headless client T09 <-> mock provider.
# No network, no credentials, no real CLI. Temp dir + sockets + processes are always cleaned up.
#
# Usage:
#   scripts/e2e-slice.sh              # real daemon if it serves; else self-check, exit 3 (E2E NOT RUN)
#   scripts/e2e-slice.sh --self-check # harness + client against the built-in FAKE daemon, exit 0/1
#   scripts/e2e-slice.sh --real       # real daemon only; exit 3 if it never serves
# Exit: 0 pass | 1 a check failed, or the daemon refused its config (78/73/69/64/75, see below)
#       | 3 real daemon not ready (E2E not run) | 2 harness error.
# One daemon per scenario (the mock provider takes its scenario at spawn, never from chat text):
#   EMZA_CHANNEL=test EMZA_MOCK_SCENARIO=<name> (R2-44: the provider is the package emza/mock-provider of the
#   registry, seeded from the emza-providers-mock next to emza-server, or EMZA_MOCK_BIN) EMZA_SOCKET=<tmp>/emza.sock
#   EMZA_DB=<tmp abs>/db/daemon.sqlite (parent dir 0700)
# Sections that need the real daemon (interrupt, restart, durable DB) are SKIPPED, never faked,
# under --self-check: the fake daemon cannot interrupt, persist or restart.
# Daemon exit codes told apart: 78 bad config, 73 DB/socket not creatable or not private,
# 69 / 75 / 64 (transport), 70 internal. SIGTERM (143) on cleanup is normal.
set -uo pipefail
cd "$(dirname "$0")/.."
ROOT="$(pwd -P)"
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}" CARGO_TERM_COLOR=never

MODE="${1:-auto}"
TMP="$(mktemp -d /tmp/emza-e2e.XXXXXX)" || exit 2
SOCK="$TMP/d.sock"
PIDS=()
FAILS=0
SCEN_ARGS=""
DAEMON_RC=""
DAEMON_KIND=""
DAEMON_PID=""
DBTAG=""   # DB directory name; empty = the scenario's own. Restarts reuse the tag to reuse the DB.
CLIENT="target/debug/examples/e2e_client"

cleanup() {
  local rc=$? p
  for p in "${PIDS[@]:-}"; do [ -n "$p" ] && kill -9 "$p" 2>/dev/null; done
  wait 2>/dev/null
  rm -rf "$TMP"
  local left=0
  [ -e "$TMP" ] && left=$((left + 1))
  pgrep -f "$TMP" >/dev/null 2>&1 && left=$((left + 1))
  echo "CLEANUP: leftover=$left (tmp dir + processes referencing it)"
  [ "$left" -ne 0 ] && [ "$rc" -eq 0 ] && rc=1
  exit "$rc"
}
trap cleanup EXIT

ok()   { echo "PASS  $1"; }
bad()  { echo "FAIL  $1"; FAILS=$((FAILS + 1)); }
check() { # name cmd...
  local n="$1"; shift
  if "$@" >/dev/null 2>&1; then ok "$n"; else bad "$n"; fi
}

echo "== build"
BUILD=(cargo build --offline --locked -p emza-client --examples)
[ "$MODE" != "--self-check" ] && BUILD=(cargo build --offline --locked -p emza-server -p emza-providers-mock -p emza-client --examples)
"${BUILD[@]}" || { echo "build failed"; [ "$MODE" = "--self-check" ] && exit 2; MODE="--self-check"; \
  cargo build --offline --locked -p emza-client --examples || exit 2; echo "(real daemon did not build: self-check only)"; }

stop_daemon() { [ -n "$DAEMON_PID" ] && { kill -9 "$DAEMON_PID" 2>/dev/null; wait "$DAEMON_PID" 2>/dev/null; }; DAEMON_PID=""; }

daemon_rc_name() {
  case "$1" in
    78) echo "78 = bad daemon config or local state a restart cannot fix (EMZA_* env, the dev/test provider on stable, a provider package that is not installed, not enabled, quarantined or does not match its hash, provider not spawnable, database written by a newer version of Emza)" ;;
    73) echo "73 = DB or socket could not be created / not private" ;;
    69) echo "69 = transport: service unavailable" ;;
    64) echo "64 = daemon usage error" ;;
    75) echo "75 = socket is already served by another daemon" ;;
    143) echo "143 = stopped by SIGTERM" ;;
    70) echo "70 = internal daemon error" ;;
    *) echo "$1 = unexpected daemon exit" ;;
  esac
}

start_daemon() { # kind scenario ; sets DAEMON_PID, DAEMON_RC when it exited early
  stop_daemon
  DAEMON_RC=""
  rm -f "$SOCK"
  if [ "$1" = fake ]; then
    "$CLIENT" fake-daemon --socket "$SOCK" --scenario "$2" --events 40 --delay-ms 100 >"$TMP/daemon.log" 2>&1 &
  else
    local dbdir="$TMP/db-${DBTAG:-$2}"
    mkdir -p "$dbdir" && chmod 700 "$dbdir"
    EMZA_CHANNEL=test \
    EMZA_MOCK_SCENARIO="$2" \
    EMZA_DB="$dbdir/daemon.sqlite" \
    EMZA_SOCKET="$SOCK" \
      "$ROOT/target/debug/emza-server" >"$TMP/daemon.log" 2>&1 &
  fi
  DAEMON_PID=$!; PIDS+=("$DAEMON_PID")
  local i
  for i in $(seq 1 50); do
    [ -S "$SOCK" ] && kill -0 "$DAEMON_PID" 2>/dev/null && return 0
    if ! kill -0 "$DAEMON_PID" 2>/dev/null; then
      wait "$DAEMON_PID"; DAEMON_RC=$?; DAEMON_PID=""
      return 1
    fi
    sleep 0.1
  done
  return 1
}

if [ "$MODE" = "--self-check" ]; then DAEMON_KIND=fake; else DAEMON_KIND=real; fi
if ! start_daemon "$DAEMON_KIND" usage; then
  if [ "$DAEMON_KIND" = real ]; then
    case "$DAEMON_RC" in
      78|73|69|64|75)
        echo "FAIL  real daemon refused to start: $(daemon_rc_name "$DAEMON_RC")"
        echo "daemon log: $(head -c 300 "$TMP/daemon.log")"
        echo "E2E-SLICE: FAIL (daemon exit $DAEMON_RC)"; exit 1 ;;
    esac
    echo "REAL DAEMON NOT READY (no socket; emza-server exit=${DAEMON_RC:-still running, no socket}: $(daemon_rc_name "${DAEMON_RC:-?}"))."
    if [ "$MODE" = "--real" ]; then echo "E2E NOT RUN"; exit 3; fi
    echo "== falling back to harness self-check against the FAKE daemon"
    DAEMON_KIND=fake; REAL_MISSING=1
    start_daemon fake usage || { echo "fake daemon failed"; exit 2; }
  else
    echo "fake daemon failed"; exit 2
  fi
fi
echo "== daemon: $DAEMON_KIND sock=$SOCK"

# scenario -> expected terminal event type
expect_term() { case "$1" in error|disconnect) echo run.failed ;; *) echo run.completed ;; esac; }
TEXT="xin chào (e2e)"  # chat text carries no scenario; the daemon was started with it

for sc in usage no_usage error slow disconnect no_interrupt; do
  start_daemon "$DAEMON_KIND" "$sc" || { bad "[$sc] daemon did not start ($(daemon_rc_name "${DAEMON_RC:-?}")): $(head -c 200 "$TMP/daemon.log")"; continue; }
  out="$TMP/$sc.jsonl"
  "$CLIENT" run --socket "$SOCK" --thread auto --text "$TEXT" --out "$out" --timeout-ms 30000 >"$TMP/$sc.log" 2>&1
  rc=$?
  [ $rc -eq 0 ] && ok "[$sc] events complete, seq contiguous from 1 (client rc=0)" || bad "[$sc] client rc=$rc: $(tail -1 "$TMP/$sc.log")"
  check "[$sc] last event is $(expect_term "$sc")" grep -q "\"type\":\"$(expect_term "$sc")\"}\?" <(tail -1 "$out")
  case "$sc" in
    usage)    check "[usage] has usage event"      grep -q '"type":"usage"' "$out" ;;
    no_usage) check "[no_usage] has NO usage event" bash -c "! grep -q '\"type\":\"usage\"' '$out'" ;;
  esac
done

echo "== kill client mid-run, resume with since_seq"
start_daemon "$DAEMON_KIND" slow || bad "slow daemon did not start"
out1="$TMP/k1.jsonl"; out2="$TMP/k2.jsonl"
"$CLIENT" run --socket "$SOCK" --thread auto --text "$TEXT" --out "$out1" --timeout-ms 30000 >/dev/null 2>&1 &
CP=$!; PIDS+=("$CP")
for i in $(seq 1 100); do [ "$(wc -l <"$out1" 2>/dev/null || echo 0)" -ge 3 ] && break; sleep 0.1; done
kill -9 "$CP" 2>/dev/null; wait "$CP" 2>/dev/null
last=$(wc -l <"$out1" | tr -d ' ')
run=$(head -1 "$out1" | sed -n 's/.*"run_id":"\([^"]*\)".*/\1/p')
if [ "$last" -ge 3 ] && [ -n "$run" ]; then
  ok "client killed after $last events (run=$run)"
  "$CLIENT" resume --socket "$SOCK" --run "$run" --since "$last" --out "$out2" --timeout-ms 30000 >"$TMP/k2.log" 2>&1
  rc=$?
  [ $rc -eq 0 ] && ok "resume since_seq=$last: rest received, contiguous from $((last + 1)), terminal reached" \
                 || bad "resume rc=$rc: $(tail -1 "$TMP/k2.log")"
  total=$(( last + $(wc -l <"$out2" | tr -d ' ') ))
  dups=$(cat "$out1" "$out2" | sed -n 's/.*"seq":\([0-9]*\).*/\1/p' | sort -n | uniq -d | wc -l | tr -d ' ')
  [ "$dups" -eq 0 ] && ok "no duplicate seq across both parts (total $total events)" || bad "duplicate seq: $dups"
else
  bad "could not get >=3 events before kill (last=$last run=$run)"
fi

if [ "$DAEMON_KIND" = real ]; then
  echo "== interrupt mid-run (slow): the provider acks, the run ends run.interrupted, seq contiguous"
  start_daemon real slow || bad "[interrupt] slow daemon did not start"
  "$CLIENT" interrupt --socket "$SOCK" --thread auto --text "$TEXT" --after 3 --expect interrupted \
    --out "$TMP/int.jsonl" --timeout-ms 30000 >"$TMP/int.log" 2>&1
  rc=$?
  [ $rc -eq 0 ] && ok "[interrupt] ended run.interrupted after run.interrupt ($(tail -1 "$TMP/int.log"))" \
                || bad "[interrupt] client rc=$rc: $(tail -1 "$TMP/int.log")"
  check "[interrupt] last event is run.interrupted" grep -q '"type":"run.interrupted"' <(tail -1 "$TMP/int.jsonl")
  check "[interrupt] no run.completed was invented" bash -c "! grep -q '\"type\":\"run.completed\"' '$TMP/int.jsonl'"

  echo "== interrupt on a provider that cannot (no_interrupt): refused with interrupt_unsupported, run completes"
  start_daemon real no_interrupt || bad "[no_interrupt] daemon did not start"
  "$CLIENT" interrupt --socket "$SOCK" --thread auto --text "$TEXT" --after 3 --expect unsupported \
    --out "$TMP/noint.jsonl" --timeout-ms 30000 >"$TMP/noint.log" 2>&1
  rc=$?
  [ $rc -eq 0 ] && ok "[no_interrupt] interrupt refused, run completed ($(tail -1 "$TMP/noint.log"))" \
                || bad "[no_interrupt] client rc=$rc: $(tail -1 "$TMP/noint.log")"

  echo "== daemon killed (-9) and restarted mid-run on the same socket and DB: client resumes, no loss, no duplicates"
  DBTAG=restart
  start_daemon real slow || bad "[restart] slow daemon did not start"
  # T16c: the run this daemon dies in is lost, and the restarted daemon must say so (an error
  # reply to the resubscribe), never invent an ending: `--expect lost`.
  "$CLIENT" watch-reconnect --socket "$SOCK" --thread auto --text "$TEXT" --idle-ms 1500 --expect lost \
    --out "$TMP/rs.jsonl" --timeout-ms 40000 >"$TMP/rs.log" 2>&1 &
  CP=$!; PIDS+=("$CP")
  for i in $(seq 1 100); do [ "$(wc -l <"$TMP/rs.jsonl" 2>/dev/null || echo 0)" -ge 3 ] && break; sleep 0.1; done
  before=$(wc -l <"$TMP/rs.jsonl" | tr -d ' ')
  stop_daemon
  start_daemon real slow || bad "[restart] daemon did not restart ($(daemon_rc_name "${DAEMON_RC:-?}")): $(head -c 200 "$TMP/daemon.log")"
  wait "$CP"; rc=$?
  [ $rc -eq 0 ] && ok "[restart] client Disconnected -> Reconnecting -> Resumed -> run reported lost, after $before events ($(tail -1 "$TMP/rs.log"))" \
                || bad "[restart] client rc=$rc: $(tail -1 "$TMP/rs.log")"
  rs_run=$(head -1 "$TMP/rs.jsonl" | sed -n 's/.*"run_id":"\([^"]*\)".*/\1/p')
  rs_n=$(wc -l <"$TMP/rs.jsonl" | tr -d ' ')
  "$CLIENT" replay --socket "$SOCK" --run "$rs_run" --since 0 --idle-ms 800 --expect lost --out "$TMP/rs-replay.jsonl" \
    --timeout-ms 20000 >"$TMP/rs-replay.log" 2>&1
  rc=$?
  [ $rc -eq 0 ] && ok "[restart] the new daemon replays the run from its DB ($(tail -1 "$TMP/rs-replay.log"))" \
                || bad "[restart] replay rc=$rc: $(tail -1 "$TMP/rs-replay.log")"
  check "[restart] what the client saw is a prefix of what the DB holds (no event lost or rewritten)" \
    cmp -s "$TMP/rs.jsonl" <(head -n "$rs_n" "$TMP/rs-replay.jsonl")
  # T16c: thread.history tells the truth about the run the dead daemon left behind.
  rs_thread=${rs_run%%:*}
  "$CLIENT" history --socket "$SOCK" --thread "$rs_thread" --out "$TMP/rs-hist.jsonl" >"$TMP/rs-hist.log" 2>&1
  [ $? -eq 0 ] && ok "[restart] thread.history answered ($(tail -1 "$TMP/rs-hist.log"))" || bad "[restart] history: $(tail -1 "$TMP/rs-hist.log")"
  check "[restart] history reports the run as lost, with the user text and the exact event count" \
    bash -c 'l=$(grep -F "\"run_id\":\"$1\"" "$2" | head -1); [ -n "$l" ] && echo "$l" | grep -q "\"state\":\"lost\"" && echo "$l" | grep -qF "\"user_text\":\"$3\"" && echo "$l" | grep -q "\"last_seq\":$4[,}]"' _ "$rs_run" "$TMP/rs-hist.jsonl" "$TEXT" "$(wc -l <"$TMP/rs-replay.jsonl" | tr -d ' ')"
  check "[restart] no terminal event was invented for the lost run" \
    bash -c '! grep -Eq "\"type\":\"run\.(completed|failed|interrupted)\"" "$1"' _ "$TMP/rs-replay.jsonl"
  DBTAG=

  echo "== clean stop (SIGTERM) and restart on the same DB: a completed run replays identically"
  DBTAG=durable
  start_daemon real usage || bad "[durable] daemon did not start"
  "$CLIENT" run --socket "$SOCK" --thread auto --text "$TEXT" --out "$TMP/dur1.jsonl" --timeout-ms 30000 >"$TMP/dur1.log" 2>&1
  [ $? -eq 0 ] && ok "[durable] run completed before the stop" || bad "[durable] first run: $(tail -1 "$TMP/dur1.log")"
  kill -TERM "$DAEMON_PID" 2>/dev/null; wait "$DAEMON_PID" 2>/dev/null; term_rc=$?; DAEMON_PID=""
  [ "$term_rc" -eq 0 ] && ok "[durable] daemon exited 0 on SIGTERM" || bad "[durable] daemon exit $term_rc on SIGTERM"
  start_daemon real usage || bad "[durable] daemon did not restart"
  du_run=$(head -1 "$TMP/dur1.jsonl" | sed -n 's/.*"run_id":"\([^"]*\)".*/\1/p')
  "$CLIENT" replay --socket "$SOCK" --run "$du_run" --since 0 --idle-ms 800 --out "$TMP/dur2.jsonl" \
    --timeout-ms 20000 >"$TMP/dur2.log" 2>&1
  [ $? -eq 0 ] && ok "[durable] replay after restart ($(tail -1 "$TMP/dur2.log"))" || bad "[durable] replay: $(tail -1 "$TMP/dur2.log")"
  check "[durable] every event, terminal included, is byte-identical after the restart" cmp -s "$TMP/dur1.jsonl" "$TMP/dur2.jsonl"
  du_thread=${du_run%%:*}
  "$CLIENT" history --socket "$SOCK" --thread "$du_thread" --out "$TMP/dur-hist.jsonl" >"$TMP/dur-hist.log" 2>&1
  check "[durable] history after the restart: the run is completed, text and event count intact" \
    bash -c 'l=$(grep -F "\"run_id\":\"$1\"" "$2" | head -1); echo "$l" | grep -q "\"state\":\"completed\"" && echo "$l" | grep -qF "\"user_text\":\"$3\"" && echo "$l" | grep -q "\"last_seq\":$4[,}]"' _ "$du_run" "$TMP/dur-hist.jsonl" "$TEXT" "$(wc -l <"$TMP/dur2.jsonl" | tr -d ' ')"
  DBTAG=

  echo "== thread.list past the old 256-thread ceiling: paged, never refused, nothing repeated (contract 9)"
  DBTAG=paging
  start_daemon real usage || bad "[paging] daemon did not start"
  # 300 threads, daemon-default page (256): the case that used to be `invalid_request`.
  "$CLIENT" list-threads --socket "$SOCK" --create 300 --group e2e-paging --expect-count 300 --min-pages 2 \
    --out "$TMP/list-default.txt" >"$TMP/list-default.log" 2>&1
  [ $? -eq 0 ] && ok "[paging] 300 threads listed in pages with the default limit ($(tail -1 "$TMP/list-default.log"))" \
                || bad "[paging] default limit: $(tail -1 "$TMP/list-default.log")"
  "$CLIENT" list-threads --socket "$SOCK" --limit 100 --expect-count 300 --min-pages 3 \
    --out "$TMP/list-100.txt" >"$TMP/list-100.log" 2>&1
  [ $? -eq 0 ] && ok "[paging] the same 300 threads with limit 100 ($(tail -1 "$TMP/list-100.log"))" \
                || bad "[paging] limit 100: $(tail -1 "$TMP/list-100.log")"
  check "[paging] both listings are the same threads in the same order" cmp -s "$TMP/list-default.txt" "$TMP/list-100.txt"
  "$CLIENT" list-threads --socket "$SOCK" --group e2e-paging --scoped 1 --limit 7 --expect-count 300 --min-pages 43 \
    --out "$TMP/list-group.txt" >"$TMP/list-group.log" 2>&1
  [ $? -eq 0 ] && ok "[paging] scoped to the group, limit 7 ($(tail -1 "$TMP/list-group.log"))" \
                || bad "[paging] scoped: $(tail -1 "$TMP/list-group.log")"
  DBTAG=

  echo "== groups and feeds (contract 10): group.create in NFC, group.list by activity, roots and children with card fields"
  DBTAG=feed
  start_daemon real usage || bad "[feed] daemon did not start"
  "$CLIENT" feed-check --socket "$SOCK" >"$TMP/feed.log" 2>&1
  [ $? -eq 0 ] && ok "[feed] groups, roots and children as the contract says ($(tail -1 "$TMP/feed.log"))" \
                || bad "[feed] $(tail -1 "$TMP/feed.log")"
  DBTAG=

  echo "== projects (contract 11): the default project, project.create and project.rename in NFC, groups per project, activity order, one sentence per refusal"
  DBTAG=project
  start_daemon real usage || bad "[project] daemon did not start"
  "$CLIENT" project-check --socket "$SOCK" >"$TMP/project.log" 2>&1
  [ $? -eq 0 ] && ok "[project] projects and their groups as the contract says ($(tail -1 "$TMP/project.log"))" \
                || bad "[project] $(tail -1 "$TMP/project.log")"
  DBTAG=

  echo "== packages (contract 15): the provider is a package of the registry; list, refusals, no path in a reply"
  DBTAG=package
  start_daemon real usage || bad "[package] daemon did not start"
  "$CLIENT" package-check --socket "$SOCK" >"$TMP/package.log" 2>&1
  [ $? -eq 0 ] && ok "[package] registry and wire as the contract says ($(tail -1 "$TMP/package.log"))" \
                || bad "[package] $(tail -1 "$TMP/package.log")"
  check "[package] the provider runs from the hashed directory of the registry, not from a path in the environment" \
    bash -c "pgrep -f '$TMP/db-package/daemon.sqlite.packages/packages/' >/dev/null"
  DBTAG=

  echo "== demo scenario (Lô 17.2): three different turns of rich content (Markdown, tools), then they repeat"
  DBTAG=demo
  start_daemon real demo || bad "[demo] daemon did not start"
  for n in 1 2 3 4; do
    "$CLIENT" run --socket "$SOCK" --thread auto --text "$TEXT" --out "$TMP/demo$n.jsonl" --timeout-ms 30000 >"$TMP/demo$n.log" 2>&1
    rc=$?
    [ $rc -eq 0 ] && ok "[demo] turn $n completed, seq contiguous ($(tail -1 "$TMP/demo$n.log"))" || bad "[demo] turn $n client rc=$rc: $(tail -1 "$TMP/demo$n.log")"
  done
  check "[demo] turn 1: a heading, bold text and at least two tool calls" \
    bash -c "grep -qF '## ' '$TMP/demo1.jsonl' && grep -qF '**' '$TMP/demo1.jsonl' && [ \"\$(grep -c '\"type\":\"tool.started\"' '$TMP/demo1.jsonl')\" -ge 2 ]"
  check "[demo] turn 2: a code block and at least three tool calls" \
    bash -c "grep -qF '\`\`\`rust' '$TMP/demo2.jsonl' && [ \"\$(grep -c '\"type\":\"tool.started\"' '$TMP/demo2.jsonl')\" -ge 3 ]"
  check "[demo] turns 1, 2 and 3 are three different answers" \
    bash -c "[ \"\$(wc -l <'$TMP/demo1.jsonl')\" != \"\$(wc -l <'$TMP/demo2.jsonl')\" ] && [ \"\$(wc -l <'$TMP/demo2.jsonl')\" != \"\$(wc -l <'$TMP/demo3.jsonl')\" ]"
  check "[demo] turn 4 is turn 1 again" \
    bash -c "[ \"\$(wc -l <'$TMP/demo4.jsonl')\" = \"\$(wc -l <'$TMP/demo1.jsonl')\" ]"
  DBTAG=

  echo "== attachments (contract 12): limits, refusals before a byte, two files up in chunks, an upload abandoned, a daemon restart, the files attached and read by the mock"
  DBTAG=attach
  export EMZA_ATTACH_MAX_BYTES=2097152 EMZA_ATTACH_MAX_FILES=3
  start_daemon real usage || bad "[attachments] daemon did not start"
  "$CLIENT" attachment-check --socket "$SOCK" --phase upload --state "$TMP/attachments.state" \
    --max-bytes 2097152 --max-files 3 >"$TMP/attachments-upload.log" 2>&1
  [ $? -eq 0 ] && ok "[attachments] limits, refusals and two uploads ($(tail -1 "$TMP/attachments-upload.log"))" \
                || bad "[attachments] upload phase: $(tail -1 "$TMP/attachments-upload.log")"
  # Nothing of a file may reach the daemon's log: not a line of its text, not its name (18.1).
  nolog() { # label
    if grep -q -e 'Dòng văn bản thử nghiệm' -e 'văn bản.txt' -e 'ảnh dán.png' -e 'dở dang' "$TMP/daemon.log"; then
      bad "[attachments] $1: the daemon log holds file content or a file name"
    else
      ok "[attachments] $1: the daemon log holds no file content and no file name ($(wc -l <"$TMP/daemon.log" | tr -d ' ') lines)"
    fi
  }
  nolog "after the uploads"
  PARTS="$TMP/db-attach/daemon.sqlite.attachments/uploads"
  [ "$(find "$PARTS" -type f 2>/dev/null | wc -l | tr -d ' ')" = 1 ] \
    && ok "[attachments] the upload the client walked away from has a part file on disk" \
    || bad "[attachments] expected one part file in $PARTS, found $(find "$PARTS" -type f 2>/dev/null | wc -l | tr -d ' ')"
  start_daemon real usage || bad "[attachments] daemon did not restart"
  [ "$(find "$PARTS" -type f 2>/dev/null | wc -l | tr -d ' ')" = 0 ] \
    && ok "[attachments] the restart removed the abandoned upload" \
    || bad "[attachments] a part file survived the restart"
  "$CLIENT" attachment-check --socket "$SOCK" --phase attach --state "$TMP/attachments.state" \
    --max-files 3 >"$TMP/attachments-attach.log" 2>&1
  [ $? -eq 0 ] && ok "[attachments] the stored files survived the restart and the mock read them ($(tail -1 "$TMP/attachments-attach.log"))" \
                || bad "[attachments] attach phase: $(tail -1 "$TMP/attachments-attach.log")"
  nolog "after the run that read them"
  unset EMZA_ATTACH_MAX_BYTES EMZA_ATTACH_MAX_FILES
  DBTAG=
else
  echo "== interrupt / restart / durable DB / paging / feeds / projects / demo / attachments: SKIPPED (fake daemon cannot interrupt, persist or restart)"
fi

echo "== kill -9 daemon: client must report connection lost"
[ "$DAEMON_KIND" = real ] && { start_daemon real slow || bad "[kill] slow daemon did not start"; }
"$CLIENT" watch-disconnect --socket "$SOCK" --thread auto --text "$TEXT" --out "$TMP/d.jsonl" --timeout-ms 20000 >"$TMP/dc.log" 2>&1 &
CP=$!; PIDS+=("$CP")
for i in $(seq 1 100); do [ "$(wc -l <"$TMP/d.jsonl" 2>/dev/null || echo 0)" -ge 2 ] && break; sleep 0.1; done
kill -9 "$DAEMON_PID" 2>/dev/null; wait "$DAEMON_PID" 2>/dev/null; DAEMON_PID=""
wait "$CP"; rc=$?
[ $rc -eq 0 ] && ok "client reported Disconnected -> Reconnecting after daemon kill -9 ($(tail -1 "$TMP/dc.log"))" \
              || bad "client rc=$rc after daemon kill: $(tail -1 "$TMP/dc.log")"

echo "== result"
if [ "$FAILS" -ne 0 ]; then echo "E2E-SLICE: FAIL ($FAILS check(s), daemon=$DAEMON_KIND)"; exit 1; fi
if [ "$DAEMON_KIND" = fake ]; then
  if [ -n "${REAL_MISSING:-}" ]; then
    echo "E2E-SLICE: SELF-CHECK PASS (fake daemon). Real E2E NOT RUN: daemon not ready."; exit 3
  fi
  echo "E2E-SLICE: SELF-CHECK PASS (fake daemon, not the real E2E)"; exit 0
fi
echo "E2E-SLICE: PASS (real daemon)"
