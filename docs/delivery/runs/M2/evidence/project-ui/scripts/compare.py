#!/usr/bin/env python3
"""Lô 14.2: composites "before | after | Rune opencode demo" (each scaled to 1280 wide) in compare/.
The demo has no project switcher; its sidebar top (Home / Search / New session over one-line rows)
is the reference for the rows around the new button.
Usage (repo root): python3 -I docs/delivery/runs/M2/evidence/project-ui/scripts/compare.py"""
import pathlib
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
E = ROOT / "docs/delivery/runs/M2/evidence/project-ui"
DEMO = pathlib.Path.home() / ".cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/opencode"
PAIRS = [  # (name, before, after, demo)
    ("switcher-dark", "feed-dark-2x", "feed-dark-2x", "home.png"),
    ("menu-dark", "feed-dark-2x", "menu-dark-2x", "sidebar-status.png"),
    ("menu-light", "feed-light-2x", "menu-light-2x", "session-light.png"),
    ("second-project-dark", "feed-dark-2x", "second-dark-2x", "home.png"),
]
W = 1280
def load(path):
    im = Image.open(path).convert("RGB")
    return im.resize((W, round(im.height * W / im.width)))
for name, before, after, demo in PAIRS:
    imgs = [(load(E / "before" / f"{before}.png"), "before (Lô 15, shell-native)"),
            (load(E / "after" / f"{after}.png"), "after (Lô 14.2)"),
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
