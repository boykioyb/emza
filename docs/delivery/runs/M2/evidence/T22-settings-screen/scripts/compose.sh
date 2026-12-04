#!/usr/bin/env bash
# T22 composite: [T21 popover | T22 Settings screen | Rune demo], all @2x (1 pt = 2 px), no
# resizing, so they are at the same scale. Light and dark.
set -euo pipefail
E=docs/delivery/runs/M2/evidence/T22-settings-screen
T21=docs/delivery/runs/M2/evidence/T21-control-polish/snaps
DEMO=$HOME/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo
FONT="/System/Library/Fonts/Supplemental/Arial Unicode.ttf"
W=/tmp/t22/compose
mkdir -p "$E/composites" "$W"
label() { # in out text
  magick "$1" -background '#E8E8E8' -fill '#111111' -font "$FONT" -pointsize 30 -gravity northwest \
    -splice 0x52 -annotate +14+10 "$3" "$2"
}
for scheme in light dark; do
  label "$T21/$scheme-settings.png" "$W/a-$scheme.png" "TRƯỚC (T21): popover, app --snap offscreen $scheme @2x 1440x900"
  label "$E/snaps/$scheme-settings.png" "$W/b-$scheme.png" "SAU (T22): màn Settings riêng, app --snap offscreen $scheme @2x 1440x900"
  label "$DEMO/settings-$scheme.png" "$W/c-$scheme.png" "MẪU Rune: demo/settings-$scheme.png (620x520 @2x)"
  magick "$W/a-$scheme.png" "$W/b-$scheme.png" "$W/c-$scheme.png" -background white -gravity east -splice 24x0 -gravity north \
    +append +repage "$E/composites/settings-t21-t22-demo-$scheme.png"
done
magick identify "$E"/composites/*.png
