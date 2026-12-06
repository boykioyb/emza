#!/usr/bin/env python3
"""Static query-boundary invariants for the M2 gate (incremental G5 evidence).

This is deliberately narrow and deterministic: it proves hard source invariants, not full scope
correctness. Full G5 still needs the method-by-method isolation inventory and behavioral tests.
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

RULES = (
    ("unbounded-limit", re.compile(r"\bLIMIT\s+-1\b", re.IGNORECASE)),
    ("fts-match-outside-storage", re.compile(r"\bMATCH\b")),
    ("provider-db-path", re.compile(r"(?:\.emza|emza\.sqlite)", re.IGNORECASE)),
)
SOURCE_DIRS = ("apps", "crates", "packages", "tests", "sdk")


def source_files(root: Path):
    for name in SOURCE_DIRS:
        base = root / name
        if base.exists():
            yield from sorted(base.rglob("*.rs"))


def code_line(line: str) -> str:
    stripped = line.strip()
    if stripped.startswith("//"):
        return ""
    return line


def violations(root: Path):
    for path in source_files(root):
        rel = path.relative_to(root).as_posix()
        in_storage = rel.startswith("crates/storage/")
        in_provider_package = rel.startswith("packages/providers/")
        try:
            lines = path.read_text(encoding="utf-8").splitlines()
        except UnicodeDecodeError:
            continue
        for number, raw in enumerate(lines, 1):
            line = code_line(raw)
            if not line:
                continue
            for rule, pattern in RULES:
                if rule == "fts-match-outside-storage" and in_storage:
                    continue
                if rule == "provider-db-path" and not in_provider_package:
                    continue
                if pattern.search(line):
                    yield f"{rel}:{number}: {rule}"


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    args = parser.parse_args()
    found = list(violations(args.root.resolve()))
    for item in found:
        print(item)
    if found:
        print(f"QUERY-BOUNDARIES: FAIL ({len(found)} violations)")
        return 1
    print("QUERY-BOUNDARIES: PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
