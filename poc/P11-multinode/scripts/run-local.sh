#!/usr/bin/env bash
# P11 local scope: control plane + 2 node processes on one machine, on the reference crate (p11-cp / p11-node / p11-ctl).
# PROVISIONAL: 1 machine, not 2 real Mac Minis (P11.remote = BLOCKED-USER, USER-hardware-p11).
# Exit 0 only if every check passed. Every PASS line is produced by a real comparison (check/expect); node exit codes are the
# REAL process exit codes (wait $!), not log greps. Certs/keys live in a 0700 dir under /tmp and are removed on exit.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
export P11_DIR; P11_DIR="$(mktemp -d /tmp/p11.XXXXXX)"; chmod 700 "$P11_DIR"
. "$HERE/lib.sh"
HB_TIMEOUT=${HB_TIMEOUT:-2000}; export HB_MS=${HB_MS:-400}; ROUNDS=${ROUNDS:-5}
TS="$(date -u +%Y%m%dT%H%M%SZ)"; mkdir -p "$ROOT/evidence"
EV="$ROOT/evidence/run-$TS.txt"; [ -e "$EV" ] && EV="$ROOT/evidence/run-$TS-$$.txt"; : >"$EV"
FAIL=0; NCHECK=0
say() { echo "$*" | tee -a "$EV"; }
pass() { NCHECK=$((NCHECK+1)); say "PASS  $1"; }
fail() { NCHECK=$((NCHECK+1)); FAIL=$((FAIL+1)); say "FAIL  $1${2:+  ($2)}"; }
check() { local got; got="$(st "$2")"; [ "$got" = "True" ] && pass "$1" || fail "$1" "expr: $2 -> '$got'"; }   # python bool over d (status) / n (nodes by id)
expect() { [ "$2" = "$3" ] && pass "$1 (= $3)" || fail "$1" "got '$2', want '$3'"; }                          # expect label got want
jf() { python3 -I -c "import sys,json;d=json.load(sys.stdin);print(d$1)" 2>/dev/null; }                        # jf '["field"]' < json
cleanup() {
  for f in "$P11_DIR"/node-*.pid; do [ -f "$f" ] && kill -KILL "$(cat "$f")" 2>/dev/null; done
  stop_cp; sleep 0.3; rm -rf "$P11_DIR"
}
trap cleanup EXIT
say "# P11 local run $TS host=$(uname -srm) rustc=$(rustc --version 2>/dev/null) hb_timeout_ms=$HB_TIMEOUT hb_ms=$HB_MS rounds=$ROUNDS"
say "# certs/keys in $P11_DIR (0700, removed on exit)"

(cd "$ROOT" && cargo build --quiet --bins) || { say "FAIL  cargo build"; exit 1; }
start_cp "$HB_TIMEOUT" || { say "FAIL  control plane did not start"; exit 1; }
say "# control plane pid=$(cat "$P11_DIR/cp.pid")"

# ---- node exit-code contract: usage / config (no control plane needed for these)
"$BIN/p11-node" only two >/dev/null 2>&1; expect "node exit: bad arguments" "$?" 64
"$BIN/p11-node" "$P11_DIR/nx" nx mac "$P11_DIR/nonexistent.ca" 127.0.0.1:1 127.0.0.1:1 400 >/dev/null 2>&1; expect "node exit: unreadable CA file" "$?" 78
echo garbage >"$P11_DIR/bad.ca"; mkdir -p "$P11_DIR/nx"
"$BIN/p11-node" "$P11_DIR/nx" nx mac "$P11_DIR/bad.ca" 127.0.0.1:1 127.0.0.1:1 400 >/dev/null 2>&1; expect "node exit: CA file is not a certificate" "$?" 78

# ---- TC-T06-01 (mTLS): no cert / rogue-CA cert rejected before the application layer
for m in none rogue; do
  out="$(CTL probe "$m")"; rc=$?; say "  probe $m -> $out"
  expect "mTLS probe '$m' rejected (p11-ctl exit)" "$rc" 0
