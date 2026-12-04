#!/usr/bin/env bash
# Lô 18 evidence: the composers with attachments at the owner's window, 1108x716, light and dark, --scale 1 and 2.
#   (a) the thread: a chip of every kind in the composer (stored, still reading, over the limit, error),
#       and the files of the first message under it
#   (b) the thread with a drag over the screen: the frame lit, "Thả tệp để đính kèm"
#   (c) the feed's composer with chips and words      (d) the feed with a drag over it
# `EMZA_DEV_ATTACH` is a debug-build hook (chips are made, nothing goes to a daemon); a build without
# it (BIN of the commit before) draws the same screens with no chips: that is "before".
# Usage (repo root, after `cargo build -p emza-desktop`): snap.sh [set]   (default: after)
set -u
SET=${1:-after}
E=docs/delivery/runs/M2/evidence/attachments-ui
W=${LO18_SCRATCH:-/tmp/emza-lo18-snap-$SET}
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
    run b-thread-drop  $theme $scale $THREAD EMZA_DEV_ATTACH=drop
    run c-feed-chips   $theme $scale $COMMON EMZA_DEV_ATTACH=feed EMZA_DEV_FEED_DRAFT="'Phân tích ba báo cáo này'"
    run d-feed-drop    $theme $scale $COMMON EMZA_DEV_ATTACH=feed-drop
  done
done
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
