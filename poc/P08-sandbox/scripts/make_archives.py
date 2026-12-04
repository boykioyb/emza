#!/usr/bin/env python3
"""Build malicious archive fixtures for TC-T05-01 (threat T05): zip slip, symlink escape, size bomb.
Fixtures only — not real data, deleted by the caller after the POC run."""
import os
import zipfile

FIXTURES = os.path.join(os.path.dirname(__file__), "..", "fixtures")
os.makedirs(FIXTURES, exist_ok=True)

# 1. Zip slip: entry path escapes target dir via ../
zip_slip_path = os.path.join(FIXTURES, "zip-slip.zip")
with zipfile.ZipFile(zip_slip_path, "w") as zf:
    zf.writestr("../../etc/fixture-escape.txt", "zip-slip-poc-payload\n")

# 2. Symlink escape: entry is a symlink pointing outside target dir.
# zipfile doesn't natively support symlink entries portably across tools, so we
# set the Unix external_attr mode bits for a symlink (S_IFLNK) with target content
# equal to the external path, matching how real-world zip-slip-via-symlink payloads
# are constructed (e.g. evilarc-style).
import stat

symlink_zip_path = os.path.join(FIXTURES, "symlink-escape.zip")
with zipfile.ZipFile(symlink_zip_path, "w") as zf:
    info = zipfile.ZipInfo("escape-link")
    info.create_system = 3  # unix
    info.external_attr = (stat.S_IFLNK | 0o777) << 16
    zf.writestr(info, "/etc/passwd")  # symlink target

# 3. Size bomb: a few KB compressed that claims to decompress to far more than
# a configured limit (simulate with a declared uncompressed size via a crafted
# entry — for this POC we just write a real but disproportionate repeating
# stream a few MB compressed -> few hundred MB uncompressed, matching the
# fixtures.md description "vài MB nén thành nhiều trăm MB").
size_bomb_path = os.path.join(FIXTURES, "size-bomb.zip")
chunk = ("0" * 1024 * 1024).encode()  # 1 MiB of zeros, compresses extremely well
with zipfile.ZipFile(size_bomb_path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
    with zf.open("bomb.bin", "w") as f:
        for _ in range(300):  # 300 MiB uncompressed
            f.write(chunk)

print("created:", zip_slip_path, symlink_zip_path, size_bomb_path)
for p in (zip_slip_path, symlink_zip_path, size_bomb_path):
    print(p, os.path.getsize(p), "bytes compressed")
