#!/usr/bin/env python3
"""Lô 22: composites "mẫu | sau | trước" at the owner's window (1108x716, 1x) in compare/.
`mockup/` holds the owner-approved mockup (docs/ui/mockups/owner-1x, redrawn for ADR-0027) rendered at 1x by
Playwright (screen 1: the empty thread in a group per day, screen 2: a thread with content); `before/` is
the app at c17ff33, `after/` the app now. The other scenes have no mockup screen.
Usage (repo root): python3 -I docs/delivery/runs/M2/evidence/no-child-threads/scripts/compare.py"""
import pathlib
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
E = ROOT / "docs/delivery/runs/M2/evidence/no-child-threads"
MOCK = {"a-empty-light": "mau-1-1x.png", "b-content-light": "mau-2-1x.png"}
(E / "compare").mkdir(exist_ok=True)
for name in ("a-empty-light", "b-content-light", "c-empty-dark-dark", "d-children-light", "e-feed-light"):
    panels = []
    if name in MOCK:
        panels.append((E / "mockup" / MOCK[name], "mẫu (owner-1x)"))
    panels.append((E / "after" / f"{name}-1x.png", "sau (Lô 22)"))
    panels.append((E / "before" / f"{name}-1x.png", "trước (c17ff33)"))
    ims = [(Image.open(p).convert("RGB"), c) for p, c in panels if p.exists()]
    if len(ims) < 2:
        continue
    h = max(i.height for i, _ in ims)
    sheet = Image.new("RGB", (sum(i.width for i, _ in ims) + 8 * (len(ims) - 1), h + 24), (128, 128, 128))
    d = ImageDraw.Draw(sheet)
    x = 0
    for im, caption in ims:
        sheet.paste(im, (x, 24))
        d.text((x + 8, 6), caption, fill=(255, 255, 255))
        x += im.width + 8
    sheet.save(E / "compare" / f"{name}-1x.png")
    print(name, sheet.size)
