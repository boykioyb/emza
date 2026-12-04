#!/usr/bin/env python3
"""Re-measure the P03 logged-out observations on the Codex CLI pin 0.173.0 (owner, 2026-12-04).

Same read-only RPCs as the Emza Codex package (packages/providers/codex/src/requests.rs), same child
env (config.rs CHILD_ENV + CODEX_HOME, no HOME) and the same new-profile config.toml (file auth store,
analytics off), against a throwaway CODEX_HOME. No login, no credential, no spend: only initialize,
initialized, account/read, account/rateLimits/read, model/list, modelProvider/capabilities/read.
If account/read ever returns an account, the run aborts without printing it (a real login leaked in).
Identifiers (userId, installationId, serverName) are recorded as a type, never as a value.

Cases:
  pkg-direct    package env, no proxy; outbound TCP of the process group sampled with lsof
  pkg-log       package env + HTTPS_PROXY/HTTP_PROXY to P03's logging CONNECT proxy
  pkg-deny      package env + the same proxy refusing every CONNECT (403)
  p03-home-log  as pkg-log plus a throwaway HOME (how P03 ran on 0.167.0)

--features-off adds [features] plugins, remote_plugin, plugin_sharing, skill_mcp_dependency_install
= false to the profile's config.toml (flag names from `codex features list` of 0.173.0).

Usage: python3 -I probe.py <absolute codex binary> <log-proxy.py> <out.json> [--cases a,b] [--features-off]
"""
import argparse
import json
import os
import re
import select
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

DEADLINE = 20
CONFIG = 'cli_auth_credentials_store = "file"\n\n[analytics]\nenabled = false\n'
FEATURES_OFF = ("\n[features]\nplugins = false\nremote_plugin = false\nplugin_sharing = false\n"
                "skill_mcp_dependency_install = false\n")
CASES = (("pkg-direct", None, False, 0), ("pkg-log", "log", False, 18911),
         ("pkg-deny", "deny-all", False, 18912), ("p03-home-log", "log", True, 18913))
PATHS = re.compile(r"(/[^\s\"']+)+")


class Aborted(Exception):
    pass


class Reader:
    def __init__(self, pipe):
        self.fd = pipe.fileno()
        self.buf = bytearray()
        self.frames = []

    def frame(self, remaining):
        while True:
            nl = self.buf.find(b"\n")
            if nl >= 0:
                raw = bytes(self.buf[:nl])
                del self.buf[: nl + 1]
                f = json.loads(raw)
                self.frames.append(f)
                return f
            if not select.select([self.fd], [], [], remaining)[0]:
                raise RuntimeError("deadline")
            chunk = os.read(self.fd, 65536)
            if not chunk:
                raise RuntimeError("stdout closed")
            self.buf.extend(chunk)

    def reply(self, rid):
        end = time.monotonic() + DEADLINE
        while True:
            left = end - time.monotonic()
            if left <= 0:
                raise RuntimeError("deadline")
            f = self.frame(left)
            if f.get("id") == rid and "method" not in f:
                return f


def outbound(pgid):
    """Remote end and state of every TCP socket of the process group (pgid == pid: own session)."""
    out = subprocess.run(["/usr/sbin/lsof", "-g", str(pgid), "-a", "-i", "TCP", "-n", "-P", "-F", "nT"],
                         capture_output=True, text=True).stdout
    found, name = set(), None
    for line in out.splitlines():
        if line.startswith("n"):
            name = line[1:]
        elif line.startswith("TST=") and name and "->" in name:
            found.add(f"{name.split('->', 1)[1]} {line[4:]}")
    return found


def shape(v):
    if v is None:
        return None
    if isinstance(v, dict):
        return {"type": "object", "keys": sorted(v)}
    return {"type": type(v).__name__}


def small(v):
    """Booleans, null and short enum-like words as they are; anything else as its type."""
    if v is None or isinstance(v, bool):
        return v
    if isinstance(v, str) and len(v) <= 40 and re.fullmatch(r"[A-Za-z_\-]+", v):
        return v
    return type(v).__name__


