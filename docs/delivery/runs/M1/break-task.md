# M1 — Break task

Scoring criteria for each POC: `docs/delivery/runs/M0/test-checklist.md` (not repeated here). Shared output: `poc/Pnn-<slug>/` (throwaway code) + `docs/poc/results/Pnn.md` (environment, commands, exit codes, redacted logs, expected/actual, status, workarounds, affected ADRs). Verify = QA rereads the evidence and reruns at least 1 main command themselves.

| ID | Backlog | Task | Owner | Verify | Depends | Acceptance | Non-goals |
|---|---|---|---|---|---|---|---|
| M1-T00 | M1-07 | Pin the toolchain: Rust (≥ Rune's requirement at the pinned rev), Rune git rev, rustfmt/clippy; record the planned `rust-toolchain.toml` (no workspace commit yet), `rustc -V`, a Rune example build, `cargo deny --version` | DevOps | QA-2 | — | Pins have upstream links + check dates; the Rune example builds & runs on the dev machine, commands + exit codes recorded; Emza MSRV = the pin | Workspace Cargo.lock, CI (M2-01b) |
| M1-T01 | M1-01 | P01 Rune IME VI/JA, resize, split, mock streaming, multiwindow | Dev-7 (Dev-8 assisting) | Dev-6 | T00 | Per the P01 checklist | Product UI |
| M1-T02 | M1-04 | P08 sandbox + gateway (MCP/curl/subprocess/browser deny, cross-project, archive TC-T05-01) | Security | QA-1 | T00 | Per the P08 checklist; unconfirmed APIs recorded as "unsupported" | Real pen-testing |
| M1-T03 | M1-05 | P10 daemon IPC (UDS + loopback mTLS), closing the UI while a job runs, reconnect, replay | Dev-1 | QA-2 | T00 | Per the P10 checklist (local scope) | Real remote |
| M1-T04 | M2 prep | P14 vault + SQLite: migrations, backup/restore, FTS scope, durable events | Dev-4 | QA-2 | T00 | Per the P14 checklist | Product schema |
| M1-T05 | M1-03 | P09 native PTY: multi-tab, TUI, Unicode, resize, Ctrl+C, input lease | Dev-2 | Dev-5 | T03 | Per the P09 checklist | |
| M1-T06 | — | P13 plugin runtime: local install, dynamic settings, scoped tools, crash isolation (WASM trap evidence) | Dev-3 | Dev-5 | T02 | Per the P13 checklist | Marketplace |
| M1-T07 | M1-02 | P02 Claude Code headless (no-account part + mock; 3 auth cases) | Dev-1 | QA-1 | T02 | Per the P02 checklist; `P02.real` BLOCKED-USER | Real accounts |
| M1-T08 | M1-02 | P03 Codex app-server (no-account part + mock; 3 auth cases) | Dev-3 | QA-1 | T02 | Per the P03 checklist; `P03.real` BLOCKED-USER | Real accounts |
| M1-T09 | M1-05 | P11 control plane + 2 node processes on 1 machine | DevOps + Dev-1 | QA-2 | T02, T03 | Per the P11 checklist; `P11.remote` BLOCKED-USER, PROVISIONAL | Real Mac Minis |
| M1-T10 | M1-02 | P04 separating 2 account profiles (Keychain/LaunchAgent, Emza test secrets) | Security + Dev-3 | QA-1 | T07, T08 | Per the P04 checklist; a mandatory case leaking a secret → FAIL | `P04.real` |
| M1-T11 | M4 prep | P06 parallel workers/worktrees, conflict detection | Dev-2 | Dev-5 | T07, T08 | Per the P06 checklist | |
| M1-T12 | — | P15 resource lifecycle: idle suspend, orphan cleanup, bounded RAM/queues, GC | DevOps | QA-2 | T04, T05, T03 | Per the P15 checklist | |
| M1-T13 | — | P16 browser/UI automation: separate profile, headless, Rune semantics | Dev-6 | Dev-5 | T01, T02, T06 | Per the P16 checklist | |
| M1-T14 | M1-02 | P05 quota/billing: default-deny method allowlist on the mock | Dev-3 | QA-1 | T10 | Per the P05 checklist; real quota UNKNOWN | `P05.real` |
| M1-T15 | M1-06 | P07 cross-provider/node handoff checkpoint (mock = PROVISIONAL) | TL + Dev-4 | QA-2 | T07, T08, T11, T04 | Per the P07 checklist | `P07.real` |
| M1-T16 | M1-06 | P12 partition/crash: stale leases, checkpoint recovery, reconcile, replay TC-T10-01 | Dev-1 | QA-2 | T15, T09 | Per the P12 checklist (1 machine) | `P12.remote` |
| M1-T17 | — | Update ADRs from the results + `decisions.md` + graph (exit 0) | TL | QA-2 | T01–T16 | Every ADR states whether its POC closes it + why | |
| M1-T18 | — | Independent review + gate summary | QA-2 reviews; PO summarises | — | T00–T17 | review.md verdict with evidence | |
