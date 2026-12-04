#!/usr/bin/env bash
# T22 evidence: Settings screen offscreen snaps (@2x). Fresh prefs dirs; HC from a prefs file.
set -u
E=docs/delivery/runs/M2/evidence/T22-settings-screen
rm -rf /tmp/t22 && mkdir -p /tmp/t22/std /tmp/t22/hc /tmp/t22/min
printf 'high_contrast=true\n' > /tmp/t22/hc/shell-prefs.txt
: > $E/snap-commands.log
run() { # prefs-dir theme size name
  cmd="env EMZA_PREFS_DIR=/tmp/t22/$1 EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 EMZA_DEV_SETTINGS=1 target/debug/emza-desktop --theme $2 --size $3 --at 2.0 --snap $E/snaps/$4.png --tree $E/snaps/$4.tree.txt"
  echo "\$ $cmd" >> $E/snap-commands.log
  eval "$cmd" >> $E/snap-commands.log 2>&1
  echo "exit=$?" >> $E/snap-commands.log
}
run std dark 1440x900 dark-settings
run std light 1440x900 light-settings
run hc dark 1440x900 hc-dark-settings
run min dark 420x800 min420-dark-settings
run min light 420x800 min420-light-settings
