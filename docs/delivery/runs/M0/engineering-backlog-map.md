# M0-T06 — Mapping engineering standards (MUST/SHOULD) to the backlog and milestones

Date: 2026-12-01
Scope: Map each MUST/SHOULD in `docs/engineering/*.md` (including `review-checklist.md`) to a backlog item in `docs/delivery/backlog.md` or a milestone/"Engineering gates" entry in `docs/delivery/milestones.md`. Exclude MAY and optional items. All proposals are in this file. The original backlog, milestones.md, review-checklist.md, and MUST standards are outside the scope of edits.

Method: The engineering standards are written in prose and do not label each sentence MUST or SHOULD. Under the convention in `docs/engineering/README.md` ("MUST is mandatory. SHOULD allows an exception documented in an ADR"), classify absolute directives and prohibitions ("never", "no X", "must", "mandatory") as MUST and recommendations and preferences ("prefer", "avoid", "candidate", "validate") as SHOULD. The acceptance criteria in backlog.md are broad and copied directly from milestone exit gates. Many MUST rows therefore map to a milestone or work-package group without a dedicated test case. This is a limitation of the current backlog.

## Mapping table

### README.md (RM)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| RM-1 | MUST | Do not create empty crates just to match the target tree | M2-01 (Rust workspace) | Review by milestone and avoid scaffolding in bulk. |
| RM-2 | MUST | Changes to boundaries or MUST standards require an ADR and review | M0-01 (Review all requirements; ADR) | Process for changing standards. |
| RM-3 | MUST | Changes to goals, the primary stack, permissions, or costs require user approval | M0-01 | A process guard with no dedicated test case. Track it through the CLAUDE.md workflow. |
| RM-4 | MUST | Adaptive Execution is the default, with no mandatory hard token budget per task | M4-08 (quota) | Directly matches M4 acceptance, "no mandatory per-task token cap". |

### architecture-rules.md (AR)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| AR-1 | MUST | Modular monolith with ports and adapters. The domain does not depend on SQLx/Tokio/Rune/HTTP/CLI/OS | M2-02 (domain) | |
| AR-2 | MUST | Application defines ports and does not import concrete storage/transport/UI implementations | M2-02 | |
| AR-3 | MUST | Protocol DTO ≠ domain entity. Map at the boundary | M2-04 (event store) | The `protocol` crate has no dedicated backlog ID yet and relies on M2-02/M2-04. |
| AR-4 | MUST | Plugins depend only on the public SDK/protocol and have no dependency on the DB or internal domain | M6-05 (local packages), M6-07 (artifact contract) | |
| AR-5 | MUST | Telemetry adapters must not introduce dependency cycles | M7-06 (diagnostics) | |
| AR-6 | MUST | The UI calls services and does not write to the DB directly | M3-01 (Native shell) | |
| AR-7 | MUST | All local and remote paths enforce the same authorization | M5-01 (Server/node enrollment) | |
| AR-8 | SHOULD | Avoid generic repositories, service locators, singletons, god objects, and premature abstraction. Prefer composition and narrow traits | M2 Engineering gate (via review-checklist RV-2) | Enforce through code review. No dedicated automated test. |
| AR-9 | MUST | Do not require Node/Electron/web runtime. An optional JS runtime needs its own ADR | M9-04 (optional web runtime decision) | |
| AR-10 | MUST | M2: generate a dependency allowlist from `cargo metadata` and use xtask `check-architecture` to reject forbidden edges and cycles in CI | M2-01 — sub-item M2-01a (proposed, awaiting PO addition to the backlog) | ADR-0014 identifies this as within M2-01 (Rust workspace). It is a sub-item and requires xtask before the third crate. |
| AR-11 | MUST | Document exceptions to boundaries (owner, rationale, expiry/review date) | M2-01 — sub-item M2-01a (proposed, awaiting PO addition to the backlog) | Shares sub-item M2-01a with AR-10. |
| AR-12 | MUST | Do not create speculative microservices | M2-01 | |
| AR-13 | MUST | Do not duplicate business logic across local and remote adapters | M5-01, M6-01 | |

