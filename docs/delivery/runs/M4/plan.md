# M4 — Workforce and governance: plan

Owner: PO, TL: TL. Status: **PROPOSED** (planning only; no M4 implementation has run).
Written on 2026-12-05 against `main` `19e795c`, before the M3 implementation PRs have merged. This document plans M4 without claiming that its M3 dependencies are complete.

Sources reviewed:
- `docs/delivery/milestones.md` (M4), `docs/delivery/backlog.md` (M4-01…M4-08, including M4-03a).
- `docs/product/requirements.md` (R03, R04, R08, R13), `docs/product/mvp-scope.md`, `docs/product/glossary.md`.
- `docs/architecture/{domain,execution,dependency-graph,threat-model,providers-context,plugins-settings,system}.md`.
- ADR-0006 (checkpoints), ADR-0007 (lease fencing), ADR-0011 (settings), ADR-0013 (quota/account policy), ADR-0018 (migrations), ADR-0020 (vault ACL), ADR-0028 (features first, then tests), ADR-0029 (provider session pool), ADR-0032 (solo Leader membership).
- Current implementation state in `STATUS.md` and the open M3 runtime/account work. M3 is therefore a dependency risk, not a completed input.

## 1. Goal and brief conclusions

**M4 goal** (`milestones.md`): reusable team/membership, goal/task DAG, Leader delegation, parallel worktrees, structured results, adaptive recovery, quality gates, and quota. Exit gate: two independent tasks run concurrently; loop stops across retries; goal verified; no mandatory per-task token cap.

**Conclusions from documentation and current code:**
1. M4 is the first milestone where execution becomes multi-task and multi-worker. The central new boundary is not the provider runtime; it is the **control-plane contract** for goals, tasks, leases, attempts, worktrees, results, approvals, and audit.
2. `crates/scheduler` and `crates/governance` do not exist yet. `docs/architecture/dependency-graph.md` already reserves them for M4. They must be created with narrow ports rather than letting the server become an unstructured orchestration blob.
3. M3 solo Leader and provider session pooling are architectural inputs. At planning time they are still in open implementation work, so M4 must treat them as unstable interfaces and isolate them behind application ports.
4. The critical security gate is **M4-03a / TC-T09-01a**: delegation must stay disabled until storage-layer append-only audit and denial of self-approval/self-escalation pass. This is a hard gate, not a test embellishment.
5. Real provider handoff (`P07.real`) and real quota/spend behavior are external dependencies. They remain **BLOCKED-USER** unless the owner supplies accounts and authorizes cost. M4 can still implement and test the control plane using the mock provider and synthetic workers.

## 2. Scope and non-goals

**In M4:**
- Durable Goal contract and versioned acceptance criteria.
- Durable Task DAG with dependencies, priorities, state machine, stop conditions, input/output refs, and optimistic versions.
- Worker attempts, lease/heartbeat/cancellation, checkpoint references, and reconciliation state for unknown side effects.
- Scheduler readiness and placement on the local execution node only, including capability/permission/quota/resource-slot checks.
- Parallel worktree allocation for independent write tasks, integration branch/test flow, and explicit conflict state.
- Reusable team/membership model beyond the M3 solo special case, without breaking solo projects.
- Leader delegation decisions recorded as typed internal messages; deterministic scheduler behavior remains outside the LLM.
- Structured result contract: outcome, evidence refs, tests, modified files/revision, remaining risks, and verification state.
- Adaptive recovery: repeated-error/no-progress/diff-reversal/delegation-cycle detection, bounded recovery across attempts, and no endless task recreation.
- Quality gates and quota policy model. Token/time estimates are soft signals; no mandatory per-task hard token cap.
- Append-only audit for delegation, approval, task/goal mutation, lease fencing, recovery, and quality-gate decisions.

**Outside M4 (non-goals):**
- Remote nodes, mTLS enrollment, failover across machines, central cluster quota enforcement, and Mac Mini evidence (M5).
- Full workbench terminal/files/diff UI (M6), learning loops beyond simple evidence capture (M7), marketplace/signing (M10).
- Automatic account pooling/routing across cloud accounts (still disabled by ADR-0013).
- A mandatory per-task token cap, or any claim that provider-reported quota is exact when it is estimated/unknown.
- Leader autonomy that can approve its own privilege escalation or mutate audit history.
- Live process migration or cross-node native session resume.

