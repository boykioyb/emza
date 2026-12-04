#!/usr/bin/env python3
"""Run the native P01 scenario and check its log against the observable criteria."""

import argparse
import math
from itertools import groupby
from pathlib import Path
import re
import subprocess
import time


APP = Path(__file__).resolve().parent / "target/debug/emza-p01-rune-ui"
MARKER_CHECK = "A retains the draft marker through close of B"
FOCUS_CHECK = "B receives native focus after the explicit request"


def verify(output):
    checks = []
    windows = dict(re.findall(r"^created id=([AB]) mac_window=Some\((\d+)\)$", output, re.M))
    checks.append(("distinct native window IDs", set(windows) == {"A", "B"} and
                   len(set(windows.values())) == 2))
    sizes = re.findall(r"^drawn id=A size=(480x360|880x600) .*controls_fit=(true|false)$", output, re.M)
    cycle = [size for size, _ in groupby(size for size, _ in sizes)]
    checks.append(("five min/max cycles with controls inside the view",
                   cycle == ["480x360", "880x600"] * 5 and all(fit == "true" for _, fit in sizes)))

    before_close, close, after_request_close = output.partition("\nclose_request id=B\n")
    _, request, settling_b = before_close.partition("\nfocus_request id=B\n")
    checks.append((FOCUS_CHECK, "native_focus id=B focused=true" in settling_b
                   if request and close else None))

    b_frames = re.findall(r"^drawn id=B .*", before_close, re.M)
    closed_b, resumed_a, after_close = after_request_close.partition("after_close id=A\n")
    a_frames = re.findall(r"^drawn id=A .*", after_close, re.M)
    checks.append(("B draws its own fixture and focus before closing",
                   bool(b_frames and 'field=Some("draft-right") own_fixture=true' in b_frames[-1]
                        and "closed id=B" in closed_b and resumed_a)))
    checks.append(("A redraws with the left draft focused after B closes",
                   any('field=Some("draft-left")' in frame for frame in a_frames)))
    a_markers = re.findall(r"^drawn id=A .* own_fixture=(true|false)\b", output, re.M)
    marker_ok = False if "false" in a_markers else (True if a_frames and a_markers else None)
    checks.append((MARKER_CHECK, marker_ok))

    stream = re.search(r"^stream id=A run=1 tokens=120 .*tokens_per_sec=([\d.]+)$", output, re.M)
    checks.append(("120 mock tokens at >=20 token/s", bool(stream and float(stream[1]) >= 20.0)))
    presented = re.findall(
        r"^present id=A run=1 token=(\d+) frame=\d+ latency_ms=([\d.]+)$", output, re.M,
    )
    checks.append(("120 distinct Metal presentation timestamps",
                   [int(token) for token, _ in presented] == list(range(1, 121))))
    if presented:
        latencies = sorted(float(ms) for _, ms in presented)
        p95 = latencies[math.ceil(0.95 * len(latencies)) - 1]
        print(f"presentation_samples={len(latencies)} p95_latency_ms={p95:.3f} "
              f"max_latency_ms={latencies[-1]:.3f}")

    return checks


def run_native(path, mode):
    started = time.monotonic()
    with path.open("x", encoding="utf-8") as log:
        print(f"mode={mode}", file=log, flush=True)
        try:
            run = subprocess.run([APP, mode], stdout=log, stderr=subprocess.STDOUT,
                                 timeout=25, check=False)
            status = run.returncode
        except subprocess.TimeoutExpired:
            status = 124
        print(f"exit={status} elapsed_seconds={time.monotonic() - started:.3f}", file=log)


def verify_log(path):
    output = path.read_text(encoding="utf-8")
    checks = [("native app exit 0", bool(re.search(r"^exit=0$", output, re.M))
               or bool(re.search(r"^exit=0 elapsed_seconds=", output, re.M)))]
    checks.extend(verify(output))
    for label, passed in checks:
        status = {True: "PASS", False: "FAIL", None: "UNKNOWN"}[passed]
        print(f"{status} {label}")
    return dict(checks)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path, help="log file or new log directory with --repeat")
    source = parser.add_mutually_exclusive_group()
    source.add_argument("--read", action="store_true", help="verify an existing log")
    source.add_argument("--repeat", type=int, choices=range(2, 21), metavar="2..20",
                        help="run sequentially and summarize each check")
    parser.add_argument("--editable", action="store_true", help="seed editable native drafts")
    args = parser.parse_args()

    mode = "--native-smoke-editable" if args.editable else "--native-smoke"
    paths = [args.log]
    if args.repeat:
        args.log.mkdir()
        paths = [args.log / f"run-{n:02}.log" for n in range(1, args.repeat + 1)]

    results = []
    for path in paths:
        print(path, flush=True)
        if not args.read:
            run_native(path, mode)
        results.append(verify_log(path))

    if args.repeat:
        for label in results[0]:
            states = [checks[label] for checks in results]
            print(f"{label}: pass={states.count(True)} fail={states.count(False)} "
                  f"unknown={states.count(None)} total={len(states)}")
    return 0 if all(all(checks.values()) for checks in results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
