#!/usr/bin/env bash
# M3-T21 evidence: the Settings screen at the owner's window (1108x716), light, 1x.
#   before: the binary of e6c7f06 (no language picker, Vietnamese words written in the code)
#   after : this branch, with the prefs file saying locale=vi | ja | en (no daemon: `EMZA_CHAT_SCENARIO`
#           is the fixture mode); `system` leaves the prefs without a locale (the default).
# `EMZA_DEV_SETTINGS` opens Settings from the start (a snap cannot press a key).
# Usage (repo root): BIN=<binary> snap.sh <before|after>
set -u
SET=${1:-after}
E=docs/delivery/runs/M3/evidence/i18n-infra
W=${I18N_SCRATCH:-/tmp/emza-i18n-snap-$SET}
OUT=$E/$SET
rm -rf "$W" && mkdir -p "$OUT"
: > $OUT/snap-commands.log
run() { # name locale size theme
  local name=$1 locale=$2 size=$3 theme=$4
  mkdir -p "$W/prefs-$name"
  if [ "$locale" = "none" ]; then printf '' > "$W/prefs-$name/shell-prefs.txt"; else printf 'locale=%s\n' "$locale" > "$W/prefs-$name/shell-prefs.txt"; fi
  local cmd="env EMZA_PREFS_DIR=$W/prefs-$name EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 EMZA_DEV_SETTINGS=1 ${BIN:-target/debug/emza-desktop} --theme $theme --size $size --scale 1 --at 2.0 --snap $OUT/$name.png --tree $OUT/$name.tree.txt"
  echo "\$ $cmd (prefs: locale=$locale)" >> $OUT/snap-commands.log
  eval "$cmd" >> $OUT/snap-commands.log 2>&1
  echo "exit=$?" >> $OUT/snap-commands.log
}
if [ "$SET" = before ]; then
  run settings-light-1108 none 1108x716 light
else
  run settings-light-1108 vi 1108x716 light      # the same screen as before, plus the picker
  run settings-ja-light-1108 ja 1108x716 light   # the whole screen in Japanese (machine translation, unreviewed)
  run settings-en-light-1108 en 1108x716 light   # in English
  run settings-ja-dark-1108 ja 1108x716 dark
  run settings-vi-light-420 vi 420x700 light     # the narrowest window
  run settings-ja-light-420 ja 420x700 light
fi
grep -c '^exit=0' $OUT/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $OUT/snap-commands.log | sed 's/^/snaps run: /'
