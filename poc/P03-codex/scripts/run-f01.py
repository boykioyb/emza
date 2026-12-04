#!/usr/bin/env python3
"""P03-F01 POC — observe Codex app-server 0.167.0 egress when logged out,
WITHOUT a Seatbelt network-deny wrapper (matching QA-1's break case in
docs/delivery/runs/M1/review.md:200, not P03.md's own Seatbelt-wrapped path).

Runs the same RPC sequence as probe.py's readonly_rpc (initialize ->
initialized -> account/read -> account/rateLimits/read -> model/list)
against the pinned native binary, three times:
  1. log-proxy.py in "log" mode via HTTPS_PROXY      -> does app-server
     respect HTTPS_PROXY? how many CONNECTs, to which host?
  2. log-proxy.py in "deny-all" mode via HTTPS_PROXY -> does app-server
     still exit cleanly / return the same RPC results when every egress
     attempt is refused, or does it hang/crash?
  3. log-proxy.py in "log" mode again, but with an added config.toml
     [otel] exporter/trace_exporter/metrics_exporter = "none" (the only
     telemetry-disable keys that exist in this pinned binary's own
     generated schema, v2/ConfigRequirementsReadResponse.json ->
     OtelRequirements/OtelExporter; there is no other documented telemetry
     switch for this binary) -> does that config change egress to 0?

No credential thật, no spend (read-only, logged-out RPCs only, same as
probe.py), no system-wide config change (each case runs in its own throwaway
HOME/CODEX_HOME/TMPDIR, env -i style, no Seatbelt here on purpose to
reproduce QA-1's break case, no persistent LaunchAgent/profile).

Usage: run-f01.py <path-to-native-codex-binary>
"""
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

DEADLINE_SECONDS = 15
MAX_REPLY_BYTES = 1024 * 1024
HERE = Path(__file__).resolve().parent
LOG_PROXY = HERE / "log-proxy.py"
PIN = "codex-cli 0.167.0"


class Replies:
    def __init__(self, pipe):
        self.fd = pipe.fileno()
        self.pending = bytearray()

    def read_for(self, request_id):
        import select
        deadline = time.monotonic() + DEADLINE_SECONDS
        count = 0
        while count < 64:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise RuntimeError("RPC deadline exceeded")
            newline = self.pending.find(b"\n")
            if newline >= 0:
                frame = json.loads(self.pending[:newline])
                del self.pending[:newline + 1]
                if frame.get("id") == request_id and "method" not in frame:
                    return frame
                count += 1
                continue
            ready = select.select([self.fd], [], [], remaining)[0]
            if not ready:
                raise RuntimeError("RPC deadline exceeded")
            chunk = os.read(self.fd, 4096)
            if not chunk:
                raise RuntimeError("app-server closed stdout before reply")
            self.pending.extend(chunk)
        raise RuntimeError("too many frames before RPC response")


def run_rpc_sequence(codex_bin, env, cwd):
    """Same RPC sequence as probe.py's readonly_rpc, no Seatbelt wrapper."""
    command = [str(codex_bin), "app-server", "--strict-config", "--listen", "stdio://"]
    proc = subprocess.Popen(
        command, cwd=cwd, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        stderr=subprocess.PIPE, start_new_session=True,
    )
    reader = Replies(proc.stdout)

    def send(message):
        proc.stdin.write(json.dumps(message).encode() + b"\n")
        proc.stdin.flush()

    def request(request_id, method, params=None):
        message = {"id": request_id, "method": method}
        if params is not None:
            message["params"] = params
        send(message)
        return reader.read_for(request_id)

    result = {"ok": False, "error": None, "exit": None, "model_count": None}
    try:
        init = request(1, "initialize", {"clientInfo": {"name": "emza_poc_f01", "version": "0.0.0"}})["result"]
        send({"method": "initialized"})
        account = request(2, "account/read", {"refreshToken": False})["result"]
        auth = request(3, "account/rateLimits/read")
        models = request(4, "model/list", {})["result"]["data"]
        result["model_count"] = len(models)
        result["account_is_none"] = account.get("account") is None
        result["auth_error"] = auth.get("error", {}).get("message")
        proc.stdin.close()
        code = proc.wait(timeout=DEADLINE_SECONDS)
        result["exit"] = code
        result["ok"] = True
    except Exception as e:
        result["error"] = str(e)
        try:
            result["exit"] = proc.wait(timeout=2)
        except Exception:
            result["exit"] = "still-running-after-2s"
    finally:
        if proc.poll() is None:
            import signal
            os.killpg(proc.pid, signal.SIGKILL)
            try:
                proc.wait(timeout=5)
            except Exception:
                pass
    return result


