#!/bin/bash
# P02-F01: observe CLI egress on ca (b) without MITM, via local CONNECT proxy.
# usage: run-f01.sh [claude-binary]
set -u
CL=${1:-$HOME/.local/share/claude/versions/2.1.322}
HERE="$(cd "$(dirname "$0")" && pwd)"
S=$(mktemp -d /tmp/p02f01-XXXXXX)
mkdir -p "$S/home" "$S/cfg" "$S/work"
PORT=18899

run_case() { # name, extra_env (string, may be empty), proxy_mode
  local name=$1 extra_env=$2 mode=$3
  local log="$S/$name.proxy.jsonl"
  : > "$log"
  python3 -I "$HERE/log-proxy.py" "$mode" "$PORT" "$log" >"$S/$name.proxy.out" 2>&1 &
  local ppid=$!
  sleep 0.4
  ( cd "$S/work" && env -i PATH=/usr/bin:/bin HOME="$S/home" CLAUDE_CONFIG_DIR="$S/cfg" TMPDIR="$S" \
      HTTPS_PROXY="http://127.0.0.1:$PORT" HTTP_PROXY="http://127.0.0.1:$PORT" \
      $extra_env \
      perl -e 'alarm 30; exec @ARGV' "$CL" -p hello --output-format json \
      >"$S/$name.out" 2>"$S/$name.err" </dev/null )
  local e=$?
  kill "$ppid" 2>/dev/null
  wait "$ppid" 2>/dev/null
  echo "=== [$name] mode=$mode extra_env=[$extra_env] exit=$e"
  echo "--- stdout (redacted)"; sed -E 's#(sk-[A-Za-z0-9_-]{8})[A-Za-z0-9_-]*#\1<redacted>#g' "$S/$name.out"
  echo "--- stderr (redacted, first 400B)"; head -c 400 "$S/$name.err"
  echo "--- proxy log ($log):"; cat "$log" 2>/dev/null
  echo "$name $e" >> "$S/exits"
}

echo "isolated dir: $S"
echo "##### case F01-log: HTTPS_PROXY log-mode (allow+log), no disable var, chưa đăng nhập"
run_case f01_log "" log
echo
echo "##### case F01-denyall: HTTPS_PROXY deny-all (403 mọi CONNECT), kỳ vọng vẫn báo lỗi auth rõ, không treo"
run_case f01_denyall "" deny-all
echo
echo "##### case F01-nonessential: + CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1, proxy log-mode"
run_case f01_nonessential "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1" log
echo
echo "S=$S"
