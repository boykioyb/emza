# Initial backlog

IDs stable; estimates and owners TBD after POC. P0 = MVP gate; P1/P2 = post-MVP. Split each item into implement/test/review tasks.

| ID | Milestone | Priority | Work package | Acceptance |
|---|---|---|---|---|
| M0-01 | M0 | P0 | Review all requirements; ADR | No unresolved critical decision hidden; POC plan and acceptance reviewed. |
| M0-02 | M0 | P0 | dependency graph | No unresolved critical decision hidden; POC plan and acceptance reviewed. |
| M0-03 | M0 | P0 | threat model | No unresolved critical decision hidden; POC plan and acceptance reviewed. |
| M0-04 | M0 | P0 | version candidates | No unresolved critical decision hidden; POC plan and acceptance reviewed. |
| M0-05 | M0 | P0 | test hardware and POC fixtures. | No unresolved critical decision hidden; POC plan and acceptance reviewed. |
| M1-01 | M1 | P0 | Rune resize/IME/stream | Each critical POC has reproducible evidence or explicit blocker and mitigation; no unsafe capability enabled. |
| M1-02 | M1 | P0 | CLI adapters/auth/model/usage | Each critical POC has reproducible evidence or explicit blocker and mitigation; no unsafe capability enabled. |
| M1-03 | M1 | P0 | PTY | Each critical POC has reproducible evidence or explicit blocker and mitigation; no unsafe capability enabled. |
| M1-04 | M1 | P0 | OS isolation | Each critical POC has reproducible evidence or explicit blocker and mitigation; no unsafe capability enabled. |
| M1-05 | M1 | P0 | IPC/remote two nodes | Each critical POC has reproducible evidence or explicit blocker and mitigation; no unsafe capability enabled. |
| M1-06 | M1 | P0 | checkpoint/lease. | Each critical POC has reproducible evidence or explicit blocker and mitigation; no unsafe capability enabled. |
| M1-07 | M1 | P0 | Pin Rust/Rune toolchain + POC evidence (proposed in M0, engineering-backlog-map) | Rust toolchain + Rune git rev pinned; real lint/test/platform-matrix commands recorded. Does not include the workspace Cargo.lock or cargo deny CI (M2-01b). |
| M2-01 | M2 | P0 | Rust workspace | Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues. |
| M2-01a | M2 | P0 | (child of M2-01) xtask check-architecture | Dependency allowlist from cargo metadata, runs in CI, rejects forbidden edges/cycles; exceptions have an owner, rationale and expiry. |
| M2-01b | M2 | P0 | (child of M2-01) CI quality gate | fmt/check/clippy -D warnings/test --locked/doc/cargo deny, Cargo.lock committed, macOS UI + Linux headless; a failing gate blocks merge. |
| M2-02 | M2 | P0 | domain | Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues. |
| M2-03 | M2 | P0 | SQLite migrations | Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues. |
| M2-04 | M2 | P0 | event store | Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues. |
| M2-05 | M2 | P0 | daemon/supervisor | Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues. |
| M2-06 | M2 | P0 | settings schema | Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues. |
| M2-07 | M2 | P0 | vault ACL | Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues. |
| M2-08 | M2 | P0 | package registry | Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues. |
| M2-09 | M2 | P0 | mock provider. | Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues. |
| M3-01 | M3 | P0 | Native shell | Real supported provider end-to-end; account isolation; disconnect UI preserves run; no secret logs. |
| M3-02 | M3 | P0 | onboarding | Real supported provider end-to-end; account isolation; disconnect UI preserves run; no secret logs. |
| M3-03 | M3 | P0 | account login/discovery | Real supported provider end-to-end; account isolation; disconnect UI preserves run; no secret logs. |
| M3-04 | M3 | P0 | solo project leader | Real supported provider end-to-end; account isolation; disconnect UI preserves run; no secret logs. |
| M3-05 | M3 | P0 | group/thread/chat/composer | Real supported provider end-to-end; account isolation; disconnect UI preserves run; no secret logs. |
| M3-06 | M3 | P0 | streaming/resume/inspector. | Real supported provider end-to-end; account isolation; disconnect UI preserves run; no secret logs. |
| M3-07 | M3 | P0 | Localization VI/JA + IME on the main inputs | Resource-key localization; IME tests for accented Vietnamese and Japanese in the composer/settings; Unicode renders correctly; technical names are not translated. |
| M4-01 | M4 | P0 | Reusable team/membership | Two independent tasks run concurrently; loop stops across retries; goal verified; no mandatory per-task token cap. |
| M4-02 | M4 | P0 | goal/task DAG | Two independent tasks run concurrently; loop stops across retries; goal verified; no mandatory per-task token cap. |
| M4-03 | M4 | P0 | leader delegation | Two independent tasks run concurrently; loop stops across retries; goal verified; no mandatory per-task token cap. |
| M4-03a | M4 | P0 | (child of M4-03) Block self-approval/self-escalation + append-only audit | Bots cannot approve their own work or escalate their own permissions; append-only actor/before/after audit for approval/delegation; PASS before delegation is enabled (TC-T09-01a). |
| M4-04 | M4 | P0 | parallel worktrees | Two independent tasks run concurrently; loop stops across retries; goal verified; no mandatory per-task token cap. |
| M4-05 | M4 | P0 | structured results | Two independent tasks run concurrently; loop stops across retries; goal verified; no mandatory per-task token cap. |
| M4-06 | M4 | P0 | adaptive recovery | Two independent tasks run concurrently; loop stops across retries; goal verified; no mandatory per-task token cap. |
| M4-07 | M4 | P0 | quality gates | Two independent tasks run concurrently; loop stops across retries; goal verified; no mandatory per-task token cap. |
| M4-08 | M4 | P0 | quota. | Two independent tasks run concurrently; loop stops across retries; goal verified; no mandatory per-task token cap. |
| M5-01 | M5 | P0 | Server/node enrollment | MacBook disconnect and two Mac Mini nodes tested; node loss recovery and stale lease rejection; unknown side effects reconciled. |
| M5-02 | M5 | P0 | mTLS | MacBook disconnect and two Mac Mini nodes tested; node loss recovery and stale lease rejection; unknown side effects reconciled. |
| M5-03 | M5 | P0 | heartbeat | MacBook disconnect and two Mac Mini nodes tested; node loss recovery and stale lease rejection; unknown side effects reconciled. |
| M5-04 | M5 | P0 | capability scheduling | MacBook disconnect and two Mac Mini nodes tested; node loss recovery and stale lease rejection; unknown side effects reconciled. |
| M5-05 | M5 | P0 | remote events | MacBook disconnect and two Mac Mini nodes tested; node loss recovery and stale lease rejection; unknown side effects reconciled. |
| M5-06 | M5 | P0 | checkpoints | MacBook disconnect and two Mac Mini nodes tested; node loss recovery and stale lease rejection; unknown side effects reconciled. |
| M5-07 | M5 | P0 | central quota | MacBook disconnect and two Mac Mini nodes tested; node loss recovery and stale lease rejection; unknown side effects reconciled. |
| M5-08 | M5 | P0 | failover. | MacBook disconnect and two Mac Mini nodes tested; node loss recovery and stale lease rejection; unknown side effects reconciled. |
| M6-01 | M6 | P0 | Remote/local file/editor/diff/preview | PTY input lease and reconnect; path security; install/disable plugin without core changes; layout state preserved. |
| M6-02 | M6 | P0 | multi-tab PTY | PTY input lease and reconnect; path security; install/disable plugin without core changes; layout state preserved. |
| M6-03 | M6 | P0 | layout | PTY input lease and reconnect; path security; install/disable plugin without core changes; layout state preserved. |
| M6-04 | M6 | P0 | MCP gateway | PTY input lease and reconnect; path security; install/disable plugin without core changes; layout state preserved. |
| M6-05 | M6 | P0 | local packages | PTY input lease and reconnect; path security; install/disable plugin without core changes; layout state preserved. |
| M6-06 | M6 | P0 | plugin settings | PTY input lease and reconnect; path security; install/disable plugin without core changes; layout state preserved. |
| M6-07 | M6 | P0 | artifact contract. | PTY input lease and reconnect; path security; install/disable plugin without core changes; layout state preserved. |
| M7-01 | M7 | P0 | Skill/memory proposals/version/evidence | Learning rollback and scope tests; safe GC dry run; no orphan processes; durable reminders and restore tested. |
| M7-02 | M7 | P0 | project isolation | Learning rollback and scope tests; safe GC dry run; no orphan processes; durable reminders and restore tested. |
| M7-03 | M7 | P0 | My Work/reminders | Learning rollback and scope tests; safe GC dry run; no orphan processes; durable reminders and restore tested. |
| M7-04 | M7 | P0 | health/cleanup/archive | Learning rollback and scope tests; safe GC dry run; no orphan processes; durable reminders and restore tested. |
| M7-05 | M7 | P0 | backup | Learning rollback and scope tests; safe GC dry run; no orphan processes; durable reminders and restore tested. |
| M7-06 | M7 | P0 | diagnostics. | Learning rollback and scope tests; safe GC dry run; no orphan processes; durable reminders and restore tested. |
| M7-07 | M7 | P0 | Rerun TC-T09-01 when the Leader may approve project changes/learning | Anti-self-approval + append-only audit apply to the extended approvals, with the same mechanism as M4-03a (TC-T09-01b). |
| M8-01 | M8 | P0 | End-to-end demo | All mandatory requirements for MVP pass with evidence; critical security blockers zero; release approval. |
| M8-02 | M8 | P0 | soak/stress | All mandatory requirements for MVP pass with evidence; critical security blockers zero; release approval. |
| M8-03 | M8 | P0 | security regression | All mandatory requirements for MVP pass with evidence; critical security blockers zero; release approval. |
| M8-04 | M8 | P0 | packaging macOS/server/node | All mandatory requirements for MVP pass with evidence; critical security blockers zero; release approval. |
| M8-05 | M8 | P0 | onboarding docs | All mandatory requirements for MVP pass with evidence; critical security blockers zero; release approval. |
| M8-06 | M8 | P0 | upgrade/rollback. | All mandatory requirements for MVP pass with evidence; critical security blockers zero; release approval. |
| M9-01 | M9 | P1 | Advanced docking | Plugin isolation, preview compatibility and UI state tests. |
| M9-02 | M9 | P1 | LSP/viewers | Plugin isolation, preview compatibility and UI state tests. |
| M9-03 | M9 | P1 | Artifact Studio/Mini Apps | Plugin isolation, preview compatibility and UI state tests. |
| M9-04 | M9 | P1 | optional web runtime decision. | Plugin isolation, preview compatibility and UI state tests. |
| M10-01 | M10 | P1 | Marketplace/private registry | Package lifecycle, permission review, external write tests, no hardcoded integration. |
| M10-02 | M10 | P1 | workflows | Package lifecycle, permission review, external write tests, no hardcoded integration. |
| M10-03 | M10 | P1 | Slack/GitHub/Sheets | Package lifecycle, permission review, external write tests, no hardcoded integration. |
| M10-04 | M10 | P1 | PM Cockpit/Log Time | Package lifecycle, permission review, external write tests, no hardcoded integration. |
| M10-05 | M10 | P1 | account pools. | Package lifecycle, permission review, external write tests, no hardcoded integration. |
| M11-01 | M11 | P1 | Encrypted multi-device sync | Offline conflict/tombstone tests; recovery key/restore; approved rollback. |
| M11-02 | M11 | P1 | conflict resolution | Offline conflict/tombstone tests; recovery key/restore; approved rollback. |
| M11-03 | M11 | P1 | self-dev UI automation and stable update supervisor. | Offline conflict/tombstone tests; recovery key/restore; approved rollback. |
| M12-01 | M12 | P1 | Infrastructure plugins | Spend authorization, orphan billing reconciliation, partition and load tests. |
| M12-02 | M12 | P1 | cloud burst | Spend authorization, orphan billing reconciliation, partition and load tests. |
| M12-03 | M12 | P1 | optional HA | Spend authorization, orphan billing reconciliation, partition and load tests. |
| M12-04 | M12 | P1 | advanced scheduling/learning/analytics. | Spend authorization, orphan billing reconciliation, partition and load tests. |