def make_env_root(with_otel_none: bool):
    directory = tempfile.mkdtemp(prefix="emza-p03f01-")
    root = Path(directory).resolve()
    for name in ("home", "codex", "work", "tmp"):
        (root / name).mkdir(mode=0o700)
    config = 'cli_auth_credentials_store = "file"\n[analytics]\nenabled = false\n'
    if with_otel_none:
        config += '[otel]\nexporter = "none"\ntrace_exporter = "none"\nmetrics_exporter = "none"\n'
    (root / "codex/config.toml").write_text(config)
    return root


def run_case(label, codex_bin, proxy_mode, with_otel_none, port):
    root = make_env_root(with_otel_none)
    log_path = root / "proxy.jsonl"
    log_path.touch()
    proxy = subprocess.Popen(
        [sys.executable, "-I", str(LOG_PROXY), proxy_mode, str(port), str(log_path)],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
    )
    time.sleep(0.3)  # let the proxy bind before the client tries to use it

    env = {
        "PATH": "/usr/bin:/bin",
        "HOME": str(root / "home"),
        "CODEX_HOME": str(root / "codex"),
        "TMPDIR": str(root / "tmp"),
        "LC_ALL": "C",
        "HTTPS_PROXY": f"http://127.0.0.1:{port}",
        "HTTP_PROXY": f"http://127.0.0.1:{port}",
    }

    rpc_result = run_rpc_sequence(root / "work" if False else codex_bin, env, root / "work")

    time.sleep(0.3)  # let any in-flight proxy handler finish writing its log line
    proxy.terminate()
    try:
        proxy.wait(timeout=3)
    except subprocess.TimeoutExpired:
        proxy.kill()

    entries = []
    if log_path.exists():
        for line in log_path.read_text().splitlines():
            if line.strip():
                entries.append(json.loads(line))

    print(f"--- {label} ---")
    print(f"env: otel_none={with_otel_none} proxy_mode={proxy_mode} HTTPS_PROXY=127.0.0.1:{port}")
    print(f"rpc_result: {json.dumps(rpc_result)}")
    print(f"proxy_connect_count={len(entries)}")
    for e in entries:
        print(f"  CONNECT host={e['host']} port={e['port']} mode={e['mode']} decision={e['decision']}")
    shutil.rmtree(root, ignore_errors=True)
    return {"label": label, "rpc_result": rpc_result, "entries": entries}


def main():
    codex_bin = Path(sys.argv[1]).resolve(strict=True)
    print(f"binary={codex_bin}")
    results = []
    results.append(run_case("F01-log (no otel config, proxy=log)", codex_bin, "log", False, 18901))
    results.append(run_case("F01-denyall (no otel config, proxy=deny-all)", codex_bin, "deny-all", False, 18902))
    results.append(run_case("F01-otel-none (otel exporter=none, proxy=log)", codex_bin, "log", True, 18903))

    print("\n=== summary ===")
    for r in results:
        hosts = sorted({e["host"] for e in r["entries"]})
        print(f"{r['label']}: connects={len(r['entries'])} hosts={hosts} "
              f"rpc_ok={r['rpc_result']['ok']} rpc_exit={r['rpc_result']['exit']} "
              f"auth_error={r['rpc_result'].get('auth_error')}")


if __name__ == "__main__":
    main()