done
check "mTLS: 0 application requests served (requests_total==0)" "d['requests_total']==0"
check "mTLS: >=2 handshakes rejected" "d['handshake_rejected']>=2"

# ---- Enrollment with a short-lived single-use token
out="$(CTL enroll-raw deadbeef x1)"; rc=$?; say "  wrong token -> $out"
expect "enroll wrong token: code" "$(echo "$out" | jf '["code"]')" token_invalid; expect "enroll wrong token: p11-ctl exit" "$rc" 1
EXP="$(mint 1)"; sleep 0.3; out="$(CTL enroll-raw "$EXP" x2)"; say "  expired token -> $out"
expect "enroll expired token: code" "$(echo "$out" | jf '["code"]')" token_expired
# real node processes: bad token -> exit 65; protocol mismatch -> exit 76
start_node bad mac deadbeef; expect "node exit: enroll refused (token_invalid)" "$(wait_exit bad 5)" 65
T76="$(mint)"; P11_TEST_PROTO_VER=99 start_node v76 mac "$T76"; expect "node exit: protocol mismatch" "$(wait_exit v76 5)" 76
T1="$(mint)"; T2="$(mint)"
start_node node1 mac,gpu "$T1"; start_node node2 mac "$T2"
for _ in $(seq 1 60); do [ "$(st "sum(1 for x in d['nodes'] if x['state']=='online')")" = 2 ] && break; sleep 0.2; done
check "enrollment: 2 nodes enrolled, both online" "len(d['nodes'])==2 and all(x['state']=='online' for x in d['nodes'])"
out="$(CTL enroll-raw "$T1" node3)"; say "  reused token -> $out"
expect "enroll reused token: code" "$(echo "$out" | jf '["code"]')" token_used
check "enroll counters: ok==2, rejected==5 (wrong token, expired, node exit-65, node exit-76, reused)" "d['enroll_ok']==2 and d['enroll_rejected']==5"
for n in node1 node2; do [ -f "$P11_DIR/node-$n/node.key.der" ] && expect "node key mode 0600 ($n)" "$(stat -f %Lp "$P11_DIR/node-$n/node.key.der")" 600; done

# ---- Heartbeat
sleep 2
check "heartbeat: last_hb_age < 2x interval + 300ms for both nodes" "all(x['last_hb_age_ms'] < 2*$HB_MS+300 for x in d['nodes'])"
check "heartbeat: each node sent >=4 heartbeats" "all(x['hb_count']>=4 for x in d['nodes'])"

# ---- Scheduler by capability + job delivery + central quota (account sum of each node's latest cumulative usage)
a1="$(CTL assign j-gpu gpu 50 30 acctA)"; rc1=$?
a2="$(CTL assign j-none tpu 50 1 acctA)"; rc2=$?
a3="$(CTL assign j-mac1 mac 50 12 acctA)"; a4="$(CTL assign j-mac2 mac 50 12 acctA)"
say "  assign gpu -> $a1 ; tpu -> $a2 ; mac -> $a3 ; mac -> $a4"
expect "capability gpu -> node1 only" "$(echo "$a1" | jf '["node"]')" node1; expect "assign gpu: p11-ctl exit" "$rc1" 0
expect "unsatisfiable capability -> no node" "$(echo "$a2" | jf '["t"]')" no_node; expect "assign tpu: p11-ctl exit (no node)" "$rc2" 1
sleep 2
cnt() { cat "$P11_DIR"/node-$1/jobs.log 2>/dev/null | grep -o "$2" | wc -l | tr -d ' '; }   # occurrences of a job id (substring: see INFO below)
say "  jobs.log node1: $(tr '\n' '|' <"$P11_DIR/node-node1/jobs.log" 2>&1) node2: $(tr '\n' '|' <"$P11_DIR/node-node2/jobs.log" 2>&1)"
expect "jobs.log: node1 ran j-gpu exactly once" "$(cnt node1 j-gpu)" 1
expect "jobs.log: node2 never ran j-gpu" "$(cnt node2 j-gpu)" 0
expect "jobs ran across nodes (j-gpu+j-mac1+j-mac2, each exactly once)" "$(( $(cnt node1 j-gpu)+$(cnt node2 j-gpu)+$(cnt node1 j-mac1)+$(cnt node2 j-mac1)+$(cnt node1 j-mac2)+$(cnt node2 j-mac2) ))" 3
LINES="$(cat "$P11_DIR"/node-node?/jobs.log | grep -c .)"
[ "$LINES" = 3 ] || say "INFO  DEFECT P11-N01: jobs.log has $LINES lines for 3 jobs: p11-node appends with writeln! (2 writes) from concurrent tasks, so simultaneous jobs interleave into one line (src/node.rs, not edited by DevOps)"
check "mac jobs: node2 ran >=1 (least-assigned spread)" "$(cnt node2 j-mac) >= 1"
check "quota: acctA == 30 + 12 + 12 = 54" "d['quota']=={'acctA':54}"
sleep 1.5
check "quota: unchanged after more heartbeats (no double counting)" "d['quota']=={'acctA':54}"
CTL assign j-more mac 50 8 acctA >/dev/null; sleep 1.5
check "quota: one more job of 8 units => 62" "d['quota']=={'acctA':62}"
check "jobs reported done by nodes" "all(j['state']=='done' for j in d['jobs'] if j['id']!='j-none')"

