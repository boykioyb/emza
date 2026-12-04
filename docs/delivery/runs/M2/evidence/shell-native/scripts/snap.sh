#!/usr/bin/env bash
# Lô 15 evidence: empty, "Group mới" dialog, feed, thread, plus the feed with an unread group, in
# light and dark at --scale 1 and --scale 2, offscreen with `emza-desktop --snap`; the palette and
# the keyboard ring at 1x. Same mock (`normal`, 10 s) and window (1280x800) as Lô 13's.
# Usage (repo root, after `cargo build -p emza-desktop`): snap.sh after
# (`before/` is Lô 13's `ui-polish/after/`: the same code as `m2/integration` b228848, so no second run.)
set -u
SET=${1:?after}
E=docs/delivery/runs/M2/evidence/shell-native
W=${LO15_SCRATCH:-/tmp/emza-lo15-snap}
OUT=$E/$SET
rm -rf "$W" && mkdir -p "$W/prefs" "$OUT"
: > $OUT/snap-commands.log
printf '' > "$W/prefs/shell-prefs.txt"
run() { # name theme scale env...
  local name=$1 theme=$2 scale=$3; shift 3
  local cmd="env EMZA_PREFS_DIR=$W/prefs EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 $* target/debug/emza-desktop --theme $theme --size 1280x800 --scale $scale --at 2.0 --snap $OUT/$name-$theme-${scale}x.png --tree $OUT/$name-$theme-${scale}x.tree.txt"
  echo "\$ $cmd" >> $OUT/snap-commands.log
  eval "$cmd" >> $OUT/snap-commands.log 2>&1
  echo "exit=$?" >> $OUT/snap-commands.log
}
for theme in light dark; do
  for scale in 1 2; do
    run empty  $theme $scale EMZA_DEV_EMPTY=1
    run dialog $theme $scale EMZA_DEV_DIALOG=group
    run feed   $theme $scale
    run thread $theme $scale EMZA_DEV_ROUTE=thread
    run feed-unread $theme $scale EMZA_DEV_UNREAD=1
  done
done
for theme in light dark; do
  run feed-keyboard $theme 1 EMZA_DEV_FEED_KEYBOARD=1
  run palette $theme 1 EMZA_DEV_PALETTE=1
done
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
