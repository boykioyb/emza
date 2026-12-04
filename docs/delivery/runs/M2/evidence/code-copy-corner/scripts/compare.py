#!/usr/bin/env python3
"""Lô 21.1: composites "trước | sau" at the owner's window (1108x716, 1x) in compare/.
`before/` is the app at `c17ff33` (the copy button on a row under the block), `after/` the app with the
button in the block's top-right corner. rest = the pointer elsewhere, hover = the pointer on the block.
Usage (repo root): python3 -I docs/delivery/runs/M2/evidence/code-copy-corner/scripts/compare.py"""
import pathlib
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
E = ROOT / "docs/delivery/runs/M2/evidence/code-copy-corner"
(E / "compare").mkdir(exist_ok=True)
for scene in ("rest", "hover"):
    for theme in ("light", "dark"):
        name = f"{scene}-{theme}-1x"
        panels = [(E / "before" / f"{name}.png", "trước (c17ff33)"), (E / "after" / f"{name}.png", "sau (Lô 21.1)")]
        ims = [(Image.open(p).convert("RGB"), c) for p, c in panels if p.exists()]
        if len(ims) < 2:
            continue
        h = max(i.height for i, _ in ims)
        sheet = Image.new("RGB", (sum(i.width for i, _ in ims) + 8, h + 24), (128, 128, 128))
        d = ImageDraw.Draw(sheet)
        x = 0
        for im, caption in ims:
            sheet.paste(im, (x, 24))
            d.text((x + 8, 6), caption, fill=(255, 255, 255))
            x += im.width + 8
        sheet.save(E / "compare" / f"{name}.png")
        print(name, sheet.size)