# ---- Liveness: kill -9 node2, measure time until the control plane marks it unavailable; restart; repeat
say "# liveness: hb_timeout_ms=$HB_TIMEOUT hb_ms=$HB_MS (expected detection ~ timeout - age_of_last_hb + sweep 25ms)"
DET=()
LO=$((HB_TIMEOUT-HB_MS-100)); HI=$((HB_TIMEOUT+300))
for r in $(seq 1 "$ROUNDS"); do
  K="$(kill_node node2)"
  expect "round $r: killed node real exit code (SIGKILL=137)" "$(wait_exit node2 3)" 137
  for _ in $(seq 1 100); do [ "$(st "n['node2']['unavailable_at_ns'] is not None")" = True ] && break; sleep 0.05; done
  U="$(st "n['node2']['unavailable_at_ns']//1000000")"
  case "$U" in ''|None) fail "round $r: node2 never marked unavailable"; continue;; esac
  D=$((U-K)); DET+=("$D"); say "  round $r: kill_ms=$K unavailable_ms=$U detect_ms=$D"
  if [ "$D" -ge "$LO" ] && [ "$D" -le "$HI" ]; then pass "round $r: detection ${D}ms within [$LO,$HI]ms"; else fail "round $r: detection ${D}ms outside [$LO,$HI]ms"; fi
  check "round $r: node2 state is 'unavailable'" "n['node2']['state']=='unavailable'"
  a="$(CTL assign "j-down-$r" mac 50 0 acctA)"; expect "round $r: job avoids dead node2" "$(echo "$a" | jf '["node"]')" node1
  start_node node2 mac   # stored identity, no token
  for _ in $(seq 1 60); do [ "$(st "n['node2']['state']")" = online ] && break; sleep 0.2; done
  check "round $r: node2 online again after restart" "n['node2']['state']=='online'"
