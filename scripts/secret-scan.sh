#!/usr/bin/env bash
# Secret scan for files git would track (M2-T01c). Never prints matched values: only file:line and rule name.
# Exit 0 = no findings, 1 = findings. Deterministic, offline. Not a replacement for gitleaks (not installed here).
# Usage: scripts/secret-scan.sh [--all]   (default: tracked + untracked-not-ignored; --all adds ignored files too)
set -uo pipefail
cd "$(dirname "$0")/.."
if [ "${1:-}" = "--all" ]; then LIST=$(find . -type f -not -path './.git/*' -not -path '*/target/*' -not -path './poc/rune-upstream/*' | sed 's#^\./##')
else LIST=$(git ls-files -co --exclude-standard); fi
fail=0
# 1) file names that should never be committed
while IFS= read -r f; do
  case "$f" in
    *.pem|*.key|*.der|*.p12|*.pfx|*.keychain-db|*.env|.env|.env.*|*id_rsa*|*id_ed25519*|*.kdbx|*.sqlite|*.db|*credentials*.json)
      echo "FILE  $f (sensitive file name)"; fail=1;;
  esac
done <<< "$LIST"
# 2) content patterns (regex, case-sensitive); values are never echoed
declare -a RULES=(
  'private-key|-----BEGIN [A-Z ]*PRIVATE KEY-----'
  'aws-access-key|AKIA[0-9A-Z]{16}'
  'github-token|gh[pousr]_[A-Za-z0-9]{36,}'
  'github-fine-pat|github_pat_[A-Za-z0-9_]{20,}'
  'anthropic-key|sk-ant-[A-Za-z0-9_-]{20,}'
  'openai-key|sk-[A-Za-z0-9]{32,}'
  'google-api-key|AIza[0-9A-Za-z_-]{35}'
  'slack-token|xox[baprs]-[A-Za-z0-9-]{10,}'
  'stripe-key|[sr]k_live_[0-9A-Za-z]{16,}'
  'jwt|eyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}'
  'bearer-literal|[Aa]uthorization: *[Bb]earer +[A-Za-z0-9._-]{20,}'
  'generic-assign|(password|passwd|secret|api_?key|token)["'"'"']? *[:=] *["'"'"'][A-Za-z0-9/+_.-]{16,}["'"'"']'
)
for r in "${RULES[@]}"; do
  name="${r%%|*}"; re="${r#*|}"
  while IFS= read -r f; do
    [ -f "$f" ] || continue
    # skip binaries and this script itself
    [ "$f" = "scripts/secret-scan.sh" ] && continue
    grep -Iq . "$f" 2>/dev/null || continue
    # allowlist: lines marked 'secret-scan:allow', or holding the P04 fake fixture 'emza-poc-fake-secret-*' (owner DevOps, fixture is fake by design)
    hits=$(grep -nE -e "$re" "$f" 2>/dev/null | grep -v -e 'secret-scan:allow' -e 'emza-poc-fake-secret-' | cut -d: -f1 | head -5 | tr '\n' ',')
    [ -n "$hits" ] && { echo "RULE  $name  $f:${hits%,}"; fail=1; }
  done <<< "$LIST"
done
[ "$fail" -eq 0 ] && echo "SECRET-SCAN: PASS (0 findings)" || echo "SECRET-SCAN: FINDINGS (values not printed)"
exit "$fail"
