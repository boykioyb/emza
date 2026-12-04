#!/usr/bin/env bash
# P15 gate: fmt, clippy, tests, then prove no process or temp dir is left behind. Exit 0 only if all pass.
set -u; cd "$(dirname "$0")"
fail=0; step() { echo "== $*"; "$@" || { echo "FAIL: $*"; fail=1; }; }
step cargo fmt --check
step cargo clippy --all-targets -- -D warnings
step cargo test
sleep 1
left="$(pgrep -fl 'p15-worker|target/debug/p15 ' || true)"
[ -z "$left" ] && echo "PASS no p15 process left" || { echo "FAIL leftover processes:"; echo "$left"; fail=1; }
tmp="$(ls -d "${TMPDIR:-/tmp}"/p15-* /tmp/p15-* 2>/dev/null | head -3)"
[ -z "$tmp" ] && echo "PASS no p15-* temp dirs left" || { echo "FAIL leftover temp: $tmp"; fail=1; }
leak="$(find . -path ./target -prune -o \( -name '*.der' -o -name '*.pem' -o -name '*.key*' \) -print)"
[ -z "$leak" ] && echo "PASS no key/cert files in tree" || { echo "FAIL $leak"; fail=1; }
exit $fail
