#!/usr/bin/env bash
# T29 composite [SAU T25 (settings-1440-light, 48 pt header) | SAU T29 (settings-light) | MẪU Rune demo settings-light.png], @2x.
# The "before" is the T25 Settings snap (the last Settings snap before this slice). Reads T25 and the Rune
# checkout, writes only under the T29 folder.
set -euo pipefail
B=docs/delivery/runs/M2/evidence/T25-shell-sidebar
E=docs/delivery/runs/M2/evidence/T29-settings
DEMO=$HOME/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/settings-light.png
FONT="/System/Library/Fonts/Supplemental/Arial Unicode.ttf"
W=${T29_SCRATCH:-/tmp/emza-t29-snap}/compose
mkdir -p "$E/composites" "$W"
label() { magick "$1" -background '#E8E8E8' -fill '#111111' -font "$FONT" -pointsize 30 -gravity northwest -splice 0x52 -annotate +14+10 "$3" "$2"; }
label "$B/snaps/settings-1440-light.png" "$W/a.png" "HIỆN TẠI (T25): Settings, light @2x"
label "$E/snaps/settings-light.png" "$W/b.png" "SAU (T29): Settings, light @2x"
label "$DEMO" "$W/c.png" "MẪU Rune demo settings-light @2x"
magick "$W/a.png" "$W/b.png" "$W/c.png" -background white -gravity east -splice 24x0 -gravity north +append +repage "$E/composites/T29-now-after-kit.png"
magick identify -format '%f %wx%h\n' "$E"/composites/*.png
