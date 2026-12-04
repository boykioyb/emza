#!/usr/bin/env bash
set -u
E=docs/delivery/runs/M2/evidence/T21-control-polish
: > $E/snap-commands.log
for v in "std dark dark" "std light light" "hc dark hc-dark"; do
  set -- $v
  for scene in "chat:" "settings:EMZA_DEV_SETTINGS=1" "palette:EMZA_DEV_PALETTE=1" "inspector:EMZA_DEV_INSPECTOR=1"; do
    name=${scene%%:*}; extra=${scene#*:}
    cmd="env EMZA_PREFS_DIR=/tmp/t21/$1 EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 $extra target/debug/emza-desktop --theme $2 --size 1440x900 --at 2.0 --snap $E/snaps/$3-$name.png --tree $E/snaps/$3-$name.tree.txt"
    echo "\$ $cmd" >> $E/snap-commands.log
    eval "$cmd" >> $E/snap-commands.log 2>&1
    echo "exit=$?" >> $E/snap-commands.log
  done
done
