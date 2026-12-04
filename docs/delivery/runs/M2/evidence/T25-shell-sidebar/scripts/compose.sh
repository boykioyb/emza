#!/usr/bin/env bash
# T25 composites [HIỆN TẠI (T24) | SAU (T25) | MẪU Rune kit], all @2x and never resized, so the
# three panels share one scale. Copy of the T24 script reduced to the T25 slice: it reads the
# "before" snaps and the kit demo images from the T24 folder / the Rune checkout and writes only
# under the T25 folder. Run from the repo root after snap.sh.
set -euo pipefail
B=docs/delivery/runs/M2/evidence/T24-rune-kit-foundation   # read only
E=docs/delivery/runs/M2/evidence/T25-shell-sidebar
KIT=$HOME/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/kit
FONT="/System/Library/Fonts/Supplemental/Arial Unicode.ttf"
W=${T25_SCRATCH:-/tmp/emza-t25-snap}/compose
mkdir -p "$E/composites" "$W"
label() { # in out text
  magick "$1" -background '#E8E8E8' -fill '#111111' -font "$FONT" -pointsize 30 -gravity northwest \
    -splice 0x52 -annotate +14+10 "$3" "$2"
}
trio() { # before after kit out text-before text-after text-kit
  label "$1" "$W/a.png" "$5"; label "$2" "$W/b.png" "$6"; label "$3" "$W/c.png" "$7"
  magick "$W/a.png" "$W/b.png" "$W/c.png" -background white -gravity east -splice 24x0 \
    -gravity north +append +repage "$4"
}
trio "$B/snaps/shell-chat.png" "$E/snaps/shell-chat.png" "$KIT/shell-light.png" \
  "$E/composites/T25-now-after-kit.png" \
  "HIỆN TẠI (T24): shell-chat, app --snap light @2x" \
  "SAU (T25): shell-chat, app --snap light @2x" \
  "MẪU Rune kit 71add23: shell-light (SplitView, Sidebar, Toolbar), @2x"
trio "$B/snaps/drawer.png" "$E/snaps/drawer.png" "$KIT/shell-peek.png" \
  "$E/composites/T25-drawer-now-after-kit-peek.png" \
  "HIỆN TẠI (T24): drawer 540x900" \
  "SAU (T25): drawer 540x900" \
  "MẪU Rune kit: shell-peek (sidebar_peek, mở theo hover)"
magick identify -format '%f %wx%h\n' "$E"/composites/*.png
