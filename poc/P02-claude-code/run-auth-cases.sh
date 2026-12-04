#!/bin/bash
# P02 auth cases (a)(b) against the PINNED claude binary, in an isolated HOME/CLAUDE_CONFIG_DIR, scrubbed env.
# usage: run-auth-cases.sh [claude-binary]   (default: version 2.1.322 under ~/.local/share/claude/versions)
CL=${1:-$HOME/.local/share/claude/versions/2.1.322}
S=$(mktemp -d /tmp/p02-XXXXXX); mkdir -p "$S/home" "$S/cfg" "$S/work"
run() { ( cd "$S/work" && env -i PATH=/usr/bin:/bin HOME="$S/home" CLAUDE_CONFIG_DIR="$S/cfg" TMPDIR="$S" perl -e 'alarm 60; exec @ARGV' "$CL" "$@" ); }
rc=0
case_run() { # name, args...
  local n=$1; shift; local t0=$(date +%s)
  run "$@" >"$S/$n.out" 2>"$S/$n.err" </dev/null; local e=$?
  echo "=== [$n] claude $* | exit=$e secs=$(( $(date +%s)-t0 ))"
  echo "--- stdout (first 1200B, redacted)"; head -c 1200 "$S/$n.out" | sed -E 's#(sk-[A-Za-z0-9_-]{8})[A-Za-z0-9_-]*#\1<redacted>#g; s#(Bearer )[A-Za-z0-9._-]+#\1<redacted>#g'
  echo "--- stderr (first 600B, redacted)"; head -c 600 "$S/$n.err" | sed -E 's#(sk-[A-Za-z0-9_-]{8})[A-Za-z0-9_-]*#\1<redacted>#g; s#(Bearer )[A-Za-z0-9._-]+#\1<redacted>#g'
  echo "$n $e" >> "$S/exits"
}
echo "isolated dir: $S (HOME=$S/home CLAUDE_CONFIG_DIR=$S/cfg), env scrubbed (env -i), no ANTHROPIC_* vars"
echo "##### CASE (a): metadata, not logged in"
case_run a_version --version
case_run a_help --help
case_run a_authstatus auth status
echo "##### CASE (b): account-requiring operations, not logged in"
case_run b_stream -p hello --output-format stream-json --verbose
case_run b_json -p hello --output-format json
case_run b_resume -p again --resume 00000000-0000-4000-8000-000000000000 --output-format json
case_run b_compact -p /compact --output-format json
echo "##### leftovers in isolated cfg:"; ls -A "$S/cfg"
echo "S=$S"
