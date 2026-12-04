#!/usr/bin/env bash
# Slice composites [HIỆN TẠI (T24) | SAU (T2x) | MẪU Rune kit], all @2x and never resized, so the
# three panels share one scale. T24 has no "after" yet: the middle panel is a placeholder. A slice
# that is done passes its own after-snap, e.g.
#   AFTER=docs/delivery/runs/M2/evidence/T25-shell/snaps/shell-chat.png compose.sh T25
# Without an argument every slice is rebuilt. Run from the repo root after snap.sh.
set -euo pipefail
E=docs/delivery/runs/M2/evidence/T24-rune-kit-foundation
DEMO=$HOME/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo
KIT=$DEMO/kit
FONT="/System/Library/Fonts/Supplemental/Arial Unicode.ttf"
W=/tmp/t24/compose
mkdir -p "$E/composites" "$W"
label() { # in out text
  magick "$1" -background '#E8E8E8' -fill '#111111' -font "$FONT" -pointsize 30 -gravity northwest \
    -splice 0x52 -annotate +14+10 "$3" "$2"
}
placeholder() { # like-image out slice
  magick "$1" -fill '#F2F2F2' -colorize 100 -fill '#888888' -font "$FONT" -pointsize 44 \
    -gravity center -annotate +0+0 "chưa làm: lát $3 thay ảnh này bằng snap sau" "$2"
}
# The light reference panel of a multi-panel side-ui demo (3 panels of 1445 px), cropped to w x h.
panel() { magick "$KIT/$1" -crop "$2+0+0" +repage "$3"; }
kit_for() { # slice -> $W/kit-<slice>.png and caption
  case $1 in
    T25) cp "$KIT/shell-light.png" "$W/kit-T25.png"; echo "shell-light (SplitView, Sidebar, Toolbar)" ;;
    T26) magick "$KIT/markdown-code-light.png" -crop 1360x1800+0+0 +repage "$W/kit-T26.png"
         echo "markdown-code-light (Markdown, code block)" ;;
    T27) cp "$KIT/tree-light.png" "$W/kit-T27.png"; echo "tree-light (List/Tree, Collapsible)" ;;
    T28) panel side-ui-text-input--states-light.png 700x632 "$W/ti.png"
         magick "$KIT/popup-list.png" "$W/ti.png" -background white -gravity northwest -append +repage "$W/kit-T28.png"
         echo "popup-list + text-input (PopupList, TextInput)" ;;
    T29) cp "$DEMO/settings-light.png" "$W/kit-T29.png"; echo "settings-light (Switch, SegmentedControl)" ;;
    T30) panel side-ui-toast--all-examples-light.png 1445x960 "$W/toast.png"
         panel side-components-card--warning-light.png 1445x300 "$W/card.png"
         magick "$W/toast.png" "$W/card.png" -background white -gravity northwest -append +repage "$W/kit-T30.png"
         echo "toast + card warning (Toast, Card::accent)" ;;
  esac
}
before_for() { # slice -> snap name
  case $1 in T25) echo shell-chat ;; T26) echo shell-chat ;; T27) echo inspector ;;
    T28) echo palette ;; T29) echo settings ;; T30) echo disconnected ;; esac
}
build() { # slice [after]
  local s=$1 after=${2:-} before cap
  before=$E/snaps/$(before_for "$s").png
  cap=$(kit_for "$s")
  label "$before" "$W/a.png" "HIỆN TẠI (T24): $(before_for "$s"), app --snap light @2x"
  if [ -n "$after" ]; then
    label "$after" "$W/b.png" "SAU ($s): $(basename "$after"), app --snap light @2x"
  else
    placeholder "$before" "$W/b0.png" "$s"
    label "$W/b0.png" "$W/b.png" "SAU ($s): chưa có"
  fi
  label "$W/kit-$s.png" "$W/c.png" "MẪU Rune kit 71add23: $cap, @2x"
  magick "$W/a.png" "$W/b.png" "$W/c.png" -background white -gravity east -splice 24x0 \
    -gravity north +append +repage "$E/composites/$s-now-after-kit.png"
}
if [ $# -ge 1 ]; then build "$1" "${AFTER:-}"; else for s in T25 T26 T27 T28 T29 T30; do build $s; done; fi
# T25 also covers the narrow-window drawer (GAP-09); the kit only peeks the sidebar on hover.
label "$E/snaps/drawer.png" "$W/d.png" "HIỆN TẠI (T24): drawer 540x900"
label "$KIT/shell-peek.png" "$W/p.png" "MẪU Rune kit: shell-peek (sidebar_peek, mở theo hover)"
magick "$W/d.png" "$W/p.png" -background white -gravity east -splice 24x0 -gravity north +append +repage \
  "$E/composites/T25-drawer-now-kit-peek.png"
magick identify -format '%f %wx%h\n' "$E"/composites/*.png