## 3. Inventory and dependency assessment

Legend: **SUFFICIENT** = can be built on directly, **PARTIAL** = exists but incomplete/unmerged, **MISSING** = absent, **BLOCKED-USER** = needs owner/account/hardware/cost decision.

| Input | Current state | M4 consequence | Assessment |
|---|---|---|---|
| SQLite migrations, one writer, transactional storage | M2/M3 base exists and is used by runtime/settings/account slices | M4 entities must follow the same migration and transactional rules | **SUFFICIENT** as pattern |
| Solo Leader, account references, run snapshots | Implemented in open M3 work, not merged at planning time | Team/membership model must extend rather than rewrite solo rows | **PARTIAL** |
| Provider session pool | Core exists in open M3 work; lifecycle/waiting queue incomplete | Workers can share the runtime port, but M4 must not assume real-provider correctness | **PARTIAL** |
| Mock provider | Exists, deterministic scenarios | Main executable fixture for concurrent control-plane tests | **SUFFICIENT** for control-plane tests |
| Goal/Task/Worker/Lease storage | No tables or ports | First implementation wave | **MISSING** |
| Scheduler/governance crates | No crates | Create both with architecture-gate edges | **MISSING** |
| Audit append-only enforcement | Audit storage tests exist in independent M2 work, but delegation-specific principal enforcement is absent | M4-03a hard gate | **PARTIAL/MISSING** |
| Native resume/checkpoint portability | ADR-0030 pieces exist; positive provider evidence missing | Worker recovery must label checkpoint support Unknown until verified | **PARTIAL** |
| Real provider handoff/quota | Requires real accounts/cost | Cannot be closed automatically | **BLOCKED-USER** |
| Parallel worktree behavior | No product runtime support; agents currently use git worktrees externally | Implement as daemon-managed local worktree allocation with explicit conflict state | **MISSING** |

## 4. First-principles design constraints

1. **The scheduler must be deterministic.** An LLM Leader may propose a DAG or recovery decision, but readiness, lease fencing, permission checks, quota accounting, and audit writes are Rust control-plane behavior.
2. **No silent side effects.** Every task mutation, lease transition, approval, recovery action, and result acceptance has actor/correlation/version/audit. Unknown external side effects block naive retry until reconciled.
3. **Optimistic concurrency.** Goal, task, membership, worktree, and result records carry versions; stale writers receive typed conflicts.
4. **Migrations are feature commits.** Schema, ports, storage implementation, and migration tests land together under ADR-0028, while broader acceptance evidence can be deferred to the test phase.
5. **No invented capabilities.** Provider resume/checkpoint/quota values are `Unknown` unless observed. Quota estimates are labeled estimates, never hard guarantees.
6. **Solo remains a degenerate team.** The M3 solo Leader path must keep working as one active Leader membership with no team instance.

## 5. Proposed architecture

### 5.1 Crates and boundaries

Create two crates reserved by the dependency graph:

- `crates/scheduler` (`emza-scheduler`): durable job/task readiness, DAG evaluation, placement decisions, lease assignment, worktree allocation requests, and deterministic recovery triggers. Depends on `application` and `domain`; no provider, transport, UI, or SQLite implementation details.
- `crates/governance` (`emza-governance`): goal contract evaluation, quality-gate rules, quota policy decisions, adaptive-loop detection, delegation/approval policy, and structured-result assessment. Depends on `application` and `domain`; no direct DB or provider process control.

`apps/server` remains the composition root. `crates/storage` implements repositories. `crates/runtime` remains a run executor, not a task scheduler.

### 5.2 Core entities

Minimum durable entities, names provisional until the migration ADR/implementation:

