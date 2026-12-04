#!/usr/bin/env python3
"""Lô 21: composites "mẫu | sau | trước" at the owner's window (1108x716) in compare/.
`mockup/` holds the owner-approved mockup rendered at 1x by Playwright (docs/ui/mockups/owner-1x);
`before/` is the app at `a1a49be` (before the thread form), `after/` the app now.
(a) the owner's empty thread, (b) a thread with content, (c) a thread longer than the window (no mockup).
Usage (repo root): python3 -I docs/delivery/runs/M2/evidence/thread-form/scripts/compare.py"""
import pathlib
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
E = ROOT / "docs/delivery/runs/M2/evidence/thread-form"
MOCK = {"a-empty": "mau-1-1x.png", "b-content": "mau-2-1x.png"}
(E / "compare").mkdir(exist_ok=True)
for scene in ("a-empty", "b-content", "c-long"):
    for theme in ("light", "dark"):
        for scale in (1, 2):
            if scale == 2 and theme == "dark":
                pass
            name = f"{scene}-{theme}-{scale}x"
            panels = []
            if scene in MOCK and theme == "light" and scale == 1:
                panels.append((E / "mockup" / MOCK[scene], "mẫu (owner-1x)"))
            panels.append((E / "after" / f"{name}.png", "sau (Lô 21)"))
            panels.append((E / "before" / f"{name}.png", "trước (a1a49be)"))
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
