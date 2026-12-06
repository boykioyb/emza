# Milestones — implementation gates

M0–M8 = MVP critical path. M9–M12 may proceed independently after MVP with dependencies reviewed. No fixed delivery date: estimate after M1; prior 10–16 week estimate predates distributed scope and is not a commitment. Each gate requires evidence, not just code.

## M0 — Architecture review
- Depends on: None
- Deliverables: Review all requirements; ADR, dependency graph, threat model, version candidates, test hardware and POC fixtures.
- Exit gate: No unresolved critical decision hidden; POC plan and acceptance reviewed.
- Status: DONE (conditional PASS, 2026-12-01, follow-up closed)
- Evidence: docs/delivery/runs/M0/review.md (Re-review 3), STATUS.md
- Owner: PO

## M1 — Technical POC
- Depends on: M0
- Deliverables: Rune resize/IME/stream, CLI adapters/auth/model/usage, PTY, OS isolation, IPC/remote two nodes, checkpoint/lease.
- Exit gate: Each critical POC has reproducible evidence or explicit blocker and mitigation; no unsafe capability enabled.
- Status: IN PROGRESS (plan 2026-12-01)
- Evidence: docs/delivery/runs/M1/
- Owner: PO. Individual POC owners are listed in runs/M1/break-task.md

## M2 — Platform foundation
- Depends on: M1
- Deliverables: Rust workspace, domain, SQLite migrations, event store, daemon/supervisor, settings schema, vault ACL, package registry, mock provider.
- Exit gate: Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues.
- Status: IN PROGRESS (run 1 since 2026-12-01: vertical UI slice on the mock provider per ADR-0016. Supervisor, settings schema, vault ACL, package registry, and off-machine CI have not started)
- Evidence: docs/delivery/runs/M2/ (plan.md, "Remaining M2 work" section, break-task.md, review.md), STATUS.md
- Owner: PO, TL. Individual task owners are listed in runs/M2/break-task.md

## M3 — Single bot vertical slice
- Depends on: M2
- Deliverables: Native shell, onboarding, account login/discovery, solo project leader, group/thread/chat/composer, streaming/resume/inspector.
- Exit gate: Real supported provider end-to-end; account isolation; disconnect UI preserves run; no secret logs.
- Status: NOT STARTED
- Evidence: pending
- Owner: assigned during planning

## M4 — Workforce and governance
- Depends on: M3
- Deliverables: Reusable team/membership, goal/task DAG, leader delegation, parallel worktrees, structured results, adaptive recovery, quality gates, quota.
- Exit gate: Two independent tasks run concurrently; loop stops across retries; goal verified; no mandatory per-task token cap.
- Status: IN PROGRESS (planning baseline 2026-12-05; no implementation yet)
- Evidence: pending
- Owner: assigned during planning

## M5 — Remote and cluster
- Depends on: M4
- Deliverables: Server/node enrollment, mTLS, heartbeat, capability scheduling, remote events, checkpoints, central quota, failover.
- Exit gate: MacBook disconnect and two Mac Mini nodes tested; node loss recovery and stale lease rejection; unknown side effects reconciled.
- Status: NOT STARTED
- Evidence: pending
- Owner: assigned during planning

## M6 — Workbench and extensibility
- Depends on: M5
- Deliverables: Remote/local file/editor/diff/preview, multi-tab PTY, layout, MCP gateway, local packages, plugin settings, artifact contract.
- Exit gate: PTY input lease and reconnect; path security; install/disable plugin without core changes; layout state preserved.
- Status: NOT STARTED
- Evidence: pending
- Owner: assigned during planning

## M7 — Learning and operations
- Depends on: M6
- Deliverables: Skill/memory proposals/version/evidence, project isolation, My Work/reminders, health/cleanup/archive, backup, diagnostics.
- Exit gate: Learning rollback and scope tests; safe GC dry run; no orphan processes; durable reminders and restore tested.
- Status: NOT STARTED
- Evidence: pending
- Owner: assigned during planning

## M8 — MVP release gate
- Depends on: M7
- Deliverables: End-to-end demo, soak/stress, security regression, packaging macOS/server/node, onboarding docs, upgrade/rollback.
- Exit gate: All mandatory requirements for MVP pass with evidence; critical security blockers zero; release approval.
- Status: NOT STARTED
- Evidence: pending
- Owner: assigned during planning

## M9 — Advanced workbench and artifacts
- Depends on: M8
- Deliverables: Advanced docking, LSP/viewers, Artifact Studio/Mini Apps, optional web runtime decision.
- Exit gate: Plugin isolation, preview compatibility and UI state tests.
- Status: NOT STARTED
- Evidence: pending
- Owner: assigned during planning

## M10 — Resource ecosystem and integrations
- Depends on: M8
- Deliverables: Marketplace/private registry, workflows, Slack/GitHub/Sheets, PM Cockpit/Log Time, account pools.
- Exit gate: Package lifecycle, permission review, external write tests, no hardcoded integration.
- Status: NOT STARTED
- Evidence: pending
- Owner: assigned during planning

## M11 — Sync and self-development
- Depends on: M8
- Deliverables: Encrypted multi-device sync, conflict resolution, self-dev UI automation and stable update supervisor.
- Exit gate: Offline conflict/tombstone tests; recovery key/restore; approved rollback.
- Status: NOT STARTED
- Evidence: pending
- Owner: assigned during planning

## M12 — Cloud and scale
- Depends on: M8
- Deliverables: Infrastructure plugins, cloud burst, optional HA, advanced scheduling/learning/analytics.
- Exit gate: Spend authorization, orphan billing reconciliation, partition and load tests.
- Status: NOT STARTED
- Evidence: pending
- Owner: assigned during planning

## Engineering gates (v1.1, additive)
| Milestone | Additional required evidence |
|---|---|
| M0 | Review target tree, dependency allowlist, naming, data/protocol conventions; ADR for conflicts; engineering checklist mapped to backlog. |
| M1 | Pin supported Rust/Rune/toolchain; verify lint/test/platform matrix and sandbox; record actual commands. |
| M2 | Workspace skeleton only for current scope; CI fmt/check/clippy/test/architecture/security gates; migrations and fake adapters. |
| M3 | Feature UI structure, typed provider errors, account isolation and real provider contract tests. |
| M4 | State machine, adaptive governance, bounded retries, goal evidence and parallel worktree tests. |
| M5 | RPC compatibility, node auth, lease/partition/reconnect and remote path tests. |
| M6 | SDK contract, plugin lifecycle, design system and PTY control tests. |
| M7 | Learning versioning, GC safety, redaction, retention and recovery tests. |
| M8 | Full DoD, release compatibility, security scan, soak and rollback evidence. |
| M9–M12 | Same engineering gates plus feature-specific compatibility/security/performance evidence. |
