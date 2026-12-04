#!/usr/bin/env bash
# T13 acceptance evidence: the "Dừng rồi gửi" dialog (Enter on a busy composer). Offscreen, @2x, fixture
# scenario `interrupted` while the run is going (0.2 s, before it ends at 0.6 s), the dialog opened from the start
# (`EMZA_DEV_STOP_SEND=1`, `--snap` cannot press Enter). Dark, light, HC. Writes only under this folder.
set -u
E=docs/delivery/runs/M2/evidence/T13-acceptance
W=${T13_SCRATCH:-/tmp/emza-t13-snap}
rm -rf "$W" && mkdir -p "$W" "$E/snaps"
: > $E/snap-commands.log
prefs() { local d=$W/prefs-$1; mkdir -p "$d"; { [ "${2:-}" = 1 ] && echo high_contrast=true; } > "$d/shell-prefs.txt"; echo "$d"; }
run() { # name theme prefsdir
  local name=$1 theme=$2 pd=$3
  cmd="env EMZA_PREFS_DIR=$pd EMZA_CHAT_SCENARIO=interrupted EMZA_CHAT_AT_MS=200 EMZA_DEV_STOP_SEND=1 target/debug/emza-desktop --theme $theme --size 1440x900 --scale 2 --at 0.1 --snap $E/snaps/$name.png --tree $E/snaps/$name.tree.txt"
  echo "\$ $cmd" >> $E/snap-commands.log
  eval "$cmd" >> $E/snap-commands.log 2>&1
  echo "exit=$?" >> $E/snap-commands.log
}
run stop-send-dark  dark  "$(prefs a)"
run stop-send-light light "$(prefs b)"
run stop-send-hc    dark  "$(prefs c 1)"
grep -c '^exit=0' $E/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $E/snap-commands.log | sed 's/^/snaps run: /'
