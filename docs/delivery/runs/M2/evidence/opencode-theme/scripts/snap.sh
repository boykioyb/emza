#!/usr/bin/env bash
# Lô 19 evidence: the empty group, the feed and the thread, light and dark at --scale 1 and
# --scale 2, plus the ⌘K palette at 1x, offscreen with `emza-desktop --snap`; same mock (`normal`,
# 10 s) as Lô 13 to 16, window 1280x820 (the size of the Rune demo images).
# Usage (repo root): snap.sh <binary> <set>   e.g. snap.sh target/debug/emza-desktop after
# `before` is the same script on the binary of `m2/composer-polish` a03a85e (Lô 16.1, before the
# theme); `after` is the binary with the OpenCode theme.
set -u
BIN=${1:?binary}
SET=${2:?before|after}
E=docs/delivery/runs/M2/evidence/opencode-theme
W=${LO19_SCRATCH:-/tmp/emza-lo19-snap-$SET}
OUT=$E/$SET
rm -rf "$W" && mkdir -p "$W/prefs" "$OUT"
: > $OUT/snap-commands.log
printf '' > "$W/prefs/shell-prefs.txt"
run() { # name theme scale env...
  local name=$1 theme=$2 scale=$3; shift 3
  local cmd="env EMZA_PREFS_DIR=$W/prefs EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 $* $BIN --theme $theme --size 1280x820 --scale $scale --at 2.0 --snap $OUT/$name-$theme-${scale}x.png --tree $OUT/$name-$theme-${scale}x.tree.txt"
  echo "\$ $cmd" >> $OUT/snap-commands.log
  eval "$cmd" >> $OUT/snap-commands.log 2>&1
  echo "exit=$?" >> $OUT/snap-commands.log
}
for theme in light dark; do
  for scale in 1 2; do
    run empty  $theme $scale EMZA_DEV_EMPTY=1
    run feed   $theme $scale
    run thread $theme $scale EMZA_DEV_ROUTE=thread
  done
  run palette $theme 1 EMZA_DEV_PALETTE=1
done
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
