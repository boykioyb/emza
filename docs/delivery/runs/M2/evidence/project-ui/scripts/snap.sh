#!/usr/bin/env bash
# Lô 14.2 evidence: the project switcher. Feed (first project), the menu open, the second (empty)
# project, the "Dự án mới" dialog, light and dark at --scale 1 and --scale 2, and the drawer of a
# narrow window with the menu open (1x). Offscreen with `emza-desktop --snap`; same mock (`normal`,
# 10 s) and window (1280x800) as Lô 13 and Lô 15.
# Usage (repo root, after `cargo build -p emza-desktop`): snap.sh after
# (`before/` is Lô 15's `shell-native/after/`: the same code but for the switcher.)
set -u
SET=${1:?after}
E=docs/delivery/runs/M2/evidence/project-ui
W=${LO142_SCRATCH:-/tmp/emza-lo142-snap}
OUT=$E/$SET
rm -rf "$W" && mkdir -p "$W/prefs" "$OUT"
: > $OUT/snap-commands.log
printf '' > "$W/prefs/shell-prefs.txt"
run() { # name theme scale size env...
  local name=$1 theme=$2 scale=$3 size=$4; shift 4
  local cmd="env EMZA_PREFS_DIR=$W/prefs EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 $* target/debug/emza-desktop --theme $theme --size $size --scale $scale --at 2.0 --snap $OUT/$name-$theme-${scale}x.png --tree $OUT/$name-$theme-${scale}x.tree.txt"
  echo "\$ $cmd" >> $OUT/snap-commands.log
  eval "$cmd" >> $OUT/snap-commands.log 2>&1
  echo "exit=$?" >> $OUT/snap-commands.log
}
for theme in light dark; do
  for scale in 1 2; do
    run feed    $theme $scale 1280x800
    run menu    $theme $scale 1280x800 EMZA_DEV_PROJECT_MENU=1
    run second  $theme $scale 1280x800 EMZA_DEV_PROJECT=second
    run dialog  $theme $scale 1280x800 EMZA_DEV_DIALOG=project
  done
  run drawer-menu $theme 1 420x800 EMZA_DEV_DRAWER=1 EMZA_DEV_PROJECT_MENU=1
done
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
