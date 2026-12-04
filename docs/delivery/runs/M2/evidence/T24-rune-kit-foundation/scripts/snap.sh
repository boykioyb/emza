#!/usr/bin/env bash
# T24 evidence: the "before" (hiện tại) snaps of every migration slice T25–T31, offscreen @2x,
# light, mock scenario `normal` at 10 s. Fresh prefs dir. Run from the repo root after
# `cargo build -p emza-desktop`. Each slice re-snaps its own "after" with the same flags.
set -u
E=docs/delivery/runs/M2/evidence/T24-rune-kit-foundation
rm -rf /tmp/t24 && mkdir -p /tmp/t24/prefs
: > $E/snap-commands.log
run() { # name size extra-env...
  local name=$1 size=$2; shift 2
  cmd="env EMZA_PREFS_DIR=/tmp/t24/prefs EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 $* target/debug/emza-desktop --theme light --size $size --scale 2 --at 2.0 --snap $E/snaps/$name.png --tree $E/snaps/$name.tree.txt"
  echo "\$ $cmd" >> $E/snap-commands.log
  eval "$cmd" >> $E/snap-commands.log 2>&1
  echo "exit=$?" >> $E/snap-commands.log
}
run shell-chat 1440x900
run drawer 540x900 EMZA_DEV_DRAWER=1
run inspector 1440x900 EMZA_DEV_INSPECTOR=1
run palette 1440x900 EMZA_DEV_PALETTE=1
run settings 1440x900 EMZA_DEV_SETTINGS=1
run disconnected 1440x900 EMZA_DEV_DISCONNECTED=1
