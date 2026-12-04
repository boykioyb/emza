#!/usr/bin/env bash
set -euo pipefail
E=docs/delivery/runs/M2/evidence/T21-control-polish
S=$E/snaps
C=$E/composites
OWNER_C=/Users/user/.openmausbot/attachments/7bb85dae-eb5d-8f8b-8c20-4dddfb5971c6.png
OWNER_S=/Users/user/.openmausbot/attachments/dc0fb605-7af2-87b7-b4c9-7433c553eb79.png
DEMO=$HOME/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo
FONT="/System/Library/Fonts/Supplemental/Arial Unicode.ttf"
label() { # in out text
  magick "$1" -background '#E8E8E8' -fill '#111111' -font "$FONT" -pointsize 26 -gravity northwest \
    -splice 0x44 -annotate +12+8 "$3" "$2"
}
mkdir -p "$C" /tmp/t21/c
# Composer: all @2x, composer left edge at x=50 in every strip, 1706x320.
magick "$OWNER_C" -crop 1706x320+0+540 +repage /tmp/t21/c/c0.png
magick "$S/light-chat.png" -crop 1706x320+890+1472 +repage /tmp/t21/c/c1.png
magick "$S/dark-chat.png" -crop 1706x320+890+1472 +repage /tmp/t21/c/c2.png
magick "$DEMO/opencode/session-bottom.png" -crop 1706x320+793+1310 +repage /tmp/t21/c/c3.png
label /tmp/t21/c/c0.png /tmp/t21/c/l0.png "TRƯỚC: ảnh owner, cửa sổ thật (light, @2x)"
label /tmp/t21/c/c1.png /tmp/t21/c/l1.png "SAU: app --snap offscreen light @2x 1440x900"
label /tmp/t21/c/c2.png /tmp/t21/c/l2.png "SAU: app --snap offscreen dark @2x 1440x900"
label /tmp/t21/c/c3.png /tmp/t21/c/l3.png "DEMO Rune: demo/opencode/session-bottom.png (dark @2x)"
magick /tmp/t21/c/l0.png /tmp/t21/c/l1.png /tmp/t21/c/l2.png /tmp/t21/c/l3.png -background white -append "$C/composer-before-after-demo.png"
# Footer strip: owner window footer, app status bar (panel width), demo status bar.
magick "$OWNER_C" -crop 1706x70+0+790 +repage /tmp/t21/c/f0.png
magick "$S/light-chat.png" -crop 2324x76+538+1716 +repage /tmp/t21/c/f1.png
magick "$S/dark-chat.png" -crop 2324x76+538+1716 +repage /tmp/t21/c/f2.png
magick "$DEMO/opencode/session-bottom.png" -crop 2010x76+537+1557 +repage /tmp/t21/c/f3.png
label /tmp/t21/c/f0.png /tmp/t21/c/g0.png "TRƯỚC: owner"
label /tmp/t21/c/f1.png /tmp/t21/c/g1.png "SAU: app light"
label /tmp/t21/c/f2.png /tmp/t21/c/g2.png "SAU: app dark"
label /tmp/t21/c/f3.png /tmp/t21/c/g3.png "DEMO Rune opencode"
magick /tmp/t21/c/g0.png /tmp/t21/c/g1.png /tmp/t21/c/g2.png /tmp/t21/c/g3.png -background white -gravity west -append "$C/footer-before-after-demo.png"
# Settings: owner popover (light), app popover light/dark (same crop), demo settings-light/dark.
magick "$OWNER_S" -crop 900x600+122+10 +repage /tmp/t21/c/s0.png
magick "$S/light-settings.png" -crop 900x600+1980+68 +repage /tmp/t21/c/s1.png
magick "$S/dark-settings.png" -crop 900x600+1980+68 +repage /tmp/t21/c/s2.png
magick "$DEMO/settings-light.png" -crop 1240x720+0+0 +repage /tmp/t21/c/s3.png
label /tmp/t21/c/s0.png /tmp/t21/c/t0.png "TRƯỚC: owner (light)"
label /tmp/t21/c/s1.png /tmp/t21/c/t1.png "SAU: app light"
label /tmp/t21/c/s2.png /tmp/t21/c/t2.png "SAU: app dark"
label /tmp/t21/c/s3.png /tmp/t21/c/t3.png "DEMO Rune: demo/settings-light.png"
magick /tmp/t21/c/t0.png /tmp/t21/c/t1.png /tmp/t21/c/t2.png /tmp/t21/c/t3.png -background white -gravity north +append "$C/settings-before-after-demo.png"
magick identify "$C"/*.png