### repository-layout.md (RL)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| RL-1 | MUST | Build the target tree by milestone without scaffolding in bulk | M2-01 | |
| RL-2 | MUST | Organize modules by feature and the domain by capability. Avoid a giant models.rs | M2-02 | |
| RL-3 | MUST | Each crate has a README covering purpose, API, dependencies, invariants, and tests | M2-01 | No dedicated acceptance test. Track through review-checklist (RV-11 Documentation). |
| RL-4 | MUST | Name crates `emza-*` and avoid `common/utils/helpers` | M2-01 | |
| RL-5 | MUST | Store runtime data outside the repository and credentials in the OS secret store. Keep credentials out of plaintext config | M2-06 (settings schema), M5-02 (via SO-4) | Overlaps SO-4. Real testing is tracked under M5-02. |
| RL-6 | MUST | Stable and Dev use separate directories, IPC endpoints, and credentials | M8-06 (upgrade/rollback) | |
| RL-7 | MUST | Do not commit target/local DB-WAL/logs/worktrees/tokens/user data | M2-01 | Enforced through `.gitignore` and git-delivery, with no dedicated test. |

### rust-conventions.md (RC)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| RC-1 | MUST | Pin the stable toolchain and MSRV after M1 (M1 portion). Commit Cargo.lock, forbid wildcard and unpinned git dependencies, and review licenses and advisories (M2 CI portion) | M1-07 (proposed, toolchain pin and POC evidence) + M2-01 — sub-item M2-01b (proposed, Cargo.lock/`cargo deny` portion) | ADR-0014 splits this by milestone. Toolchain/MSRV pinning and POC evidence belong to M1 (M1-07). Committing the lockfile and running `cargo deny` in CI belong to M2 (M2-01b, in the CI pipeline group). |
| RC-2 | MUST | Follow naming conventions (snake_case/PascalCase/SCREAMING_SNAKE_CASE) and name things for their domain intent | M2-01 — sub-item M2-01b (proposed, awaiting PO addition to the backlog) | Enforceable only through CI linting (clippy/rustfmt). Map to M2-01 based on ADR-0014. |
| RC-3 | MUST | Use default rustfmt, add rustdoc to public APIs, and link every TODO to a backlog ID | M2-01 — sub-item M2-01b (proposed, awaiting PO addition to the backlog) | In the same CI pipeline group as RC-2 (M2-01b). |
| RC-4 | MUST | Use strong IDs/newtypes, exhaustive matches, and validating constructors. Forbid `unsafe` by default | M2-02 | |
| RC-5 | MUST | No `unwrap/expect/panic!/todo!/unimplemented!` on reachable paths. Use checked arithmetic and UTC/monotonic clocks. Inject clock and ID generator for tests | M2-02 | |
| RC-6 | MUST | Use typed errors (thiserror) and stable error codes. Keep secrets and raw payloads private. Map NotFound/Conflict/... | M2-02 | Overlaps error handling in SO. |
| RC-7 | MUST | Clippy warnings fail CI. Avoid broad `allow` and silent mock fallback in production | M2-01 — sub-item M2-01b (proposed, awaiting PO addition to the backlog) | In the same CI pipeline group as RC-2/RC-3 (M2-01b). |

### persistence.md (PS)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| PS-1 | MUST | SQLite has a single authoritative writer and no shared NAS DB. Add a Postgres adapter when needed | M2-03 (SQLite migrations) | |
| PS-2 | MUST | Separate SQLx migrations by dialect and use the same contract tests | M2-03 | |
| PS-3 | MUST | Naming conventions for tables/columns, PK/FK, created_at/updated_at/version/deleted_at | M2-03 | |
| PS-4 | MUST | Scope columns to vault/project. Composite FKs prevent cross-vault references | M2-07 (vault ACL) | |
| PS-5 | MUST | No unbounded SELECT or SELECT *. Parameterize SQL, allowlist sort fields, and use stable pagination with a page size cap | M2-03 | Current acceptance does not explicitly specify a "query safety" test — partial. |
| PS-6 | MUST | Keep migrations immutable after release. Test fresh/upgrade/failure/recovery cases. Use expand-contract. Do not promise a down-migration when it loses data | M2-03 | |
| PS-7 | MUST | Enable FKs, use WAL and a busy timeout, bound the pool, and keep transactions short. Do not await LLM/network calls in a DB transaction | M2-03, M2-05 (daemon) | |
| PS-8 | MUST | Use a transactional outbox, publish after commit, deduplicate in consumers, and use CAS version/lease epoch | M2-04 (event store) | |
| PS-9 | MUST | No plaintext credentials. Redact sensitive fields and scope the FTS index | M2-06, M5-02 (via SO-4) | |
| PS-10 | MUST | Use blob content hashes, atomic writes and verification, and lease-aware GC by reference count or reachability. Deletion respects retention/tombstones/legal holds | M7-04 (health/cleanup/archive) | Blobs in `vault`/`storage` have no dedicated M2 ID yet. The primary GC test is in M7-04. |