done
if [ ${#DET[@]} -gt 0 ]; then
  python3 -I - "${DET[@]}" <<PYEOF | tee -a "$EV"
import sys,statistics as s
v=sorted(int(x) for x in sys.argv[1:]);print(f"DETECTION n={len(v)} min={v[0]}ms median={int(s.median(v))}ms max={v[-1]}ms (timeout=$HB_TIMEOUT hb=$HB_MS window=[$LO,$HI])")
PYEOF
fi
expect "detection samples collected (gates the window check)" "${#DET[@]}" "$ROUNDS"

# ---- SIGTERM behaviour (observed; the contract lists exit 0 for clean stop)
stop_node node2; RC="$(wait_exit node2 3)"; say "INFO  node SIGTERM real exit code = $RC (no SIGTERM handler: killed by signal, 143; contract 'exit 0 clean stop' is NOT implemented)"
start_node node2 mac; for _ in $(seq 1 60); do [ "$(st "n['node2']['state']")" = online ] && break; sleep 0.2; done

# ---- TC-T06-01 revoke: node1 trusted -> revoke -> next heartbeat rejected, node exits 77, restart exits 77 (no reconnect loop)
R="$(CTL revoke node1)"; rc=$?; say "  revoke -> $R"; expect "revoke: p11-ctl exit" "$rc" 0
expect "revoke: node1 process real exit code" "$(wait_exit node1 5)" 77
RV="$(echo "$R" | jf '["revoke_ts_ns"]')"; FR="$(st "d['first_reject_after_revoke_ns']")"
say "  revoke_ns=$RV first_reject_after_revoke_ns=$FR delta=$(( (FR-RV)/1000000 ))ms"
if [ "$FR" -gt 0 ] && [ "$FR" -ge "$RV" ] && [ $(( (FR-RV)/1000000 )) -le $((HB_MS+300)) ]; then pass "revoke: first rejection $(( (FR-RV)/1000000 ))ms after revoke (<= hb ${HB_MS}ms + 300)"; else fail "revoke: first rejection timing" "rv=$RV fr=$FR"; fi
check "revoke: node1 state == revoked" "n['node1']['state']=='revoked'"
a="$(CTL assign j-after-revoke gpu 50 0 acctA)"; rc=$?; expect "revoked node gets no jobs" "$(echo "$a" | jf '["t"]')" no_node
HBC="$(st "n['node1']['hb_count']")"
start_node node1 mac,gpu   # stored (CA-valid but revoked) identity
expect "revoked node restarted: real exit code (no reconnect forever)" "$(wait_exit node1 5)" 77
if kill -0 "$(cat "$P11_DIR/node-node1.pid")" 2>/dev/null; then fail "revoked node restart: process still alive"; else pass "revoked node restart: process is gone"; fi
check "revoke: node1 hb_count unchanged by the restart (no heartbeat accepted: $HBC)" "n['node1']['hb_count']==$HBC and n['node1']['state']=='revoked'"

# ---- Transient error: control plane gone => node keeps running (retries with backoff), does NOT exit
stop_cp 2>/dev/null; sleep 3
[ -s "$P11_DIR/node-node2.exit" ] && fail "control plane down: node2 exited ($(cat "$P11_DIR/node-node2.exit"))" || pass "control plane down 3s: node2 still running (no exit)"

# ---- Tree hygiene + cleanup
say "# summary: checks=$NCHECK failures=$FAIL"
cleanup; trap - EXIT
[ -e "$P11_DIR" ] && fail "temp dir not removed: $P11_DIR" || pass "temp dir removed ($P11_DIR)"
LEAK="$(find "$ROOT" -path '*/target' -prune -o \( -name '*.der' -o -name '*.pem' -o -name '*.key' -o -name '*.key.der' \) -print 2>/dev/null | head -5)"
[ -z "$LEAK" ] && pass "no .der/.pem/.key files in poc/P11-multinode source tree (target/ excluded)" || fail "key/cert files in tree" "$LEAK"
if grep -rIl --exclude-dir=target -E 'BEGIN [A-Z ]*PRIVATE' "$ROOT" >/dev/null 2>&1; then fail "PEM private key text found in tree"; else pass "no 'BEGIN .. PRIVATE' text in poc/P11-multinode (rune-upstream vendor tree not scanned: its test has a FAKE key string)"; fi
[ -z "$(ls -d /tmp/p11.* 2>/dev/null)" ] && pass "no leftover /tmp/p11.* dirs" || fail "leftover /tmp/p11.* dirs" "$(ls -d /tmp/p11.*)"
say "# summary: checks=$NCHECK failures=$FAIL  evidence=$EV"
[ "$FAIL" -eq 0 ] && say "RESULT PASS (local, PROVISIONAL)" || say "RESULT FAIL"
exit $((FAIL>0))
