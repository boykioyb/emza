#!/usr/bin/env bash
# T28 composite [HIỆN TẠI (T24 palette.png) | SAU (T28 palette-light) | MẪU Rune kit popup-list.png], @2x.
# The "before" is the T24 snap (the palette as T21/T23 drew it); the shell around it also differs
# since T25. Reads T24 and the Rune checkout, writes only under the T28 folder.
set -euo pipefail
B=docs/delivery/runs/M2/evidence/T24-rune-kit-foundation
E=docs/delivery/runs/M2/evidence/T28-palette
KIT=$HOME/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/kit
FONT="/System/Library/Fonts/Supplemental/Arial Unicode.ttf"
W=${T28_SCRATCH:-/tmp/emza-t28-snap}/compose
mkdir -p "$E/composites" "$W"
label() { magick "$1" -background '#E8E8E8' -fill '#111111' -font "$FONT" -pointsize 30 -gravity northwest -splice 0x52 -annotate +14+10 "$3" "$2"; }
label "$B/snaps/palette.png" "$W/a.png" "HIỆN TẠI (T24): palette, app --snap @2x"
label "$E/snaps/palette-light.png" "$W/b.png" "SAU (T28): palette-light, app --snap light @2x"
label "$KIT/popup-list.png" "$W/c.png" "MẪU Rune kit 71add23: popup-list @2x"
magick "$W/a.png" "$W/b.png" "$W/c.png" -background white -gravity east -splice 24x0 -gravity north +append +repage "$E/composites/T28-now-after-kit.png"
magick identify -format '%f %wx%h\n' "$E"/composites/*.png