### protocol-events.md (PE)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| PE-1 | MUST | IPC/RPC share a contract. Version as `emza.v1`, make additive changes, reserve fields, and do not reuse tags | M1-05 (IPC/remote two nodes), M5-05 (remote events) | |
| PE-2 | MUST | Define optional DTO fields explicitly and bound payloads. Do not serialize raw domain objects as the wire contract | M2-04 | |
| PE-3 | MUST | Authenticate every request. Take the principal from the verified connection and distrust the caller-supplied actor | M5-01, M3-03 (account login/discovery) | |
| PE-4 | MUST | Request ID, correlation ID, deadline, and idempotency key for mutations | M2-04, M5-05 | |
| PE-5 | MUST | Stable error code, safe message, and retryable flag. Do not expose stack traces to clients | M2-02 (via RC-6) | |
| PE-6 | MUST | Reconnect streams with a cursor, gap detection, and snapshot resync. Require backpressure and cancellation. Limit size and rate | M3-06 (streaming/resume/inspector) | |
| PE-7 | MUST | Chunk remote files, verify integrity, and canonicalize paths. Keep remote and local paths distinct | M6-01 (remote/local file/editor/diff/preview) | |
| PE-8 | MUST | Include all event envelope fields (event_id, type, schema_version, aggregate_id/version, vault/project, occurred_at, actor, correlation/causation, payload) | M2-04 | |
| PE-9 | MUST | At-least-once delivery, idempotent consumers, and per-aggregate ordering | M2-04 | |
| PE-10 | MUST | Separate durable domain events from transient UI telemetry | M2-04 | |
| PE-11 | MUST | Transactional outbox, bounded replay, dead-letter/quarantine, and redaction before persistence | M2-04, SO | |
| PE-12 | MUST | Do not use the event bus for synchronous authorization | M2-04 | |
| PE-13 | MUST | External effects require idempotency and reconciliation. Do not blindly retry an unknown outcome | M5-08 (failover) | |
| PE-14 | MUST | Contract fixtures cover old and new versions, duplicates, reconnects, invalid scope, and stale leases | M0-05 (test hardware/POC fixtures), M1-05 | |

### runtime-concurrency.md (RN)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| RN-1 | MUST | Use structured concurrency, owned task handles, cancellation tokens, and joins on shutdown. Forbid detached spawns and use bounded channels/semaphores | M2-05 (daemon/supervisor) | |
| RN-2 | MUST | Run blocking I/O on a bounded blocking pool. Do not hold sync locks across await | M2-05 | |
| RN-3 | MUST | Set I/O and heartbeat timeouts. Drive the watchdog by progress and avoid arbitrary fixed durations | M5-03 (heartbeat) | |
| RN-4 | MUST | Retry only failures classified as transient, with backoff and jitter and a limit by fingerprint and goal lineage. New workers, models, or nodes do not reset retry history | M4-06 (adaptive recovery) | |
| RN-5 | MUST | No mandatory hard token budget. Use soft adaptive estimates, enforce quota/spend centrally, and fail closed on unknown quota | M4-08 (quota) | |
| RN-6 | MUST | Trigger the Leader on meaningful events and avoid triggering it on every tool call | M4-03 (leader delegation) | |
| RN-7 | MUST | Persist and validate state transitions. Keep worker attempts separate from task identity | M4-02 (goal/task DAG) | |
| RN-8 | MUST | Acquire leases atomically. Epochs and fencing tokens increase monotonically. Only the current owner can renew | M1-06 (checkpoint/lease), M5-06 (checkpoints) | |
| RN-9 | MUST | Stop sensitive actions when a node is partitioned. Reconcile external effects before rescheduling. Fencing is effective only where the sink enforces it | M5-08 (failover) | |
| RN-10 | MUST | Checkpoint the goal, task, version, workspace revision, evidence, remaining work, and provider capability. Do not claim live process migration | M1-06 | |
| RN-11 | MUST | The supervisor owns the process group. Validate identity before killing. Shut down gracefully, then terminate within a bound and reap children | M2-05 | |
| RN-12 | MUST | One PTY writer lease and multiple observers. Detaching the UI does not terminate the process. Replay on UI reconnect and bound scrollback | M1-03 (PTY), M6-02 (multi-tab PTY) | |
| RN-13 | MUST | Throttle scheduling under resource pressure and avoid destructive cleanup | M7-04 (health/cleanup/archive) | |
| RN-14 | MUST | Shut down in the order drain→checkpoint→cancel→join→persist | M2-05 | |
| RN-15 | MUST | Test simulated clock, node loss, duplicate dispatch, cancellation, and stale writes | M5 tests (M5-01..08), testing-ci | |

