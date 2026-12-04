#!/usr/bin/env bash
# T23 evidence: kit dialog offscreen snaps (@2x, 1440x900): light, dark and HC dark for
# "Tạo group" (empty and with a name), "Đổi tên thread", "Lưu trữ thread?" and the context menu.
# Fresh prefs dirs; HC from a prefs file. Run from the repo root after `cargo build -p emza-desktop`.
set -u
E=docs/delivery/runs/M2/evidence/T23-dialog-polish
rm -rf /tmp/t23 && mkdir -p /tmp/t23/std /tmp/t23/hc
printf 'high_contrast=true\n' > /tmp/t23/hc/shell-prefs.txt
: > $E/snap-commands.log
run() { # prefs-dir theme dialog name
  cmd="env EMZA_PREFS_DIR=/tmp/t23/$1 EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 EMZA_DEV_DIALOG=$3 target/debug/emza-desktop --theme $2 --size 1440x900 --scale 2 --at 2.0 --snap $E/snaps/$4.png --tree $E/snaps/$4.tree.txt"
  echo "\$ $cmd" >> $E/snap-commands.log
  eval "$cmd" >> $E/snap-commands.log 2>&1
  echo "exit=$?" >> $E/snap-commands.log
}
for d in group group-text rename archive menu; do
  run std light $d light-$d
  run std dark $d dark-$d
  run hc dark $d hc-dark-$d
done
