#!/usr/bin/env bash
# Installs versioned hooks from scripts/git-hooks into .git/hooks (copy, idempotent).
set -euo pipefail
cd "$(dirname "$0")/.."
for h in scripts/git-hooks/*; do
  install -m 0755 "$h" ".git/hooks/$(basename "$h")"
  echo "installed .git/hooks/$(basename "$h")"
done