### ui-conventions.md (UI)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| UI-1 | MUST | Prefer native Rune. Verify API, IME, rendering, and docking in a POC | M1-01 (Rune resize/IME/stream) | |
| UI-2 | MUST | Feature views compose the design system and do not call the DB or providers directly | M3-01 (Native shell) | |
| UI-3 | MUST | Separate view state, persisted layout, and runtime state. Dispatch typed commands and tag async responses with the request/view generation | M3-01 | |
| UI-4 | MUST | No blocking I/O on the UI thread | M3-01 | |
| UI-5 | MUST | On reconnect, clearly show stale/connecting/error states and preserve drafts, scroll position, selection, and unsaved state | M3-06 (streaming/resume/inspector) | |
| UI-6 | MUST | Virtualize long lists, batch streaming deltas, and bound history. Never report fake success or fabricated telemetry | M3-06 | |
| UI-7 | MUST | Use semantic design tokens and avoid hardcoded hex values. Support dark/light/high-contrast modes and accessible names. Do not convey status by color alone | M3-05 (group/thread/chat/composer) | The `design-system` crate has no dedicated ID yet and shares M3-05/M6 acceptance. |
| UI-8 | MUST | Localize through resource keys and test Vietnamese/Japanese Unicode and IME | M3-07 (proposed, awaiting PO addition to the backlog) | UI-1 is the only existing backlog coverage for localization/IME testing. It covers IME in the Rune technical POC and does not cover multilingual Emza content. ADR-0014 confirms this is separate from M1-01/P01. |
| UI-9 | MUST | No fixed window width. Resize, dock, or hide panels without restarting the runtime | M6-03 (layout) | |
| UI-10 | MUST | Settings schema registry and scope inspector. Do not hardcode plugin pages | M2-06 (settings schema), M6-06 (plugin settings) | |
| UI-11 | MUST | Standard loading/empty/error/permission-denied/offline states | M3-01 | |
| UI-12 | MUST | UI snapshots are evidence and do not replace interaction tests | M1/M2 Engineering gate (via review-checklist RV-9) | |

### plugin-conventions.md (PC)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| PC-1 | MUST | The `emza.toml` manifest contains all fields (id, version, SDK compatibility, dependencies, entrypoint, capabilities, settings schema, checksum/signature) | M6-05 (local packages) | |
| PC-2 | MUST | Installed ≠ assigned ≠ authorized. Deny by default. A grant is the intersection of user/vault/project/bot/node policies | M2-08 (package registry) | |
| PC-3 | MUST | No direct DB access, secret export, arbitrary native library loading, or unrestricted shell | M6-07 (artifact contract) | |
| PC-4 | MUST | Stable, versioned DTOs in the public SDK, capability discovery, and full lifecycle (install/enable/disable/update/uninstall/health/migration/cleanup) | M6-05 | |
| PC-5 | MUST | Quarantine on crash/timeout and bound IPC | M6-05 | |
| PC-6 | MUST | First-party plugins follow the same contract. No hardcoded provider/model/role/integration in core | M2-08, M10-01/M10-03 | |
| PC-7 | MUST | Standard package layout, scoped lockfiles, pinned versions for active runs, and renewed approval for permission updates | M6-05 | |
| PC-8 | MUST | Sanitize project data and secrets when publishing resources | M7-06 (diagnostics, via security-observability SO-9) | |
| PC-9 | MUST | Namespace settings by package ID. Uninstall does not silently delete user data | M6-06 (plugin settings) | |
| PC-10 | MUST | Plugin GC is limited to its own namespace and requires host authorization | M7-04 (health/cleanup/archive) | |
| PC-11 | MUST | Test incompatible SDK, invalid manifest, missing dependency, revoked permission, and crash isolation | M6 tests (M6-01..07) | |

