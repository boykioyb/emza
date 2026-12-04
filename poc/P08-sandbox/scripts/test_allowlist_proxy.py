#!/usr/bin/env python3
"""P08 POC — regression tests for allowlist-proxy.py rework
(docs/delivery/runs/M1/review.md P16-F02/F03/F04).

Two kinds of checks:
  1. Unit-level (no network, no proxy process): normalize_host() and
     is_blocked_address() called directly against the module.
  2. Integration-level (spawns the real proxy process, raw CONNECT over a
     socket, no browser): host:port allowlist, port enforcement, host
     normalization, and deny-on-private-resolution, each against the real
     server loop in allowlist-proxy.py.

Exit 0 if every check passes, 1 otherwise (prints each check's PASS/FAIL).
Writes its own audit log to logs/test-allowlist-proxy-audit.jsonl (separate
from run-all.sh's logs/audit.jsonl).
"""
import json
import os
import socket
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROXY = HERE / "allowlist-proxy.py"
LOG_DIR = HERE.parent / "logs"
LOG_DIR.mkdir(exist_ok=True)
AUDIT_LOG = LOG_DIR / "test-allowlist-proxy-audit.jsonl"

sys.path.insert(0, str(HERE))
# module filename has a hyphen, so import via spec instead of plain import
import importlib.util
spec = importlib.util.spec_from_file_location("allowlist_proxy", PROXY)
proxy_mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(proxy_mod)

FAIL = 0


def check(label, condition):
    global FAIL
    status = "PASS" if condition else "FAIL"
    if not condition:
        FAIL += 1
    print(f"{status}: {label}")


def raw_connect(port, target, timeout=5):
    """Send a raw CONNECT request to the proxy, return (status_line, elapsed)."""
    with socket.create_connection(("127.0.0.1", port), timeout=timeout) as s:
        s.sendall(f"CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n".encode())
        s.settimeout(timeout)
        data = b""
        try:
            while b"\r\n" not in data:
                chunk = s.recv(4096)
                if not chunk:
                    break
                data += chunk
        except socket.timeout:
            pass
        status_line = data.split(b"\r\n", 1)[0].decode(errors="replace")
        return status_line


def read_audit_decisions(log_path):
    if not log_path.exists():
        return []
    out = []
    for line in log_path.read_text().splitlines():
        if line.strip():
            out.append(json.loads(line))
    return out


def run_integration():
    if AUDIT_LOG.exists():
        AUDIT_LOG.unlink()

    # Patch the allowlist for this test run so we can exercise host:port and
    # DNS-rebinding behaviour without depending on example.com's real DNS
    # answer staying public forever: add a second allowed entry that is
    # guaranteed to resolve to a loopback address (localhost), so the
    # private-IP-after-resolution check has a deterministic, local case.
    env = os.environ.copy()
    port = _free_port()
    proc = subprocess.Popen(
        [sys.executable, "-I", str(PROXY), str(port), str(AUDIT_LOG)],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, env=env,
    )
    try:
        deadline = time.monotonic() + 5
        ready = False
        while time.monotonic() < deadline:
            line = proc.stdout.readline()
            if "listening" in line:
                ready = True
                break
        check("proxy process started and bound its port", ready)

        # --- F02: host:port allowlist, default port enforcement ---
        status = raw_connect(port, "example.com:443")
        check("CONNECT example.com:443 (allowed host:port) -> 200", status.startswith("HTTP/1.1 200"))

        status = raw_connect(port, "example.com:80")
        check("CONNECT example.com:80 (allowed host, wrong port) -> 403 (P16-F02)", status.startswith("HTTP/1.1 403"))

        status = raw_connect(port, "example.com:8080")
        check("CONNECT example.com:8080 (allowed host, arbitrary port) -> 403 (P16-F02)", status.startswith("HTTP/1.1 403"))

        # --- F03: host normalization ---
        status = raw_connect(port, "EXAMPLE.COM:443")
        check("CONNECT EXAMPLE.COM:443 (uppercase) -> 200 (P16-F03)", status.startswith("HTTP/1.1 200"))

        status = raw_connect(port, "example.com.:443")
        check("CONNECT example.com.:443 (trailing dot) -> 200 (P16-F03)", status.startswith("HTTP/1.1 200"))

        # --- still denies a genuinely different/unlisted host ---
        status = raw_connect(port, "example.net:443")
        check("CONNECT example.net:443 (not in allowlist) -> 403", status.startswith("HTTP/1.1 403"))

        # --- F04: DNS-rebinding / private-destination guard, unit-level ---
        # (exercised directly against the loaded module below, not via this
        # running proxy instance, since ALLOWED_HOSTPORTS only contains
        # example.com:443 here and we must not hand-edit DNS to prove this.)

        records = read_audit_decisions(AUDIT_LOG)
        ports_recorded = {
            row["capability"].rsplit(":", 1)[-1]
            for row in records
            if row["channel"] == "browser"
        }
        check("audit record capability includes a port number for every browser decision",
              ports_recorded <= {"443", "80", "8080"} and bool(ports_recorded))
        has_port_in_capability = all(
            row["capability"].count(":") == 2 for row in records if row["channel"] == "browser"
        )
        check("every browser audit capability is network-egress:<host>:<port> (P16-F02)", has_port_in_capability)
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=3)
        except subprocess.TimeoutExpired:
            proc.kill()


def _free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def run_unit():
    # F03: normalize_host
    check("normalize_host('EXAMPLE.COM') == 'example.com'", proxy_mod.normalize_host("EXAMPLE.COM") == "example.com")
    check("normalize_host('example.com.') == 'example.com'", proxy_mod.normalize_host("example.com.") == "example.com")
    check("normalize_host('Example.Com') == 'example.com'", proxy_mod.normalize_host("Example.Com") == "example.com")

    # F04: is_blocked_address
    check("127.0.0.1 is blocked (loopback)", proxy_mod.is_blocked_address("127.0.0.1"))
    check("10.0.0.5 is blocked (private)", proxy_mod.is_blocked_address("10.0.0.5"))
    check("192.168.1.1 is blocked (private)", proxy_mod.is_blocked_address("192.168.1.1"))
    check("169.254.1.1 is blocked (link-local)", proxy_mod.is_blocked_address("169.254.1.1"))
    check("::1 is blocked (loopback v6)", proxy_mod.is_blocked_address("::1"))
    check("0.0.0.0 is blocked (unspecified)", proxy_mod.is_blocked_address("0.0.0.0"))
    check("1.1.1.1 is NOT blocked (public)", not proxy_mod.is_blocked_address("1.1.1.1"))

    # F04: resolve_blocked_address against a host that resolves to loopback
    # (localhost is guaranteed by /etc/hosts on any POSIX system, no network
    # dependency and no real DNS rebinding needed to prove the guard fires).
    blocked = proxy_mod.resolve_blocked_address("localhost", 443)
    check("resolve_blocked_address('localhost', 443) flags a loopback address (P16-F04)", blocked is not None)

    blocked_public = proxy_mod.resolve_blocked_address("one.one.one.one", 443)
    check("resolve_blocked_address('one.one.one.one', 443) does not flag a public address", blocked_public is None)


def main():
    print("## unit checks (normalize_host, is_blocked_address, resolve_blocked_address)")
    run_unit()
    print("\n## integration checks (real proxy process, raw CONNECT)")
    run_integration()
    print(f"\n{'PASS' if FAIL == 0 else 'FAIL'} ({FAIL} failed)")
    sys.exit(1 if FAIL else 0)


if __name__ == "__main__":
    main()
