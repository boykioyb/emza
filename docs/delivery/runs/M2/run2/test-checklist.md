# M2 — Test checklist (run 2: outstanding exit-gate criteria)

Status: **partially evidenced** (2026-12-04). This file lists test cases against the acceptance criteria in [break-task.md](break-task.md) and criteria G0–G10 in section 9 of [plan.md](plan.md). Rows marked PASS below were verified on `main`; rows left NOT RUN still need implementation or gate-time execution.

Evidence commands run on 2026-12-04: `LIBRARY_PATH=target/syslib cargo test -p emza-storage --locked` exit 0; `LIBRARY_PATH=target/syslib cargo test -p emza-protocol --test settings --locked` exit 0 (8 passed); `LIBRARY_PATH=target/syslib cargo test -p emza-vault --locked` exit 0 (7 passed).

- Valid statuses: NOT RUN / PASS / PARTIAL / FAIL / BLOCKED / BLOCKED-USER / PROVISIONAL. Record PASS only with a command and exit code.
- **Case types:** `A` = acceptance (normal path). `P` = fault case (mid-operation restart, corrupted DB, incorrect permissions, full queue, malicious input).
- **Blocking:** Section A (deterministic gates), all `P` cases for security tasks, and the Security section. **Non-blocking:** the "Follow-up QA" column (ADR-0016 #3).
- Numbers in parentheses, such as `(64)`, are PROVISIONAL thresholds defined in tested configuration. They are not commitments.
- Slow cases (real kill -9, repeated restarts) run with `EMZA_GATE_SLOW=1` at gate evaluation and are excluded from the default `ci-local`.
- Tests use `SCHEMA_VERSION` and relative values in place of hardcoded migration numbers.

## A. Deterministic gates (`scripts/ci-local.sh`, rerun for each task)
| Gate | Command | Expected | Status | Evidence |
|---|---|---|---|---|
| fmt, check, clippy, test, doctest | as in [run 1](../test-checklist.md), section A | 0 | NOT RUN | |
| check-architecture + self-test | `cargo xtask check-architecture` / `--inject supervisor:storage` | 0 / 1 | NOT RUN (R2-12) | |
| kit-guard, check-graph | as in run 1 | 0 | NOT RUN | |
| cargo-deny | `cargo deny check` (requires network access to RustSec) | 0 | NOT RUN: new crate (R2-41). `SKIPPED` when offline, with no PASS recorded | |
| CI parity | `scripts/check-ci-parity.sh` | 0 | NOT RUN (R2-50) | |
| Exit gate | `EMZA_GATE_SLOW=1 scripts/exit-gate-m2.sh` | 0 | NOT RUN (R2-60) | |
| secret-scan | `scripts/secret-scan.sh` | 0 | NOT RUN | |
| Trailer | `git log --format='%(trailers:key=Co-Authored-By)' <base>..HEAD` | empty | NOT RUN | |

## B. Foundation — migration and audit (R2-01, R2-02)
| ID | Task | Type | Test case → expected | Command / test | Status | Follow-up QA |
|---|---|---|---|---|---|---|
| MIG-01 | R2-01 | A | New DB → `user_version = SCHEMA_VERSION`. Reopen → same version | `cargo test -p emza-storage` | PASS | Dev-5 |
| MIG-02 | R2-01 | A | Upgrade from the immediately preceding version to each step N (v1→v2→…→vN) → old data is preserved and new tables are empty | same as above | PASS | Dev-5 |
| MIG-03 | R2-01 | A | Upgrade directly from v1 to vN in a single open | same as above | PASS | Dev-5 |
| MIG-04 | R2-01 | A | Roll back one step at a time (dev/test). For steps that contain data, record the data-loss warning in the test | same as above | PASS | Dev-5 |
| MIG-05 | R2-01 | P | DB created by a **newer** version → rejected, file untouched (hash before/after) | `database_from_a_newer_build_is_refused_untouched` (extend to vN) | PASS | Dev-5 |
| MIG-06 | R2-01 | P | Kill the process mid-migration transaction → on reopen, the old `user_version` and schema are intact, and upgrade can be retried | test killing the child process during `execute_batch` | NOT RUN | Dev-5 |
| MIG-07 | R2-01 | P | Corrupt DB file (truncated, garbage written, invalid header) → reject with a safe error (no paths/SQL) and **preserve the original file intact** | corrupt DB test | NOT RUN | Dev-5, Security |
| MIG-08 | R2-01 | P | DB fills during a write (small `PRAGMA max_page_count`) → distinct **retryable** `E_STORAGE` for the currently non-retryable `SQLITE_FULL` case, with no partial write. Running out of disk does not wedge the daemon | `disk_full_is_retryable` | NOT RUN | Dev-5 |
| MIG-09 | R2-01 | P | Incorrect permissions (0644 on the DB file or 0755 on its directory) → daemon rejects (already implemented in `private_db_path`). Direct opens through storage are also blocked after T03-F01 | `cargo test -p emza-server` + storage | NOT RUN (T03-F01 belongs to the backend track) | Security |
| MIG-10 | R2-01 | A | A pre-migration DB backup (Online Backup API) can be created and opened when the migration step contains data | backup test | NOT RUN | Dev-5 |
| MIG-11 | R2-01 | P | `schema_step` name mismatch (dev DB ran v5=settings, current array says v5=package) → reject with `E_SCHEMA_MISMATCH`, apply no steps, leave file unchanged | `schema_step_mismatch_is_refused` | PASS | Dev-5, Security |
| MIG-12 | R2-01 | A | `schema_step` backfills names for v1 and v2 on upgrade to v3. A newly created DB contains all rows | test | PASS | Dev-5 |
| AUD-01 | R2-02 | A | `append` then `list_page` by scope → correct `(at_ms,id)` order and all fields | `cargo test -p emza-storage` | NOT RUN | Dev-5 |
| AUD-02 | R2-02 | P | `UPDATE`/`DELETE` on `audit_event` → trigger aborts (test at the SQL layer) | `audit_rejects_update_and_delete` | NOT RUN | Security |
| AUD-03 | R2-02 | P | `list_page` with a missing or empty scope → error. Neither scope can see the other's rows | `audit_list_requires_scope_and_caps_page` | NOT RUN | Security |
| AUD-04 | R2-02 | P | Payload > 16 KiB or containing a secret pattern → reject without writing | `audit_payload_over_limit_refused` | NOT RUN | Security |
| AUD-05 | R2-02 | P | Dev-7 exceeds the cap → results capped at the exact limit with a next-page cursor | as in AUD-03 | NOT RUN | Dev-5 |

## B2. Entry criteria and query caps (R2-00, R2-03)
| ID | Task | Type | Test case → expected | Command / test | Status | Follow-up QA |
|---|---|---|---|---|---|---|
| ENT-01 | R2-00 | A | Recorded answers to Q1–Q4, Q14. Starting commit recorded. `ci-local` exit 0 on the merged tree. T16c has been merged and the next migration number is confirmed | minutes + log | NOT RUN | PO |
| BND-01 | R2-03 | P | Scan `crates/storage` source: no remaining `LIMIT -1` or read queries without `LIMIT` | scan test | NOT RUN | Dev-5 |
| BND-02 | R2-03 | P | `list_threads`/`list_messages`/`replay_run_events` with data beyond the cap → return a capped page with a cursor and avoid reading all results | `list_calls_are_capped` | NOT RUN | Dev-5 |
| BND-03 | R2-03 | P | Subscribe to a finished run with `since_seq = last` → deliver any remaining events and remove the subscription, ending the 10 ms polling loop | `finished_run_subscription_is_dropped` | NOT RUN | Dev-5 |
| BND-04 | R2-03 | P | Exceed the subscription cap per connection → clear error, with no effect on other connections | `subs_per_connection_are_capped` | NOT RUN | Dev-5 |
| BND-05 | R2-03 | P | `queue_full` during `pump` → notify the client without silently canceling the subscription | `pump_overflow_is_reported` | NOT RUN | Dev-5 |
| BND-06 | R2-03 | P | `list_local_threads(None)` is inaccessible through client-controlled paths or enforces a cap | test | NOT RUN | Security |

## C. Supervisor (R2-10…R2-13, M2-05)
| ID | Task | Type | Test case → expected | Command / test | Status | Follow-up QA |
|---|---|---|---|---|---|---|
| HLT-01 | R2-10 | A | Round-trip `system.health` fixture. Unknown fields do not prevent decoding. Reply ≤ 1 KiB | `cargo test -p emza-protocol` | NOT RUN | Dev-5 |
| HLT-02 | R2-10 | P | Reply contains no DB path, environment variables, or run text (canary scan) | scan test | NOT RUN | Security |
| HLT-03 | R2-10 | P | `Backend::health` has no default implementation (missing implementations fail compilation). `MemoryBackend` implements it explicitly. Health still responds when all 64 ordinary connections are in use (dedicated slot/socket) | `cargo test -p emza-transport` | NOT RUN | Dev-5 |
| HLT-04 | R2-11 | A | Health responds while the worker is busy. `last_tick_age_ms` increases while the worker is blocked | `health_answers_while_worker_is_busy` | NOT RUN | Dev-5 |
| HLT-05 | R2-11 | P | Non-retryable storage error while writing (e.g. corrupt/locked DB) → `admitting=false`, then the daemon **exits 70**. Log contains only the error code | `storage_wedge_exits_70_after_reporting_it` | NOT RUN | Dev-5 |
| HLT-06 | R2-11 | P | After `admission_error`, reject `run.start` explicitly so it **cannot stay** `Queued` indefinitely (regression test for the existing gap) | `start_is_refused_after_admission_error` | NOT RUN | Dev-5 |
| HLT-07 | R2-11 | A | Long migration: socket is already bound, health reports `phase=starting` and then `ready`. SIGTERM → `draining`, then exit 0 | wiring test | NOT RUN | Dev-5 |
| HLT-08 | R2-10 | P | Server-side `validate()` rejects a malformed `system.health` command (T02-F02) | `cargo test -p emza-transport` | NOT RUN | Dev-5 |
| HLT-09 | R2-11 | P | Provider crashes: run fails (`provider_failed`), daemon **stays up**, and health reports `provider=down`. The next run is accepted and then fails explicitly instead of remaining `Queued` indefinitely | `provider_crash_fails_run_without_exiting` | NOT RUN | Dev-5 |
| HLT-10 | R2-11 | P | Provider sends one invalid event (`invalid_provider_event`) → run fails. Daemon **stays up** and leaves `admission_error` unset | `invalid_provider_event_fails_run_without_exiting` | NOT RUN | Dev-5 |
| HLT-11 | R2-11 | P | DB created by a newer version or corrupt on startup → exit **78**, file intact and retained. Incorrect permissions → exit **73** | `schema_newer_exits_78` | NOT RUN | Security |
| SUP-01 | R2-13 | A | Daemon exits 0 → supervisor exits 0 without restarting it | `scripts/supervisor-check.sh`, `cargo test -p emza-supervisor` | NOT RUN | Dev-5 |
| SUP-02 | R2-13 | P | Exit 64 / 69 / 78 (including newer/corrupt DB per ADR-0019) → report a clear error without restarting or entering a deterministic crash loop | same as above | NOT RUN | Dev-5 |
| SUP-03 | R2-13 | P | Exit 73 due to **incorrect permissions** (0755 on DB directory, socket cannot be created) → no restart or loop | same as above | NOT RUN | Security |
| SUP-04 | R2-13 | P | Exit 75: second daemon on the same socket/DB → do not restart and **do not kill** the first daemon. Its active run is unaffected | same as above (depends on T16c) | NOT RUN | Dev-5 |
| SUP-05 | R2-13 | P | Exit 70 (wedge) → restart with backoff + jitter. Incomplete run becomes `lost`. Client resumes at the correct cursor | same as above | NOT RUN | Dev-5 |
| SUP-06 | R2-13 | P | **Mid-run kill -9** in each run phase (`queued`, `streaming`, `tool_running`, `interrupting`, and while writing an event) → daemon restarts, events are neither lost nor duplicated, final state is correct, and replay is byte-identical | `EMZA_GATE_SLOW=1` | NOT RUN | Dev-5 |
| SUP-07 | R2-13 | P | Exit 101 (simulated panic via helper) and termination by signal → restart and count the crash | same as above | NOT RUN | Dev-5 |
| SUP-08 | R2-13 | P | Crash loop: N crashes within the window → `crash_loop` and supervisor stops with a code other than 0. Count blocked spawn attempts (no busy loop) | same as above | NOT RUN | Dev-5 |
| SUP-09 | R2-13 | P | Daemon receives `SIGSTOP` (hangs): K failed health checks (K × poll interval > 35 s) → SIGTERM → timeout → SIGKILL the **daemon group** → restart. With the mock, no provider child is orphaned | same as above | NOT RUN | Security |
| SUP-09b | R2-13 | P | Daemon receives SIGKILL while the provider has a **grandchild process** (`sleep 300`). Record whether the grandchild survives. T05-F01 puts the provider in a separate process group, so `killpg` on the daemon group does not reach it. The expected result is **PARTIAL**, **carried forward to the M3 gate** (requires owner acceptance, Q7). A mock exiting on stdin EOF cannot justify PASS. This does not block a conditional M2 PASS if documented as specified | same as above | NOT RUN (expected PARTIAL, carried forward to M3) | Security |
| SUP-10 | R2-13 | P | Extended `starting` within its separate deadline → **no premature restart**. Past the `starting` deadline → treat as hung. Health still responds when all 64 ordinary connections are in use | same as above | NOT RUN | Dev-5 |
| SUP-11 | R2-13 | A | SIGTERM to supervisor → daemon shuts down cleanly (exit 0), socket is cleaned up, and supervisor exits 0 | same as above | NOT RUN | Dev-5 |
| SUP-12 | R2-13 | P | Supervisor receives kill -9 → orphaned daemon remains running (record behavior). New supervisor observes exit 75 and reports it without killing the daemon | same as above | NOT RUN | Security |
| SUP-13 | R2-13 | P | Supervisor/daemon logs contain no environment variables, user paths, or run text. Secret canary does not appear | log scan | NOT RUN | Security |
| SUP-14 | R2-13 | P | An unrelated process with the same binary name survives (same-name canary). Kill targets only the group created by the supervisor | same as above | NOT RUN | Security |
| SUP-15 | R2-12 | P | Invalid configuration (daemon path missing or non-executable) → clear error without repeated spawn attempts | `cargo test -p emza-supervisor` | NOT RUN | Dev-5 |
| SUP-16 | R2-13 | P | Disk full → daemon reports `degraded`. The supervisor **does not restart** because a restart would not help. No restart loop | same as above | NOT RUN | Dev-5 |
| SUP-17 | R2-13 | P | Provider stays `down` while the daemon is still up → supervisor restarts after the deadline. Deterministic provider failure → the `crash_loop` breaker stops and reports it | same as above | NOT RUN | Dev-5 |

## D. Settings (R2-20…R2-22, M2-06)
| ID | Task | Type | Test case → expected | Command / test | Status | Follow-up QA |
|---|---|---|---|---|---|---|
| SET-01 | R2-20 | A | Precedence order `Defaults<User<Vault<Project<TeamInstance<Membership<Thread<Task/Run` for `merge=override` | `override_order_matches_adr_0011` (exhaustive over 2^8 scope sets) | NOT RUN | Dev-5 |
| SET-02 | R2-20 | A | Team and Membership conflict → Membership wins | same as above | NOT RUN | Dev-5 |
| SET-03 | R2-20 | A | `intersect`: result is never broader than any configured scope | `intersect_is_never_wider_than_any_scope` | NOT RUN | Security |
| SET-04 | R2-20 | A | `union_deny` is the union of the deny lists | resolver test | NOT RUN | Dev-5 |
| SET-05 | R2-20 | A | Higher scope is `locked` → lower scope cannot override. Lock **takes effect on the next read**. Inspector gives the source, reason, and reset instructions | `lock_always_wins` | NOT RUN | Dev-5 |
| SET-06 | R2-20 | P | Declaring `sensitivity=security\|spend` with `merge=override` is rejected at registration | declaration test | NOT RUN | Security |
| SET-07 | R2-20 | P | A `sensitivity=secret` key rejects values and accepts only refs | `secret_key_rejects_values` | NOT RUN | Security |
| SET-08 | R2-20 | P | Wrong key namespace, wrong type, out-of-range or overlong value → reject with a safe error | validation test | NOT RUN | Dev-5 |
| SET-09 | R2-20 | A | Device dimension applies only to `scope=device` keys and stays outside the precedence chain | resolver test | NOT RUN | Dev-5 |
| SET-10 | R2-21 | P | `set` with stale `expected_version` → `E_STALE_VERSION`, value unchanged | `cargo test -p emza-storage` | NOT RUN | Dev-5 |
| SET-11 | R2-21 | P | Two scopes with the same key cannot see each other's data. Reject calls with no scope | scope test | NOT RUN | Security |
| SET-12 | R2-21 | P | `audit_event` has redacted before/after values. Secret canary does not appear in the DB or logs | scan | NOT RUN | Security |
| SET-13 | R2-21 | P | Kill the process mid-`set` transaction → the old value remains and there is no orphaned audit row | process kill test | NOT RUN | Dev-5 |
| SET-14 | R2-22 | A | Wire round-trip fixture. Unknown fields do not prevent decoding | `cargo test -p emza-protocol` | PASS | Dev-5 |
| SET-15 | R2-22 | P | A `set` that expands permissions or spend in **any** scope (`approval` is not implemented yet) → deny and audit the denial. Ignore the actor parameter and use the connection's actor | `cargo test -p emza-settings` | NOT RUN | Security |
| SET-16 | R2-22 | A | `next_request`: when a value changes, open requests keep their snapshot and new requests see the new value. `instant` sees it immediately (same pattern as P13) | service test | NOT RUN | Dev-5 |
| SET-17 | R2-22 | P | Unsupported `apply_mode` (`session_restart`, `app_restart`, `approval`) → can be saved, but report `not_applied` and make no claim it took effect | service test | NOT RUN | Dev-5 |
| SET-18 | R2-22 | P | Command mailbox full → retryable `queue_full`. Lists beyond the cap are truncated or refused | wiring test | NOT RUN | Dev-5 |
| SET-19 | R2-21 | A | Rollback: write the `before` value read from `audit_event` → restores the old value, increments the version, and adds an audit row | `cargo test -p emza-storage` | NOT RUN | Dev-5 |

## E. Vault ACL (R2-30…R2-33, M2-07) — Security approval
| ID | Task | Type | Test case → expected | Command / test | Status | Follow-up QA |
|---|---|---|---|---|---|---|
| VAU-01 | R2-31 | A | No grant → deny all actions (default deny) | `default_deny_without_grant` | PASS | Security |
| VAU-02 | R2-31 | A | Deny takes precedence over allow for the same object | `deny_beats_allow` | PASS | Security |
| VAU-03 | R2-31 | P | Revoke grant between two actions → the next action is denied (no cache) | `revoke_applies_to_next_action` | NOT RUN | Security |
| VAU-04 | R2-31 | P | Unimplemented policy layer (bot/node/tool) → deny by default | `unknown_layer_fails_closed` | PASS | Security |
| VAU-05 | R2-31 | P | `update` with a stale `version` → conflict, no overwrite | `stale_version_update_is_conflict` | NOT RUN | Dev-5 |
| VAU-06 | R2-31 | P | Document and test that the composition root constructs the `Principal` and the gateway API rejects free-form actor strings in action parameters. (This cannot be enforced at the type level. Binding the peer UID belongs to M6-04) | API test | NOT RUN | Security |
| VAU-07 | R2-32 | P | Write a `vault_doc` referencing another vault's `project_id` → blocked by the composite foreign key | `fts_rejects_cross_vault_reference` | NOT RUN | Security |
| VAU-08 | R2-32 | P | `thread_id` with no `project_id` → rejected by CHECK | schema test | NOT RUN | Dev-5 |
| VAU-09 | R2-32 | A | Search in vault A never returns vault B rows. A shared keyword finds only vault A rows | `fts_scope_no_cross_vault_leak` | NOT RUN | Security |
| VAU-10 | R2-32 | P | Query containing FTS5 syntax (`vault_id:vB`, `OR`, `NEAR`, `*`, quotation marks, `"`, `-`, `^`) → escaped and returns no rows from other vaults (7 P14 cases + new cases) | `fts_query_is_escaped` | NOT RUN | Security |
| VAU-11 | R2-32 | P | Query length or results exceed the cap → reject or truncate. Pagination by `(created_ms,id)` stays stable | test | NOT RUN | Dev-5 |
| VAU-12 | R2-32 | A | Each allow/deny writes an `audit_event` with no document contents | test | NOT RUN | Security |
| SEC-V-01 | R2-33 | P | Gateway: `read` a document in vault B with a principal authorized only for vault A → deny | `cargo test -p emza-tests-harness --test vault_security` | NOT RUN | Security |
| SEC-V-02 | R2-33 | P | Gateway: cross-vault, cross-project, and cross-thread `list` / `search` / `update` → deny or return empty | same as above | NOT RUN | Security |
| SEC-V-03 | R2-33 | P | The mock process (plugin) is never *given* a DB path/handle (absent from env/argv). Direct DB file access from a process with the same UID **cannot** be blocked without a sandbox. Record **Unknown / residual risk** and leave PASS unset | same as above | NOT RUN | Security |
| SEC-V-04 | R2-33 | P | xtask `check-architecture`: `plugin-host`/`packages/*` → `storage`/`vault` is denied (`--inject providers-mock:storage`, `plugin-host:vault` exit 1) | `cargo xtask check-architecture --inject …` | NOT RUN | Security |
| SEC-V-05 | R2-33 | P | Daemon/gateway logs contain no document contents or search terms | log scan | NOT RUN | Security |
| SEC-V-06 | R2-33 | P | Gateway accepts `Principal` only from the composition root. A call with a principal that lacks a grant → deny. (Wire impersonation is N/A because vault is unavailable on the wire in M2. See SET-15 and PKG-21 for equivalent settings/package cases) | test | NOT RUN | Security |
| SEC-V-07 | R2-33 | P | Two connections update the same document concurrently → one succeeds and one gets a conflict | test | NOT RUN | Dev-5 |
| SEC-V-08 | R2-33 | P | DB becomes corrupt/full during a document write → safe error and FTS remains consistent with the source table | test | NOT RUN | Dev-5 |
| SEC-V-09 | R2-33 | A | Vietnamese with diacritics: record search behavior (whether unaccented queries match) and **make no support claim** | observational test | NOT RUN | Security |
| SEC-V-10 | R2-33 | P | Removing or hiding vault viewing permissions does not reveal existence (same `not_found` error for "does not exist" and "viewing is not permitted") | test | NOT RUN | Security |
| SEC-V-11 | R2-33 | P | Gateway cannot modify/delete audit records (`append` is the only write path) | test | NOT RUN | Security |
| SEC-V-12 | R2-33 | P | FTS snippets/ranking do not expose content outside the caller's permissions | test | NOT RUN | Security |

## F. Package registry (R2-40…R2-45, M2-08)
| ID | Task | Type | Test case → expected | Command / test | Status | Follow-up QA |
|---|---|---|---|---|---|---|
| PKG-01 | R2-41 | A | Valid manifest → all fields parse | `cargo test -p emza-plugin-host` | NOT RUN | Dev-5 |
| PKG-02 | R2-41 | P | Invalid TOML, missing fields, invalid ID/SemVer/SDK range, empty `channels` → error with stable code | `manifest_empty_channels_refused` and other cases | NOT RUN | Dev-5 |
| PKG-03 | R2-41 | P | Unknown `type` → `type_unsupported` | `manifest_unknown_type_is_unsupported` | NOT RUN | Dev-5 |
| PKG-04 | R2-41 | P | Absolute, empty, or `..`-containing `entrypoint` → reject | `manifest_rejects_path_escape` | NOT RUN | Security |
| PKG-05 | R2-41 | P | Manifest > 64 KiB → reject | `manifest_size_capped` | NOT RUN | Security |
| PKG-06 | R2-41 | A | Unknown keys → ignore and include a warning in the result | test | NOT RUN | Dev-5 |
| PKG-07 | R2-42 | P | Invalid state transition (e.g. `quarantined → enabled` without approval) → reject | state machine test | NOT RUN | Dev-5 |
| PKG-08 | R2-42 | P | Stale `version` on a state update → `E_STALE_VERSION`. All queries are scoped | `cargo test -p emza-storage` | NOT RUN | Dev-5 |
| PKG-09 | R2-43 | A | Install from a local directory → present in the registry, **still disabled** | `cargo test -p emza-plugin-host` | NOT RUN | Dev-5 |
| PKG-10 | R2-43 | P | Directory contains a symlink that escapes the root, FIFO, or device file → reject and leave nothing behind | test | NOT RUN | Security |
| PKG-11 | R2-43 | P | File modified after staging (TOCTOU) → hash mismatch, do not run | test | NOT RUN | Security |
| PKG-12 | R2-43 | P | **Interrupted install** (kill between staging and rename) → package is neither visible nor enabled. Clean up incomplete staging at startup | `install_interrupted_leaves_nothing_visible` | NOT RUN | Dev-5 |
| PKG-13 | R2-43 | P | Too many files, files too large, or nesting too deep → reject (size bomb) | test | NOT RUN | Security |
| PKG-14 | R2-43 | P | `enable` without a user grant → reject | test | NOT RUN | Security |
| PKG-15 | R2-43 | P | An update **expands** capabilities → `pending_approval`, no automatic enablement. The package cannot approve itself | `update_with_new_capability_needs_approval` | NOT RUN | Security |
| PKG-16 | R2-43 | A | Uninstall removes only the package directory and row (preserves settings, see PKG-24) | `cargo test -p emza-plugin-host` | NOT RUN | Dev-5 |
| PKG-17 | R2-43 | P | N consecutive failures → `quarantined`, no automatic re-enablement. Failure counter **survives daemon restart** | `crash_loop_quarantines_package` | NOT RUN | Dev-5 |
| PKG-18 | R2-44 | A | Daemon selects the provider by package ID. Dev/test behavior is unchanged, and `scripts/e2e-slice.sh --real` still passes all cases | command + recorded PASS count | NOT RUN | Dev-5 |
| PKG-19 | R2-44 | P | Package not `enabled`, `quarantined`, wrong channel, or a `dev,test` package on stable → daemon exits 78 with a reason and does not run it | `cargo test -p emza-server` | NOT RUN | Security |
| PKG-20 | R2-44 | P | G10: scan `apps/server` and `crates/plugin-host` for any remaining `"mock"` string comparisons or hardcoded provider names outside fixtures/tests | scan test | NOT RUN | Security |
| PKG-21 | R2-44 | P | Wire `package.install{path}` with an unreadable or unauthorized path → safe error (no real path exposed). Reject peers with a different UID (after T08a) | test | NOT RUN | Security |
| PKG-22 | R2-44 | P | Command mailbox fills during install → retryable `queue_full`, no partial install | test | NOT RUN | Dev-5 |
| PKG-23 | R2-44 | A | Package `settings` declarations are passed to the settings registry at the composition root | `package_settings_registered_at_composition_root` | NOT RUN | Dev-5 |
| PKG-24 | R2-44 | A | Uninstall preserves namespace settings and marks them as orphaned | `uninstall_keeps_user_settings` | NOT RUN | Dev-5 |
| PKG-25 | R2-44 | P | `stable` channel: the existing env path (`EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM`) still starts non-mock providers. Packages limited to `dev,test` and `package.install` are rejected on stable. Publisher `emza` cannot be installed over the wire | `cargo test -p emza-server` | NOT RUN | Security |
| SEC-P-01 | R2-45 | P | `entrypoint` path traversal / symlink: never run files outside the package directory | `cargo test -p emza-tests-harness --test package_security` | NOT RUN | Security |
| SEC-P-02 | R2-45 | P | Modify a package file on disk after install → reject the next run (hash) | same as above | NOT RUN | Security |
| SEC-P-03 | R2-45 | P | Any provider `ProviderEvent`/frame **cannot** change registry state, grants, or settings | same as above | NOT RUN | Security |
| SEC-P-04 | R2-45 | P | Provider environment still follows a fixed allowlist (no DB path or tokens) | same as above | NOT RUN | Security |
| SEC-P-05 | R2-45 | P | Provider is never *given* a DB path/handle via env/argv/hello. Direct reads by processes with the same UID cannot be blocked without a sandbox. Record **Unknown / residual risk** and leave PASS unset | same as above | NOT RUN | Security |
| SEC-P-06 | R2-45 | P | Manifest attempts to declare `settings` outside the package namespace → reject | same as above | NOT RUN | Security |
| SEC-P-07 | R2-45 | P | Two packages with the same ID and different publishers, or similar IDs: record behavior (typosquatting is covered by M10-01, with no claim here) | same as above | NOT RUN | Security |
| SEC-P-08 | R2-45 | P | Uninstall an active package → provider process is stopped and reaped, leaving no orphan | same as above | NOT RUN | Security |
| SEC-P-09 | R2-45 | P | Install two packages with the same ID concurrently → one succeeds and one errors | same as above | NOT RUN | Dev-5 |
| SEC-P-10 | R2-45 | P | `audit_event` captures all install/enable/disable/update/uninstall/approve actions (actor, scope, result), with no secrets | same as above | NOT RUN | Security |
| SEC-P-11 | R2-45 | P | Disk fills during staging → retryable error and no incomplete directory left behind | same as above | NOT RUN | Dev-5 |
| SEC-P-12 | R2-45 | P | Manifest with unusually deep nesting or a TOML file with a very large number of keys → bounded memory usage | same as above | NOT RUN | Security |

## G. CI (R2-50…R2-53, M2-01b)
| ID | Task | Type | Test case → expected | Command / test | Status | Follow-up QA |
|---|---|---|---|---|---|---|
| CI-01 | R2-50 | A | Each `ci-local.sh` gate has a corresponding workflow line. Deleting a line makes the script fail. YAML parses offline (record Unknown if tooling is unavailable) | `scripts/check-ci-parity.sh` | NOT RUN | DevOps |
| CI-02 | R2-50 | P | Workflow contains no secrets or `pull_request_target`, uses `permissions: contents: read`, and pins actions to full SHAs | automated scan | NOT RUN | Security |
| CI-03 | R2-53 | A | Merge runs `ci-local`. Save the log with the merge commit hash | log | NOT RUN | DevOps |
| CI-04 | R2-53 | P | Forced `ci-local` failure (via environment variable) → block merge. Neither fast-forward merges nor merges completed with `git commit` after conflict resolution bypass the gate (`merge.ff=false` + `pre-push` check). Record `--no-verify` | log | NOT RUN | DevOps |
| CI-05 | R2-51 | A | For packages independent of Rune, run `cargo check/test` in a Linux container → per-package results | log | NOT RUN (requires approval to pull the image) | Dev-5 |
| CI-06 | R2-51 | P | Differences between macOS and Linux (peer UID, `flock`, `process_group`) → record a result or Unknown for each | log | NOT RUN | Dev-5 |
| CI-07 | R2-52 | P | Jobs `macos-ui` and `linux-headless` pass on a clean commit. The remote blocks merging a commit with a deliberate failure | owner-provided log | **BLOCKED-USER** | DevOps |

## H. Exit gate (R2-60, R2-61)
Mark each G row below PASS only when **all** linked cases have passed with evidence. Harness tests live under `tests/{recovery,contract,security,queue}/`. Cargo does not discover subdirectories automatically, so `tests/Cargo.toml` must declare `[[test]] name path` for each target (`vault_security`, `package_security`, …).
| Gate | Automated cases (harness) | Required fault cases | Evidence | Status |
|---|---|---|---|---|
| G1 Restart | `tests/recovery/restart_*` (daemon kill -9 in 5 phases, SIGTERM, wedge 70, health timeout), SUP-05/06/09/09b/17, HLT-09, REC-01, T05-F01 | Restart while writing an event. Corrupt DB after crash. Incorrect permissions (SUP-03). Full queue during restart. **REC-01: a `lost` run does not wait indefinitely when the client resumes** (T16c only changes `run.state`, and `pump` only removes a subscription upon seeing a terminal event. Confirm with the backend track). Provider with a grandchild = PARTIAL, carried forward to the M3 gate (SUP-09b) | log + exit code + `leftover=0` | NOT RUN |
| G2 Replay | `tests/contract/replay_*`: exclusive `since_seq`, no gaps starting from 1, reject future cursors, page ≤ 256, byte-identical replay after each restart cycle | Corrupt event in DB → `replay_unavailable` error (no panic), oversized cursor, oversized page | same as above | NOT RUN |
| G3 Migration | MIG-01…MIG-10 on the v1→vN chain | Interrupt mid-step (MIG-06), corrupt DB (MIG-07), full disk (MIG-08), newer DB (MIG-05) | same as above | NOT RUN |
| G4 Runtime independent of UI | `tests/contract/ui_independence`: close client mid-run → run continues and completes. `cargo tree -p emza-server` contains no `rune`/`emza-desktop`/`emza-design-system`. xtask F5 | Client receives kill -9 mid-run. Connections exceed 64 | same as above | NOT RUN |
| G5 Scoped and bounded queries | `tests/security/scope_inventory`: each repository/gateway method (thread, message, run, event, audit, settings, vault, package) has a two-scope isolation and cap test (BND-01…06). `MATCH` appears only in storage (source scan) | Call without scope, fabricated scope, cross-vault/thread/project, `list_local_threads(None)`, `record_run_state`/`append_run_event` locked by run | same as above | NOT RUN (currently **partial**) |
| G6 Bounded queues | Q-01…Q-15 below | Overflow each queue | same as above | NOT RUN |
| G7 Run 2 features | SUP-*, SET-*, VAU-*, SEC-V-*, PKG-*, SEC-P-* | see each section | same as above | NOT RUN |
| G8 Engineering gates | `ci-local` exit 0. No empty crate skeletons remain (`tests/src_placeholder.txt` addressed). Remote CI | — | log | NOT RUN · Remote CI **BLOCKED-USER** |
| G9 Security | Security approval (R2-30, R2-33, R2-45), `secret-scan` exit 0, and log scan | No open Major findings affecting the feature | review.md | NOT RUN |
| G10 No hardcoding | PKG-20 + scan of `apps/server`/`crates/*` | — | log | NOT RUN |
| G0 Entry/exit criteria (**M2 is BLOCKED if unmet** and cannot receive a conditional PASS) | M1 closed. ADR-0004/0005/0008/0010/0011/0014/0015 accepted. ADR-0016 reviewed again. Run 1 tasks DONE or BLOCKED with a reason | — | PO/owner minutes | NOT RUN (outside run 2 authority) |

### Q — Queue inventory (input to G6)
| ID | Queue | Cap | Overflow case → expected | Exists? | Status |
|---|---|---|---|---|---|
| Q-01 | UDS connections | 64 | The 65th connection receives a retryable `internal` error frame and then closes. Existing connections are unaffected (behavior read in `server.rs:149-152`, no cap-reaching test yet) | partial (`many_idle_clients_do_not_block_a_new_one`) | NOT RUN |
| Q-02 | JSON-lines frame | 64 KiB | Oversize → error and close. Exactly 64 KiB is accepted. A flood with no newline is cut off | yes | NOT RUN (rerun in harness) |
| Q-03 | Write to slow client | 5 s | Client does not read → write error and connection closes (behavior read in `server.rs:218, 257-258`). The daemon does not hang and the run continues | no case found | NOT RUN |
| Q-04 | Worker command mailbox | 64 | The 65th command → retryable `queue_full`. Over 10 s → `timeout` "outcome may be unknown" | none found | NOT RUN |
| Q-05 | Run queue | 32 | The 33rd run → `queue_full` before writing to DB. FIFO | yes | NOT RUN (rerun) |
| Q-06 | Provider stdout | 64 lines · 64 KiB/line | Provider floods output → run fails and provider is reaped | yes | NOT RUN (rerun) |
| Q-07 | Command to provider | 1 · 64 KiB | Oversize/provider does not read → `invalid_input`/reap | yes | NOT RUN (rerun) |
| Q-08 | Replay page | 256 | Request a larger limit → truncate to the exact cap | partial | NOT RUN |
| Q-09 | Thread list | 256 | Larger group → `invalid_request` "choose a smaller group" (behavior read in `worker.rs:136-141`) | no case found | NOT RUN |
| Q-10 | Settings/vault/package/audit list | configurable (PROVISIONAL) | Over the cap → truncate or reject, with a page cursor | new | NOT RUN |
| Q-11 | Package staging (files/depth/size) | configurable | Over the cap → reject and leave no incomplete work | new | NOT RUN |
| Q-12 | Supervisor restart queue | 1 + breaker | Exceed crash threshold → `crash_loop`, no further spawning | new | NOT RUN |
| Q-13 | Others discovered during implementation | — | Add rows as needed to account for every queue | — | NOT RUN |
| Q-14 | `subs` per connection | new cap (PROVISIONAL) | Over the cap → clear error. Drop subscriptions for finished runs. Notify client of `queue_full` during `pump` | no (currently uncapped) | NOT RUN |
| Q-15 | `list_threads`/`replay_run_events`/`list_messages` read queries | new cap | No `LIMIT -1`. Return a page + cursor | no (currently uncapped) | NOT RUN |

## I. Combined security checks (blocking)
| Item | Check | Status |
|---|---|---|
| Secret | `scripts/secret-scan.sh` exit 0. The secret canary does not appear in the DB, audit records, logs, or health responses | NOT RUN |
| File permissions | DB 0600 in a 0700 directory (already implemented). Package staging directory 0700. Socket 0600 | NOT RUN |
| Egress | Run 2 opens no network connections and runs no real CLI (except `cargo deny` fetching RustSec and deliberate `cargo fetch`) | NOT RUN |
| Principal | Accept actor only from the authenticated connection. Caller parameters cannot supply it (requires T08a) | NOT RUN |
| No hardcoding | G10 | NOT RUN |
| Open Major findings affecting the feature | None remaining (ADR-0016 #4) | NOT RUN |
