#!/usr/bin/env bash
# Lô 21 evidence: the thread form at the owner's window, 1108x716, light and dark, --scale 1 and 2.
#   (a) the owner's empty thread with two child threads (debug fixture EMZA_DEV_FIXTURE=owner-empty)
#   (b) a thread with content: a reply with a list and a code block (b-reply.md)
#   (c) a thread longer than the window: the composer stays at the bottom, the content scrolls over it
#       (c-long-reply.md)
# Usage (repo root, after `cargo build -p emza-desktop`): snap.sh [set]   (default: after)
set -u
SET=${1:-after}
E=docs/delivery/runs/M2/evidence/thread-form
W=${LO21_SCRATCH:-/tmp/emza-lo21-snap-$SET}
OUT=$E/$SET
rm -rf "$W" && mkdir -p "$W/prefs" "$OUT"
: > $OUT/snap-commands.log
printf '' > "$W/prefs/shell-prefs.txt"
run() { # name theme scale env...
  local name=$1 theme=$2 scale=$3; shift 3
  local cmd="env EMZA_PREFS_DIR=$W/prefs EMZA_DEV_ROUTE=thread $* ${BIN:-target/debug/emza-desktop} --theme $theme --size 1108x716 --scale $scale --at 2.0 --snap $OUT/$name-$theme-${scale}x.png --tree $OUT/$name-$theme-${scale}x.tree.txt"
  echo "\$ $cmd" >> $OUT/snap-commands.log
  eval "$cmd" >> $OUT/snap-commands.log 2>&1
  echo "exit=$?" >> $OUT/snap-commands.log
}
for theme in light dark; do
  for scale in 1 2; do
    run a-empty   $theme $scale EMZA_DEV_FIXTURE=owner-empty
    run b-content $theme $scale EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 EMZA_DEV_REPLY_MD_FILE=$E/scripts/b-reply.md
    run c-long    $theme $scale EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 EMZA_DEV_REPLY_MD_FILE=$E/scripts/c-long-reply.md
  done
done
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
