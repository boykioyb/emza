#!/usr/bin/env bash
# T26 composite [HIỆN TẠI (sau T25) | SAU (T26) | MẪU Rune kit], @2x, never resized. The T25
# shell-chat is what T26 started from (a plain-text reply); the middle panel is the same view with a
# Markdown reply seeded (`EMZA_DEV_REPLY_MD`), which the old renderer could not draw (no headings,
# lists, inline code, syntax colours). Reads the T25 snap and the kit demo image, writes only under
# the T26 folder.
set -euo pipefail
B=docs/delivery/runs/M2/evidence/T25-shell-sidebar
E=docs/delivery/runs/M2/evidence/T26-chat-composer
KIT=$HOME/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/kit
FONT="/System/Library/Fonts/Supplemental/Arial Unicode.ttf"
W=${T26_SCRATCH:-/tmp/emza-t26-snap}/compose
mkdir -p "$E/composites" "$W"
label() { magick "$1" -background '#E8E8E8' -fill '#111111' -font "$FONT" -pointsize 30 -gravity northwest -splice 0x52 -annotate +14+10 "$3" "$2"; }
magick "$KIT/markdown-code-light.png" -crop 1360x1800+0+0 +repage "$W/kit.png"
label "$B/snaps/shell-chat.png" "$W/a.png" "HIỆN TẠI (sau T25): shell-chat, app --snap light @2x"
label "$E/snaps/chat-light.png" "$W/b.png" "SAU (T26): chat-light, trả lời Markdown (EMZA_DEV_REPLY_MD), app --snap light @2x"
label "$W/kit.png" "$W/c.png" "MẪU Rune kit 71add23: markdown-code-light (Markdown, code block), @2x"
magick "$W/a.png" "$W/b.png" "$W/c.png" -background white -gravity east -splice 24x0 -gravity north +append +repage "$E/composites/T26-now-after-kit.png"
magick identify -format '%f %wx%h\n' "$E"/composites/*.png
