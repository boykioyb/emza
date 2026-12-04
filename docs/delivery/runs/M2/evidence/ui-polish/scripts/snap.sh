#!/usr/bin/env bash
# Lô 13 evidence: the four screens (empty, "Group mới" dialog, feed, thread) in light and dark, at
# --scale 1 (the owner's 1920x1080 1x screen) and --scale 2, offscreen with `emza-desktop --snap`.
# Usage (repo root, after `cargo build -p emza-desktop`): snap.sh before|after
set -u
SET=${1:?before|after}
E=docs/delivery/runs/M2/evidence/ui-polish
W=${LO13_SCRATCH:-/tmp/emza-lo13-snap}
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
  done
done
# Extras (1x): the ring of the keyboard's card, the ⌘K palette, and a dialog in high contrast.
mkdir -p "$W/prefs-hc" && echo high_contrast=true > "$W/prefs-hc/shell-prefs.txt"
for theme in light dark; do
  run feed-keyboard $theme 1 EMZA_DEV_FEED_KEYBOARD=1
  run palette $theme 1 EMZA_DEV_PALETTE=1
done
OLD_W=$W; W=$W/hc-run
mkdir -p "$W"; cp -r "$OLD_W/prefs-hc" "$W/prefs"
run dialog-hc light 1 EMZA_DEV_DIALOG=group
run dialog-hc dark 1 EMZA_DEV_DIALOG=group
W=$OLD_W
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
