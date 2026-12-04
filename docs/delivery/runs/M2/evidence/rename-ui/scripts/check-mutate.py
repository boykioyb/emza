#!/usr/bin/env python3
"""Lô 14.3 real-daemon check: each mutation of the UI is applied in a scratch worktree of HEAD, and
`scripts/dev-desktop.sh --check` (the real daemon, the rename phase of
`chat::tests_live_daemon::t16c_real_daemon_round_trip_through_the_composer`) must FAIL on it.
Usage (repo root): python3 docs/delivery/runs/M2/evidence/rename-ui/scripts/check-mutate.py
Writes real-daemon/mutation.log next to the README."""
import os, pathlib, subprocess

ROOT = pathlib.Path(__file__).resolve().parents[7]
EV = ROOT / "docs/delivery/runs/M2/evidence/rename-ui/real-daemon"
WT = pathlib.Path("/tmp/emza-rename-mut")
HEAD = subprocess.check_output(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, text=True).strip()
M = [
 ("R143/ui-ignores-the-ack", "apps/desktop/src/chat/live.rs", "s.ws.project_renamed(&project);", ""),
 ("R143/rename-sent-with-swapped-arguments", "apps/desktop/src/chat/live.rs", "client.rename_project(project, title).ok()", "client.rename_project(title, project).ok()"),
 ("R143/name-shown-is-not-the-daemons", "apps/desktop/src/shell/state.rs", "            .project_title()\n            .or(self.project.as_deref())", "            .project\n            .as_deref()\n            .or(self.ws.project_title())"),
]

def run(cmd, cwd, env=None):
    return subprocess.run(cmd, cwd=cwd, env=env, text=True, capture_output=True)

def main():
    if WT.exists():
        run(["git", "worktree", "remove", "--force", str(WT)], ROOT)
    run(["git", "worktree", "add", "--detach", str(WT), "HEAD"], ROOT)
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target"))
    log = [f"# check-mutate.py (on {HEAD}): scripts/dev-desktop.sh --check must FAIL on each"]
    caught = 0
    for mid, rel, old, new in M:
        path = WT / rel
        src = path.read_text()
        n = src.count(old)
        if n != 1:
            log.append(f"{mid}: MUTATION DOES NOT APPLY ({n} matches)")
            print(log[-1], flush=True)
            continue
        path.write_text(src.replace(old, new, 1))
        r = run(["scripts/dev-desktop.sh", "--check"], WT, env)
        path.write_text(src)
        out = r.stdout + r.stderr
        fails = [l for l in out.splitlines() if l.startswith("FAIL")]
        if r.returncode == 1 and fails:
            caught += 1
            why = next((l.strip() for l in out.splitlines() if "panicked" in l or "no refusal" in l or "timed out" in l), "")
            log.append(f"{mid}: CAUGHT (--check FAIL, {len(fails)} of 3 scenarios) {why[:160]}")
        elif r.returncode == 0:
            log.append(f"{mid}: SURVIVED (--check PASS)")
        else:
            log.append(f"{mid}: INCONCLUSIVE (exit {r.returncode}, not a test failure)")
        print(log[-1], flush=True)
    log += ["", f"# result: {caught}/{len(M)} caught"]
    EV.mkdir(parents=True, exist_ok=True)
    (EV / "mutation.log").write_text("\n".join(log) + "\n")
    run(["git", "worktree", "remove", "--force", str(WT)], ROOT)

main()
