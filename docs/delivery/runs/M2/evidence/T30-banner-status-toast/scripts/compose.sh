#!/usr/bin/env bash
# T30 composites, @2x: [HIỆN TẠI (T24 disconnected.png) | SAU (T30 banner-disconnected-light) | MẪU Rune kit Card warning]
# and [SAU (T30 toast-light) | MẪU Rune kit toast]. The "before" is the T24 snap (the banner as T19-T23 drew it; the shell
# around it also differs since T25). Reads T24 and the Rune checkout, writes only under the T30 folder.
set -euo pipefail
B=docs/delivery/runs/M2/evidence/T24-rune-kit-foundation
E=docs/delivery/runs/M2/evidence/T30-banner-status-toast
KIT=$HOME/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/kit
FONT="/System/Library/Fonts/Supplemental/Arial Unicode.ttf"
W=${T30_SCRATCH:-/tmp/emza-t30-snap}/compose
mkdir -p "$E/composites" "$W"
label() { magick "$1" -background '#E8E8E8' -fill '#111111' -font "$FONT" -pointsize 30 -gravity northwest -splice 0x52 -annotate +14+10 "$3" "$2"; }
label "$B/snaps/disconnected.png" "$W/a.png" "HIỆN TẠI (T24): banner mất kết nối, @2x"
label "$E/snaps/banner-disconnected-light.png" "$W/b.png" "SAU (T30): banner trên Card::accent + Button, light @2x"
label "$KIT/side-components-card--warning-light.png" "$W/c.png" "MẪU Rune kit 71add23: Card warning @2x"
magick "$W/a.png" "$W/b.png" "$W/c.png" -background white -gravity east -splice 24x0 -gravity north +append +repage "$E/composites/T30-banner-now-after-kit.png"
label "$E/snaps/toast-light.png" "$W/d.png" "SAU (T30): toast 'Đã sao chép', light @2x"
label "$KIT/side-ui-toast--all-examples-light.png" "$W/e.png" "MẪU Rune kit 71add23: Toast @2x"
magick "$W/d.png" "$W/e.png" -background white -gravity east -splice 24x0 -gravity north +append +repage "$E/composites/T30-toast-after-kit.png"
magick identify -format '%f %wx%h\n' "$E"/composites/*.png
