#!/usr/bin/env python3
"""M3-T22: diffs the "before" and "after" snaps pixel by pixel and writes compare/report.md (a table per snap:
identical or the number of differing pixels and the box they are in). The conversion to keys must not change
a Vietnamese screen, so every row must say identical; a differing one gets a side-by-side sheet in compare/.
Usage (repo root): python3 -I docs/delivery/runs/M3/evidence/i18n-strings/scripts/compare.py"""
import pathlib
from PIL import Image, ImageChops, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[7]
E = ROOT / "docs/delivery/runs/M3/evidence/i18n-strings"
(E / "compare").mkdir(exist_ok=True)
rows, same = [], 0
names = sorted(p.name for p in (E / "before").glob("*.png"))
for name in names:
    b, a = E / "before" / name, E / "after" / name
    if not a.exists():
        rows.append((name, "MISSING in after", ""))
        continue
    ib, ia = Image.open(b).convert("RGB"), Image.open(a).convert("RGB")
    if ib.size != ia.size:
        rows.append((name, f"size {ib.size} vs {ia.size}", ""))
        continue
    diff = ImageChops.difference(ib, ia)
    box = diff.getbbox()
    if box is None:
        same += 1
        rows.append((name, "identical", ""))
        continue
    n = sum(1 for px in diff.getdata() if px != (0, 0, 0))
    rows.append((name, f"{n} pixels differ", str(box)))
    sheet = Image.new("RGB", (ib.width * 2 + 8, ib.height + 24), (128, 128, 128))
    d = ImageDraw.Draw(sheet)
    sheet.paste(ib, (0, 24))
    sheet.paste(ia, (ib.width + 8, 24))
    d.text((8, 6), "before", fill=(255, 255, 255))
    d.text((ib.width + 16, 6), "after", fill=(255, 255, 255))
    sheet.save(E / "compare" / name)
out = ["| snap | result | box of the difference |", "|---|---|---|"] + [f"| {n} | {r} | {b} |" for n, r, b in rows]
out.append("")
out.append(f"{same} of {len(names)} identical")
(E / "compare" / "report.md").write_text("\n".join(out) + "\n")
print(f"{same} of {len(names)} identical")
for n, r, b in rows:
    if r != "identical":
        print(n, r, b)
