#!/usr/bin/env bash
# Self-test of check-query-boundaries.py using synthetic trees; no repository source is scanned here.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

mkdir -p "$tmp/clean/crates/application/src" "$tmp/bad/crates/application/src" "$tmp/bad/packages/providers/x/src"
cat > "$tmp/clean/crates/application/src/ok.rs" <<'RS'
/// Documentation may mention MATCH and LIMIT -1; comments are not executable SQL.
pub fn bounded() -> &'static str { "SELECT * FROM t WHERE id = ?1 LIMIT 1" }
RS

python3 scripts/check-query-boundaries.py --root "$tmp/clean" >/dev/null

cat > "$tmp/bad/crates/application/src/bad.rs" <<'RS'
pub fn bad() -> &'static str { "SELECT * FROM fts WHERE body MATCH ?1 LIMIT -1" }
RS
cat > "$tmp/bad/packages/providers/x/src/main.rs" <<'RS'
fn main() { println!("~/.emza/emza.sqlite"); }
RS
if python3 scripts/check-query-boundaries.py --root "$tmp/bad" >"$tmp/out" 2>&1; then
  echo "negative fixture unexpectedly passed" >&2
  exit 1
fi
grep -q 'fts-match-outside-storage' "$tmp/out"
grep -q 'unbounded-limit' "$tmp/out"
grep -q 'provider-db-path' "$tmp/out"
echo "QUERY-BOUNDARIES-SELFTEST: PASS"
