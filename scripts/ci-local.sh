#!/usr/bin/env bash
# Local CI gate for the Emza workspace (M2-T01, testing-ci.md). Deterministic, no credentials.
# Defaults to offline (no network, no cost); set CARGO_NET_OFFLINE=false to allow fetching.
# ADR-0016: these checks are the blocking gate while QA review runs post-hoc.
# Usage: scripts/ci-local.sh            # exit 0 only if every gate passes
set -uo pipefail
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"
export CARGO_TERM_COLOR=never

declare -a NAMES=() CODES=()
gate() { # name expected_exit cmd...
  local name="$1" want="$2"; shift 2
  echo "== $name: $*"
  "$@"
  local got=$?
  NAMES+=("$name"); CODES+=("$got/$want")
  [ "$got" -eq "$want" ] || echo "!! $name: exit $got, expected $want"
}
check_graph() {
  python3 -c "$(sed -n '/^```python check-graph/,/^```$/p' docs/architecture/dependency-graph.md | sed '1d;$d')" \
    docs/architecture/dependency-graph.md "$@"
}

gate fmt                0 cargo fmt --all -- --check
gate check              0 cargo check --workspace --all-targets --locked
gate clippy             0 cargo clippy --workspace --all-targets --locked -- -D warnings
gate test               0 cargo test --workspace --locked
gate doctest            0 cargo test --workspace --doc --locked
gate check-architecture 0 cargo run --quiet --locked -p xtask -- check-architecture
gate arch-selftest      1 cargo run --quiet --locked -p xtask -- check-architecture --inject domain:storage
# ADR-0017: no new hand-drawn pattern the Rune kit already ships (ratchet baseline in
# docs/ui/rune-kit-gap-audit.md); the self-test injects a raw text_input into a view.
gate kit-guard          0 cargo run --quiet --locked -p xtask -- check-ui-kit
gate kit-guard-selftest 1 cargo run --quiet --locked -p xtask -- check-ui-kit \
  --inject 'apps/desktop/src/chat/view.rs:let probe = text_input(&draft, style);'
gate check-graph        0 check_graph
gate graph-selftest     1 check_graph --inject-crate domain:storage
# M2 G5 hard source invariants: no LIMIT -1, raw FTS MATCH only in storage, no DB path literals
# in provider packages. This is incremental evidence, not the full method-by-method scope matrix.
gate query-boundaries   0 python3 scripts/check-query-boundaries.py
gate query-boundaries-selftest 0 scripts/test-check-query-boundaries.sh
# cargo-deny needs the public RustSec advisory DB (network, free). ci-local is offline by default,
# so the gate is opt-out only when explicitly asked: EMZA_CI_DENY=0 skips it (prints SKIPPED, never PASS).
if [ "${EMZA_CI_DENY:-1}" = "0" ]; then
  echo "== cargo-deny: SKIPPED (EMZA_CI_DENY=0)"
else
  gate cargo-deny 0 cargo deny check
fi

echo; echo "== summary (got/expected)"
fail=0
for i in "${!NAMES[@]}"; do
  echo "${NAMES[$i]} ${CODES[$i]}"
  got="${CODES[$i]%/*}"; want="${CODES[$i]#*/}"
  [ "$got" -eq "$want" ] || fail=1
done
[ "$fail" -eq 0 ] && echo "CI-LOCAL: PASS" || echo "CI-LOCAL: FAIL"
exit "$fail"
