# M2 — Platform foundation, run 2: remaining exit gates — plan

**Conclusion:** Run 2 covers the 5 items deferred from run 1 (M2-05, M2-06, M2-07, M2-08, M2-01b) and uses a harness to evaluate the M2 exit gates. The proposal has 27 tasks, 5 parallel workstreams (supervisor, settings, vault, registry, CI), and two final gate evaluation tasks. Run 2 covers only the technical side of the exit gates. G0 (M1 closed, 7 ADRs accepted) is outside run 2's authority and **remains unmet**, so M2 is **BLOCKED** until the owner closes G0, even if all run 2 tasks are done. Once G0 is met, the best possible verdict is **conditional PASS** (creating the remote and CI runners is BLOCKED-USER). Security must approve vault ACL before implementation. This revision has undergone one round of independent review (see `review.md` section 2).

Status: **APPROVED (owner 2026-12-03, "complete M2 + M3"), following [ADR-0028](../../../../adr/ADR-0028-features-first-then-tests.md): implement first, defer tests until the end.** The migration numbering ledger in section 6.2 is outdated (v3 through v5 have been used). See ADR-0028 section 7 for the correct numbers. Q2 through Q15 use the defaults in section 12.
Owner: PO, TL: TL. Prepared on 2026-12-02 against baseline `d99be2c` (branch `m2/run1-baseline`).
Basis: [ADR-0016](../../../../adr/ADR-0016-delivery-priority-exception-ui-slice.md), "Remaining M2 work" §4–5 in the [run 1 plan](../plan.md), `docs/delivery/milestones.md` (M2), `docs/delivery/backlog.md` (M2-01b, M2-05…08), and the parent session's decision file (Batch 3 and the T16c section).

## 1. Goal
After run 2, the `emza-server` daemon runs under a supervisor, with real settings, vault, and package registry support and an exit gate test suite, **without a UI** or **a real provider**:

```
emza-supervisor ──spawn/health/restart──► emza-server (daemon)
   (client + protocol)                      ├─ settings (crates/settings, pure) ─ SettingsRepository ─┐
                                            ├─ vault   (crates/vault, ACL + gateway) ─ VaultRepository ┤ storage (SQLite)
                                            ├─ plugin-host: package registry (emza.toml, lifecycle) ───┘   migration v3…v7
                                            └─ runtime + plugin-host ── stdio SDK ──► provider package (mock, registered via the registry)
tests/ (emza-tests-harness): recovery · contract · security · queue-bounds  ──► evaluate G1…G10
```

Run 2 **leaves the run 1 UI slice unchanged**. The UI lane (`m2/ui`) and backend lane (T16c, T05-F01, T08a, T02-F02, T03-F01) run separately. Run 2 starts tasks in shared areas only after the backend lane merges (section 6).

## 2. Scope, non-goals, constraints
**In scope:**
- M2-05: `apps/supervisor`, health contract, and exit-code-based restart policy.
- M2-06: `crates/settings` (pure registry + resolver per ADR-0011), storage, and wire commands.
- M2-07: `crates/vault` (scope model + ACL + in-process gateway), storage with scoped FTS5. No wire exposure yet.
- M2-08: `emza.toml` v1 manifest, registry (local directory installation, enable/disable/uninstall, grant, pin), and provider selection through the registry in the daemon.
- M2-01b: draft CI workflow, still disabled, Linux headless feasibility, and temporary local gate.
- Exit gate evaluation: recovery/contract/security/queue-bounds harness and G0…G10 evaluation table.
- Shared foundation: schema conventions ADR, `schema_step`, append-only `audit_event` table, and limits for currently unbounded queries and subscriptions.

**Non-goals:**
- No code in this planning round. File edits are limited to `docs/delivery/runs/M2/run2/` and one reference line in run 1's `plan.md`.
- No settings/health/package UI (UI lane, with run 2 defining only the data contracts). No `apps/cli` (question Q9).
- No remote, accounts, runners, or services (BLOCKED-USER, section 5.6).
- No real provider or account (M3). No network access or execution of real CLI tools.
- No MCP gateway, bot/team/membership, or package "assigned" state (M4/M6). No wire access to the vault for bots (M6-04).
- No package signing or marketplace (M10-01), archive import (no zip slip surface yet), launchd plist/packaging (M8), or self-update (M11-03).
- No at-rest DB encryption (ADR-0010 default A), PostgreSQL, sync, or complete backups (M7-05).
- No sandbox, quota, hard cap, or resume claims. Record unverified items as `Unknown` (section 13).

**Constraints:**
- `CLAUDE.md`: do not hardcode providers, models, roles, skills, or integrations. Plugins have no DB access. No real credentials in fixtures or logs. State unknowns explicitly.
- ADR-0014/0015: modular monolith, pure `domain`, `application` depends only on `domain`, and capability crates do not depend on each other (F1–F11 of `dependency-graph.md`). `apps/supervisor` may depend only on `client protocol telemetry`.
- ADR-0016 #4: disable any feature affected by a Major security finding. #5: remove any crate that reaches the M2 exit gate without an implementation task.
- Each task requires `scripts/ci-local.sh` exit 0 and tests for its own acceptance criteria. Security must review any task involving network access, command execution, or credentials.
- Run 2 migrations start at **v3** (backend T16c uses v2, section 6.2).
- Commit with the repository's Git identity, without a `Co-Authored-By` trailer or a "Generated with" line.

## 3. Starting point (baseline code reviewed, verification not rerun)
| Area | State at `d99be2c` | Source |
|---|---|---|
| Daemon | One `emza-daemon` thread owns SQLite and **one** provider spawned at startup. Command queue capacity 64, run queue capacity 32. No provider respawn. | `apps/server/src/wiring.rs`, `wiring/worker.rs` |
| Daemon failure state | **A provider crash does not set `admission_error`.** `PluginHost::next` returns `Failed`, `RunService::stage_failure` returns `Ok`, and `stage_failure` also swallows the `exited` error from the next `send`. The daemon continues admitting runs, all fail immediately, and nothing respawns the provider. `admission_error` is set only when `advance()` returns a non-retryable `Err` or errors 3 times in a row: `invalid_provider_event` (the provider sent an invalid event), storage error, or invariant violation. Once set, the worker stops calling `advance` and rejects `run.interrupt`, but `Wiring::start` **does not check it**, so `run.start` is still accepted and stays `Queued` indefinitely. The daemon remains alive and the socket still accepts connections. | `crates/runtime/src/service.rs:268-280, 355-392, 465-471`, `crates/plugin-host/src/lib.rs:190, 222-226`, `apps/server/src/wiring/worker.rs:52-67`, `wiring.rs:216-232` |
| Daemon exit codes | 0 / 64 / 69 / 70 / 73 / 75 / 78 (README). **Code 70 currently has several meanings.** `backend()` returns 70 for every initialization error other than `provider_failed`, including failure to open the DB, `E_SCHEMA_NEWER`, DB corruption, and missing migration steps. Accept loop errors also use 70. ADR-0004 (proposal 2) assigns "corrupt local state" to 78 (no restart) and reserves 70 for "invariant violation" (restart). The node exit-code table is only **proposed**, and is not yet applied to the daemon. T16c may add a code for "DB lock held". | `apps/server/src/main.rs`, `wiring/worker.rs:285-297`, ADR-0004 |
| Startup recovery | No scan for unfinished runs to mark `lost` yet (T16c). No exclusive DB lock yet (T16c). The DB is opened and migrated **before** `bind` (`main.rs:76` vs. `:83`), so no socket can answer health requests during migration. | `main.rs`, parent session section T16c #2 |
| Migration | Integer `PRAGMA user_version`, `migrate_to` requires consecutive steps, and v1 = `grp thread message run run_event`. Tests cover fresh install, rollback to 0, and rejection of a newer DB. | `crates/storage/src/migrations.rs`, `tests/store.rs` |
| Deviations from standards | `persistence.md` requires SQLx, timestamped migration names, plural table names, and `created_at` + `version`. Actual v1 uses rusqlite, `user_version`, singular table names, `created_ms`, and no `version`. | Compare `persistence.md` with `migrations.rs` |
| Vault/project | The schema has no `vault_id` or `project` yet. `grp`/`thread` do not belong to a vault. | `migrations.rs` |
| Queries and subscriptions | `list_threads` and `replay_run_events` pass `LIMIT -1`. `list_messages` has no `LIMIT`. `list_local_threads(None)` lists all groups. `record_run_state`/`append_run_event` lock only by run, with no thread check. Per-connection `subs` are unbounded. A subscription to a finished run with `since_seq = last` is never removed and polls every 10 ms, and `queue_full` during `pump` cancels the subscription. These paths violate `persistence.md` ("No unbounded SELECT"). | `crates/storage/src/lib.rs`, `crates/application/src/ports.rs:88-94`, `crates/transport/src/server.rs:223-410` |
| Provider | Configured via environment (`EMZA_PROVIDER`, `EMZA_PROVIDER_PROGRAM`, `EMZA_PROVIDER_ARGS`). The "mock only in dev/test" rule uses the string comparison `provider == "mock"`. No manifest yet. | `wiring.rs:35-130` |
| Plugin-host | Spawn with an environment allowlist, hello + SDK version check, kill + wait on drop. Kills only the PID, with no process-group kill (T05-F01). | `crates/plugin-host/src/lib.rs` |
| Transport | UDS, socket 0600 in a 0700 directory, 64 KiB frame, up to 64 connections. Peer uid checks are pending (T08a "Not met yet"). | `crates/transport/src/server.rs` |
| Settings / vault / package | No `settings`, `vault`, or `security` crate yet, and no `apps/supervisor` or `apps/cli`. | `Cargo.toml` |
| Reusable POCs | P13 (`emza.toml` manifest, settings `apply_mode`, per-install grants, quarantine: PASS), P14 (scoped vault/FTS5, backup: PASS), P11 (node exit codes, `PartialEq`: proposed). ADR-0015 #3 permits selective copying only, with no imports. | `docs/poc/results/{P13,P14}.md` |
| CI | `scripts/ci-local.sh` (macOS, offline by default), `pre-push` hook. No `.github/` or remote. | `scripts/`, empty `git remote -v` output |

