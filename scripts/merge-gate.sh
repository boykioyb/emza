#!/usr/bin/env bash
# Temporary local merge gate (M2-R2-53, plan 5.6 option C). NOT a replacement for independent CI.
# Runs scripts/ci-local.sh and stores the log, named by the merge inputs, under
# docs/delivery/runs/M2/evidence/merge-gate/. Called by scripts/git-hooks/pre-merge-commit.
# Usage: scripts/merge-gate.sh [--dry-run]
#   --dry-run   do not run ci-local; write a log marked DRY-RUN to a temp dir (or EMZA_MERGE_GATE_LOGDIR)
# Env: EMZA_MERGE_GATE_FORCE_FAIL=1  simulate a failing ci-local (exit 1) to test blocking.
#      EMZA_MERGE_GATE_LOGDIR=dir    override the log directory.
# Note: in pre-merge-commit the merge commit does not exist yet, so the log is keyed by
# HEAD (first parent), MERGE_HEAD (merged tip) and the tree hash that will be committed.
# The merge commit hash is only known after the commit; record it with `git log -1` afterwards.
set -uo pipefail
cd "$(dirname "$0")/.."
dry=0
[ "${1:-}" = "--dry-run" ] && dry=1

short() { git rev-parse --verify -q --short=12 "$1" 2>/dev/null || echo none; }
head_h=$(short HEAD)
merge_h=$(short MERGE_HEAD)
tree_h=$(git write-tree 2>/dev/null | cut -c1-12)
[ -n "$tree_h" ] || tree_h=notree
if [ -n "${EMZA_MERGE_GATE_LOGDIR:-}" ]; then dir="$EMZA_MERGE_GATE_LOGDIR"
elif [ "$dry" -eq 1 ]; then dir="$(mktemp -d "${TMPDIR:-/tmp}/emza-merge-gate.XXXXXX")"
else dir="docs/delivery/runs/M2/evidence/merge-gate"; fi
mkdir -p "$dir"
log="$dir/merge-${head_h}+${merge_h}-tree-${tree_h}.log"

{
  echo "merge-gate: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "head=$(git rev-parse HEAD 2>/dev/null) merge_head=$(git rev-parse --verify -q MERGE_HEAD 2>/dev/null || echo none) tree=$tree_h"
  echo "branch=$(git rev-parse --abbrev-ref HEAD 2>/dev/null) dry_run=$dry"
} > "$log"

if [ "$dry" -eq 1 ]; then
  echo "DRY-RUN: ci-local not executed (this proves nothing about the code)" >> "$log"
  code=0
elif [ "${EMZA_MERGE_GATE_FORCE_FAIL:-0}" = "1" ]; then
  echo "FORCED FAILURE (EMZA_MERGE_GATE_FORCE_FAIL=1)" >> "$log"
  code=1
else
  scripts/ci-local.sh >> "$log" 2>&1
  code=$?
fi
echo "merge-gate-exit=$code" >> "$log"
echo "merge-gate: exit $code, log $log"
exit "$code"
