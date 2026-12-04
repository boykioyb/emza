# M0-T02 — Proposed architecture skeleton (M1/M2 → M7)

- **Owner:** TL · Date: 2026-12-01 · Status: proposed, pending M0-T07 review
- **Documentation only.** Code scaffolding, crate creation, and toolchain pinning are non-goals for T02.
- **Companion documents:** `docs/architecture/dependency-graph.md` (machine-readable graph + validation script), ADR-0001…0015 in `docs/adr/`.

## 0. Summary
1. M1 **creates no product crates**. POC code lives under `poc/Pxx-<slug>/`. Each POC is a standalone Cargo project outside the workspace (ADR-0015 #3). M1 pins the actual toolchain after P01 successfully builds Rune.
2. M2 creates a workspace with **17 members** with substantive content for the M2 backlog (domain, application, protocol, client, transport, storage, settings, security, vault, plugin-host, runtime, telemetry, sdk, providers-mock, server, cli, supervisor), plus `xtask` and `tests/`. Create the remaining crates in the milestones that need them (table in §2).
3. Retain the target tree in `repository-layout.md` with 5 small adjustments: add `crates/client`, add `packages/providers/mock`, add temporary `poc/`, defer `migrations/postgres/` until there is a Postgres ADR, and move `packages/{integrations,infrastructure,resources}` to M9–M12. All are recorded in ADR-0015.
4. The repo **is not yet a Git repository** (checked 2026-12-01: `git rev-parse` → "not a git repository"). M2-01 requires a Git repo before CI. The user/PO decides where to host the remote.

## 1. Target tree review (`docs/engineering/repository-layout.md`)

| Item | Assessment | Action |
|---|---|---|
| `apps/{desktop,server,node,cli,supervisor}` as composition roots | Complies with architecture-rules | Retain. Use binary names from ADR-0015 #10 |
| `crates/*` organized by capability | Correct and matches the graph | Retain and prohibit capabilities from calling each other (F3) |
| No client crate for UI/CLI yet | Gap: the desktop would have to pull in `transport`/`application` → violates F5 | Add `crates/client` (ADR-0015 #4) |
| `sdk/` at the root | Appropriate (public contract, separately versioned) | Retain, package `emza-sdk` (ADR-0015 #13) |
| `packages/providers/{claude-code,codex}` | Missing the mock for M2-09 | Add `packages/providers/mock` (ADR-0015 #7) |
| `crates/storage/migrations/postgres/` | Conflicts with ADR-0005 (Postgres deferred) and the rule against empty scaffolding | Defer until the Postgres ADR (M12-03) |
| `packages/{integrations,infrastructure,resources}` | Belongs to M9–M12 | Skip for the MVP unless there is a real package |
| `tests/` cross-crate harness | Complies with testing-ci | Package `emza-tests`, a workspace member starting in M2 |
| `deploy/{macos,linux,docker}` | macOS/linux are needed for M8 packaging. Docker is outside the MVP | `deploy/macos` in M8 (LaunchAgent, ADR-0003), `deploy/linux` when there is a Linux node, and docker after MVP |
| `.github/workflows/` | Requires a Git remote (pending) | M2-01, after the repo exists |
| `.DS_Store` currently at root | Must not be committed | `.gitignore` in M2-01 must exclude it |
| No `poc/` | M1 needs a place for POC code | Add temporary `poc/` outside the workspace. Archive or delete after M1 (ADR-0015 #3) |

## 2. Creation plan by milestone

| Milestone | Create | Do not create (reason) | Related gates |
|---|---|---|---|
| **M1** | `poc/P01-rune-ime/` … `poc/P16-ui-automation/` (standalone Cargo projects with their own `rust-toolchain.toml` if needed). Add `rust-toolchain.toml` at the root **after** P01 (`1.99.1` is the upstream Rune toolchain at commit `71add23e` per that repo's `rust-toolchain.toml`. This is **not** a verified minimum. Emza's MSRV and pin are UNKNOWN until M1-07, to be chosen after P01. See `version-candidates.md` §2) | All product crates | ADR-0001, 0002, 0003, 0013 require POC evidence |
| **M2** | Root: `Cargo.toml` (workspace, `[workspace.dependencies]`, `[workspace.lints]`), `Cargo.lock`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `deny.toml`, `.cargo/config.toml`, `.editorconfig`, `.gitignore`, `.github/workflows/`. `xtask/` (check-architecture reads `cargo metadata`). Crates: `domain`, `application`, `protocol`, `client`, `transport` (local UDS), `storage` (SQLite + migrations/sqlite), `settings`, `security`, `vault`, `plugin-host`, `runtime` (runs the mock provider), `telemetry`, `sdk/`, `packages/providers/mock`. Apps: `server` (daemon), `supervisor`, `cli`. `tests/` | `design-system`, `desktop` (no UI in M2), `scheduler`, `governance`, `cluster`, `workbench`, `learning`, `maintenance`, `node` | ADR-0004, 0005, 0008, 0010, 0011, 0014, 0015 |
| **M3** | `crates/design-system`, `apps/desktop`, `packages/providers/claude-code`, `packages/providers/codex`. Add the Rune `[patch.crates-io]` at the root | — | ADR-0001, 0002, 0003, 0013 |
| **M4** | `crates/scheduler`, `crates/governance` | — | ADR-0006, 0007 |
| **M5** | `crates/cluster`, `apps/node`. Add remote mTLS to transport | — | ADR-0003/0004/0005/0010 `.remote`, 0006, 0007 |
| **M6** | `crates/workbench` (file/editor/PTY/layout) | — | ADR-0003, 0008, 0009 |
| **M7** | `crates/learning`, `crates/maintenance` | — | ADR-0012 (retention) |
| **M8** | `deploy/macos` (LaunchAgent, packaging), `deploy/linux` if there is a Linux node | — | ADR-0012.thresholds |

Composition roots add dependency edges only when the corresponding crate exists. xtask compares the actual graph with `dependency-graph.md`. Update the docs in the same PR if they diverge.

## 3. Dependency allowlist

### 3.1 Internal
Source of truth: `docs/architecture/dependency-graph.md` §1.3–1.4 (`deps crate` and `deps forbid` blocks). Summary:

| Crate | Allowed internal dependencies |
|---|---|
| domain, protocol, sdk, design-system, telemetry, xtask | None |
| application | domain |
| storage, runtime, scheduler, cluster, governance, vault, security, settings, learning, maintenance, workbench | application, domain |
| plugin-host | application, domain, sdk |
| transport | application, domain, protocol |
| client | protocol |
| packages/providers/* | sdk (protocol is allowed but not planned) |
| desktop | design-system, client, protocol, telemetry |
| cli, supervisor | client, protocol, telemetry |
| server | All library crates except client and design-system, with no direct sdk dependency |
| node | application, domain, protocol, transport, runtime, workbench, security, plugin-host, telemetry |
| tests-harness | All library crates + providers-mock. Run app binaries without linking them |

### 3.2 External (candidates, unpinned; versions in `version-candidates.md`)
| External crate | Allowed in | Notes |
|---|---|---|
| `sqlx` **or** `rusqlite` | storage | Select in P14 (ADR-0005). No other crate accesses SQL |
| `rune` (anomalyco/rune, pinned Git rev) + `[patch.crates-io]` for 8 crates | design-system, desktop | Time-limited Git dependency exception (ADR-0015 #6) |
| `tonic`, `prost` | protocol, transport, client (prost only in protocol) | ADR-0004. Verify UDS + streaming in P10 |
| `rustls` | transport, client | mTLS (ADR-0004, ADR-0010) |
| `axum` | transport | Only if HTTP/WS is required |
| `portable-pty`, `alacritty_terminal` or `vt100` | workbench, runtime / design-system | Select in P09 |
| `tokio` | All crates **except** domain (MUST), with application and sdk also proposed for exclusion | Runtime-independent async ports |
| `thiserror` | Libraries | Typed errors |
| `anyhow` | Apps and xtask only | rust-conventions |
| `tracing` (facade) | All crates | Subscribers only in telemetry/apps |
| `serde`, `serde_json`, `uuid` | domain (serde derives only), protocol, storage… | `uuid` v7 is an ID candidate |
| `bincode` | **Forbidden** | Repo archived (version-candidates §5) |

`deny.toml` (M2): `sources.allow-git = ["https://github.com/anomalyco/rune"]`, deny on advisories. Finalize the license allowlist (MIT, Apache-2.0, BSD-2/3, ISC, 0BSD, Unicode, Zlib…) in M2 after actually running `cargo deny`. It is currently **UNKNOWN** because `cargo-deny` has yet to be installed (version-candidates §1).

## 4. Naming

| Item | Convention | Source |
|---|---|---|
| Package / import | `emza-<name>` / `emza_<name>` | repository-layout |
| Binary | `emza-desktop`, `emza-server`, `emza-node`, `emza`, `emza-supervisor` | ADR-0015 #10 |
| Module | By feature: `goal/{mod,entity,id,acceptance,error}.rs`. Avoid `common/utils/helpers` | repository-layout |
| Identifier | `snake_case` / `PascalCase` / `SCREAMING_SNAKE_CASE`. Booleans use `is_/has_/can_`. Include units in the name (`timeout_ms`) or use `Duration` | rust-conventions |
| ID | Newtype (`GoalId(Uuid)`). Do not pass bare `Uuid`/`String` values through the API | rust-conventions |
| Event type | `<aggregate>.<past_tense_verb>.v<major>`, e.g. `task.accepted.v1` | protocol-events, ADR-0015 #5 |
| Proto | Package `emza.v1`, one service per file | ADR-0015 #11 |
| Plugin ID | `<publisher>/<name>` in lowercase kebab case, first-party `emza/…` | ADR-0015 #2 |
| Settings key | `<publisher>.<name>.<key>` for plugins, `emza.<area>.<key>` for core | plugin-conventions, ADR-0015 #2 |
| Env var | Prefix `EMZA_` | ADR-0015 #14 |
| Migration | `<UTC timestamp>_<snake_case>.sql`, immutable after release | persistence |
| Branch / commit | `feat/M2-T001-<slug>`; Conventional Commits | git-delivery |
| ADR file | `docs/adr/ADR-NNNN-<slug>.md` | ADR-0015 #1 |
| POC | `poc/Pxx-<slug>/` | ADR-0015 #3 |

## 5. Data conventions (proposed, entries marked "P14" will be decided by the POC)
- **ID:** UUIDv7 (candidate). SQLite representation (`BLOB(16)` or `TEXT`): P14.
- **Time:** UTC. SQLite representation (`INTEGER` epoch ms or `TEXT` RFC 3339): P14. Use a monotonic clock for elapsed time and allow clock injection in tests.
- **Money/quota:** integers (e.g., micro-USD, token count) with checked arithmetic. Do not use floats. Always include the source `measured | estimated | unknown`.
- **Tables:** plural `snake_case` names, `id` primary key, `<entity>_id` foreign keys, `created_at`/`updated_at`. Aggregates have `version` (CAS) and, when leased, `lease_epoch` (ADR-0007). Each user data table has `vault_id` (and `project_id` where applicable) to scope queries and FTS.
- **JSON column:** only for versioned payloads. Do not use for relational invariants.
- **Blob:** stored outside the DB, content-addressed (SHA-256 candidate hash, to be finalized in P14), with atomic writes and verification. The DB stores references. GC uses reachability + leases (ADR-0012).
- **Secret:** never store the secret in the DB, only a reference to the OS store (ADR-0010).
- **Outbox:** state and outbox share a transaction. Publish after commit. Consumers deduplicate by `event_id`.

## 6. Protocol conventions
- One `emza.v1` contract, two bindings: local UDS and remote mTLS (ADR-0004). Handshake: version range + capabilities.
- Each request: request ID, correlation ID, deadline, idempotency key for mutations, `expected_version` for aggregate updates. Derive the principal from the authenticated connection. Do not trust the caller's `actor`.
- Errors: stable machine code (`NOT_FOUND`, `CONFLICT`, `FORBIDDEN`, `INVALID_INPUT`, `UNAVAILABLE`, `DEADLINE_EXCEEDED`, `CANCELLED`…) + safe message + `retryable` flag, with no stack traces.
- Stream: cursor, gap detection → snapshot, backpressure, cancellation, and size/rate limits.
- Event envelope follows `protocol-events.md`. `event_type` carries the major version, and `schema_version` is the revision (ADR-0015 #5). Keep durable domain events separate from ephemeral UI telemetry.
- Proto changes are additive by default. Do not reuse tags. Removed fields must be `reserved`.
- The plugin protocol (SDK) has a separately versioned contract with framed messages over stdio/UDS (ADR-0008). It does not share `emza.v1`.

## 7. Conflicts → ADRs
| Conflict | ADR |
|---|---|
| ADR filenames, plugin IDs, POC location, client crate, event versioning, Rune Git dependency, mock provider, telemetry, cross-capability dependencies, binary names, proto namespace, encrypted sync/marketplace scope, SDK location, env prefix | ADR-0015 (#1–#14) |
| P02/P03 ↔ P08 dependency direction differs between TL and QA | Resolved in `dependency-graph.md` §2.2 (using QA's direction) |
| Threat model suggests API keys for headless nodes ↔ strict subscription policy | ADR-0013 (Consequences). This is the source of truth for headless fallback order: LaunchAgent → disable the OAuth provider → API key only if the user authorizes a budget |
| User-supplied resources (2 Mac Minis, provider accounts) block M1–M4 through hard USER dependencies (T07 review, F01) | `dependency-graph.md` §2.1 and §2.4 (rework 2026-12-01). Split nodes `Pnn.real` (real accounts) and `Pnn.remote` (2 Mac Minis). USER edges are soft (`~`, `BLOCKED-USER` + mitigation) in M1/M2 and hard starting in **M3** (`P02.real`–`P05.real`) and **M5** (`P11.remote`, `P12.remote`). Local ADR-0006/0007 close in M4 with evidence from 1 machine. The `.remote` portions of ADR-0003/0004/0005/0006/0007/0010 block M5. The script checks policy using the `deps usergate` block |
| Baseline v1.1 | ADR-0014 |

## 8. Upstream checks (2026-12-01)
| Component | Link | Main findings | Still UNKNOWN |
|---|---|---|---|
| Rune UI | https://github.com/anomalyco/rune (head `71add23e500d76f4fc62802b5b8203ed111c6c03`), `README.md`, `crates/rune/README.md`, `PLAN.md`, `rust-toolchain.toml` | Pre-release, no releases/tags, pinned `dev` revision, required `[patch.crates-io]`, toolchain 1.99.1, edition 2024, PRs not accepted. IME via winit is "incomplete" (PLAN) | Actual vi/ja IME, docking, terminal widget, `rune-mermaid` (README 404) |
| Claude Code | https://code.claude.com/docs/en/headless.md, `cli-reference.md`, `env-vars.md`, `sandboxing.md`, `permissions.md` (same directory). Local `2.1.322`, npm latest `2.1.333` | `-p` + stream-json, resume/fork, `system/init`, `api_retry`. `ANTHROPIC_API_KEY` takes precedence with `-p`. Hooks/`.mcp.json` run without prompting when `--bare` is absent | Model discovery, reading quotas, headless compact |
| Codex | https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md, https://developers.openai.com/codex/app-server; local `0.167.0`, `generate-json-schema` (106 methods); npm `0.172.0` | app-server is `[experimental]` and uses JSON-RPC over stdio. Supports `model/list`, `thread/*`, `turn/*`. Quota has 3 groups (ADR-0013): reads (`account/rateLimits/read`, `account/usage/read`) are allowed. Consuming earned reset credits (`account/rateLimitResetCredit/consume`) and emailing the workspace owner (`account/sendAddCreditsNudgeEmail`) are denied by default because they have side effects | Actual behavior with an account, billing of the 2 methods with side effects, actual quota/zero spend, differences from 0.167 → 0.172 |
| Libraries (SQLx, tonic, rustls, PTY…) | `version-candidates.md` (DevOps, M0-T04) | Unpinned candidates. The appendix to `version-candidates.md` cross-checks declared licenses and `rust-version` against the registry versions (portable-pty declares no `rust-version`) | UDS/mTLS via tonic, FTS5 via SQLx, transitive/vendored crate licenses and advisories (`cargo deny` has yet to run, M2) |

Details and commands are in the Evidence sections of ADR-0001/0002/0003.

## 9. Non-goals for this document
Creating Cargo files, selecting specific versions, running POCs, editing `requirements.md`/`mvp-scope.md` (notes proposed for the PO in T07, ADR-0015 #12), and updating `STATUS.md` (the PO consolidates updates in T07) are out of scope.
