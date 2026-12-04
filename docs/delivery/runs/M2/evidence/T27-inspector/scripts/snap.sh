#!/usr/bin/env bash
# T27 evidence: the inspector on the Rune kit, offscreen @2x, mock scenario `normal` at 10 s, 1440x900,
# inspector open (`EMZA_DEV_INSPECTOR=1`), tab chosen with `EMZA_DEV_INSPECTOR_TAB`. Dark, light and HC dark
# for Overview, and dark for Timeline, Tools and Raw. Writes only under the T27 folder and a scratch dir.
set -u
E=docs/delivery/runs/M2/evidence/T27-inspector
W=${T27_SCRATCH:-/tmp/emza-t27-snap}
rm -rf "$W" && mkdir -p "$W" "$E/snaps"
: > $E/snap-commands.log
prefs() { local d=$W/prefs-$1; mkdir -p "$d"; { [ "${2:-}" = 1 ] && echo high_contrast=true; } > "$d/shell-prefs.txt"; echo "$d"; }
run() { # name theme prefsdir tab
  local name=$1 theme=$2 pd=$3 tab=$4
  cmd="env EMZA_PREFS_DIR=$pd EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 EMZA_DEV_INSPECTOR=1 EMZA_DEV_INSPECTOR_TAB=$tab target/debug/emza-desktop --theme $theme --size 1440x900 --scale 2 --at 2.0 --snap $E/snaps/$name.png --tree $E/snaps/$name.tree.txt"
  echo "\$ $cmd" >> $E/snap-commands.log
  eval "$cmd" >> $E/snap-commands.log 2>&1
  echo "exit=$?" >> $E/snap-commands.log
}
run overview-dark  dark  "$(prefs d)"   overview
run overview-light light "$(prefs l)"   overview
run overview-hc    dark  "$(prefs h 1)" overview
run timeline-dark  dark  "$(prefs t)"   timeline
run tools-dark     dark  "$(prefs o)"   tools
run raw-dark       dark  "$(prefs r)"   raw
grep -c '^exit=0' $E/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $E/snap-commands.log | sed 's/^/snaps run: /'
