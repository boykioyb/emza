#!/usr/bin/env python3
"""Lô 18: composites "trước | sau" at the owner's window (1108x716) in compare/.
`before/` is the app at `6905832` (the composer's paperclip off, no chips), `after/` the app now with the
`EMZA_DEV_ATTACH` debug hook (see snap.sh).
Usage (repo root): python3 -I docs/delivery/runs/M2/evidence/attachments-ui/scripts/compare.py"""
import pathlib
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
E = ROOT / "docs/delivery/runs/M2/evidence/attachments-ui"
(E / "compare").mkdir(exist_ok=True)
for scene in ("a-thread-chips", "b-thread-drop", "c-feed-chips", "d-feed-drop"):
    for theme in ("light", "dark"):
        for scale in (1, 2):
            name = f"{scene}-{theme}-{scale}x"
            panels = [(E / "before" / f"{name}.png", "trước (6905832)"), (E / "after" / f"{name}.png", "sau (Lô 18)")]
            ims = [(Image.open(p).convert("RGB"), c) for p, c in panels if p.exists()]
            if len(ims) < 2:
                continue
            # at 2x every panel is scaled to 1108 wide so a sheet stays a sheet
            ims = [(im.resize((1108, round(im.height * 1108 / im.width))), c) for im, c in ims]
            h = max(i.height for i, _ in ims)
            sheet = Image.new("RGB", (sum(i.width for i, _ in ims) + 8 * (len(ims) - 1), h + 24), (128, 128, 128))
            d = ImageDraw.Draw(sheet)
            x = 0
            for im, caption in ims:
                sheet.paste(im, (x, 24))
                d.text((x + 8, 6), caption, fill=(255, 255, 255))
                x += im.width + 8
            sheet.save(E / "compare" / f"{name}.png")
            print(name, sheet.size)