### security-observability.md (SO)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| SO-1 | MUST | Threat model covers malicious prompts/skills/plugins, shell bypass, path traversal, node impersonation, replay, cross-project leakage, credential theft, external side effects, and spend | M0-03 (threat model) | |
| SO-2 | MUST | Authorize at the execution boundary every time. Hiding a UI control does not enforce security | M5-01, M3-03 | |
| SO-3 | MUST | Verify OS sandboxing and network/FS restrictions on the actual platform. Deny capabilities if isolation is unavailable | M1-04 (OS isolation) | |
| SO-4 | MUST | Short-lived enrollment, mTLS, node revocation, and scoped secrets from the OS store. No credentials in argv/logs/context/fixtures. Use TLS even over VPN | M5-02 (mTLS) | |
| SO-5 | MUST | Validate archive extraction against zip slip, symlinks, and size bombs | M6-05, M8-03 (security regression) | |
| SO-6 | MUST | Do not allow untrusted HTML or scripts in a privileged UI | M3-01, M9-03 (Artifact Studio/Mini Apps) | |
| SO-7 | MUST | Human approval for policy expansion, sensitive external writes, and unauthorized spend | M4-07 (quality gates), M12-01 (spend authorization) | |
| SO-8 | MUST | Audit logs record before/after state and actor. Bots cannot delete audit records or approve their own privilege escalation | M4-03a (proposed, awaiting PO addition to the backlog) — must PASS before enabling M4 delegation. Rerun/extend in M7-07 (proposed, awaiting PO addition to the backlog) | PO decision (STATUS.md) splits TC-T09-01. **M4-03a** (sub-item of M4-03 leader delegation) covers blocking self-approval and privilege escalation plus append-only auditing for approval/delegation actions, and must PASS before delegation is enabled in M4. **M7-07** covers rerunning TC-T09-01 when scope expands to Leader approval of project changes/learning. The gate matches `threat-model.md` line ~60 and §5 ~89 (T09 = M4-03a primary + M7-07 rerun). |
| SO-9 | MUST | Standard structured tracing fields. Do not log full prompts/tool args/environment/headers by default. Redact at the source | M7-06 (diagnostics) | |
| SO-10 | MUST | Standard log levels (ERROR/WARN/INFO/DEBUG/TRACE). Do not use println for service logs. Bound metric label cardinality | M7-06 | |
| SO-11 | MUST | Clearly distinguish measured, estimated, and unknown usage in reports | M4-08 (quota) | |
| SO-12 | MUST | Separate audit retention from diagnostic logs. Preview and redact diagnostic exports. Do not auto-upload | M7-06, M7-05 (backup) | |
| SO-13 | MUST | Test redaction, ACLs, revocation at runtime, sandbox bypass, and log pressure | M8-03 (security regression) | |

### testing-ci.md (TC)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| TC-1 | MUST | Colocated unit tests, per-crate integration tests, and a separate E2E harness. Use naming conventions, arrange-act-assert, and a deterministic fake clock/provider/transport. Keep real credentials and network access out of the default suite | M2-01 | |
| TC-2 | MUST | Test invariants and failure paths. Avoid assertions against internals and flaky sleep-based tests. Use barriers and controlled time | M2-01 | |
| TC-3 | MUST | Property-test state transitions, scope, and serialization. Fuzz parsers in high-risk areas | M2-02 | No dedicated item for property or fuzz testing yet — partial. |
| TC-4 | MUST | Real provider and macOS hardware tests are opt-in, use authorized accounts, and do not expand spend | M1-02 (CLI adapters/auth/model/usage), M3-01 | |
| TC-5 | MUST | Sanitize and version fixtures | M0-05 (test hardware/POC fixtures) | |
| TC-6 | MUST | Set up CI gates in M2: `cargo fmt/check/clippy/test/doc`, `xtask check-architecture`, and `cargo deny` | M2-01 — sub-item M2-01b (proposed, awaiting PO addition to the backlog) | The M2 Engineering gate specifies "CI fmt/check/clippy/test/architecture/security gates", but the M2 backlog has no item for building the CI pipeline. Map to M2-01 per ADR-0014 and use the output of M2-01a (architecture gate) as part of this gate. |
| TC-7 | MUST | Define the feature matrix and use separate jobs for native macOS UI and Linux headless | M2-01 — sub-item M2-01b (proposed, awaiting PO addition to the backlog) | Grouped with TC-6 (M2-01b). |
| TC-8 | MUST | Pin tooling for security/dependency/license scans and set expiration dates for exceptions | M8-03 (security regression), grouped with the CI pipeline | |
| TC-9 | MUST | Reproducible builds, signed packages/checksums, migration smoke tests, and rollback evidence | M8-04 (packaging), M8-06 (upgrade/rollback) | |
| TC-10 | MUST | Test two remote nodes, partitioning, stale fencing, duplicate events, unknown quota, loop recovery, UI reconnect, PTY, and cleanup safety | M5 tests, M1-05 | |
| TC-11 | MUST | Define M8 soak/stress targets after the baseline and record the hardware/workload | M8-02 (soak/stress) | |
| TC-12 | MUST | Gate failures block merges. Track flaky tests and keep them visible. Evidence includes command/commit/env/exit/report/limitation | M2-01 — sub-item M2-01b (proposed, awaiting PO addition to the backlog) | In the same CI pipeline group as TC-6/TC-7 (M2-01b). |

