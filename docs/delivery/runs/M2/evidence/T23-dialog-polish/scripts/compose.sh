#!/usr/bin/env bash
# T23 composite for "Tạo group": [owner screenshot | app after | Rune kit text-input + button demo],
# all @2x (1 pt = 2 px) and never resized, so they are at the same scale. The owner image is a
# 1817x990 crop of a Retina screenshot; the app snap is cropped to the same 1817x990 around the
# dialog; the kit demos are cropped to their first (reference) panel.
set -euo pipefail
E=docs/delivery/runs/M2/evidence/T23-dialog-polish
OWNER=${OWNER:-/Users/user/.openmausbot/attachments/3a650ba5-8db7-8403-9fc5-0c4fd79593fc.png}
KIT=$HOME/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/kit
FONT="/System/Library/Fonts/Supplemental/Arial Unicode.ttf"
W=/tmp/t23/compose
mkdir -p "$E/composites" "$W"
label() { # in out text
  magick "$1" -background '#E8E8E8' -fill '#111111' -font "$FONT" -pointsize 30 -gravity northwest \
    -splice 0x52 -annotate +14+10 "$3" "$2"
}
cp "$OWNER" "$E/composites/owner-before.png"
label "$OWNER" "$W/a.png" "TRƯỚC: ảnh owner (dialog tự vẽ), @2x"
magick "$KIT/side-ui-text-input--states-light.png" -crop 700x632+0+0 +repage "$W/kit-input.png"
magick "$KIT/side-ui-button--all-states-light.png" -crop 1445x700+0+0 +repage "$W/kit-button.png"
magick "$W/kit-input.png" "$W/kit-button.png" -background white -gravity northwest -append +repage "$W/kit.png"
label "$W/kit.png" "$W/c.png" "MẪU Rune kit: text-input + button (demo/kit, panel tham chiếu, @2x)"
for state in group group-text; do
  magick "$E/snaps/light-$state.png" -crop 1817x990+520+400 +repage "$W/b-$state.png"
  label "$W/b-$state.png" "$W/b-$state-l.png" "SAU (T23): kit Dialog, app --snap offscreen light @2x 1440x900 ($state)"
  magick "$W/a.png" "$W/b-$state-l.png" "$W/c.png" -background white -gravity east -splice 24x0 \
    -gravity north +append +repage "$E/composites/tao-group-owner-after-kit-$state.png"
done
magick identify "$E"/composites/*.png