## 4. Selection principles
1. Run tasks on paths already tested in run 1 (UDS, SQLite, plugin-host stdio). Use an additive command where sufficient.
2. Keep the attack surface as small as the gate allows. Keep vault in process, with no wire commands, and install registry packages from local directories only.
3. Use one recovery path (restart daemon + scan for `lost` runs + replay) in place of two paths (in-process provider respawn + restart).
4. All numerical thresholds (backoff, crash count, page size) are PROVISIONAL, configured and tested, and carry no commitment yet.
5. Resolve discrepancies between standards and actual code explicitly in ADRs (section 5.0).

## 5. Options and trade-offs by area

### 5.0 Shared foundation (R2-01, R2-02)
**Schema conventions** (ADR-0018 also defines the `schema_step` table to check migration step names, a single write connection for all new ports, and mapping for `SQLITE_FULL`. ADR-0019 is the daemon exit code/lifecycle contract in R2-10, ADR-0020 covers vault, and ADR-0021 covers registry).
| # | Option | Advantages | Disadvantages |
|---|---|---|---|
| A | Keep rusqlite + `user_version` + singular tables + `*_ms`. Record the exception to `persistence.md` in an ADR. Mutable tables add a `version` column (CAS) | Matches v1 and T16c, avoids rewriting storage, and uses 1 file per migration step | Documented standards deviation; the PostgreSQL adapter (ADR-0005 `.remote`) must map names |
| B | Follow `persistence.md` for new tables (plural, `created_at`) | Follows the standard | Two naming styles in one DB complicate queries |
| C | Migrate v1 to the standard first | Consistent | Breaks a released migration and overlaps with the backend lane |

**Recommendation: A**, with ADR-0018 (provisional number, verify availability when creating). Require a `version` column for mutable aggregates (setting, vault_doc, package state). Tests read `SCHEMA_VERSION` and avoid hardcoded migration numbers.

**Audit table.** `security.md` and `vault-learning.md` require "ACL … audit", settings require "audit/rollback", and the registry needs a record of grants. M4-03a owns the gate against self-approval. Move a minimal `audit_event` table (append-only via a `RAISE(ABORT)` trigger on UPDATE/DELETE) forward to migration v3 so all three areas can share it. The SQLite trigger is a process-level guardrail and **cannot** stop someone holding a DB handle (blocked by F7). TC-T09-01a must still verify M4-03a. If the owner declines to move it forward (Q11), drop R2-02 and have settings retain prior values in its own table.

### 5.1 M2-05 — Supervisor
**Two separate responsibilities:** (a) the daemon reports its state and exits at the right time, and (b) an external process manages its lifecycle.

| # | Option | Advantages | Disadvantages |
|---|---|---|---|
| A | Use only launchd/systemd (`KeepAlive`, `Restart=`) | No additional code | launchd only distinguishes exit 0 from a code other than 0 (ADR-0004, `man launchd.plist` macOS 27.0). No crash-loop counter or health checks, unsuitable for dev, and failure states go undetected |
| B | `apps/supervisor` (crate `emza-supervisor`, already in the graph) parents the daemon, with launchd/systemd (M8) only keeping the supervisor alive | Applies exit-code rules, backoff, and breaker. Health via `emza-client`. Supports deterministic tests | Adds a binary. If the parent dies, the child is orphaned (see mechanism below) |
| C | Daemon monitors itself (watchdog thread) | One process | Cannot detect a whole-process hang. Violates "supervisor owns restart/update" (`system.md`) |

**Recommendation: B**, with daemon changes (R2-10, R2-11):
- **Health bypasses the inbox.** The additive `system.health` command reads atomics updated on each worker iteration: `phase`, `admitting`, `provider: up|down|unknown`, `queue_depth/capacity`, `last_tick_age_ms`, `schema_version`, `uptime_ms`. Routing through the command inbox (CALL_TIMEOUT 10 s) would make "busy" indistinguishable from "hung". Omit paths, environment, and run content. `Backend::health` **has no default implementation**. Every backend (including `MemoryBackend`) implements it explicitly, because a `starting` default would cause the supervisor to kill a healthy backend.
- **Minimum hang threshold.** The worker can legitimately block for up to 30 s in plugin-host `send` (idle/write timeout) plus SQLite's 5 s `busy_timeout`, so K × polling interval must exceed approximately 35 s (PROVISIONAL, remeasure). Health shares the socket with a 64-connection limit. A client with the same uid could occupy all 64 and make the supervisor think the daemon is hung. In R2-10, choose a reserved health slot or a separate health socket (ADR-0019).
- **Match failure states to the behavior reviewed in section 3:**
  - *Provider errors* (crash, timeout, `invalid_provider_event`, auth, quota) **fail the run without exiting the daemon**. The daemon counts consecutive errors, and health reports `provider=down` if the provider dies. This requires an `is_alive` accessor in `PluginHost` and a method on the provider port, so R2-11 extends to `crates/runtime`, `crates/plugin-host`, and `crates/application/src/provider.rs`. These are backend lane files, so wait for `BE`.
  - *Storage/invariant errors* (`admission_error` unrelated to the provider) trigger a flush, log (code only), `phase=draining`, and exit **70**.
  - If `provider=down` exceeds its deadline, the supervisor restarts the daemon using the same recovery path (restart + scan for `lost` + replay). If the provider fails deterministically, the `crash_loop` breaker stops and reports the failure as intended. Fix the missing `admission_error` check in `Wiring::start` as well. Defer in-process provider respawn to M3 (Q8).
- **Startup order.** The DB is currently opened and migrated before `bind`. To report `phase=starting` during a long migration, R2-11 reorders startup: DB lock (T16c) → `bind` → health `starting` → migrate + spawn provider → `ready`. This touches T16c #2 (DB lock, startup order), so coordinate with the backend lane. If the order stays unchanged, the supervisor must tolerate "connection refused" during a separate `starting` deadline, and the health case during migration must be dropped.
- **Exit-code contract in ADR-0019** (provisional number). Separate storage initialization from 70. Proposed mapping: DB open failure due to permissions/path → 73; newer/corrupt DB or missing migration step → 78 (no restart, because it cannot fix the problem); reserve 70 for invariant violations, accept loop errors, and wedges. Disk full (`SQLITE_FULL`) currently maps to non-retryable `E_STORAGE`, which wedges and restarts in a loop. R2-01 maps it to a separate retryable error, and the supervisor does not restart for disk full (a restart does not help). Code 75 in `sysexits.h` is `EX_TEMPFAIL`. The table uses it for "another instance is running, do not restart", so ADR-0019 records the deviation from ADR-0004.

