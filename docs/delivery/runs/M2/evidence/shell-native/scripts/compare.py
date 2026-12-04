#!/usr/bin/env python3
"""Lô 15: composites "before | after | Rune opencode demo" (each scaled to 1280 wide) in compare/.
Usage (repo root): python3 -I docs/delivery/runs/M2/evidence/shell-native/scripts/compare.py"""
import pathlib
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
E = ROOT / "docs/delivery/runs/M2/evidence/shell-native"
DEMO = pathlib.Path.home() / ".cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/opencode"
PAIRS = [  # (name, before, after, demo)
    ("feed-vs-home-dark", "feed-dark-2x", "feed-dark-2x", "home.png"),
    ("thread-vs-session-top-dark", "thread-dark-2x", "thread-dark-2x", "session-top.png"),
    ("thread-vs-session-light", "thread-light-2x", "thread-light-2x", "session-light.png"),
    ("sidebar-unread-vs-sidebar-status", "feed-unread-dark-2x", "feed-unread-dark-2x", "sidebar-status.png"),
]
W = 1280
def load(path):
    im = Image.open(path).convert("RGB")
    return im.resize((W, round(im.height * W / im.width)))
for name, before, after, demo in PAIRS:
    b = E / "before" / f"{before}.png"
    imgs = [(load(b), "before (m2/integration b228848)") if b.exists() else None,
            (load(E / "after" / f"{after}.png"), "after (m2/shell-native)"),
            (load(DEMO / demo), f"Rune demo: {demo}")]
    imgs = [i for i in imgs if i]
    h = max(i.height for i, _ in imgs)
    sheet = Image.new("RGB", (W * len(imgs) + 8 * (len(imgs) - 1), h + 28), (128, 128, 128))
    d = ImageDraw.Draw(sheet)
    for n, (im, caption) in enumerate(imgs):
        x = n * (W + 8)
        sheet.paste(im, (x, 28))
        d.text((x + 8, 8), caption, fill=(255, 255, 255))
    (E / "compare").mkdir(exist_ok=True)
    sheet.save(E / "compare" / f"{name}.png")
    print(name, sheet.size)
