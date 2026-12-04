#!/usr/bin/env bash
# Lô 18.1 evidence: the Lô 18 scenes (a) and (c) with attachments as cards, at the owner's window
# 1108x716, light and dark, --scale 1 and 2.
#   (a) the thread: a card of every kind in the composer (stored, still reading, over the limit, error),
#       the provider's line under them, and the files of the first message under it
#   (c) the feed's composer with cards and words
# `EMZA_DEV_ATTACH` is a debug-build hook (cards are made, nothing goes to a daemon). "before" is the binary
# of `e0bab16` (Lô 18 chips, same hook), "after" the app of this change.
# Usage (repo root): BIN=<binary> snap.sh <before|after>
set -u
SET=${1:-after}
E=docs/delivery/runs/M2/evidence/attachment-cards
W=${LAC_SCRATCH:-/tmp/emza-lac-snap-$SET}
OUT=$E/$SET
rm -rf "$W" && mkdir -p "$W/prefs" "$OUT"
: > $OUT/snap-commands.log
printf '' > "$W/prefs/shell-prefs.txt"
run() { # name theme scale env...
  local name=$1 theme=$2 scale=$3; shift 3
  local cmd="env EMZA_PREFS_DIR=$W/prefs $* ${BIN:-target/debug/emza-desktop} --theme $theme --size 1108x716 --scale $scale --at 2.0 --snap $OUT/$name-$theme-${scale}x.png --tree $OUT/$name-$theme-${scale}x.tree.txt"
  echo "\$ $cmd" >> $OUT/snap-commands.log
  eval "$cmd" >> $OUT/snap-commands.log 2>&1
  echo "exit=$?" >> $OUT/snap-commands.log
}
COMMON="EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000"
THREAD="EMZA_DEV_ROUTE=thread $COMMON"
for theme in light dark; do
  for scale in 1 2; do
    run a-thread-chips $theme $scale $THREAD EMZA_DEV_ATTACH=chips,sent
    run c-feed-chips   $theme $scale $COMMON EMZA_DEV_ATTACH=feed EMZA_DEV_FEED_DRAFT="'Phân tích ba báo cáo này'"
  done
done
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
