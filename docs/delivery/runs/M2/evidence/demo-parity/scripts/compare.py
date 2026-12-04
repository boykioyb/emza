#!/usr/bin/env python3
"""Lô 17: composites "before | after | Rune opencode demo" (each scaled to 1280 wide) in compare/.
`before` is the code of `c3d4adb` (Lô 20): Lô 19's opencode-theme/after for the feed and the empty
group, Lô 20's slack-thread/after for the thread (the rich reply has no before: the old thread shown).
Usage (repo root): python3 -I docs/delivery/runs/M2/evidence/demo-parity/scripts/compare.py"""
import pathlib
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
EV = ROOT / "docs/delivery/runs/M2/evidence"
E = EV / "demo-parity"
DEMO = pathlib.Path.home() / ".cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/demo/opencode"
PAIRS = [  # (name, before file, after snap, demo)
    ("feed-dark-vs-home", EV / "opencode-theme/after/feed-dark-2x.png", "feed-dark-2x", "home.png"),
    ("feed-light-vs-session-light", EV / "opencode-theme/after/feed-light-2x.png", "feed-light-2x", "session-light.png"),
    ("empty-dark-vs-home", EV / "opencode-theme/after/empty-dark-2x.png", "empty-dark-2x", "home.png"),
    ("thread-dark-vs-session-top", EV / "slack-thread/after/thread-dark-2x.png", "thread-dark-2x", "session-top.png"),
    ("thread-rich-dark-vs-session-top", EV / "slack-thread/after/thread-dark-2x.png", "thread-rich-dark-2x", "session-top.png"),
    ("thread-rich-light-vs-session-light", EV / "slack-thread/after/thread-light-2x.png", "thread-rich-light-2x", "session-light.png"),
]
W = 1280
def load(path):
    im = Image.open(path).convert("RGB")
    return im.resize((W, round(im.height * W / im.width)))
(E / "compare").mkdir(exist_ok=True)
for name, before, snap, demo in PAIRS:
    imgs = [(load(before), "before (m2/composer-polish c3d4adb, Lô 20)"),
            (load(E / "after" / f"{snap}.png"), "after (Lô 17.1: badges, header, feed)"),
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