def profile_summary(home):
    files = [p.relative_to(home) for p in home.rglob("*") if p.is_file()]
    top = sorted({re.sub(r"^\.tmp/plugins-clone-.*", ".tmp/plugins-clone-*",
                         "/".join(p.parts[:2]) if p.parts[0] == ".tmp" else p.parts[0]) for p in files})
    return {"files": len(files), "top_level": top,
            "skills_files": sum(1 for p in files if p.parts[0] == "skills"),
            "plugin_clone_dirs": len({p.parts[1] for p in files if p.parts[0] == ".tmp"
                                      and p.parts[1].startswith("plugins-clone-")})}


def case(label, codex, proxy_script, proxy_mode, with_home, port, config):
    root = Path(tempfile.mkdtemp(prefix="emza-codex-recheck-")).resolve()
    for d in ("codex", "tmp", "work", "home"):
        (root / d).mkdir(mode=0o700)
    cfg = root / "codex" / "config.toml"
    cfg.write_text(config)
    cfg.chmod(0o600)
    env = {"PATH": "/usr/bin:/bin", "LANG": "en_US.UTF-8", "TMPDIR": str(root / "tmp"),
           "CODEX_HOME": str(root / "codex")}
    if with_home:
        env["HOME"] = str(root / "home")
    proxy, proxy_log = None, root / "proxy.jsonl"
    if proxy_mode:
        proxy_log.touch()
        proxy = subprocess.Popen([sys.executable, "-I", proxy_script, proxy_mode, str(port), str(proxy_log)],
                                 stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(0.4)
        env["HTTPS_PROXY"] = env["HTTP_PROXY"] = f"http://127.0.0.1:{port}"

    res = {"case": label, "env_names": sorted(env), "proxy_mode": proxy_mode}
    err_path = root / "stderr.txt"
    with open(err_path, "wb") as err:
        proc = subprocess.Popen([codex, "app-server", "--strict-config", "--listen", "stdio://"],
                                cwd=root / "work", env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                stderr=err, start_new_session=True)
    rd, seen = Reader(proc.stdout), set()

    def send(msg):
        proc.stdin.write(json.dumps(msg).encode() + b"\n")
        proc.stdin.flush()

    def req(rid, method, params=None, with_params=True):
        msg = {"id": rid, "method": method}
        if with_params:
            msg["params"] = params
        send(msg)
        r = rd.reply(rid)
        seen.update(outbound(proc.pid))
        return r

    try:
        init = req(1, "initialize", {"clientInfo": {"name": "emza", "title": None, "version": "0.0.0"},
                                     "capabilities": {"experimentalApi": False}})
        r = init.get("result") or {}
        ua = r.get("userAgent")
        res["initialize"] = {"keys": sorted(r), "codexHome_is_profile": r.get("codexHome") == env["CODEX_HOME"],
                             "platformFamily": small(r.get("platformFamily")), "platformOs": small(r.get("platformOs")),
                             "userAgent_product": ua.split(" ", 1)[0] if isinstance(ua, str) else ua,
                             "error": init.get("error")}
        send({"method": "initialized"})
        acc = req(2, "account/read", {"refreshToken": False})
        a = acc.get("result") or {}
        if a.get("account") is not None:
            raise Aborted("account/read returned an account: a real login reached the throwaway profile")
        res["account_read"] = {"result_keys": sorted(a), "account_is_null": "account" in a and a["account"] is None,
                               "requiresOpenaiAuth": a.get("requiresOpenaiAuth"), "userId": shape(a.get("userId")),
                               "workspaceRouting": shape(a.get("workspaceRouting")), "error": acc.get("error")}
        rl = req(3, "account/rateLimits/read", {"excludeResetCreditDetails": True})
        res["rate_limits_read"] = {"error": rl.get("error"), "has_result": "result" in rl}
        rl0 = req(4, "account/rateLimits/read", with_params=False)
        res["rate_limits_read_no_params"] = {"error": rl0.get("error"), "has_result": "result" in rl0}
        ml = req(5, "model/list", {})
        data = (ml.get("result") or {}).get("data") or []
        res["model_list"] = {"count": len(data), "ids": [m.get("id") for m in data],
                             "nextCursor": (ml.get("result") or {}).get("nextCursor"), "error": ml.get("error")}
        cap = req(6, "modelProvider/capabilities/read", {})
        res["capabilities_read"] = {"result": cap.get("result"), "error": cap.get("error")}
        cap0 = req(7, "modelProvider/capabilities/read", with_params=False)
        res["capabilities_read_no_params"] = {"result": cap0.get("result"), "error": cap0.get("error")}
        end = time.monotonic() + 3  # keep sampling for connections opened after the last reply
        while time.monotonic() < end:
            seen.update(outbound(proc.pid))
            time.sleep(0.2)
        proc.stdin.close()
        res["exit"] = proc.wait(timeout=DEADLINE)
        res["ok"] = True
    except Aborted as e:
        res["ok"], res["ABORT"] = False, str(e)
    except Exception as e:  # noqa: BLE001
        res["ok"], res["error"] = False, f"{type(e).__name__}: {e}"
    finally:
        if proc.poll() is None:
            os.killpg(proc.pid, signal.SIGKILL)
            proc.wait(timeout=5)
        if proxy:
            time.sleep(0.3)
            proxy.terminate()
            proxy.wait(timeout=5)

    res["frames_total"] = len(rd.frames)
    res["frames_with_jsonrpc_field"] = sum(1 for f in rd.frames if "jsonrpc" in f)
    res["notifications"] = [{"method": f["method"], "params": {k: small(v) for k, v in (f.get("params") or {}).items()}}
                            for f in rd.frames if "method" in f and "id" not in f]
    res["server_requests"] = sorted({f["method"] for f in rd.frames if "method" in f and "id" in f})
    res["direct_tcp"] = sorted(seen)
    if proxy_mode:
        res["proxy_connects"] = [f"{e['host']}:{e['port']} {e['decision']}"
                                 for e in map(json.loads, filter(str.strip, proxy_log.read_text().splitlines()))]
    stderr = err_path.read_text(errors="replace").splitlines()
    res["stderr_lines"] = len(stderr)
    res["stderr_redacted"] = [PATHS.sub("<PATH>", ln)[:300] for ln in stderr[:20]]
    iid = root / "codex" / "installation_id"
    res["installation_id"] = shape(iid.read_text().strip()) if iid.exists() else None
    res["profile_after"] = profile_summary(root / "codex")
    res["home_files_after"] = sum(1 for p in (root / "home").rglob("*") if p.is_file())
    shutil.rmtree(root, ignore_errors=True)
    return res


def login_status(codex, config):
    root = Path(tempfile.mkdtemp(prefix="emza-codex-recheck-")).resolve()
    for d in ("codex", "tmp"):
        (root / d).mkdir(mode=0o700)
    (root / "codex" / "config.toml").write_text(config)
    env = {"PATH": "/usr/bin:/bin", "LANG": "en_US.UTF-8", "TMPDIR": str(root / "tmp"),
           "CODEX_HOME": str(root / "codex")}
    p = subprocess.run([codex, "login", "status"], env=env, cwd=root, capture_output=True, text=True, timeout=30)
    shutil.rmtree(root, ignore_errors=True)
    return {"exit": p.returncode, "output": PATHS.sub("<PATH>", (p.stdout + p.stderr).strip())[:300]}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("codex")
    ap.add_argument("proxy_script")
    ap.add_argument("out")
    ap.add_argument("--cases", default=",".join(c[0] for c in CASES))
    ap.add_argument("--features-off", action="store_true")
    a = ap.parse_args()
    if not os.path.isabs(a.codex):
        sys.exit("binary path must be absolute")
    config = CONFIG + (FEATURES_OFF if a.features_off else "")
    wanted = set(a.cases.split(","))
    v = subprocess.run([a.codex, "--version"], capture_output=True, text=True, env={"PATH": "/usr/bin:/bin"})
    results = {"version": v.stdout.strip(), "version_exit": v.returncode, "config_toml": config,
               "login_status": login_status(a.codex, config), "cases": []}
    for label, mode, home, port in CASES:
        if label not in wanted:
            continue
        r = case(label, a.codex, a.proxy_script, mode, home, port, config)
        results["cases"].append(r)
        print(f"{label}: ok={r.get('ok')} exit={r.get('exit')} abort={r.get('ABORT')} err={r.get('error')}", flush=True)
        if "ABORT" in r:
            break
    Path(a.out).write_text(json.dumps(results, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