- `goal(goal_id, project_id, thread_id, title, original_request, contract_json, status, version, created_ms, updated_ms)`
- `task(task_id, goal_id, title, instructions, acceptance_json, status, priority, assignee_membership_id, version, created_ms, updated_ms)`
- `task_edge(goal_id, before_task_id, after_task_id)` with cycle rejection in the same transaction
- `worker(worker_id, task_id, attempt, membership_id, status, lease_epoch, lease_expires_ms, worktree_id, checkpoint_ref, version, …)`
- `worktree(worktree_id, project_id, purpose, path_ref, branch_ref, integration_ref, status, conflict_state, version, …)` storing references, never secrets
- `task_result(result_id, task_id, worker_id, status, summary, evidence_json, revision, tests_json, risks_json, version, created_ms)`
- `approval(approval_id, scope, object_id, action, actor, state, reason, version, created_ms, decided_ms)`
- audit rows reuse/extend the audit model; approval/delegation rows must be append-only in enforcement, not only by convention.

Exact SQL is implementation work and needs its own migration numbering after the open M3 migrations merge.

### 5.3 Execution state machines

Task: `pending → ready → leased → running → submitted → verifying → accepted`; alternates `blocked`, `paused`, `failed`, `cancelled`.
Worker attempt: `created → leased → running → submitted`; alternates `lost`, `cancelled`, `failed`.
Result verification: `submitted → verifying → accepted/rejected/rework_required`.
Worktree: `allocated → active → integrating → merged/cleaned`; alternates `conflicted`, `abandoned`, `unknown`.

Every transition is explicit and audited. A crash sweep may mark expired leases `lost`; it must not silently mark work accepted.

### 5.4 Delegation and approval policy

- Leader proposes delegation; governance validates role/scope/policy.
- Bots cannot approve their own privilege escalation, self-delegate approval authority, or mutate audit.
- M4 delegation remains feature-flagged off until TC-T09-01a passes.
- Approval decisions are explicit objects, not implied by chat text.

### 5.5 Parallel worktrees

- Concurrent write tasks receive separate local worktrees.
- Read-only/analysis tasks may share a read-only checkout when safe.
- Shared schema/components are coordinated through explicit dependencies.
- Integration branch merge/test is a scheduler-visible task state; conflicts become typed `conflicted`, never hidden.
- The implementation must validate path containment and never expose local absolute paths on the wire.

### 5.6 Adaptive recovery

Deterministic detectors first:
- repeated identical tool arguments/errors,
- diff reversal or no-change attempts,
- no-progress timeout,
- retry/attempt budget across the whole task,
- delegation cycles,
- repeated review loops.

Recovery actions are bounded: retry same worker, replace worker, split task, pause for dependency/quota, request Leader decision, or block. A new worker does not reset the task-level recovery budget.

### 5.7 Quota and quality gates

- Quota policy has provider/account/model/concurrency/cost dimensions with `measured|estimated|unknown` provenance.
- Soft estimates inform scheduling; hard enforcement only where there is a verified provider signal or explicit owner-approved policy.
- Quality gates are per task/goal: build, tests, benchmarks, evidence completeness, independent review where required. Bot self-report is never enough.
- Goal acceptance verifies acceptance criteria coverage, not merely task completion count.

## 6. Delivery waves

Wave 0 — planning and dependency alignment (this document):
1. Approve or amend scope, entity model, crate boundaries, and owner questions.
2. Land/merge enough M3 foundation or explicitly rebase M4 planning assumptions.

Wave 1 — control-plane schema and ports:
1. Create scheduler/governance crates and architecture gates.
2. Add goal/task/DAG migrations and repositories with cycle/CAS tests.
3. Add worker/lease/worktree/result migrations and repositories with lease fencing tests.
4. Extend audit enforcement for M4 actors/actions.

Wave 2 — deterministic scheduler:
1. DAG readiness, priority, local capability/resource-slot placement.
2. Lease heartbeat/expiry/cancellation and crash sweep.
3. Parallel worktree allocator and integration state machine.
4. Mock-provider execution of independent tasks through runtime ports.

Wave 3 — delegation and governance:
1. Team/membership model beyond solo.
2. Approval objects, self-approval/self-escalation denial, audit evidence.
3. Structured results and quality gates.
4. Adaptive recovery detectors/actions.

