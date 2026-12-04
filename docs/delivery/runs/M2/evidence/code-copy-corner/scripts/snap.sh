#!/usr/bin/env bash
# Lô 21.1 evidence: the copy button of a code block, at the owner's window (1108x716), 1x.
# The reply is the `demo` scenario's code turn (packages/providers/mock/src/demo.rs, TURN_CODE), read
# from demo-reply.md by the debug hook EMZA_DEV_REPLY_MD_FILE. "hover" moves the pointer onto the block
# first (`--script hover.json`), "rest" does not.
# Usage (repo root): BIN=<binary> snap.sh <before|after>
set -u
SET=${1:-after}
E=docs/delivery/runs/M2/evidence/code-copy-corner
W=/tmp/emza-lo211-snap-$SET
OUT=$E/$SET
rm -rf "$W" && mkdir -p "$W/prefs" "$OUT"
: > $OUT/snap-commands.log
printf '' > "$W/prefs/shell-prefs.txt"
run() { # name theme extra-flags
  local name=$1 theme=$2; shift 2
  local cmd="env EMZA_PREFS_DIR=$W/prefs EMZA_DEV_ROUTE=thread EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 EMZA_DEV_REPLY_MD_FILE=$E/scripts/demo-reply.md ${BIN:?set BIN} --theme $theme --size 1108x716 --scale 1 --at 2.0 $* --snap $OUT/$name-$theme-1x.png --tree $OUT/$name-$theme-1x.tree.txt"
  echo "\$ $cmd" >> $OUT/snap-commands.log
  eval "$cmd" >> $OUT/snap-commands.log 2>&1
  echo "exit=$?" >> $OUT/snap-commands.log
}
run rest  light
run hover light "--script $E/scripts/hover.json"
run rest  dark
run hover dark  "--script $E/scripts/hover.json"
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
