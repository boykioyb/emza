#!/usr/bin/env bash
# M2-T16c: one command to open the native desktop app talking to the REAL daemon (emza-server)
# with the mock provider (the built-in package `emza/mock-provider`, seeded into the registry of the temp
# database and started from its hashed directory: R2-44) over a private UDS. No network, no credentials, no real CLI, no spend.
# Everything lives in a fresh 0700 temp dir; ~/.emza is never read or written.
#
# Usage:
#   scripts/dev-desktop.sh           # build, start daemon (dev channel + mock scenario `demo`), open the app window
#   scripts/dev-desktop.sh --check   # headless: real daemon per scenario + the desktop's own live
#                                    # source/composer/views (ignored test), no window
# Env:
#   EMZA_MOCK_SCENARIO  demo (default when opening the app: Markdown, several tools, three turns) |
#                       usage | no_usage | error | slow | disconnect | no_interrupt
#                       (`--check` always runs usage, no_usage and slow, whatever this says)
#   CARGO_TARGET_DIR    honoured (default target/)
# Exit: 0 ok (app closed normally / check passed) | 1 check failed | 2 build or harness error
#       | daemon refusal codes as named below (78 config, 73 DB/socket, 75 socket busy, ...).
set -uo pipefail
cd "$(dirname "$0")/.."
ROOT="$(pwd -P)"
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target}"
case "$TARGET" in /*) ;; *) TARGET="$ROOT/$TARGET" ;; esac
MODE="${1:-open}"
SCENARIO="${EMZA_MOCK_SCENARIO:-demo}"

case "$MODE" in
  open|--check) ;;
  -h|--help) sed -n '2,17p' "$0"; exit 0 ;;
  *) echo "unknown option: $MODE (use --check or no argument)"; exit 2 ;;
esac
case "$SCENARIO" in
  demo|usage|no_usage|error|slow|disconnect|no_interrupt) ;;
  *) echo "EMZA_MOCK_SCENARIO=$SCENARIO is not a mock scenario"; exit 2 ;;
esac

TMP="$(mktemp -d /tmp/emza-desktop.XXXXXX)" || exit 2
chmod 700 "$TMP"
SOCK="$TMP/emza.sock"
DAEMON_PID=""
APP_PID=""

cleanup() {
  local rc=$?
  [ -n "$APP_PID" ] && { kill "$APP_PID" 2>/dev/null; wait "$APP_PID" 2>/dev/null; }
  [ -n "$DAEMON_PID" ] && { kill "$DAEMON_PID" 2>/dev/null; wait "$DAEMON_PID" 2>/dev/null; }
  rm -rf "$TMP"
  [ -e "$TMP" ] && { echo "CLEANUP: could not remove $TMP"; [ "$rc" -eq 0 ] && rc=1; }
  exit "$rc"
}
trap cleanup EXIT
trap 'exit 130' INT TERM

daemon_rc_name() {
  case "$1" in
    78) echo "78 = bad daemon config or local state a restart cannot fix (EMZA_* env, the dev/test provider on stable, a provider package that is not installed, not enabled, quarantined or does not match its hash, provider not spawnable, database written by a newer version of Emza)" ;;
    73) echo "73 = DB or socket could not be created / not private" ;;
    69) echo "69 = transport: service unavailable" ;;
    64) echo "64 = daemon usage error" ;;
    75) echo "75 = socket is already served by another daemon" ;;
    70) echo "70 = internal daemon error" ;;
    *) echo "$1 = unexpected daemon exit" ;;
  esac
}

start_daemon() { # scenario [tag] ; 0 when the socket is served; a tag keeps another database
  [ -n "$DAEMON_PID" ] && { kill "$DAEMON_PID" 2>/dev/null; wait "$DAEMON_PID" 2>/dev/null; }
  DAEMON_PID=""
  rm -f "$SOCK"
  local db="$TMP/db-$1${2:+-$2}" i rc
  mkdir -p "$db" && chmod 700 "$db"
  EMZA_CHANNEL=dev \
  EMZA_MOCK_SCENARIO="$1" \
  EMZA_DB="$db/emza.sqlite" \
  EMZA_SOCKET="$SOCK" \
    "$TARGET/debug/emza-server" >"$TMP/daemon-$1.log" 2>&1 &
  DAEMON_PID=$!
  for i in $(seq 1 100); do
    [ -S "$SOCK" ] && kill -0 "$DAEMON_PID" 2>/dev/null && return 0
    if ! kill -0 "$DAEMON_PID" 2>/dev/null; then
      wait "$DAEMON_PID"; rc=$?; DAEMON_PID=""
      echo "daemon refused to start: $(daemon_rc_name "$rc")"
      echo "daemon log: $(head -c 400 "$TMP/daemon-$1.log")"
      return "$rc"
    fi
    sleep 0.1
  done
  echo "daemon did not serve $SOCK within 10s"
  return 2
}

echo "== build (offline, locked)"
cargo build --offline --locked -p emza-server -p emza-providers-mock -p emza-desktop || exit 2

if [ "$MODE" = "--check" ]; then
  echo "== build the live-daemon test"
  cargo test --offline --locked -p emza-desktop --no-run >/dev/null 2>&1 || exit 2
  FAILS=0
  for sc in usage no_usage slow; do
    start_daemon "$sc" || exit $?
    echo "== [$sc] desktop live source + composer against the real daemon"
    if EMZA_T16C_SOCKET="$SOCK" EMZA_T16C_SCENARIO="$sc" \
       cargo test --offline --locked -p emza-desktop -- --ignored --exact \
         chat::tests_live_daemon::t16c_real_daemon_round_trip_through_the_composer >"$TMP/test-$sc.log" 2>&1; then
      echo "PASS  [$sc] $(grep -E '^test result' "$TMP/test-$sc.log")"
    else
      echo "FAIL  [$sc]"; grep -A2 -E 'panicked|assert|timed out|test result' "$TMP/test-$sc.log" | head -12
      FAILS=$((FAILS + 1))
    fi
  done
  # Lô 18: attachments against the real daemon, on a database of their own (a fresh daemon: the
  # first card of the feed is the thread the test makes). The mock provider reads every byte of
  # what it is given and says its name, size and the start of its sha256.
  start_daemon usage attach || exit $?
  echo "== [attachments] a dropped file, a pasted image and a chosen file, read back by the provider"
  if EMZA_T16C_SOCKET="$SOCK" \
     cargo test --offline --locked -p emza-desktop -- --ignored --exact \
       chat::tests_live_daemon::t18_real_daemon_takes_a_file_and_a_pasted_image >"$TMP/test-attach.log" 2>&1; then
    echo "PASS  [attachments] $(grep -E '^test result' "$TMP/test-attach.log")"
  else
    echo "FAIL  [attachments]"; grep -A2 -E 'panicked|assert|timed out|test result' "$TMP/test-attach.log" | head -12
    FAILS=$((FAILS + 1))
  fi
  [ "$FAILS" -eq 0 ] || { echo "DEV-DESKTOP CHECK: FAIL ($FAILS)"; exit 1; }
  echo "DEV-DESKTOP CHECK: PASS (real daemon + mock provider, no window opened)"
  exit 0
fi

start_daemon "$SCENARIO" || exit $?
echo "== daemon up (mock scenario: $SCENARIO, private temp dir, removed on exit)"
echo "== opening Emza desktop (close the window or Ctrl+C to stop both)"
EMZA_DESKTOP_SOURCE=live EMZA_SOCKET="$SOCK" "$TARGET/debug/emza-desktop" &
APP_PID=$!
wait "$APP_PID"
APP_RC=$?
APP_PID=""
[ "$APP_RC" -ne 0 ] && echo "emza-desktop exited with $APP_RC"
exit "$APP_RC"
