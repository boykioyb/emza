#!/usr/bin/env python3
"""Lô 7 mutation check: each mutant must turn at least one `lo7_` test red.

Run from the repo root: python3 docs/delivery/runs/M2/evidence/integration-2/scripts/mutate_lo7.py
Every file is restored after each mutant, pass or fail.
"""
import subprocess, sys

STATE = "apps/desktop/src/chat/state.rs"
LIVE = "apps/desktop/src/chat/live.rs"
VIEW = "apps/desktop/src/chat/view.rs"

MUTANTS = [
    # Two guards stop a run from replaying twice: the button path takes the run out of the scroll
    # queue (`retain`) and `begin_replay` only accepts a run whose reply is still unloaded. Either
    # one alone is enough, so the mutant removes both (each alone is an equivalent mutant).
    ("a run can replay twice (queue retain and begin_replay guard both removed)", [
        (STATE, "                    && run.reply_unloaded.is_some()\n", ""),
        (LIVE, "            self.history.unloaded.retain(|(id, _)| *id != wire_id);\n", ""),
    ]),
    ("the button request is served while the link is down (no watchdog on the client's resend)", [
        (LIVE, "        if s.connection != Some(Connection::Connected) || !self.shows(selected) {\n            return false;\n        }\n        let Some(chat) = s.chat.as_mut() else {",
         "        let Some(chat) = s.chat.as_mut() else {"),
    ]),
    ("the button falls back to the scroll batch instead of its own run", [
        (LIVE, "        changed |= self.replay_requested(s, selected, clock);\n",
         "        if s.chat.as_ref().is_some_and(|c| !c.requested_replies().is_empty()) { self.load_older(); }\n"),
    ]),
    ("a stalled load does not offer the button again", [
        (STATE, "                run.reply_unloaded = Some(replay.until);\n", ""),
    ]),
    ("a stalled replay is dropped, so late events are lost (the pre-fix behaviour)", [
        (STATE, "                replay.stalled = true;\n                run.reply_unloaded = Some(replay.until);\n",
         "                run.reply_unloaded = Some(replay.until);\n                run.replay = None;\n"),
    ]),
    ("the end of a replay leaves the note (a log without text stays 'chưa tải')", [
        (STATE, "            self.reply_unloaded = None;\n            self.load_requested = false;\n", ""),
    ]),
    ("a second press after a stall is refused (begin_replay wants no replay at all)", [
        (STATE, "                if !run.replay_running()\n", "                if run.replay.is_none()\n"),
    ]),
    ("the note ignores the number of events (shown for runs with none)", [
        (STATE, "reply_unloaded: (!replay && summary.state.is_final() && summary.last_seq > 0)",
         "reply_unloaded: (!replay && summary.state.is_final())"),
    ]),
    ("the view never draws the note", [
        (VIEW, "    if !run.reply_unloaded() {\n        return None;\n    }", "    if true {\n        return None;\n    }"),
    ]),
]

def run_tests():
    r = subprocess.run(["cargo", "test", "-p", "emza-desktop", "--offline", "lo7_"],
                       capture_output=True, text=True)
    return r.returncode

failed = 0
for name, edits in MUTANTS:
    originals = {path: open(path, encoding="utf-8").read() for path, _, _ in edits}
    mutated = dict(originals)
    ok = True
    for path, old, new in edits:
        if mutated[path].count(old) != 1:
            ok = False
            break
        mutated[path] = mutated[path].replace(old, new)
    if not ok:
        print(f"SKIP (anchor not found once): {name}")
        failed += 1
        continue
    for path, text in mutated.items():
        open(path, "w", encoding="utf-8").write(text)
    try:
        code = run_tests()
    finally:
        for path, text in originals.items():
            open(path, "w", encoding="utf-8").write(text)
    verdict = "RED (killed)" if code != 0 else "GREEN (survived)"
    if code == 0:
        failed += 1
    print(f"{verdict}: {name}")
print(f"mutants: {len(MUTANTS)}, survived or skipped: {failed}")
sys.exit(1 if failed else 0)