**Restart policy by exit code (proposed, TL to finalize in ADR-0019, Q7):**
| Code | Cause | Supervisor |
|---|---|---|
| 0 | Clean shutdown (SIGTERM/INT/HUP) | No restart |
| 64, 69, 78 | Invalid arguments, missing HOME, or invalid config; after ADR-0019: newer/corrupt DB or missing migration step | No restart, report error |
| 73 | Cannot create/open socket or private DB (permissions, path) | No restart, report error |
| 75 | Another daemon is running (and the "DB lock held" code if T16c uses a separate code) | Do not restart or kill; report "another instance" |
| 70, 101, killed by signal (SIGKILL/SIGSEGV/SIGABRT) | Invariant violation, accept loop error, storage wedge, panic, crash | Restart with backoff + jitter, count crash loops, stop in `crash_loop` when over threshold |
| K health timeouts (minimum > 35 s) or prolonged `provider=down` | Hang / dead provider | SIGTERM, bounded wait, SIGKILL the process group, restart as after a crash |
| Disk full | Separate retryable `E_STORAGE` | No restart; report `degraded` |

**Child and orphan daemon cleanup (no verified mechanism yet, open issue):**
- The T05-F01 fix agreed in run 1 (`review.md`) puts the provider in a **separate process group** (`process_group(0)`). Consequently, `killpg` targeting the daemon's group **does not** reach the provider or its grandchildren if the daemon gets SIGKILL. The mock exits on stdin EOF, so the "no orphans" case will PASS without proving anything for a real provider in M3.
- Proposed approach (ADR-0019, Q7): (1) supervisor → daemon: inherited "lifeline" pipe from `std::io::pipe` (stable since Rust 1.87.0, returns `(PipeReader, PipeWriter)`, requires no new crate, works on macOS and Linux). The supervisor holds the write end, and the daemon (our code) uses a thread blocked on the read end and shuts down cleanly at EOF. The macOS-only alternative is kqueue via `nix` 0.28.0's `event` feature (feature exists, **API unread**, feature must be added to the `nix` pin). macOS lacks `PDEATHSIG`. **Neither mechanism's actual behavior has been verified**. (2) daemon → provider: daemon calls `killpg` on the provider group during shutdown (T05-F01). (3) Daemon killed by SIGKILL with a real provider that spawns grandchildren: **no verified approach yet**. Record PARTIAL/Unknown and defer to M3 (identify the group and creation time before signaling, never kill by a stale PID).
- The supervisor kills only the `Child` it holds (`Command::process_group(0)`, stable since Rust 1.64) via `nix` 0.28.0 `killpg` (`signal` feature already enabled, pulling in `process`). Adopting a pre-existing daemon is out of scope. On code 75, just report it.

