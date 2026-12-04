#!/usr/bin/env bash
# T29 evidence: the Settings screen with the high-contrast row as a kit `Switch`. Offscreen, @2x,
# 1440x900 dark / light / HC, and 420x800 (the minimum width), `EMZA_DEV_SETTINGS=1` (`--snap`
# cannot press the header button). Writes only under the T29 folder and a scratch dir.
set -u
E=docs/delivery/runs/M2/evidence/T29-settings
W=${T29_SCRATCH:-/tmp/emza-t29-snap}
rm -rf "$W" && mkdir -p "$W" "$E/snaps"
: > $E/snap-commands.log
prefs() { local d=$W/prefs-$1; mkdir -p "$d"; { [ "${2:-}" = 1 ] && echo high_contrast=true; } > "$d/shell-prefs.txt"; echo "$d"; }
run() { # name size theme prefsdir
  local name=$1 size=$2 theme=$3 pd=$4
  cmd="env EMZA_PREFS_DIR=$pd EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 EMZA_DEV_SETTINGS=1 target/debug/emza-desktop --theme $theme --size $size --scale 2 --at 2.0 --snap $E/snaps/$name.png --tree $E/snaps/$name.tree.txt"
  echo "\$ $cmd" >> $E/snap-commands.log
  eval "$cmd" >> $E/snap-commands.log 2>&1
  echo "exit=$?" >> $E/snap-commands.log
}
run settings-dark  1440x900 dark  "$(prefs d)"
run settings-light 1440x900 light "$(prefs l)"
run settings-hc    1440x900 dark  "$(prefs h 1)"
run settings-hc-on-light 1440x900 light "$(prefs h2 1)"
run settings-narrow-dark 420x800 dark "$(prefs n)"
grep -c '^exit=0' $E/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $E/snap-commands.log | sed 's/^/snaps run: /'