Wave 4 — integration and exit gate:
1. Two independent tasks concurrently in separate worktrees.
2. Loop-stop evidence across retries/worker replacement.
3. Goal verification evidence.
4. Quota policy evidence with measured/estimated/unknown labels.
5. Real-provider handoff/quota items marked `BLOCKED-USER` unless owner supplies authorization.

## 7. Verification and evidence types

Evidence types must be labeled exactly as in M3: **real**, **schema**, **handwritten mock**, **sentinel**, **synthetic**. Mock-provider concurrency proves scheduler/control-plane behavior, not real provider correctness. No evidence directory contents are committed (ADR-0034); `STATUS.md` and review docs record commands, exit codes, counts, and blockers.

Minimum exit evidence:
- migration fresh/upgrade/interruption/newer-database tests;
- DAG cycle rejection and transactional dependency tests;
- lease split-brain/fencing tests;
- concurrent task execution test using two independent mock sessions/worktrees;
- audit tamper/self-approval negative tests;
- adaptive loop-stop tests;
- quality-gate rejection/acceptance tests;
- size/redaction checks for wire payloads;
- full workspace fmt/clippy/test/secret scan on the final integration branch.

## 8. Security and threat-model gates

TC-T09-01a is mandatory before delegation is enabled:
1. A bot principal cannot UPDATE/DELETE audit rows at the storage layer.
2. A Leader bot request to approve its own escalation or delegate approval to itself is denied.
3. The denial itself writes an append-only audit record.
4. If either test is absent or failing, the delegation feature flag remains disabled and the milestone cannot pass.

Additional M4 security checks:
- worktree paths are confined to the data/workspace root and never expose secrets;
- approval/result/audit wire payloads redact paths and credentials;
- scheduler cannot be influenced by prompt text stored in task instructions without policy validation;
- recovery cannot loop real paid provider calls indefinitely;
- unknown side effects are reconciled before retrying external writes.

## 9. Owner questions / decisions needed

| # | Question | Proposed default if unanswered |
|---|---|---|
| Q1 | Should M4 start before the M3 implementation PRs merge, using their interfaces as unstable? | Yes for schema/ports/docs; no for final integration evidence |
| Q2 | Is local-only execution sufficient for M4, with all remote/cluster evidence deferred to M5? | Yes, matching milestone dependency text |
| Q3 | Maximum concurrent local workers for the first gate | 2 (the exit gate minimum), provisional |
| Q4 | Should delegation runtime remain feature-flagged until TC-T09-01a passes? | Yes, hard requirement |
| Q5 | May real provider accounts be used for handoff/quota evidence, with possible cost? | **BLOCKED-USER**; otherwise mock only |
| Q6 | Should worktree paths be visible in the UI/wire as redacted references or hidden entirely? | Redacted references only; no absolute paths in payloads |

## 10. Risks

| Risk | Impact | Mitigation |
|---|---|---|
| M3 interfaces move while M4 schema is built | Rework migrations/ports | Keep M4 behind application ports; integrate only after M3 merges |
| Goal/task model becomes overgeneral | Large complexity before first executable slice | Implement only entities needed for two-task concurrency gate first |
| Leader LLM becomes hidden scheduler | Non-deterministic, unauditable behavior | Rust owns transitions; Leader only writes proposals/decisions through governed commands |
| Self-approval gate is treated as test-only | Critical security failure | Feature flag cannot enable delegation before M4-03a PASS |
| Worktree cleanup leaks processes/files | Disk/workspace corruption | Explicit lifecycle, bounded cleanup, tests for stale/conflicted/unknown states |
| Quota evidence is overclaimed | Cost/policy violation | Labels required; unverifiable provider quota remains Unknown/BLOCKED-USER |

## 11. Stop conditions

Stop and escalate before:
- enabling delegation without M4-03a PASS;
- using real credentials or incurring provider cost without owner approval;
- changing quota/spend policy or permissions;
- weakening audit append-only enforcement;
- marking M4 done without concurrent-task, loop-stop, and goal-verification evidence.
