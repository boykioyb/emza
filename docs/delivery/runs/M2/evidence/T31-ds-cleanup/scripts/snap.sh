#!/usr/bin/env bash
# T31 evidence: the design-system gallery after the cleanup (no ThreadRow, no StreamText; the chat scene
# shows plain reply text; a presets section with the switch row and the toast). Headless capture of the
# `gallery` example, @2x: dark, light, HC dark and compact density. Writes only under the T31 folder.
set -u
E=docs/delivery/runs/M2/evidence/T31-ds-cleanup
mkdir -p "$E/snaps"
: > $E/snap-commands.log
G=target/debug/examples/gallery
cargo build -q -p emza-design-system --example gallery --offline --locked >> $E/snap-commands.log 2>&1
run() { # name theme [ENV=value...]
  local name=$1 theme=$2; shift 2
  cmd="env $* $G --theme $theme --size 1280x1700 --scale 2 --snap $E/snaps/$name.png --tree $E/snaps/$name.tree.txt"
  echo "\$ $cmd" >> $E/snap-commands.log
  eval "$cmd" >> $E/snap-commands.log 2>&1
  echo "exit=$?" >> $E/snap-commands.log
}
run gallery-dark  dark  EMZA_GALLERY_REDUCED=0
run gallery-light light EMZA_GALLERY_REDUCED=0
run gallery-hc    dark  EMZA_GALLERY_CONTRAST=high
run gallery-compact light EMZA_GALLERY_DENSITY=compact
grep -c '^exit=0' $E/snap-commands.log | sed 's/^/snaps with exit 0: /'
grep -c '^exit=' $E/snap-commands.log | sed 's/^/snaps run: /'