### git-delivery.md (GD)
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| GD-1 | MUST | Protect main. Use standard names for short-lived branches and a separate worktree for each parallel task | M0-01 | Process-level, with no automated test. |
| GD-2 | MUST | Do not force-push shared branches, reset others' work, or commit secrets or runtime data | M0-01 | |
| GD-3 | MUST | Use Conventional Commits. Link the requirement/task/milestone in the PR and include rationale/scope/tests/risk/migration/screenshot. Avoid out-of-scope refactors | All milestones (DoD for every PR) + M8 Engineering gate (via review-checklist RV-1, RV-12) | |
| GD-4 | MUST | Each milestone has `docs/delivery/runs/Mx/{plan,break-task,test-checklist,review}.md` | M0-01 | This is the output format for M0-T06 and the current run. |
| GD-5 | MUST | Task states pending/ready/running/blocked/submitted/verifying/accepted. Use evidence in place of self-reported percentages. Update STATUS.md after a verified checkpoint | M0-01 | |
| GD-6 | MUST | ADR filename `NNNN-short-title.md` and all sections (context/decision/alternatives/trade-offs/consequences/evidence/status) | M0-01 | |
| GD-7 | MUST | Do not invent a deadline before the POC | milestones.md (preamble) | |
| GD-8 | MUST | Release SemVer, changelog, compatibility matrix, checksum/signature, and backup/migration/rollback | M8-06 (upgrade/rollback) | |
| GD-9 | MUST | Isolate Stable and Dev. Updating Stable requires user approval | M8-06, M11-03 | |
| GD-10 | MUST | A blocker stops only the affected task. Independent work continues within the authorized scope | M0-01 | |

### review-checklist.md (RV) — Definition of Done for every PR
| ID | Level | Summary | Existing Backlog/Milestone | Notes |
|---|---|---|---|---|
| RV-1 | MUST | Link goal/task ID/acceptance/non-goals. Do not expand scope without approval | All milestones (DoD for every PR) | |
| RV-2 | MUST | Correct crate/module, valid dependency graph, and no duplicate local/remote logic | M2 Engineering gate | |
| RV-3 | MUST | Typed invariants, error mapping, cancellation, bounded resources, and retries | M2/M4 Engineering gate | |
| RV-4 | MUST | Boundary authorization, cross-vault/node isolation, no secret or log leaks, and reconciled external effects | M3/M5 Engineering gate | |
| RV-5 | MUST | Review DB constraints, indexes, transactions, migrations, and rollback when relevant | M2 Engineering gate | |
| RV-6 | MUST | Test protocol compatibility, idempotency, replay, and stale leases when relevant | M5 Engineering gate | |
| RV-7 | MUST | UI tokens, responsive layout, accessibility, and loading/error/offline states when relevant | M3 Engineering gate | |
| RV-8 | MUST | Plugin contract, capabilities, version, and uninstall behavior when relevant | M6 Engineering gate | |
| RV-9 | MUST | Unit, integration, and negative tests and CI gates pass. Real POC evidence supports capability claims | M1/M2 Engineering gate | |
| RV-10 | MUST | Measure performance on the hot path, avoid unbounded queues/caches/processes, and protect in-use references during cleanup | M7 Engineering gate | |
| RV-11 | MUST | Update docs/ADR/STATUS/changelog/evidence and state known limitations clearly | M0-01 | |
| RV-12 | MUST | Reviewer checks requirement coverage and regressions and does not overlook critical issues | M8 Engineering gate | |

