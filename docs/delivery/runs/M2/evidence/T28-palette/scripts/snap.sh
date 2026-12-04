#!/usr/bin/env bash
# T28 evidence: the ⌘K palette on the Rune kit. Offscreen, @2x, mock scenario `normal` at 10 s,
# palette opened from the start (`EMZA_DEV_PALETTE=1`, `--snap` cannot press ⌘K). Dark, light, HC at
# 1440x900; the list narrowed by a filter (`EMZA_DEV_PALETTE_QUERY`); a narrow 420x800 window.
# Writes only under the T28 evidence folder and a scratch dir.
set -u
E=docs/delivery/runs/M2/evidence/T28-palette
W=${T28_SCRATCH:-/tmp/emza-t28-snap}
rm -rf "$W" && mkdir -p "$W" "$E/snaps"
: > $E/snap-commands.log
prefs() { local d=$W/prefs-$1; mkdir -p "$d"; { [ "${2:-}" = 1 ] && echo high_contrast=true; } > "$d/shell-prefs.txt"; echo "$d"; }
run() { # name size theme prefsdir [ENV=value ...]
  local name=$1 size=$2 theme=$3 pd=$4; shift 4
  cmd="env EMZA_PREFS_DIR=$pd EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 EMZA_DEV_PALETTE=1 $* target/debug/emza-desktop --theme $theme --size $size --scale 2 --at 2.0 --snap $E/snaps/$name.png --tree $E/snaps/$name.tree.txt"
  echo "\$ $cmd" >> $E/snap-commands.log
  eval "$cmd" >> $E/snap-commands.log 2>&1
  echo "exit=$?" >> $E/snap-commands.log
}
run palette-dark   1440x900 dark  "$(prefs d)"
run palette-light  1440x900 light "$(prefs l)"
run palette-hc     1440x900 dark  "$(prefs h 1)"
run palette-filter-light 1440x900 light "$(prefs f)" "EMZA_DEV_PALETTE_QUERY=thiết"
run palette-narrow-dark  420x800  dark  "$(prefs n)"
grep -c '^exit=0' $E/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $E/snap-commands.log | sed 's/^/snaps run: /'