**Backend lane dependencies:** T16c supplies exclusive DB locking (flock releases when the process dies, std `File::try_lock` stable since Rust 1.89, workspace uses 1.99.1) and the `lost` scan. The supervisor relies on both, so start after T16c merges. The exit code for an existing lock remains Unknown until T16c finalizes it. **Confirm with the backend lane:** the `lost` scan only updates `run.state` (T16c #3, no terminal event), while transport `pump` only removes a subscription when it sees a terminal event (`server.rs:399-404`). Does a client resuming a `lost` run wait forever? Add a case in T16c or R2-60.

### 5.2 M2-06 — Settings schema
| # | Option | Advantages | Disadvantages |
|---|---|---|---|
| A | Registry using Rust types (`SettingDecl`) in `crates/settings`, with a pure resolver. Values stored in `setting_value` through a port | Follows ADR-0011 #6, testable without I/O, and plugins declare settings in manifests without code | Requires custom type/range validation |
| B | JSON Schema (`jsonschema` crate 0.64.1) | Standard format for plugins/UI | Adds a large dependency and has no built-in representation for `merge`/`apply_mode`/`sensitivity`. Still requires a custom resolver |
| C | Flat env/TOML config without a registry yet | Quick | Fails `plugins-settings.md` requirements and has no effective settings inspector |

**Recommendation: A.** Key declarations contain `key` (namespace `<publisher>.<name>.<key>`, ADR-0015 #2), type and constraints (bool, ranged int, length-constrained string, enum), `default`, allowed `scopes`, `owner`, `apply_mode`, `sync`, `sensitivity`, `merge = override | intersect | union_deny`, and `lockable`. The resolver returns `{value, source scope, locked, reason, how to reset}` for the effective settings inspector. CI blocks `sensitivity = security|spend` keys declaring `merge = override` (follows from ADR-0011). Precedence is `Defaults < User < Vault < Project < TeamInstance < Membership < Thread < Task/Run`, with Device as a separate dimension.
- **Property test** the resolver with **exhaustive enumeration** (small domain: 8 scopes × 3 merge types) and a fixed-seed PRNG. No `proptest` dependency needed. Request `proptest` 1.12.0 as a dev-dependency only if arbitrary sets are needed for allowlists (Q12).
- **`apply_mode` in M2** actually implements only `instant`, `next_request`, and `next_run` (existing runtime). Declare and persist `session_restart`, `app_restart`, and `approval`, but mark them "not implemented" to reflect actual behavior.
- **Expanding permissions at any scope requires approval** (ADR-0011 #5). Since M2 does not implement `apply_mode=approval`, **reject** every `set` that broadens an `intersect` or spend value beyond its current value, at every scope.
- **Do not store secrets.** `sensitivity = secret` keys accept references only and reject values (`security.md`: secrets are referenced only).
- Only User/Thread scopes can use real data in M2 (`thread` exists). Accept and resolve Vault/Project/Team/Membership/Task, but real data arrives in M3/M4. Document this in the ADR and test with fixtures.

### 5.3 M2-07 — Vault ACL (requires Security approval)
| # | Option | Advantages | Disadvantages |
|---|---|---|---|
| A | **Pure ACL model + new vault tables**, with no `vault_id` on `grp`/`thread` yet | Leaves `ThreadRepository` and all v1 queries alone (backend lane), covers "scoped queries" for vault, and adds links in M3 once `project` exists | No thread↔vault link yet. The ADR must state that this is temporary |
| B | Link everything: add `vault_id`/`project_id` to `grp`/`thread` and change all queries | Complete model immediately | Expand migration touches all storage and wire, overlaps with backend/UI, and requires `project`, which does not exist yet (M3-04) |
| C | Document ACL only, without code yet | Low cost | Fails the "vault ACL" exit gate |

**Recommendation: A**, with ADR-0020 and Security approval before implementation (Q5).
- **Scope:** `vault_id` required. `project_id` and `thread_id` optional, with `thread_id` requiring `project_id`. Use a composite foreign key to prevent cross-vault document references (`persistence.md`).
- **ACL:** default deny. Actions: `read | search | list | create | update | grant`. Effective permissions are the intersection of present layers (M2 has only vault→project→thread and per-principal grants. Mark bot/node/tool layers "not implemented, deny when unknown" to prevent permission expansion). Revocation takes effect on the next action (reread grants each time, no cache). `update` uses optimistic `version` checks.
- **M2 principal:** define `Principal` in `application` (or `domain`) so settings, plugin-host, audit, and vault can share it. Other capabilities could not use it from `crates/vault` (F3). Vault has no wire access and thus no "connection" from which to get the principal. **Only the composition root constructs `Principal`** (local user or test principal). Document and test this constraint, which the type system cannot enforce. Peer uid binding (T08a) belongs to vault wire exposure (M6-04). Settings/package wire commands (R2-22, R2-44) take the actor from the connection and ignore the actor parameter (`protocol-events.md`). Bot/membership arrives in M4.
- **FTS5:** only `crates/storage` may issue `MATCH` (P14 finding, ADR-0005). The gateway composes the outer query: escape each token as a quoted string and filter scope with a JOIN on `rowid`, outside the `MATCH` expression. Reuse the 7 FTS5 syntax attack queries from P14 as mandatory cases. Tokenizer for Vietnamese diacritics: Unknown (untested in P14).
- **No wire access.** `vault.*` over wire/MCP belongs to M6-04. Limit the surface to an in-process API + tests to reduce the attack surface and avoid touching `crates/protocol`.
- **Actual boundary:** ACL cannot block a process holding an open DB handle. A process-based provider runs under the same uid as the daemon and owns the mode-0600 DB file through that uid. File permissions **cannot** block direct reads if the path can be guessed (the environment allowlist omits `HOME`, but the default path `~/.emza/emza.sqlite` is guessable). P13 PASS was based on WASM and does not apply to processes. ADR-0008 #1 requires a process plugin + OS sandbox, and sandboxing remains Unknown (P08). Vault isolation therefore relies on the gateway and on withholding DB handles/paths *granted* to plugins (ADR-0008 #3, xtask F7). Record "direct reads cannot be blocked without a sandbox" as a residual risk in ADR-0020, with no stronger isolation claims.

### 5.4 M2-08 — Package registry (full)
| # | Option | Advantages | Disadvantages |
|---|---|---|---|
| A | Registry in `plugin-host` (manifest + lifecycle), state persisted through `PackageRegistry` port (storage adapter), local-directory installs only | Follows ADR-0015 #4/#13 and F7 (plugin-host does not depend on storage). P13 proved the model | Expands `plugin-host`. Manifest parsing lives on the host side |
| B | New `registry` crate | Clear separation | Violates "no empty crates" and adds a graph node/edges |
| C | Flat configuration registry (list of paths in config) | Very low cost | No hashes, grants, lifecycle, or pins. Does not satisfy expanded M6-05 |

**Recommendation: A.**
- **`emza.toml` v1 manifest:** `id` as `<publisher>/<name>` (kebab-case), `version` (SemVer), `sdk` (compatibility range), `type`, `channels` (allowed channels, replacing hardcoded `"mock"` comparison), `entrypoint` (relative path, prohibit `..`, absolute paths, and symlinks escaping root), `capabilities`, `settings` (declaration schema, namespaced by `id`), `files` + SHA-256. Parse `signature` but **do not verify it** (M10-01).
- **Package-declared settings:** `plugin-host` only parses the manifest's `settings` block into its own struct. The **composition root** (`apps/server`) converts it to `crates/settings` declarations and registers them, because capability crates must not depend on each other (F3, ADR-0015 #9).
- **M2 package types:** only `provider` can run. Parse other declarative types then reject them with `type_unsupported`, accurately reflecting support.
- **Lifecycle:** `install` (stage in content-addressed directory, verify hash, atomically rename) → `enable/disable` → `uninstall`. "Installed ≠ authorized": installation alone does not allow execution, which requires a user capability grant. Updates increasing capability move to `pending_approval` without auto-enabling. "Assigned" (to bot/project) belongs to M4, outside run 2.
- **Quarantine:** consecutive provider errors above threshold move the package to `quarantined` without auto-enabling.
- **Uninstall preserves user data:** keep and mark package namespace settings as orphaned (`plugin-conventions.md`).
- **Daemon provider selection through the registry (transition):** `dev`/`test` channels select providers by package id. `stable` **keeps existing environment selection** (`EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM`) until signing/sandboxing exists (M3/M10). Otherwise stable would have no runnable provider (all M2 packages are unsigned, and Q6 defaults to rejecting them on stable). ADR-0015 #7's "mock only in dev/test" is a **build/profile gate and must stay strict**. Manifest `channels` is only a second condition (AND) because the manifest is unsigned. Reserve the `emza` publisher: load only from the binary-defined built-in directory, with no wire installation. Register the mock by **seeding during the dev build/startup** (xtask or a script writes the manifest + hash for the built-in directory), since cargo build changes the binary hash on every build. Do not use `package.install`. R2-44 covers this, the scripts setting `EMZA_PROVIDER=mock`/`EMZA_MOCK_*` (`scripts/e2e-slice.sh`, `dev-desktop.sh`, `daemon-sigterm-check.sh`), and `plugin-host/src/env.rs` (`EMZA_MOCK_SCENARIO` is in the production environment allowlist). ADR-0021 must define the package id ↔ `hello.provider` mapping (currently compared to the configured string, `wiring.rs:112`). This changes `apps/server/src/wiring.rs` (backend lane), so wait for the backend merge. The owner decides the transition (Q15).
- **Process packages are trusted as user-level code until sandboxing exists** (ADR-0008 #1, P08 Unknown). Wire installation via `package.install` implicates the "no plugin DB access" rule and ADR-0016 #4. In M2 allow installs only in `dev`/`test` (or for first-party publishers only). `stable` rejects them. Security approval required (Q6).
- **Wire installation:** `package.list | install{path} | enable | disable | uninstall`. Authority is the peer's matching uid. Client-selected paths are valid only in the local single-user model. Revisit the remote model (mTLS) in M5 and record this in ADR-0021.
- **Signatures:** M2 uses hashes for integrity only (per `security.md`: "signatures integrity not trust"). Q6 asks Security which channels may install unsigned packages locally.

### 5.5 New external dependencies
Checked the crates.io API on 2026-12-02. This planning round adds no crates. Each requires an `allow <crate>: <allowed users>` line in the `deps external` block of `dependency-graph.md` (xtask enforces only declared lines. A crate without a line is unrestricted, so declare an `allow` line to preserve boundaries). Each must also pass `cargo deny check` (MIT/Apache licenses are on the `deny.toml` allowlist).
| Crate | Purpose | Proposed version | License · MSRV | Current state | Required `deps external` line |
|---|---|---|---|---|---|
| `toml` | Parse `emza.toml` | **0.9.8** (used in P13, available in the dev machine's `~/.cargo/registry` cache). Latest 1.2.3+spec-1.1.0 (MIT OR Apache-2.0, MSRV 1.85, 2026-11-25) requires a network download | MIT OR Apache-2.0 | Not in the product `Cargo.lock` yet (only transitive `toml_datetime` 1.1.3 and `toml_edit`). `toml` 0.9.8 pulls `toml_datetime` 0.7.x, producing two versions (cargo-deny `multiple-versions = warn`, nonblocking) | `allow toml: plugin-host` |
| `semver` | SDK compatibility ranges, package SemVer | 1.0.28 | MIT OR Apache-2.0 · 1.68 | **Already in `Cargo.lock`** (transitive), add as direct dependency | `allow semver: plugin-host settings` |
| `sha2` | SHA-256 package integrity | 0.11.3 | MIT OR Apache-2.0 · 1.88 | In registry cache, absent from product `Cargo.lock`. Pulls `digest`, `cpufeatures`, `cfg-if`, and `digest`'s RustCrypto dependencies (complete list and each crate's license unverified: Unknown, let `cargo deny` decide) | `allow sha2: plugin-host` |
| `nix` | `killpg`/signal for supervisor | 0.28.0 (already pinned; latest 0.32.0, **do not bump**) | MIT · 1.69 | Already pinned with `signal` (pulls `process`). There is **no** `allow nix` line yet, although server already uses nix. xtask intersects all `allow` lines (any node using the crate outside the list fails), so the integrator must maintain **one consolidated line**: `allow nix: server transport plugin-host supervisor` (backend lane adds `plugin-host` and `transport` for T05-F01/T08a; R2-12 adds only `supervisor`) |
| `proptest` (optional) | Property test | 1.12.0, dev-dependency | MIT OR Apache-2.0 · 1.88 | Unneeded with exhaustive enumeration (5.2) | `allow proptest: settings` |
Crates considered **but unused**: `ed25519-dalek` 3.0.0 (package signing, deferred to M10-01), `jsonschema` 0.64.1 (5.2 option B), `fs2`/`fd-lock` (std `File::try_lock` suffices).
**Offline:** `ci-local.sh` defaults to offline. `toml` 1.x or `proptest` requires one run of `CARGO_NET_OFFLINE=false cargo fetch` to update `Cargo.lock` and the vendor cache. Version 0.9.8 + `semver` + `sha2` are cached and **expected** to work without network access (untested: Unknown).

### 5.6 M2-01b — Off-machine CI
The repo has no remote, and CI costs are unauthorized. Run 2 **plans and drafts files**. Creating a remote, runner, and branch protection is **BLOCKED-USER**.
| # | Option | Cost (checked `docs.github.com`, 2026-12-02) | Advantages | Disadvantages |
|---|---|---|---|---|
| A | GitHub Actions, GitHub-hosted runner | Free for public repos, private repos have plan-based allowances (e.g. Free $12/month, Team $18). macOS 3–4 cores $0.062/min, Linux 2 cores $0.006/min (approximately 10× from pricing table) | No machine maintenance. Branch protection blocks merges on failure | Requires a GitHub remote (none yet), macOS costs, macOS arm64 runner label **Unknown** (pricing page does not list it) |
| B | GitHub Actions + self-hosted runner on Mac mini | Free, does not count toward allowance | Runs on real hardware with Keychain/GUI session | Executing PR code on owned hardware poses a security risk. Owner must provide machine and permissions, with Security approval |
| C | Required local gate only (hook + record) | 0 | Available now without additional permissions | Cannot block merges elsewhere, is local only, and does not meet M2-01b as written |
| D | Alternative CI platform (GitLab…) | Unknown | | Remote host undecided (Q3) |

**Recommendation:** draft workflow A (leave disabled), implement C as a stopgap, and let the owner choose A or B (Q3). Workflow: `macos-ui` runs the exact `scripts/ci-local.sh` sequence on macOS. `linux-headless` runs fmt/check/clippy/test/architecture/deny on packages without Rune dependencies (`--exclude emza-desktop --exclude emza-design-system`, build feasibility **Unknown** due to Rune/winit/wgpu system libraries and different T08a/uid-peer APIs on macOS/Linux). `cargo deny` needs network access to RustSec. Cache by `Cargo.lock`.
**Check Linux feasibility locally, at no cost:** the dev machine has `/usr/local/bin/docker` and `/usr/local/bin/orb` (executables observed, daemon not verified, commercial OrbStack license **Unknown**, ask the owner before use). **Downloading a container image involves network egress and external code. Obtain owner authorization and Security approval (ADR-0016 #4) before downloading.** R2-51 runs `cargo check/test` in a Linux container to resolve the Unknown.
**Temporary gate (C):** `pre-merge-commit` hook + existing `pre-push` (`scripts/git-hooks/pre-push`), with the integrator saving `ci-local` logs to `evidence/` alongside the merge commit hash. Known limits: `pre-merge-commit` does not run on fast-forward merges or on conflicting merges followed by `git commit`. Use `merge.ff=false` and an additional `pre-push` check for shared branches. Document that independent CI is still required.

### 5.7 Exit gate evaluation
| # | Option | Advantages | Disadvantages |
|---|---|---|---|
| A | Automated harness in `tests/` + manual evaluation table in review | Reproducible, runs in `ci-local`, real failure injection (kill -9, corrupt DB) | More effort, some cases are slow |
| B | List existing individual tests only (T03, T07, T08b) | Low cost | Run 1 notes "no one has evaluated the gate yet". No cross-component failure cases or full query and queue coverage |

**Recommendation: A.** The harness has four directories per `repository-layout.md`: `tests/recovery/`, `tests/contract/`, `tests/security/`, `tests/queue/`. Gate slow cases (real kill -9, repeated restarts) behind an env flag, exclude them from default `ci-local`, and run and log them during exit gate evaluation. Run 2 owns `tests/` and leaves backend lane test files untouched.

## 6. Dependency graph

### 6.1 Task dependencies (see `break-task.md` for details)
```mermaid
flowchart TD
  OWN[R2-00 owner approval + entry criteria] --> ADR18[R2-01 schema conventions ADR + schema_step]
  OWN --> H10
  OWN --> Q5
  OWN --> ADR21
  OWN --> ST20
  OWN --> C53[R2-53 temporary local gate]
  BE --> M41
  BE --> C51
  BE --> V31
  C51 --> C52
  BE[(backend lane merge:<br/>T16c v2, DB lock, lost scan,<br/>T05-F01, T08a, T02-F02, T03-F01)] --> ADR18
  BE --> H10[R2-10 health contract]
  ADR18 --> AUD[R2-02 audit_event]
  ADR18 --> B03[R2-03 query and subscription limits]
  B03 --> G60

  H10 --> W11[R2-11 daemon: health + exit on wedge]
  W11 --> S12[R2-12 apps/supervisor]
  S12 --> S13[R2-13 supervisor evaluation tests]

  ADR11[ADR-0011 accepted] --> ST20[R2-20 pure crates/settings]
  ST20 --> ST21[R2-21 settings + port]
  AUD --> ST21
  ST21 --> ST22[R2-22 settings wire + daemon]

  Q5[R2-30 vault ADR + Security approval] --> V31[R2-31 pure crates/vault]
  V31 --> V32[R2-32 vault + FTS5 + port]
  AUD --> V32
  V32 --> V33[R2-33 vault security tests]

  ADR21[R2-40 ADR registry + manifest] --> M41[R2-41 manifest parse/validate]
  M41 --> M42[R2-42 package + port]
  AUD --> M42
  M42 --> M43[R2-43 lifecycle + staging]
  M43 --> M44[R2-44 daemon selects provider via registry + wire]
  W11 --> M44
  ST22 --> M44
  M44 --> M45[R2-45 registry security tests]

  C53 --> G61
  C50[R2-50 workflow] --> C51[R2-51 Linux headless]
  C50 --> C52[R2-52 remote/runner BLOCKED-USER]

  S13 --> G60[R2-60 harness exit gate]
  ST22 --> G60
  V33 --> G60
  M45 --> G60
  C51 --> G60
  G60 --> G61[R2-61 evaluate gate + close ADR-0016]
  C52 -. required for unconditional PASS .-> G61
```
Critical path: backend lane merge → R2-01 → R2-02 → (R2-21, R2-42, R2-32 in actual merge order, **sequentially** because they share `MIGRATIONS`) → R2-60 → R2-61. The integrator chooses the order at merge time (section 6.2), so the graph leaves the edges between the three migration tasks unspecified. The supervisor and CI chains do not use migrations and can run concurrently.

### 6.2 Migration numbering ledger
`migrate_to` requires consecutive steps (`find(version == cur + 1)`), all steps are in one `MIGRATIONS` array, and `migrate()` compares only the integer `user_version` without identifying the step. The numbers below reflect the **proposed order, with actual numbers assigned at merge** in merge order:
| Number | Task | Contents | Notes |
|---|---|---|---|
| v1 | run 1 (T03) | `grp thread message run run_event` | Released |
| v2 | **backend lane (T16c)** | `message.run_id TEXT NULL` + index; `create_run` and `append_message(User)` in the same transaction | Pending merge. If T16c changes its design, run 2 only needs the next number |
| v3 | R2-01 | `schema_step(version, name, applied_ms)` + populate names for v1 and v2 | From here, `migrate()` checks applied step names and rejects mismatches |
| v4 | R2-02 | `audit_event` + trigger append-only | |
| v5 | R2-21 | `setting_value` (scope_kind, scope_id, key, value_json, version, locked, updated_ms) | |
| v6 | R2-42 | `package`, `package_version`, `package_grant`, `package_pin` | |
| v7 | R2-32 | `vault`, `vault_doc`, `vault_acl`, FTS5 table `vault_doc_fts` | Last because vault requires Security approval, so it does not block registry (cut order in section 11) |
Rules: (1) A migration task merges only after the preceding number. **Assign numbers at merge**. The integrator must avoid renumbering once a dev/e2e DB has run the step. If renumbering is unavoidable, delete the dev DB (`schema_step` detects the mismatch as `E_SCHEMA_MISMATCH` instead of applying the wrong step silently). (2) Tests use `SCHEMA_VERSION` and relative numbers, avoiding literals. (3) Each step covers the `persistence.md` cases: fresh install, upgrade from preceding version and from v1, rollback, rejection of a newer DB, and an **interrupted step** (transaction rolls back, `user_version` unchanged). (4) Use `down` for dev/test only, because rolling back a populated table destroys data (`persistence.md`: no guarantee of a `down` migration when it loses data). Recover from a pre-migration DB backup (Q10). (5) R2-01 splits `MIGRATIONS` into one module per step on its first merge to reduce conflicts when adding steps. (6) **ADR-0018 requires one write connection**. `SettingsRepository`, `VaultRepository`, `PackageRegistry`, and `AuditLog` share the worker's `SqliteStore` (single authoritative writer, `persistence.md`) and open no separate connections. The settings + audit transaction uses the same `SqliteStore`.

### 6.3 Backend and UI lane dependencies
| Other lane | Run 2 needs | Blocked tasks | If incomplete |
|---|---|---|---|
| Backend T16c | v2 + `thread.history` ("Final contract 7") in `crates/protocol`, `transport/wire.rs`, `wiring` | R2-10, R2-22, R2-44 (all protocol and `wiring.rs` changes) | Work only in unshared areas: R2-20, R2-31, R2-41, R2-50, ADRs |
| Backend T16c | Exclusive DB lock + exit code; startup scan for `lost` | R2-11, R2-12, R2-13, G1 | Supervisor lacks the safeguards for a safe restart |
| Backend T05-F01 | Kill provider process group (`nix` feature) | R2-12 (shares `nix`), G1 (provider crash leaves no orphans) | Record PARTIAL for the gate |
| Backend T08a | Check peer uid | R2-44 (wire installation authority), R2-22 (wire command actor) | Expose no wire commands. Vault has no T08a dependency because it has no wire exposure (deferred to M6-04) |
| Backend T02-F02/T03-F01 | `validate()` on the server; DB file permissions in storage | R2-10 (validate new commands), R2-60 | |
| UI | None | — | Run 2 leaves `apps/desktop`, `crates/design-system`, and `crates/client` alone, except for a `system.health` client call if needed (notify UI lane) |
**Wire contract rules:** new commands (`system.health`, `settings.*`, `package.*`) are additive, with a separate module per group (`protocol/src/{health,settings,package}.rs`) and fixtures + round-trip tests in `crates/protocol/tests/fixtures`. Add them after the backend merge to avoid conflicts with `thread.history`.
**Merge:** owner decision (Batch 3). Proposed order: backend → run 2 (section 6.1) → UI, or UI and backend first, followed by run 2. Keep both sets of changes in `Cargo.toml`/`Cargo.lock`, regenerate the lockfile offline, and rerun `cargo deny check` and `cargo xtask check-architecture`.

## 7. Risks, failure modes, security
| # | Risk / failure mode | Impact | Mitigation | Task |
|---|---|---|---|---|
| R1 | Supervisor restart loop (crash loop) | CPU usage, obscured root error, log flooding | Bounded backoff + jitter, `crash_loop` breaker, non-restart codes (table 5.1) | R2-12, R2-13 |
| R2 | Health reports "alive" while the worker is hung, or "dead" while the worker is legitimately busy | Supervisor fails to restart or kills a healthy daemon | Use worker loop `last_tick_age_ms` directly, bypassing the inbox. Minimum hang threshold > 35 s (worker may block up to 30 s in `send` plus 5 s `busy_timeout`). Dedicated health slot/socket prevents a client with 64 connections from triggering a spurious kill | R2-10, R2-11 |
| R3 | Health appears "dead" during a long migration | Restart mid-migration | Reorder startup (bind first, `starting`) or tolerate "connection refused" within a separate `starting` deadline. Transactional migration protects the DB on restart (interruption test) | R2-11, R2-13 |
| R4 | Two daemons open the same DB | `lost` scan terminates the other daemon's active runs | Exclusive lock from T16c; supervisor does not restart on code 75 | R2-12 |
| R5 | Supervisor dies and daemon is orphaned; daemon gets SIGKILL and a real provider + its grandchildren are orphaned | Unsupervised execution; stray processes | Lifeline pipe or kqueue for supervisor→daemon (unverified). Real provider with grandchildren: PARTIAL/Unknown, address in M3 with T05-F01 (section 5.1) | R2-12, R2-13 |
| R6 | Kill wrong process (PID reuse) | Disrupt an unrelated process | `killpg` only the group the supervisor created and whose `Child` it still holds. Never kill by name or PID saved to a file | R2-12 |
| R7 | Cross-vault leak through FTS5 | Data disclosure from another vault (T08, High) | Only storage issues `MATCH`, escape tokens, filter scope with JOIN, reuse 7 attack queries from P14 + new cases | R2-32, R2-33 |
| R8 | ACL cache retains revoked permissions | Unauthorized action after revocation | Read grants on every action and test mid-operation revocation | R2-31, R2-33 |
| R9 | DB handle holder bypasses ACL | Vault protections ineffective | Give plugins no handle (F7 + env allowlist + test), document limit in ADR, sandbox Unknown (P08) | R2-33 |
| R10 | Malicious plugin using manifest: `entrypoint` with `../`, symlink, incorrect hash, hash mismatch after staging (TOCTOU) | Execution of code outside the package | Normalize paths, reject symlinks escaping the root, hash after copying into the content-addressed directory, and run from the hashed directory | R2-41, R2-43, R2-45 |
| R11 | Package update grants itself more privileges | Privilege escalation (T02) | `pending_approval`, no auto-enable, user is the approver | R2-43, R2-45 |
| R12 | Settings writes expose secrets in audit/logs | Credential leak | `sensitivity = secret` accepts refs only. Redact audit `before/after` | R2-20, R2-21 |
| R13 | Interrupted migration, corrupt DB, full disk | Data loss, restart loop | One transaction per step, test interruption mid-step, reject corrupt/newer DB with a non-restart code and **no automatic deletion**, map disk full to a separate retryable error to avoid a wedge (currently `SQLITE_FULL` → non-retryable `E_STORAGE`) | R2-01, R2-11, R2-60 |
| R14 | Migration numbers differ across existing dev/e2e DBs | Step skipped or misapplied silently (storage compares only integers) | R2-01 `schema_step(version, name, applied_ms)` rejects name mismatches (`E_SCHEMA_MISMATCH`). Assign numbers at merge, delete dev DB if renumbered | R2-01 |
| R15 | Rune/winit does not build on Linux | Linux job fails | Exclude the two UI packages, verify locally first (R2-51), record Unknown until results exist | R2-51 |
| R16 | Remote CI leaks secrets or exceeds budget | Credential leak, spending | No secrets in PR CI, self-hosted runner for trusted PRs only, enable only after owner authorization | R2-52 |
| R17 | Rework if T16c changes design (v2, lock, exit code) | Wasted effort | Start dependent tasks only after T16c merges | section 6.3 |
| R18 | Hardcoded provider returns through the registry | Violation of CLAUDE.md | Scan for `"mock"` in `apps/server`/`plugin-host`, allowing only fixtures. Read channels from manifest | R2-44 |
| R20 | Two error counters: registry quarantine and supervisor breaker | Breaker stops before quarantine can take effect, or daemon restart loses the count | Persist provider error count for quarantine (column in `package_version`/audit). Supervisor counts daemon crashes only | R2-43, R2-12 |
| R21 | Merge hook bypass (fast-forward, conflicting merge followed by `git commit`) | Temporary gate does not block | `merge.ff=false` or an additional `pre-push` check for shared branches. Document limit in README | R2-53 |
| R19 | `kill -9` test orphans processes on dev machine | Disk/CPU usage | Harness always cleans up (as in `e2e-slice.sh`), check `leftover=0` | R2-60 |
**Security checklist (Security):** (a) vault ACL: ADR-0020 before code, (b) registry hashes and permission expansion, (c) supervisor kills only its own groups, (d) wire commands accept caller-provided paths or principals only under the documented model, (e) redaction for `audit_event`/health/logs, (f) `cargo deny` and `secret-scan.sh` pass. Disable affected features for open Major findings involving secrets, egress, sandboxing, credentials, plugin↔DB, or authorization (ADR-0016 #4).

## 8. Per-task workflow (same as run 1)
- Blocking gate: `scripts/ci-local.sh` exit 0 (cargo-deny needs network access, so use `EMZA_CI_DENY=0` only offline and record `SKIPPED` instead of PASS), plus the task's own acceptance tests and negative cases in `test-checklist.md`.
- Each task changes only crates/modules in the "File scope" column. Notify the owner before editing elsewhere.
- Evidence: record command, exit code, test name, and changed files in run 2 `test-checklist.md` and `STATUS.md`. Add an independent review entry to `review.md` within 1 day (Dev-5 for backend, Security for security, DevOps for CI).
- For wire/schema/boundary changes, update `dependency-graph.md` (add only edges for that task) and the ADR in the same diff.

## 9. M2 exit gate — evaluation criteria
Sources: `milestones.md` (M2: "Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues"), "Engineering gates" (M2), `dependency-graph.md` §2.4–2.5 (`M2: M1 ADR-0004 ADR-0005 ADR-0008 ADR-0010 ADR-0011 ADR-0014 ADR-0015`), and ADR-0016 (#1 exit gate unchanged, #5, review due at M2 exit). "Present" means tests/evidence exist from run 1. No gate evaluation has been done yet.
| ID | Criteria | Required evidence | Current state | Task |
|---|---|---|---|---|
| G0a | M1 closed: each POC P01–P16 has a recorded result, with critical POCs following F10 | M1 closure record signed by PO (outside run 2) | M1 IN PROGRESS (`milestones.md`) | Outside run 2, entry criterion |
| G0b | ADR-0004/0005/0008/0010/0011/0014/0015 **accepted** on evidence from 1 machine (mock does not close an ADR) | Accepted status + referenced evidence per ADR. ADR-0010 answers "DB at-rest" (default A) | All 7 **proposed** | R2-00, R2-61 (update) |
| G0c | Review ADR-0016 and close or extend it | "Review" section in ADR-0016, owner decision | Review due at M2 exit | R2-61 |
| G0d | Run 1 tasks all DONE or BLOCKED with reasons. Explicit BLOCKED-USER exceptions (A-IME, VoiceOver) | Status table in run 1 `break-task.md` | Mostly SUBMITTED | Outside run 2 |
| G1 | **Restart:** after daemon kill -9/SIGTERM/health timeout, supervisor brings it back. Correctly mark unfinished runs `lost`. Client resumes without missing or duplicate events. Provider crash leaves daemon up. No orphans **with the provider runnable in M2 (mock, no grandchildren)**. The "real provider with grandchildren, daemon killed by SIGKILL" case **moves to the M3 gate** (document explicitly, owner acceptance required in Q7) and is outside M2 PASS criteria | `tests/recovery/`: kill scenario in each phase (queued, streaming, tool_running, interrupting, writing), R2-13 supervisor test, logs + exit code + `leftover=0` | Individual evidence: `e2e-slice.sh --real` 36 PASS (A2). No supervisor or `lost` yet (T16c), T05-F01 incomplete | R2-11…R2-13, R2-60 |
| G2 | **Replay:** exclusive `since_seq`, gapless from 1, future cursor rejected, page ≤ limit, byte-identical replay after restart | `store.rs` (`restart_replays_every_event_and_since_seq_is_exclusive`, `a_runs_log_is_gapless_and_starts_at_one`), `uds.rs` (`subscribe_with_cursor_*`), plus replay after every supervisor restart and when the DB contains a corrupt event | Mostly present (T03, T08a, A2) | R2-60 |
| G3 | **Migration:** fresh install, upgrade from each earlier version and from v1, rollback (dev), reject newer DB, cleanly roll back interrupted step, reject corrupt DB without deleting it | Migration suite covers every v1→vN step. Interrupt case (kill process mid-transaction) and truncated/garbage DB cases | v1 present: `new_and_reopened…`, `migration_rolls_back…`, `database_from_a_newer_build_is_refused_untouched`. No multi-step chain or interruption/corrupt DB cases yet | R2-02, R2-21, R2-32, R2-42, R2-60 |
| G4 | **UI-independent runtime:** server has no UI dependency, runs continue when UI/client dies, and daemon needs no window | `cargo tree -p emza-server` excludes `rune`/`emza-desktop`/`emza-design-system`, xtask F5 passes, e2e closes client mid-run, supervisor runs daemon without UI | Present: xtask F5, T07 (`orders_and_persists_events_without_any_subscriber`), T08b/A2 | R2-60 (dependency tree script) |
| G5 | **Scoped and bounded queries:** every repository/gateway query requires scope, with two-scope isolation cases. No unbounded queries (`LIMIT -1` or missing `LIMIT`). Raw FTS only in storage. Plugins *receive* no DB path (direct reads cannot be blocked without sandboxing: **Unknown**, residual risk in ADR-0020/0021) | Method → test inventory, cross-vault/thread/project cases, plugin cases (env allowlist, xtask F7), source scan with no unbounded queries | **Partial:** `queries_never_cross_group_or_thread_scope` (T03), xtask F7. Gaps: unbounded `list_threads`/`replay_run_events`/`list_messages`, `list_local_threads(None)`, `record_run_state`/`append_run_event` lock by run without thread scope | R2-32, R2-33, R2-60 |
| G6 | **Bounded queues:** each queue/buffer has a cap, with tested behavior at capacity | One overflow case per inventory row (section 10): explicit errors, no silent loss, bounded memory | Individual cases: `rejects_queue_overflow_before_writing…`, `oversized_frame…`, `unterminated_flood…`, `many_idle_clients…` | R2-60 |
| G7 | **Supervisor, settings, vault ACL, registry** are present and meet their own acceptance criteria | Per-task tests (see `test-checklist.md`) | Not present yet | R2-12, R2-20…22, R2-31…33, R2-41…45 |
| G8 | **M2 engineering gate** (`milestones.md`): scoped workspace skeleton, working fmt/check/clippy/test/architecture/security CI, migrations, and fake adapters | `ci-local.sh` exit 0 (with cargo-deny, kit-guard, check-graph + self-test). Fake adapter for each new port (M2 engineering gate). Remove crates without implementation tasks (address `tests/src_placeholder.txt`, ADR-0016 #5). Off-machine CI: **BLOCKED-USER** | `ci-local` exit 0 (399 tests, baseline); no off-machine CI yet | R2-50…R2-53, R2-60 |
| G9 | **Security:** no open Major findings affecting features, Security-approved vault ACL, no secrets in logs/audit/fixtures | Security review (R2-30, R2-33, R2-45), `secret-scan.sh` exit 0, log redaction scan | T05-F01 Minor in M2 (Major in M3); vault absent | R2-30, R2-33, R2-45 |
| G10 | **No hardcoded providers/models/roles/integrations** | String scan test + provider selection via registry | Hardcoded `provider == "mock"` | R2-44 |

**Verdict rules:** PASS requires complete evidence for G0…G10. **Unmet G0 → BLOCKED** (M1 not closed or ADRs not accepted: `ADR-0016` #1, `milestones.md` M2 "Depends on: M1", `dependency-graph.md` §2.4). Conditional PASS requires G0. **Conditional PASS** means G0 is met and only explicit BLOCKED-USER items remain (off-machine CI, run 1 A-IME/VoiceOver) or items **carried over to the M3 gate** with written owner acceptance (currently only SUP-09b: real provider with grandchildren). Each item requires a mitigation and target milestone. PARTIAL cannot become PASS. FAIL/BLOCKED if a security item (G9) or deterministic gate (local G8) is unmet. No item can be marked PASS without evidence (`CLAUDE.md`). A G0 `PASS` lies outside run 2's authority.

## 10. Queue and buffer inventory (input for G6)
Figures come from the baseline code. The "Behavior at capacity" column uses `needs confirmation` where the code review did not establish the behavior.
| Queue | Limit | Behavior at capacity | Existing tests |
|---|---|---|---|
| Concurrent UDS connections | 64 (`MAX_CONNECTIONS`) | Connection 65 receives a retryable `internal` error frame and closes (`server.rs:149-152, 184-190`) | `many_idle_clients_do_not_block_a_new_one` (no case at the limit yet) |
| JSON-lines frame | 64 KiB | Close connection with `frame_too_large` | `oversized_frame…`, `frame_of_exactly_64_kib…`, `unterminated_flood…` |
| Writes to slow clients | `WRITE_TIMEOUT` 5 s | Deadline expiry causes a write error and closes the connection (`server.rs:218, 257-258`) | None observed |
| Worker command inbox | 64 (`INBOX_SIZE`) | Retryable `queue_full`; after 10 s, `timeout` ("outcome may be unknown") | No direct overflow case observed |
| Run queue (includes active runs) | 32 | `queue_full` before the DB write | `rejects_queue_overflow_before_writing_and_dispatches_fifo` |
| Provider stdout lines | 64 lines, 64 KiB/line | Run fails and process is reaped | `oversized_stdout_frame_fails_active_run_and_reaps_child` |
| Commands sent to provider | 1-element channel, 64 KiB | `invalid_input` / reap on write timeout | `oversized_encoded_command…`, `provider_that_never_reads_stdin…` |
| Replay page | 256 | Pagination | `subscribe_with_cursor_*` |
| Thread list | 256 | `invalid_request` "select a smaller group" (`worker.rs:136-141`) | No case observed |
| Run text | 48 KiB after escaping; DB body 1 MiB, payload 64 KiB, title 512 B | `invalid_request` | `start_limit_counts_json_escaped_bytes_and_says_why`, `invalid_input_and_unknown_parents_are_refused` |
| Subscriptions per connection (`subs`) | **Unbounded** (`server.rs:223, 329, 372`). A subscription to a finished run with `since_seq = last` is never removed and polls every 10 ms. `queue_full` during `pump` cancels the subscription | No limit or cleanup | None observed |
| `list_threads`, `replay_run_events` (trait), `list_messages` | **Unbounded** (`LIMIT -1` / no `LIMIT`) | Violates `persistence.md`. T16c `thread.history` may use this path | None observed |
| **New in run 2** | | | |
| Supervisor restart queue | 1 (one daemon) + breaker | `crash_loop`, stop | R2-13 |
| Health | Immediate response, no queue | — | R2-11 |
| Dev-7 settings / vault search / package list / audit | Configured maximum (PROVISIONAL), tie-break `(created_ms, id)` | Paginate, reject requests that exceed limit | R2-21, R2-32, R2-42, R2-02 |

## 11. Estimates (relative sizes only, no schedule; git-delivery prohibits invented deadlines)
S = one slice: one crate/primary file, a few hundred lines plus tests. M = one full crate or migration + port + adapter. L = multiple crates or a system test with failure injection.
| Workstream | Task | Size |
|---|---|---|
| Foundation | R2-00 S · R2-01 M · R2-02 M · R2-03 M | S+3M |
| Supervisor | R2-10 M · R2-11 L · R2-12 L · R2-13 M | 2M+2L |
| Settings | R2-20 M · R2-21 M · R2-22 M | 3×M |
| Vault | R2-30 S · R2-31 L · R2-32 L · R2-33 M | S+2L+M |
| Registry | R2-40 S · R2-41 M · R2-42 M · R2-43 L · R2-44 M · R2-45 M | S+4M+L |
| CI | R2-50 S · R2-51 M · R2-52 BLOCKED-USER · R2-53 S | S+M+S |
| Gate | R2-60 L · R2-61 S | L+S |
Total 27 tasks: 6 L (5 in feature workstreams + harness), 14 M, 6 S, 1 BLOCKED-USER. The largest schedule risks are Security approval for vault and waiting for the backend merge, independent of the amount of code. If scope must be cut, keep supervisor + harness + settings first (most of G1–G6), followed by registry, then vault ACL. **Start the ADR immediately** because approval takes time.

## 12. Open questions
| # | Question | Decision maker | Default without an answer | Blocks |
|---|---|---|---|---|
| Q1 | Approve this plan, priority order, and what to cut if time is short (section 11)? | Owner | Follow section 11 | R2-00 |
| Q2 | Accept ADR-0004/0005/0008/0010/0011/0014/0015 based on evidence from 1 machine? ADR-0010: is DB encryption at rest needed now? | Owner (TL drafts) | 0010 keeps default A | G0b; ADR-0011 blocks R2-20 |
| Q3 | Remote CI: which repo host (GitHub/GitLab/other), public or private, maximum authorized spend, and can we use a self-hosted Mac mini runner? Who creates the remote? | Owner | Take no action beyond temporary gate C | R2-52 (BLOCKED-USER) |
| Q4 | Finalize ADR-0018 option A (keep rusqlite + `user_version` + singular tables, an exception to `persistence.md`)? | TL | A | R2-01 |
| Q5 | **Vault ACL model** — Security approval for (a) M2 principal scope (local user + test principal only), (b) default deny + deny overrides allow?, (c) option A (separate tables) or B (link `grp`/`thread`), (d) `audit_event` contents for allow/deny, (e) FTS leak prevention (snippets, ranking), (f) tokenizer for Vietnamese diacritics | Security + TL | Option A, default deny, deny overrides | R2-30 → entire vault workstream |
| Q6 | May unsigned packages be installed locally, and on which channels? Approve `pending_approval` for updates that increase permissions. Process packages are trusted as user-level code until sandboxing exists. Limit `package.install` to dev/test (or first-party publishers only) in M2? | Security + TL | Dev/test only; stable rejects until M10-01 | R2-40, R2-43 |
| Q7 | Supervisor: exit code table (5.1) and ADR-0019, backoff/breaker thresholds (PROVISIONAL), cleanup on supervisor/daemon death (lifeline pipe, kqueue, or accept PARTIAL until M3), dedicated health slot/socket | TL (Dev-1/DevOps propose) | Follow table 5.1, no adoption, provider with grandchildren = PARTIAL | R2-10, R2-12 |
| Q8 | On provider errors, fail run + `provider=down` + supervisor restart after deadline (proposed). On storage/invariant errors, daemon exits 70. Defer in-process provider respawn to M3? | TL | As proposed | R2-11 |
| Q9 | Add `apps/cli` in run 2 to install packages and read settings/health? | Owner | No; use examples in `crates/client/examples` | R2-22, R2-44 (how to generate evidence) |
| Q10 | `down` migration and pre-migration DB backup policy | Owner + TL | `down` for dev/test only; use Online Backup API (proven in P14) before each step on a populated DB | R2-01 |
| Q11 | Move the minimal `audit_event` table from M4-03a to M2? | TL + Security | Yes | R2-02 |
| Q12 | `toml` 0.9.8 (verified in P13, offline) or 1.2.3 (latest, needs network)? Allow `proptest` as a dev-dependency? | TL | 0.9.8; no `proptest` | R2-41, R2-20 |
| Q13 | OrbStack/Docker license for commercial use, authorization to download a Linux container image (egress + external code), and whether Linux headless is required for M2 exit or only "best effort" | Owner + Security (image download) | No download; R2-51 = BLOCKED-USER; Linux required by `M2-01b` | R2-51 |
| Q14 | Merge order for the three lanes (UI, backend, run 2 docs) and who integrates | Owner | Backend first, run 2 next, UI last | R2-00 |
| Q15 | Provider selection transition: `stable` keeps env selection until M3/M10, dev/test uses registry, seed first-party packages from built-in directory, reserve `emza` publisher, keep "mock only in dev/test" build/profile gate (manifest is only an AND condition) | Owner + TL | As proposed | R2-44 |

## 13. Sources checked and remaining unknowns
**Checked (2026-12-02):**
- crates.io API: `toml` 1.2.3+spec-1.1.0 (MIT OR Apache-2.0, MSRV 1.85, 2026-11-25); `semver` 1.0.28 (MIT OR Apache-2.0, 1.68); `sha2` 0.11.3 (MIT OR Apache-2.0, 1.88, deps `cfg-if`, `cpufeatures`, `digest`); `nix` 0.28.0 (MIT, 1.69, feature `signal = [process]`, includes `fs`, `user`, `socket`), latest 0.32.0; `proptest` 1.12.0 (MIT OR Apache-2.0, 1.88); `ed25519-dalek` 3.0.0; `jsonschema` 0.64.1; `rusqlite` 0.43.0 (matches pin).
- `doc.rust-lang.org/std/fs/struct.File.html`: `File::try_lock`/`lock`/`unlock` stable since 1.89.0. Unix uses `flock(LOCK_EX|LOCK_NB)`. Lock releases when all descriptors close and returns `TryLockError::WouldBlock` if held. Locking may be advisory or mandatory.
- `doc.rust-lang.org/std/io/fn.pipe.html`: `std::io::pipe` stable since 1.87.0.
- crates.io `nix` 0.28.0: has features `event` (empty), `fs`, `signal = [process]`, and `socket`.
- `doc.rust-lang.org/std/os/unix/process/trait.CommandExt.html`: `process_group(0)` stable since 1.64.0, creates a new process group.
- `docs.github.com` (about billing for GitHub Actions): GitHub-hosted runners are free for public repos, with plan-based limits in dollars. macOS 3–4 cores $0.062/min, Linux 2 cores $0.006/min. Self-hosted runners are free and do not count toward allowances (per current pricing page, self-hosted policy for private repos not independently verified: Unknown).
- Baseline code `d99be2c` (reviewed, not run): `apps/server`, `crates/{storage,runtime,plugin-host,transport,application,domain}`.
- Documentation: `docs/architecture/*`, `docs/engineering/*`, ADR-0004/0008/0010/0011/0015/0016, `docs/poc/results/{P13,P14}.md`, `docs/delivery/runs/M2/*`.

**Unknown (no claims):** GitHub macOS arm64 runner label, whether Rune/winit/wgpu build on Linux, whether the `docker`/OrbStack daemon runs and its license, orphan daemon handling after supervisor death on macOS, exit code when the DB lock is held (T16c to decide), behavior at capacity for UDS connections and slow-client writes (section 10), SQLite version with `bundled`, FTS5 tokenizer for Vietnamese diacritics, headless Keychain (outside run 2), plugin sandbox (P08, unverified), and all backoff/breaker/page thresholds (PROVISIONAL until measured).
