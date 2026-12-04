# ADR-0018: Schema and migration conventions for run 2 (keep rusqlite + `user_version`, add the `schema_step` ledger)

- **Status:** accepted (implemented in R2-01 on branch `m2/r2-nen`, awaiting merge by the parent session)
- **Owner:** TL (parent session) · author: subagent for the "foundation" workstream
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M2/run2/plan.md` sections 5.0, 6.2, R13, R14; `break-task.md` row R2-01; ADR-0028 section 7 (migration number ledger).
- **Deviation from:** `docs/engineering/persistence.md` (plural table names, `created_at`/`updated_at`, and timestamp-based migration names). Decision 1 records the exception. All other MUST requirements still apply.
- **Related:** ADR-0005 (SQLite, one writer), ADR-0024 (one-way v4), ADR-0025 (v5), ADR-0028 (reissued migration numbers).

## Context
- Storage currently uses `rusqlite`, `PRAGMA user_version` for step numbers, a `MIGRATIONS` array in one file, singular table names (`grp`, `thread`, `message`...), and `*_ms` timestamp columns. v1 through v5 have shipped (threads, `message.run_id`, child threads, projects, attachments).
- Run 2 adds at least four more steps (audit, settings, package, vault) from four parallel workstreams, each on its own branch. There are two risks:
  1. **Renumbering.** ADR-0028 already had to reissue the ledger when v3 through v5 took those numbers. If a dev or e2e DB ran "7 = settings" and the same step later became "7 = audit", `user_version` would still be 7. Storage only compares the integer, so later steps would run against the wrong schema without warning (R14).
  2. **Merge conflicts.** All steps are in one array in one file, so the four branches edit adjacent lines.
- No decision has been recorded for interrupted steps, a full disk, `down`, pre-migration backups, or whether all new ports share a write connection.

## Options
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Keep rusqlite + `user_version` + singular tables + `*_ms`. Add a `schema_step` ledger table and one module per step. Record the exception to `persistence.md` in an ADR | Matches shipped code and T16c, avoids a storage rewrite, detects renumbering, and reduces merge conflicts | Deviates from the documented standard. The PostgreSQL adapter (ADR-0005 `.remote`) must map names |
| B | Use `persistence.md` for new tables (plural names, `created_at`) | Follows the standard | Two naming conventions in one DB make queries confusing |
| C | Convert v1 through v5 to the standard first | Consistent | Breaks shipped migrations, affects the backend workstream, and is one-way on existing user DBs |
| D | Switch to SQLx (timestamp-based migrations) | Follows the standard and has tooling | Rewrites all of storage, adds a large dependency, and is outside run 2 scope |

## Decision
1. **Option A.** Keep rusqlite and `user_version`. New tables use singular names, `*_ms` timestamps (UTC epoch ms), and text IDs. Mutable aggregates have a `version` column (compare-and-swap). This exception applies to the existing SQLite schema. A future PostgreSQL adapter will map names (ADR-0005).
2. **One module per step** under `crates/storage/src/migrations/v<N>_<name>.rs`, each exporting exactly one `STEP: Migration` constant. `MIGRATIONS` lists them in order. The SQL for v1 through v5 stays byte-for-byte identical (verified by comparing the `up` and `down` strings before the split). Only the names are added. A workstream that adds a step adds one file, one `mod` line, and one array entry.
3. **Step names are fixed:** never change `Migration.name` after release.

   | Number | Name |
   |---|---|
   | 1 | `threads_and_messages` |
   | 2 | `message_run_id` |
   | 3 | `child_threads` |
   | 4 | `projects` |
   | 5 | `attachments` |
   | 6 | `schema_step` |
   | 7 | `audit_event` |

   v8 (settings), v9 (package registry), and v10 (vault, FTS5) follow the ledger in ADR-0028 section 7. **Assign numbers at merge time** and never renumber a step once a dev or e2e DB has run it.
4. **Step ledger `schema_step(version, name, applied_ms)`** starting in v6:
   - the v6 step creates the table. The runner writes one row per step through v6 outside that step's SQL. Set `applied_ms` to 0 for v1 through v5 (they ran before the ledger existed, so their times are unknown) and use the SQLite clock for v6;
   - each later step writes its own row **in the same transaction** as its SQL, so an interrupted step leaves no row. `down` deletes the row for the reverted step (the v6 `down` drops the table);
   - `SqliteStore::open` calls `verify_steps` **before applying any step** (a mismatched ledger stops migration on an incorrect schema) and **after the last step**. The ledger must contain exactly one row per step from v1 through `user_version`, with numbers and names matching the build's array. A missing table, missing row, extra row, or different name yields `E_SCHEMA_MISMATCH` (no retry, the file **is left untouched**, and there is no automatic deletion).
   - A DB with `user_version` below 6 has no ledger and can be upgraded normally. Upgrading to v6 builds the ledger.
5. **Check order on open:** first `E_SCHEMA_NEWER` (`user_version` exceeds the build's version), then `E_SCHEMA_MISMATCH`, then apply steps. Both errors prevent restart at the daemon level (exit code wiring belongs to R2-10). R2-01 only exposes the storage error codes.
6. **One write connection.** `SettingsRepository`, `VaultRepository`, `PackageRegistry`, and `AuditLog` are ports implemented by `SqliteStore` and share the worker's write connection (single authoritative writer, `persistence.md`). Adapters never open separate write connections. Changing settings and writing the audit event use one transaction in one `SqliteStore`.
7. **`SQLITE_FULL` (disk full)** maps to `E_STORAGE` with `retryable = true` and the message "disk is full" (previously, a non-retryable `E_STORAGE` made a full disk look like permanent failure). The error code stays the same, so the wire format is unchanged. Only the `retryable` flag changes.
8. **`down` and DB backup policy** (recorded, pending implementation):
   - `down` is for dev and test only. Applying `down` to a step that holds data loses that data (v3, v4, v5, v6, and v7 all lose data), so it carries no recovery guarantee (`persistence.md` makes no promise of a down migration when data would be lost);
   - actual recovery copies back the DB backup taken **before** migration. Automatic pre-migration backups (freeze the WAL, copy the file, verify it) are outside R2-01 and belong on the R2-11/R2-12 or M7-05 (backup) backlog. Plan question Q10 remains open until then.
9. **Each new step includes all the cases in `persistence.md`** in the same commit (ADR-0028 section 3): fresh install, upgrade from the immediately preceding step, upgrade from v1, reject a newer DB, and interrupt a step midway (roll back the transaction and leave `user_version` and the ledger unchanged). Tests read step numbers from `SCHEMA_VERSION` and `MIGRATIONS`. The `emza_storage::migrate_connection_to` helper (hidden from the documentation) sets up a DB at step N for tests without using `SqliteStore`.

## Consequences
- **Benefits:** Renumbering across branches can no longer silently apply migrations to the wrong schema. Merge conflicts are limited to one `mod` line and one array line. All new capabilities share one writer and one audit table.
- **Costs:** A dev or e2e DB that ran a step that was later renumbered must be deleted (the ledger reports `E_SCHEMA_MISMATCH` and does not repair it automatically). A build newer than v6 cannot open a v5 DB after it has been upgraded. Upgrading to v6 is one-way for older binaries (`E_SCHEMA_NEWER`), as with v4 and v5.
- **Remaining risks:** The ledger only detects mismatched step names. It cannot detect edits to the SQL of a released step (the rule against editing published steps remains a convention enforced in review). Pre-migration backups are still manual.
- **Unknown:** The daemon behavior for `E_SCHEMA_MISMATCH` (exit code and terminal message for the user) is not wired up yet. It goes through the generic `wire_error` until R2-10.

## Evidence
- `crates/storage/tests/migration_steps.rs` (record all names on fresh install, upgrade from the preceding step and from v1, downgrade and upgrade again, and use `schema_step_mismatch_is_refused` to verify that four kinds of mismatch leave the file untouched).
- `crates/storage/src/migrations.rs` test `a_real_step_cut_off_half_way_changes_nothing` (interrupt each step from v6 onward after the SQL has run. Nothing remains and `user_version` and the ledger are unchanged).
- Existing test changes: `SCHEMA_VERSION` from 5 to 6 in four storage test files and step list `[1..6]` in `attachments.rs` (intentionally changed for the new step).

## Rollback
Revert the branch before any DB is upgraded to v6. After that, avoid reverting v6 on user DBs (the ledger would be lost and the schema would remain). Restore a pre-migration DB backup instead.
