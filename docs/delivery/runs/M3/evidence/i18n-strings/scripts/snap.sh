#!/usr/bin/env bash
# M3-T22 evidence: the screens at the owner's window (1108x716), light and dark, 1x, in Vietnamese, from the
# binary of the commit before the conversion ("before", e302414) and from the converted code ("after").
# Every string moved to a key keeps its Vietnamese text character for character, so the two sets must be
# the same picture: compare.py diffs them pixel by pixel.
# The prefs say locale=vi so the machine's own language cannot change a snap. Debug hooks open the screens a
# snap cannot reach by a press (`EMZA_DEV_*`, `EMZA_CHAT_SCENARIO` is the fixture mode with no daemon).
# Usage (repo root): BIN=<binary> snap.sh <before|after>
set -u
SET=${1:-after}
E=docs/delivery/runs/M3/evidence/i18n-strings
W=${I18N22_SCRATCH:-/tmp/emza-i18n22-snap-$SET}
OUT=$E/$SET
rm -rf "$W" && mkdir -p "$W/prefs" "$OUT"
: > $OUT/snap-commands.log
printf 'locale=vi\n' > "$W/prefs/shell-prefs.txt"
run() { # name theme size env...
  local name=$1 theme=$2 size=$3; shift 3
  local cmd="env EMZA_PREFS_DIR=$W/prefs EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 $* ${BIN:-target/debug/emza-desktop} --theme $theme --size $size --scale 1 --at 2.0 --snap $OUT/$name-$theme.png --tree $OUT/$name-$theme.tree.txt"
  echo "\$ $cmd" >> $OUT/snap-commands.log
  eval "$cmd" >> $OUT/snap-commands.log 2>&1
  echo "exit=$?" >> $OUT/snap-commands.log
}
for theme in light dark; do
  run feed            $theme 1108x716
  run thread          $theme 1108x716 EMZA_DEV_ROUTE=thread
  run thread-files    $theme 1108x716 EMZA_DEV_ROUTE=thread EMZA_DEV_ATTACH=chips,sent
  run thread-empty    $theme 1108x716 EMZA_DEV_ROUTE=thread EMZA_DEV_FIXTURE=owner-empty
  run inspector       $theme 1108x716 EMZA_DEV_ROUTE=thread EMZA_DEV_INSPECTOR=1
  run palette         $theme 1108x716 EMZA_DEV_ROUTE=thread EMZA_DEV_PALETTE=1
  run settings        $theme 1108x716 EMZA_DEV_SETTINGS=1
  run project-menu    $theme 1108x716 EMZA_DEV_PROJECT_MENU=1
  run drawer          $theme 480x716  EMZA_DEV_DRAWER=1
done
run inspector-tools light 1108x716 EMZA_DEV_ROUTE=thread EMZA_DEV_INSPECTOR=1 EMZA_DEV_INSPECTOR_TAB=tools
run inspector-raw   light 1108x716 EMZA_DEV_ROUTE=thread EMZA_DEV_INSPECTOR=1 EMZA_DEV_INSPECTOR_TAB=raw
run thread-failed   light 1108x716 EMZA_DEV_ROUTE=thread EMZA_DEV_SCENARIO=failed
run thread-interrupted light 1108x716 EMZA_DEV_ROUTE=thread EMZA_DEV_SCENARIO=interrupted
run thread-missing-usage light 1108x716 EMZA_DEV_ROUTE=thread EMZA_DEV_SCENARIO=missing-usage
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
