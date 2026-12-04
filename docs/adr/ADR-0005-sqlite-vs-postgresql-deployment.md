# ADR-0005: SQLite vs PostgreSQL by deployment model

- **Status:** proposed · needs-POC — before M2: `P14`; remote part (`ADR-0005.remote`) before M5: `P11.remote` (control plane on a Mac Mini), `P12.remote` (crash recovery) (nodes per `dependency-graph.md` §2.4)
- **Owner:** Dev-4 (Backend data & migrations) · Review: TL
- **Sources:** decisions.md (open ADR #5), `docs/engineering/persistence.md`, `docs/architecture/domain.md`, `system.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** closed before M2 (SQLite migrations, event store)

## Context
Spec: SQLite with a single writer, never put the DB on a shared NAS; a PostgreSQL adapter "when the deployment needs it". SQLx, separate migrations per dialect, shared contract tests. The MVP control plane is a single point of failure with no HA commitment. Needs scoped FTS5, outbox, WAL, backup/restore.

SQLx/SQLite versions and FTS5 support through SQLx: **UNKNOWN** until M0-T04/P14.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | SQLite (WAL) for both local and the MVP control plane; Postgres after the MVP | No DB server to operate; file backups; enough for 1 writer | One writer; no HA; FTS5 differs from Postgres FTS |
| B | Postgres for the control plane from the MVP, SQLite for local | Ready to scale/HA | Extra operations on the Mac Mini; two dialects from M2 → double migrations/tests |
| C | Postgres only | One dialect | Heavy for local-first; contradicts R09 |

## Trade-offs
A lowers MVP cost and fits local-first; the risk is having to port FTS and migrations when Postgres is needed. Mitigated by a storage port + dialect-independent contract tests from M2.

## Proposed decision
1. **A**: SQLite is the authoritative DB for local and the MVP control plane; one writer service owns the file; WAL + busy timeout + foreign keys enabled on every connection (checked by P14).
2. PostgreSQL adapter: not done in the MVP; reopened when HA/multi-writer is needed (M12-03) with a new ADR.
3. The storage port and contract tests are written dialect-agnostic from M2 so Postgres can be added later without changing the application.
4. IDs: UUIDv7 is the candidate (time ordering for indexes); its SQLite representation (16-byte BLOB or TEXT) and timestamps (INTEGER epoch or RFC 3339 TEXT) are settled in P14.
5. Large blobs live outside the DB (content-addressed); the DB only keeps refs.

## Consequences
No HA promise. Backup = a consistent snapshot (backup API/VACUUM INTO, chosen in P14) + the blob store. Fresh/upgrade/failure/backup-restore migration tests are needed from M2.

## POC to close
- **P14**: migrations, backup/restore, scoped FTS5 search, durable events/outbox, WAL/busy timeout, ID/timestamp representation.
- **P12**: crash mid-transaction, recovery.
- **P11**: control plane on a Mac Mini, load from two nodes.
- Blocking M2 only needs **P14** (crash mid-transaction is tried locally in P14). P12/P11 are confirmations before M5 (`ADR-0005.remote`) and do not block M2.

## POC evidence / risks (M1, updated 2026-12-01)
Status stays **proposed · needs-POC**: the P14 result is recorded, but open items remain below.
- **P14** (Dev-4, `docs/poc/results/P14.md`), **PASS**, non-critical:
  - N→N+1 migration with rollback on failure; backup/restore with the Online Backup API, including rows only present in the WAL;
  - scoped FTS; durable events after `kill -9` mid-transaction;
  - the fake secret is not in the DB/WAL/logs/backups.

  Crate used: rusqlite 0.43.0 + bundled SQLite 3.54.1. **sqlx 0.9.1 not tried**, so the crate is not settled (Context still says SQLx). ID/timestamp representation (#4) is not concluded: the POC uses `INTEGER`.
- **Finding:** per-vault FTS isolation **holds only through the gateway**.
  - Negative control: a raw `MATCH` on `docs_fts` returned 60 rows from another vault.
  - The gateway blocks it through two mechanisms: `fts_quote` forces every token into a phrase, disabling the `col:` column filter and FTS5 operators (syntax at https://www.sqlite.org/fts5.html §3.6 Column Filters, checked 2026-12-01); and it always adds `WHERE vault_id = ?`.
- **Proposed additions to the proposed decision** (settled by TL/PO when closing the ADR):
  - (a) only the storage port may issue FTS commands; no API accepts a raw `MATCH` string;
  - (b) `fts_scope_no_cross_vault_leak` and P14's 7 attack queries become contract tests in M2.
  - (c) Alternative if physical isolation is wanted: a separate FTS table or DB file per vault. The trade-off is many files, with migrations/backups multiplied by the number of vaults. Not needed for the MVP.
- **Not verified:** concurrency/`SQLITE_BUSY`, WAL checkpoints, power loss / OS crash, large DBs, a Vietnamese tokenizer.

## Evidence
Based on the internal spec and `docs/poc/results/P14.md` (2026-12-01). The SQLx part is still UNKNOWN.
