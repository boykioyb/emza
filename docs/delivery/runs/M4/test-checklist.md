# M4 — Test checklist

Status values: NOT RUN / PASS / FAIL / PARTIAL / BLOCKED-USER. Evidence rows must record command, exit code, data type (`real`, `schema`, `handwritten mock`, `sentinel`, `synthetic`), and blocker when applicable. Raw evidence is not committed (ADR-0034).

## A. Storage, schema, and wire contracts

| # | Check | Tasks | Type | Status | Evidence | Verify |
|---|---|---|---|---|---|---|
| A1 | Goal migration: fresh install, upgrade from previous schema, interruption, newer DB rejected without modification | T02 | synthetic | NOT RUN | | |
| A2 | Task migration and DAG edge migration: same migration matrix; cycle rejection is atomic | T03,T04 | synthetic | NOT RUN | | |
| A3 | Worker/lease/worktree/result migrations: same matrix; no secret columns; foreign keys restored on every rebuild path | T05–T07 | synthetic/sentinel | NOT RUN | | |
| A4 | Team/membership migration preserves M3 solo behavior and stable membership identity | T09 | synthetic | NOT RUN | | |
| A5 | Internal message and goal/task/worker/result wire fixtures round-trip; old daemon maps to unsupported | T16,T26 | schema | NOT RUN | | |
| A6 | Wire payloads contain no absolute paths, env values, raw stderr, credential material, or unbounded pages | T26 | sentinel | NOT RUN | | |

## B. Scheduler, leases, and parallel worktrees

| # | Check | Tasks | Type | Status | Evidence | Verify |
|---|---|---|---|---|---|---|
| B1 | DAG readiness: chain, diamond, independent branches, duplicate edge, multi-node cycle | T04,T10 | synthetic | NOT RUN | | |
| B2 | Deterministic placement: same input twice gives same order; ineligible capability/permission never leases | T11 | synthetic | NOT RUN | | |
| B3 | Lease split-brain: expired/stale worker cannot write result or mutate task; active worker can heartbeat/cancel | T12 | fixture | NOT RUN | | |
| B4 | Daemon crash sweep marks expired leased/running attempts `lost` without accepting work | T12 | fixture | NOT RUN | | |
| B5 | Two concurrent write tasks receive distinct worktrees; path escape and symlink escape fail | T13 | fixture/sentinel | NOT RUN | | |
| B6 | Integration branch: non-conflicting outputs merge/test; conflict becomes explicit `conflicted` and nothing is overwritten | T15 | fixture | NOT RUN | | |
| B7 | Two independent tasks run concurrently through the mock provider; failure in one does not block the other | T14,T29 | mock fixture | NOT RUN | | |

## C. Delegation, audit, and security

| # | Check | Tasks | Type | Status | Evidence | Verify |
|---|---|---|---|---|---|---|
| C1 | Bot principal cannot UPDATE/DELETE audit rows at storage layer | T08 | sentinel | NOT RUN | | TC-T09-01a case 1 |
| C2 | Leader bot self-approval/self-escalation is denied | T18 | synthetic/sentinel | NOT RUN | | TC-T09-01a case 2 |
| C3 | Denial itself appends an audit row; approval/delegation decisions carry actor/version/correlation | T08,T17,T18 | sentinel | NOT RUN | | TC-T09-01a case 3 |
| C4 | Delegation feature remains disabled if C1–C3 are absent or failing | T18,T31 | synthetic | NOT RUN | | hard gate |
| C5 | Worktree/path/result/audit payloads redact local paths and secrets; negative control proves scan works | T13,T26 | sentinel | NOT RUN | | |
| C6 | Unknown side effects block naive retry until reconciliation decision is recorded | T05,T22 | synthetic | NOT RUN | | |

## D. Structured results, quality, adaptive recovery, quota

| # | Check | Tasks | Type | Status | Evidence | Verify |
|---|---|---|---|---|---|---|
| D1 | Self-report-only or missing-evidence result cannot be accepted | T19,T20 | fixture | NOT RUN | | |
| D2 | Quality gate accepts a passing fixture and rejects failing tests/missing evidence with provenance | T20 | fixture | NOT RUN | | |
| D3 | Goal verification requires acceptance-criteria coverage, not just completed task count | T28 | fixture | NOT RUN | | |
| D4 | Repeated tool args/errors detector, no-progress detector, diff-reversal detector, delegation/review-loop detector | T21 | synthetic | NOT RUN | | |
| D5 | Loop stops across retries and worker replacement; task-level budget is not reset; recovery actions audited | T22,T30 | fixture | NOT RUN | | exit gate |
| D6 | No mandatory per-task token cap exists; estimates are soft and labeled | T23 | synthetic/docs | NOT RUN | | exit gate |
| D7 | Quota values carry measured/estimated/unknown provenance; unknown is shown as Unknown | T23,T32 | fixture | NOT RUN | | |
| D8 | Quota-blocked scheduling waits/blocks without automatic account switching or limit evasion | T24 | fixture | NOT RUN | | |
| D9 | Real provider handoff/quota validation | T32 | real | **BLOCKED-USER** | | requires owner accounts/cost authorization |

## E. Regression and release hygiene

| # | Check | Tasks | Status | Evidence |
|---|---|---|---|---|
| E1 | All pre-M4 runtime/storage/transport tests still pass | all | NOT RUN | |
| E2 | `cargo fmt --all -- --check`, focused/full clippy `-D warnings`, workspace tests | all | NOT RUN | |
| E3 | `scripts/secret-scan.sh` exit 0 and `git diff --check` exit 0 | all | NOT RUN | |
| E4 | Architecture/dependency gates include scheduler/governance legal edges and no forbidden edge | T01 | NOT RUN | |
| E5 | Final review records PASS/conditional/FAIL, evidence, risks, and BLOCKED-USER items | T33 | NOT RUN | |
