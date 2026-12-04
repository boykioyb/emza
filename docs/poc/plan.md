# POC plan — before product implementation
Use mock fixtures and test accounts with explicit authorization. Record OS/hardware/version, exact commands, logs redacted, expected/actual, pass/fail, workaround, ADR. No POC results exist yet.

| ID | Experiment | Pass evidence |
|---|---|---|
| P01 | Rune native macOS, Vietnamese/Japanese IME, resize, split, streaming | No clipping/lost input; measured frame latency; multiwindow capability recorded |
| P02 | Claude Code headless stream, auth, resume, compact, interrupt | Actual event fixture, session continuity, unsupported operations explicit |
| P03 | Codex app-server initialize/model discovery/stream/resume | Versioned protocol fixture and capability map |
| P04 | Two accounts per provider | No cross-profile credentials/session; headless login constraints documented |
| P05 | Quota and billing | Reported vs estimated; strict subscription protection verified or fail closed |
| P06 | Parallel workers/worktrees | Independent changes, conflict detection, merge/test |
| P07 | Cross-provider/node handoff | Checkpoint restores goal and code revision; no hidden state claim |
| P08 | OS sandbox and gateway | Deny Slack send via MCP, curl, subprocess, browser; deny cross-project files/secrets |
| P09 | Native PTY | Multi-tab, TUI, Unicode, resize, Ctrl+C, input lease |
| P10 | Daemon IPC and remote | Close UI while job runs, reconnect and replay events |
| P11 | Two Mac Mini nodes | Enrollment, scheduling, capability filters, heartbeat, central quota |
| P12 | Partition/crash | Stale lease rejected, checkpoint recovery, reconcile side effects |
| P13 | Plugin runtime | Local install, dynamic settings, scoped tools, crash isolation |
| P14 | Vault and SQLite | Migration, backup/restore, scoped FTS, durable events |
| P15 | Resource lifecycle | Idle suspend, orphan cleanup, bounded RAM/queues, safe GC |
| P16 | Browser/UI automation | Dedicated profile, headless limitations, Rune semantic automation |

Critical P01/P02/P03/P04/P05/P08/P10/P11/P12 gate architecture. If unavailable, document constrained MVP or request material architecture decision. Do not substitute fake success.
