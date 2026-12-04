# Sourced by the other scripts. Runs Dev-1's reference binaries (p11-cp, p11-node, p11-ctl) from the crate root.
# Needs P11_DIR: private 0700 temp dir (certs/keys are generated inside it at run time, never in the source tree).
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="$ROOT/target/debug"
CPDIR="${P11_DIR:-/nonexistent}/cp"
need_dir() { [ -n "${P11_DIR:-}" ] && [ -d "$P11_DIR" ] || { echo "P11_DIR not set / missing" >&2; exit 64; }; }
now_ms() { python3 -I -c 'import time;print(time.time_ns()//1000000)'; }
CTL() { "$BIN/p11-ctl" "$1" "$CPDIR" "${@:2}"; }
# st '<python expr over d = status JSON>'  (prints the value; nothing on error)
st() { CTL status | python3 -I -c "import sys,json;d=json.load(sys.stdin);n={x['id']:x for x in d['nodes']};print($1)" 2>/dev/null; }
mint() { CTL token "${1:-30000}" | python3 -I -c 'import sys,json;print(json.load(sys.stdin)["token"])'; }

start_cp() { # start_cp [hb_timeout_ms]
  mkdir -p "$CPDIR" "$P11_DIR/logs"; chmod 700 "$P11_DIR" "$CPDIR"
  "$BIN/p11-cp" "$CPDIR" "${1:-2000}" >"$P11_DIR/logs/cp.out" 2>&1 &
  echo $! >"$P11_DIR/cp.pid"
  for _ in $(seq 1 100); do [ -f "$CPDIR/ready" ] && return 0; sleep 0.1; done
  echo "control plane did not come up" >&2; return 1
}
# start_node NAME CAPS [TOKEN]: runs p11-node in the background; its REAL exit code goes to $P11_DIR/node-NAME.exit,
# the node pid to node-NAME.pid. Token is passed via env (kept out of the process list). Reuses the stored identity when TOKEN is empty.
start_node() {
  local n="$1" caps="$2" tok="${3:-}"
  mkdir -p "$P11_DIR/node-$n" "$P11_DIR/logs"; chmod 700 "$P11_DIR/node-$n"
  rm -f "$P11_DIR/node-$n.exit"
  (
    [ -n "$tok" ] && export P11_ENROLL_TOKEN="$tok"
    "$BIN/p11-node" "$P11_DIR/node-$n" "$n" "$caps" "$CPDIR/ca.der" \
      "127.0.0.1:$(cat "$CPDIR/enroll.port")" "127.0.0.1:$(cat "$CPDIR/node.port")" "${HB_MS:-400}" \
      >>"$P11_DIR/logs/node-$n.out" 2>&1 &
    echo $! >"$P11_DIR/node-$n.pid"
    wait $!; echo $? >"$P11_DIR/node-$n.exit"
  ) 2>/dev/null &
  for _ in $(seq 1 50); do [ -s "$P11_DIR/node-$n.pid" ] && break; sleep 0.05; done
}
# wait_exit NAME TIMEOUT_S -> prints the exit code, or "running" if the process is still alive after the timeout
wait_exit() {
  local i; for i in $(seq 1 $(( $2 * 20 ))); do
    [ -s "$P11_DIR/node-$1.exit" ] && { cat "$P11_DIR/node-$1.exit"; return 0; }; sleep 0.05
  done; echo running
}
stop_node() { kill -TERM "$(cat "$P11_DIR/node-$1.pid")" 2>/dev/null; }                    # graceful (SIGTERM)
kill_node() { kill -KILL "$(cat "$P11_DIR/node-$1.pid")" && now_ms; }                      # crash (SIGKILL); prints unix ms
stop_cp() { kill -TERM "$(cat "$P11_DIR/cp.pid" 2>/dev/null)" 2>/dev/null; return 0; }
