#!/usr/bin/env python3
"""M3-T21: composites "trước | sau (VI) | sau (JA) | sau (EN)" of the Settings screen at the owner's window
(1108x716, light, 1x) in compare/. `before/` is the app at `e6c7f06`, `after/` this branch.
Usage (repo root): python3 -I docs/delivery/runs/M3/evidence/i18n-infra/scripts/compare.py"""
import pathlib
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
E = ROOT / "docs/delivery/runs/M3/evidence/i18n-infra"
(E / "compare").mkdir(exist_ok=True)
PANELS = [
    (E / "before" / "settings-light-1108.png", "trước (e6c7f06)"),
    (E / "after" / "settings-light-1108.png", "sau, locale=vi"),
    (E / "after" / "settings-ja-light-1108.png", "sau, locale=ja"),
    (E / "after" / "settings-en-light-1108.png", "sau, locale=en"),
]
ims = [(Image.open(p).convert("RGB"), c) for p, c in PANELS if p.exists()]
# 2 x 2 sheet
w, h = ims[0][0].size
sheet = Image.new("RGB", (2 * w + 8, 2 * (h + 24) + 8), (128, 128, 128))
d = ImageDraw.Draw(sheet)
for i, (im, caption) in enumerate(ims):
    x, y = (i % 2) * (w + 8), (i // 2) * (h + 24 + 8)
    sheet.paste(im, (x, y + 24))
    d.text((x + 8, y + 6), caption, fill=(255, 255, 255))
sheet.save(E / "compare" / "settings-light-1108.png")
print("settings-light-1108", sheet.size)
narrow = [(E / "after" / "settings-vi-light-420.png", "420, vi"), (E / "after" / "settings-ja-light-420.png", "420, ja")]
ims = [(Image.open(p).convert("RGB"), c) for p, c in narrow if p.exists()]
w, h = ims[0][0].size
sheet = Image.new("RGB", (2 * w + 8, h + 24), (128, 128, 128))
d = ImageDraw.Draw(sheet)
for i, (im, caption) in enumerate(ims):
    sheet.paste(im, (i * (w + 8), 24))
    d.text((i * (w + 8) + 8, 6), caption, fill=(255, 255, 255))
sheet.save(E / "compare" / "settings-light-420.png")
print("settings-light-420", sheet.size)
