#!/usr/bin/env bash
# T30 evidence: the connection banner on `Card::accent` + kit `Button`, the status bar's health word on a
# kit `Badge`, and the copy toast. Offscreen, @2x, mock scenario `normal`, 1440x900. The banner kind is
# chosen from the start (`EMZA_DEV_BANNER=disconnected|reconnecting|restored|down`) and the toast with
# `EMZA_DEV_TOAST=1` (`--snap` cannot lose the link or press a copy button). Writes only under the T30
# folder and a scratch dir.
set -u
E=docs/delivery/runs/M2/evidence/T30-banner-status-toast
W=${T30_SCRATCH:-/tmp/emza-t30-snap}
rm -rf "$W" && mkdir -p "$W" "$E/snaps"
: > $E/snap-commands.log
prefs() { local d=$W/prefs-$1; mkdir -p "$d"; { [ "${2:-}" = 1 ] && echo high_contrast=true; } > "$d/shell-prefs.txt"; echo "$d"; }
run() { # name size theme prefsdir at ENV=value...
  local name=$1 size=$2 theme=$3 pd=$4 at=$5; shift 5
  cmd="env EMZA_PREFS_DIR=$pd EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 $* target/debug/emza-desktop --theme $theme --size $size --scale 2 --at $at --snap $E/snaps/$name.png --tree $E/snaps/$name.tree.txt"
  echo "\$ $cmd" >> $E/snap-commands.log
  eval "$cmd" >> $E/snap-commands.log 2>&1
  echo "exit=$?" >> $E/snap-commands.log
}
run banner-disconnected-dark  1440x900 dark  "$(prefs a)"   1.0 EMZA_DEV_BANNER=disconnected
run banner-disconnected-light 1440x900 light "$(prefs b)"   1.0 EMZA_DEV_BANNER=disconnected
run banner-disconnected-hc    1440x900 dark  "$(prefs c 1)" 1.0 EMZA_DEV_BANNER=disconnected
run banner-reconnecting-light 1440x900 light "$(prefs d)"   1.0 EMZA_DEV_BANNER=reconnecting
run banner-restored-light     1440x900 light "$(prefs e)"   1.0 EMZA_DEV_BANNER=restored
run banner-down-light         1440x900 light "$(prefs f)"   1.0 EMZA_DEV_BANNER=down
run banner-disconnected-narrow 420x800 light "$(prefs g)"   1.0 EMZA_DEV_BANNER=disconnected
run toast-light 1440x900 light "$(prefs h)" 0.8 EMZA_DEV_TOAST=1
run toast-dark  1440x900 dark  "$(prefs i)" 0.8 EMZA_DEV_TOAST=1
grep -c '^exit=0' $E/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $E/snap-commands.log | sed 's/^/snaps run: /'
