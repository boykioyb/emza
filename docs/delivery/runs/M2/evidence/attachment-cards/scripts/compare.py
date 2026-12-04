#!/usr/bin/env python3
"""Lô 18.1: composites "mẫu | sau | trước" at the owner's window (1108x716) in compare/.
`mockup/` holds screen 3 of the owner-approved mockup (docs/ui/mockups/owner-1x, "Tệp đính kèm") rendered at 1x
by Playwright; `before/` is the app at `e0bab16` (the Lô 18 chips, same `EMZA_DEV_ATTACH` hook), `after/` the
app now. (a) the thread with a card of every kind and the files of a message, (c) the feed's composer (no mockup).
`after/` is the code with Lô 22 merged (the Leader row); the `normal` scenario is longer than the window, so the
thread's head is scrolled off: only the cards and the provider line are to be compared with the mockup.
Usage (repo root): python3 -I docs/delivery/runs/M2/evidence/attachment-cards/scripts/compare.py"""
import pathlib
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
E = ROOT / "docs/delivery/runs/M2/evidence/attachment-cards"
MOCK = {"a-thread-chips": "mau-3-1x.png"}
(E / "compare").mkdir(exist_ok=True)
for scene in ("a-thread-chips", "c-feed-chips"):
    for theme in ("light", "dark"):
        for scale in (1, 2):
            name = f"{scene}-{theme}-{scale}x"
            panels = []
            if scene in MOCK and theme == "light" and scale == 1:
                panels.append((E / "mockup" / MOCK[scene], "mẫu (owner-1x, màn 3)"))
            panels.append((E / "after" / f"{name}.png", "sau (Lô 18.1)"))
            panels.append((E / "before" / f"{name}.png", "trước (e0bab16)"))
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
