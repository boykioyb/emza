#!/usr/bin/env python3
"""Lô 16: composites "before | after | Rune opencode demo" (each scaled to 1280 wide) in compare/.
home.png ("New session" action) and session-bottom.png / session-light.png (the composer) are the references.
Usage (repo root): python3 -I docs/delivery/runs/M2/evidence/composer-polish/scripts/compare.py"""
import pathlib
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
E = ROOT / "docs/delivery/runs/M2/evidence/composer-polish"
DEMO = pathlib.Path.home() / ".cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/opencode"
PAIRS = [  # (name, before, after, demo)
    ("feed-dark-vs-home", "feed-dark-2x", "feed-dark-2x", "home.png"),
    ("feed-light-vs-session-light", "feed-light-2x", "feed-light-2x", "session-light.png"),
    ("feed-draft-dark-vs-session-bottom", "feed-dark-2x", "feed-draft-dark-2x", "session-bottom.png"),
    ("thread-dark-vs-session-bottom", "thread-dark-2x", "thread-dark-2x", "session-bottom.png"),
    ("thread-light-vs-session-light", "thread-light-2x", "thread-light-2x", "session-light.png"),
]
W = 1280
def load(path):
    im = Image.open(path).convert("RGB")
    return im.resize((W, round(im.height * W / im.width)))
for name, before, after, demo in PAIRS:
    imgs = [(load(E / "before" / f"{before}.png"), "before (m2/integration 96b091e)"),
            (load(E / "after" / f"{after}.png"), "after (m2/composer-polish)"),
            (load(DEMO / demo), f"Rune demo: {demo}")]
    h = max(i.height for i, _ in imgs)
    sheet = Image.new("RGB", (W * len(imgs) + 8 * (len(imgs) - 1), h + 28), (128, 128, 128))
    d = ImageDraw.Draw(sheet)
    for n, (im, caption) in enumerate(imgs):
        x = n * (W + 8)
        sheet.paste(im, (x, 28))
        d.text((x + 8, 8), caption, fill=(255, 255, 255))
    sheet.save(E / "compare" / f"{name}.png")
    print(name, sheet.size)
