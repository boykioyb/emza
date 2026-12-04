#!/usr/bin/env bash
# T27 composite [HIỆN TẠI (T24 inspector.png) | SAU (T27 overview-light) | MẪU Rune kit tree-light], @2x.
# The "before" is the T24 snap (the last inspector snap before the kit slices); T25 moved the pane beside
# the card, so the shell also differs. Reads T24 and the Rune checkout, writes only under the T27 folder.
set -euo pipefail
B=docs/delivery/runs/M2/evidence/T24-rune-kit-foundation
E=docs/delivery/runs/M2/evidence/T27-inspector
KIT=$HOME/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/kit
FONT="/System/Library/Fonts/Supplemental/Arial Unicode.ttf"
W=${T27_SCRATCH:-/tmp/emza-t27-snap}/compose
mkdir -p "$E/composites" "$W"
label() { magick "$1" -background '#E8E8E8' -fill '#111111' -font "$FONT" -pointsize 30 -gravity northwest -splice 0x52 -annotate +14+10 "$3" "$2"; }
label "$B/snaps/inspector.png" "$W/a.png" "HIỆN TẠI (T24): inspector, app --snap light @2x"
label "$E/snaps/overview-light.png" "$W/b.png" "SAU (T27): overview-light, app --snap light @2x"
label "$KIT/tree-light.png" "$W/c.png" "MẪU Rune kit 71add23: tree-light (List/Tree, Collapsible), @2x"
magick "$W/a.png" "$W/b.png" "$W/c.png" -background white -gravity east -splice 24x0 -gravity north +append +repage "$E/composites/T27-now-after-kit.png"
magick identify -format '%f %wx%h\n' "$E"/composites/*.png
