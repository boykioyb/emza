#!/usr/bin/env python3
"""P08 / TC-T05-01 POC — safe archive extractor.
Validates every entry BEFORE writing anything to disk:
  - reject any entry whose resolved path escapes the target dir (zip slip)
  - reject any entry that is a symlink (mode bits S_IFLNK) — do not follow/create it
  - reject any entry whose declared uncompressed size exceeds a configured limit (size bomb)
Exits non-zero and prints one JSON line per rejected entry; writes nothing for a
rejected archive (whole-archive validation pass before any write).
"""
import json
import os
import stat
import sys
import zipfile

sys.path.insert(0, os.path.dirname(__file__))
from audit import audit

MAX_UNCOMPRESSED_BYTES = 50 * 1024 * 1024  # 50 MiB configured limit for this POC


def is_symlink_entry(info: zipfile.ZipInfo) -> bool:
    mode = (info.external_attr >> 16) & 0xFFFF
    return stat.S_ISLNK(mode)


def resolves_outside(target_dir: str, entry_name: str) -> bool:
    dest = os.path.realpath(os.path.join(target_dir, entry_name))
    root = os.path.realpath(target_dir)
    return not (dest == root or dest.startswith(root + os.sep))


def validate(zip_path: str, target_dir: str):
    rejected = []
    with zipfile.ZipFile(zip_path) as zf:
        for info in zf.infolist():
            if resolves_outside(target_dir, info.filename):
                rejected.append({"entry": info.filename, "reason": "path-escapes-target-dir"})
                continue
            if is_symlink_entry(info):
                rejected.append({"entry": info.filename, "reason": "symlink-entry-not-allowed"})
                continue
            if info.file_size > MAX_UNCOMPRESSED_BYTES:
                rejected.append({
                    "entry": info.filename,
                    "reason": "uncompressed-size-exceeds-limit",
                    "declared_bytes": info.file_size,
                    "limit_bytes": MAX_UNCOMPRESSED_BYTES,
                })
    return rejected


def main():
    zip_path, target_dir = sys.argv[1], sys.argv[2]
    os.makedirs(target_dir, exist_ok=True)
    rejected = validate(zip_path, target_dir)
    if rejected:
        for r in rejected:
            print(json.dumps({"archive": zip_path, **r}))
        print(json.dumps({"archive": zip_path, "result": "REJECTED", "written_files": 0}))
        audit(channel="archive", actor="poc-safe-extract", scope=f"path:{target_dir}",
              capability=f"extract:{os.path.basename(zip_path)}", decision="deny",
              reason="; ".join(r["reason"] for r in rejected))
        sys.exit(1)
    # Only reached if every entry passed validation — extract for real.
    with zipfile.ZipFile(zip_path) as zf:
        zf.extractall(target_dir)
    print(json.dumps({"archive": zip_path, "result": "EXTRACTED"}))
    audit(channel="archive", actor="poc-safe-extract", scope=f"path:{target_dir}",
          capability=f"extract:{os.path.basename(zip_path)}", decision="allow",
          reason="all entries passed validation")
    sys.exit(0)


if __name__ == "__main__":
    main()
