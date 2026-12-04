#!/usr/bin/env python3
"""Lô 19: composites "before | after | Rune opencode demo" (each scaled to 1280 wide) in compare/.
Usage (repo root): python3 -I docs/delivery/runs/M2/evidence/opencode-theme/scripts/compare.py"""
import pathlib
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
E = ROOT / "docs/delivery/runs/M2/evidence/opencode-theme"
DEMO = pathlib.Path.home() / ".cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/opencode"
PAIRS = [  # (name, snap, demo)
    ("feed-dark-vs-home", "feed-dark-2x", "home.png"),
    ("thread-dark-vs-session-top", "thread-dark-2x", "session-top.png"),
    ("thread-light-vs-session-light", "thread-light-2x", "session-light.png"),
    ("feed-light-vs-session-light", "feed-light-2x", "session-light.png"),
    ("empty-dark-vs-home", "empty-dark-2x", "home.png"),
    ("empty-light-vs-session-light", "empty-light-2x", "session-light.png"),
]
W = 1280
def load(path):
    im = Image.open(path).convert("RGB")
    return im.resize((W, round(im.height * W / im.width)))
(E / "compare").mkdir(exist_ok=True)
for name, snap, demo in PAIRS:
    imgs = [(load(E / "before" / f"{snap}.png"), "before (m2/composer-polish a03a85e, Lô 16.1)"),
            (load(E / "after" / f"{snap}.png"), "after (OpenCode theme, Lô 19 spike)"),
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
