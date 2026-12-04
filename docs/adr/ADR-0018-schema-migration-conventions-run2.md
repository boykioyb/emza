# ADR-0018: Schema and migration conventions for run 2 (keep rusqlite + `user_version`, add a `schema_step` step ledger)

- **Status:** accepted (implemented in R2-01, branch `m2/r2-nen`; awaiting merge by the parent session)
- **Owner:** TL (parent session) · written by: the "foundation" chain subagent
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M2/run2/plan.md` sections 5.0, 6.2, R13, R14; `break-task.md` row R2-01; ADR-0028 item 7 (number ledger).
- **Deviates from:** `docs/engineering/persistence.md` (plural table names, `created_at`/`updated_at`, timestamp-named migrations). The exception is recorded in "Decision" item 1; no other MUST standard changes.
- **Related:** ADR-0005 (SQLite, one writer), ADR-0024 (one-way v4), ADR-0025 (v5), ADR-0028 (reissued migration numbers).

## Context
- Storage currently uses `rusqlite`, `PRAGMA user_version` as the step number, a single `MIGRATIONS` array in one file, singular tables (`grp`, `thread`, `message`...), `*_ms` time columns. v1 to v5 have shipped (threads, `message.run_id`, child threads, projects, attachments).
- Run 2 adds at least four more steps (audit, settings, package, vault) from four work chains running in parallel, each on its own branch. Two risks:
  1. **Renumbering.** ADR-0028 already had to reissue the number ledger because v3 to v5 cut in. A dev or e2e DB that already ran step "7 = settings", later renamed "7 = audit", still has `user_version` 7, and storage only compares integers: later steps apply on the wrong base without any warning (R14).
  2. **Merge conflicts.** Every step lives in one array in one file, so four branches edit adjacent lines.
- There is no recorded decision yet on: interrupted steps, a full disk, `down`, a pre-migration copy, and whether every new port shares one write connection.

## Options
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Keep rusqlite + `user_version` + singular tables + `*_ms`; add a `schema_step` ledger table; one module per step; the ADR records the exception to `persistence.md` | Matches shipped code and T16c; no storage rewrite; catches renumbering; few merge conflicts | Deviates from the written standard; the PostgreSQL adapter (ADR-0005 `.remote`) must remap names |
| B | New tables follow `persistence.md` (plural, `created_at`) | Matches the standard | Two naming styles in one DB, mixed queries |
| C | Move v1 to v5 to the standard first | Uniform | Breaks shipped migrations, touches the backend lane; one-way on existing user DBs |
| D | Switch to SQLx (timestamp migrations) | Matches the standard, has tooling | Rewrites all storage, adds a large dependency, outside run 2 scope |

## Decision
1. **Option A.** Keep rusqlite and `user_version`. New tables use singular names, `*_ms` times (UTC epoch ms), text ids; mutable aggregates have a `version` column (compare-and-swap). This exception belongs to the existing SQLite schema; a future PostgreSQL adapter maps the names (ADR-0005).
2. **One module per step** `crates/storage/src/migrations/v<N>_<name>.rs`, each file exporting exactly one `STEP: Migration` constant; `MIGRATIONS` only lists them in order. v1 to v5 keep their SQL byte for byte (verified: the `up` and `down` strings match the pre-split version), only names are added. A work chain adding a step adds one file, one `mod` line and one array line.
3. **Fixed step names:** `Migration.name`, never changed after shipping.

   | Number | Name |
   |---|---|
   | 1 | `threads_and_messages` |
   | 2 | `message_run_id` |
   | 3 | `child_threads` |
   | 4 | `projects` |
   | 5 | `attachments` |
   | 6 | `schema_step` |
   | 7 | `audit_event` |

   v8 (settings), v9 (package registry), v10 (vault, FTS5) follow the ADR-0028 item 7 ledger; **numbers are assigned at merge time** and never renumbered once a dev or e2e DB has run that step.
4. **The `schema_step(version, name, applied_ms)` ledger** from v6:
   - step v6 creates the table; the runner (not the step's SQL) writes one row per step up to v6, `applied_ms` = 0 for v1 to v5 (they ran before the ledger existed, time unknown) and SQLite's time for v6;
   - every later step writes its own row **in the same transaction** as the step's SQL, so an interrupted step leaves no row; `down` deletes the row of the step being rolled back (`down` of v6 drops the whole table);
   - `SqliteStore::open` calls `verify_steps` **before applying any step** (a mismatched ledger applies nothing on the wrong base) and **after the last step**. The ledger must have exactly one row per step from v1 to `user_version`, matching the build's array in number and name. A missing table, a missing row, an extra row, a different name: `E_SCHEMA_MISMATCH` (no retry, the file is **not modified**, no automatic deletion).
   - A DB with `user_version` below 6 has no ledger yet: it upgrades normally, and the ledger is built on reaching v6.
5. **Check order on open:** `E_SCHEMA_NEWER` (`user_version` above the build) first, then `E_SCHEMA_MISMATCH`, then apply steps. Both are no-restart errors at the daemon level (wiring the exit code belongs to R2-10); R2-01 only provides the storage error codes.
6. **A single write connection.** `SettingsRepository`, `VaultRepository`, `PackageRegistry`, `AuditLog` are all ports implemented by `SqliteStore`, sharing the worker's write connection (single authoritative writer, `persistence.md`). No adapter opens its own connection. The "change settings + write audit" transaction lives in one `SqliteStore`, one transaction.
7. **`SQLITE_FULL` (disk full)** maps to `E_STORAGE` with `retryable = true` and the message "disk is full" (previously a non-retryable `E_STORAGE`, so a full disk looked like permanent damage). The code is unchanged, so the wire does not change; only the `retryable` flag changes.
8. **`down` policy and DB copies** (recorded, not implemented):
   - `down` is for dev and test only. `down` of a step with data loses data (v3, v4, v5, v6, v7 all do), so it is not promised as a recovery path (`persistence.md`: no promised down migration when data is lost);
   - real recovery is restoring the DB copy taken **before** the migration. Automatically copying before applying steps (freeze WAL, copy the file, verify) is not implemented in R2-01; it goes on the R2-11/R2-12 or M7-05 (backup) work list. The plan's question Q10 stays open until then.
9. **Every new step has all of `persistence.md`'s cases** in the same commit (ADR-0028 item 3): fresh install, upgrade from the previous step, upgrade from v1, a newer DB is refused, a step interrupted midway (transaction rolled back, `user_version` and ledger unchanged). Tests do not hardcode the step count; they read `SCHEMA_VERSION` and `MIGRATIONS`. The helper `emza_storage::migrate_connection_to` (hidden from docs) builds a DB at step N for tests without going through `SqliteStore`.

## Consequences
- **Gained:** renumbering between branches no longer applies silently on the wrong base; merge conflicts shrink to one `mod` line and one array line; every new capability shares one writer and one audit table.
- **Lost:** a dev or e2e DB that ran a renumbered step must be deleted (the ledger reports `E_SCHEMA_MISMATCH` and does not self-repair). Builds newer than v6 cannot be opened by an older binary after the upgrade; the v6 upgrade is one-way for old binaries (`E_SCHEMA_NEWER`), like v4 and v5.
- **Residual risk:** the ledger only catches mismatched step names, not someone editing the SQL of a shipped step (the "do not edit shipped steps" rule stays a convention, checked at review). The pre-migration copy is not automatic yet.
- **Unknown:** daemon behaviour on `E_SCHEMA_MISMATCH` (exit code, message for a person at a terminal) is not wired; it currently goes through the generic `wire_error` until R2-10.

## Evidence
- `crates/storage/tests/migration_steps.rs` (a fresh install records every name; upgrade from the previous step and from v1; roll back and re-apply; `schema_step_mismatch_is_refused` with four kinds of mismatch, the file untouched).
- `crates/storage/src/migrations.rs` test `a_real_step_cut_off_half_way_changes_nothing` (every step from v6 interrupted after its SQL runs: nothing remains, `user_version` and the ledger unchanged).
- Existing tests changed: `SCHEMA_VERSION` 5 to 6 in four storage test files, the step list `[1..6]` in `attachments.rs` (changed on purpose because of the new step).

## Rollback
Remove the branch before any DB reaches v6. After that: do not roll back v6 on user DBs (the ledger is lost, the schema stays); the alternative is the pre-migration DB copy.