## Proposed backlog items

We checked the proposals against `ADR-0014` (F08/T07 rework) and the PO decision at the end of `STATUS.md` (re-review 2, T09/F02). Both original CI/architecture proposals (M2-10, M2-11) overlap **M2-01 (Rust workspace)**. They are now **sub-items** of M2-01 (M2-01a, M2-01b). M1-07 keeps toolchain pinning (M1) and moves the lockfile/`cargo deny` CI work to M2-01b. The PO split TC-T09-01 (SO-8) into two parts. Blocking self-approval and privilege escalation and providing append-only auditing for approval/delegation actions go to **M4-03a** (a sub-item of M4-03 leader delegation that must PASS before M4 delegation is enabled). The rerun when scope expands to Leader approval of project changes/learning goes to **M7-07**. All rows below remain **proposed, awaiting PO addition to the backlog** and have yet to be recorded in `backlog.md`.

| Proposed ID | Milestone | Backlog relationship | Acceptance | Rationale (related MUST items) |
|---|---|---|---|---|
| M1-07 | M1 | New peer item (no overlap with M1-01..06) | Pin Rust and Rune toolchain versions in `rust-toolchain.toml` (Rust) and the manifest git revision (Rune). POC evidence records actual commands and results for the lint/test/platform matrix. Excludes workspace `Cargo.lock` and `cargo deny` (see M2-01b). | RC-1 — toolchain/MSRV pinning and POC evidence. Matches the M1 Engineering gate "Pin supported Rust/Rune/toolchain", which has no dedicated backlog item yet. |
| M2-01a | M2 | Sub-item of M2-01 (Rust workspace) | `xtask check-architecture` exists and runs before the workspace has a third crate. Generate the dependency allowlist from `cargo metadata --format-version 1` and run the check in CI to reject forbidden edges and cycles. Document each exception's owner, rationale, and expiration in the allowlist file, keeping reviewed rules separate from data observed in `cargo metadata`. | AR-10, AR-11 (dependency allowlist and exception documentation) — ADR-0014 places this in M2-01's scope as a sub-item. |
| M2-01b | M2 | Sub-item of M2-01 (Rust workspace) | The complete CI pipeline includes `cargo fmt --all -- --check`, `cargo check --workspace --all-targets --locked`, `cargo clippy ... -D warnings`, `cargo test --workspace --locked` (+ `--doc`), and `cargo deny` (licenses/advisories), with workspace `Cargo.lock` committed and separate macOS native UI and Linux headless jobs. Use M2-01a for the architecture gate. Gate failures block merges, flaky tests are tracked and stay visible, and evidence includes command/commit/env/exit/report. | RC-1 (lockfile and `cargo deny`), RC-2, RC-3, RC-7, TC-6, TC-7, TC-12 — the M2 Engineering gate requires a CI quality gate, but the M2 backlog has no dedicated work package. Place it under M2-01 so CI and xtask have a shared delivery milestone with clear ownership. |
| M3-07 | M3 | New peer item separate from M1-01 (P01 only tests Rune's IME capability) | Use resource-key localization for Vietnamese and Japanese. Test IME input with Vietnamese diacritics and Japanese (kanji/kana) in the main inputs (composer, settings). Unicode renders correctly without font issues. Technical names (IDs, code) remain untranslated. | UI-8 (localization, VN/JP Unicode tests, and IME) — UI-1/M1-01 covers IME input in the technical Rune POC and leaves Emza's multilingual content untested. |
| M4-03a | M4 | Sub-item of M4-03 (leader delegation). Must PASS before delegation is enabled in M4 | A bot cannot self-approve or escalate its privileges for its own delegation request. The append-only audit log records before/after state and actor for all approval/delegation actions. Tests confirm that audit logs for these actions cannot be deleted or changed. | SO-8 (blocking self-approval and append-only audit for approval/delegation) — PO decision (STATUS.md, re-review T09/F02) requires this gate before M4 enables delegation, ahead of M7. Matches the primary part of T09 in `threat-model.md`. |
| M7-07 | M7 | New peer item adding T09 coverage when scope expands | Rerun TC-T09-01 when approval permissions expand to Leader approval of project changes and learning (M7). Apply append-only auditing and self-approval prevention to these additional actions using the same mechanism as M4-03a. | SO-8 (rerun/extension to Leader approval of project changes/learning) — the PO assigned the rerun to M7-07 and moved the initial self-approval gate to M4-03a. Matches the rerun/extension section of T09 in `threat-model.md`. |

## Summary

Counting commands (run from the Emza root against this file after editing):

```sh
FILE=docs/delivery/runs/M0/engineering-backlog-map.md
grep -cE '^\| [A-Z]{2,3}-[0-9]+ \| MUST \|' "$FILE"              # number of MUST rows in the mapping table
grep -cE '^\| [A-Z]{2,3}-[0-9]+ \| SHOULD \|' "$FILE"            # number of SHOULD rows in the mapping table
grep -cE '^\| [A-Z]{2,3}-[0-9]+ \|.*KHÔNG CÓ' "$FILE"            # number of mapping rows still lacking a gate or ID
```

Results (rerun after editing): `139` MUST, `1` SHOULD, and `0` mapping rows still lacking a gate or ID. Every row formerly marked "NONE — new proposal" (AR-10, AR-11, RC-1, RC-2, RC-3, RC-7, TC-6, TC-7, TC-12, UI-8, SO-8) now maps to an existing gate or backlog ID or to a specific proposed ID in the "Existing Backlog/Milestone" column. The counting pattern starts at the beginning of a table row (`| <ID> |`), so it cannot accidentally match prose or the grep command in this section.

- MUST items listed total **139**
- SHOULD items listed total **1** (AR-8. Other "prefer/avoid" recommendations are included in their accompanying MUST sentences because they cannot be independently verified as separate rules)
- There are 140 rows with a level (139 MUST + 1 SHOULD), matching the actual table row count from the command above.
- MUST items mapped to a backlog item or milestone **already in backlog.md/milestones.md** (no new proposal needed) total **128**.
- **Items mapped to an existing gate or ID that previously pointed only to another standard** (now resolved directly): AR-8 (SHOULD, excluded from the MUST count) → M2 Engineering gate, PS-9/RL-5 → add M5-02, PE-5 → M2-02, UI-12 → M1/M2 Engineering gate, PC-8 → M7-06, GD-3 → DoD for all milestones + M8 Engineering gate.
- **MUST items that initially had no backlog item (11 rows): AR-10, AR-11, RC-1, RC-2, RC-3, RC-7, TC-6, TC-7, TC-12, UI-8, SO-8.** After checking ADR-0014 and the PO's decision (re-review T09/F02), all 11 items map to the following:
  - **M2-01a** (sub-item of M2-01): AR-10, AR-11 — xtask `check-architecture` and dependency allowlist, required before the third crate.
  - **M2-01b** (sub-item of M2-01): RC-1 (lockfile/`cargo deny`), RC-2, RC-3, RC-7, TC-6, TC-7, TC-12 — CI pipeline for fmt/clippy/test/doc/deny.
  - **M1-07** (new peer item): RC-1 (toolchain/MSRV pinning and POC evidence).
  - **M3-07** (new peer item): UI-8 — localization and IME content testing.
  - **M4-03a** (sub-item of M4-03 leader delegation, must PASS before enabling M4 delegation): SO-8 — blocking self-approval and append-only auditing of approval/delegation actions.
  - **M7-07** (new peer item, rerun/extension to Leader approval of project changes and learning): SO-8 — rerun TC-T09-01 when permissions expand.
- All 6 IDs above (M1-07, M2-01a, M2-01b, M3-07, M4-03a, M7-07) are **proposed, awaiting PO addition to the backlog**. The original `backlog.md` is unchanged, consistent with M0-T06/F08 scope.
- **MUST items with no gate or ID, including proposals: 0.**

### Limitations
Acceptance criteria in `docs/delivery/backlog.md` are copied directly from each milestone's broad exit gate. For example, all 9 M2 items share one acceptance statement. Most mappings to backlog items in the table above establish which milestone or work package *includes* a MUST. They do not establish that the milestone has a test case that verifies that particular MUST. Write more detailed acceptance criteria per MUST when breaking down each milestone (from M1 `break-task.md` onward). Editing the original backlog is outside this M0-T06 scope. The PO finalized the gate that prevents bots from approving their own privilege escalation (SO-8). M4-03a is the primary gate (before enabling M4 delegation) and M7-07 is the rerun on scope expansion (Leader approval of project changes/learning). This matches T09 in `threat-model.md`, which Security updated in parallel, and resolves the candidate and gate decisions.
