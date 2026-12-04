# ADR-0005: SQLite vs PostgreSQL by deployment model

- **Status:** proposed · needs-POC — before M2: `P14`. Remote portion (`ADR-0005.remote`) before M5: `P11.remote` (control plane on a Mac Mini), `P12.remote` (crash recovery) (nodes per `dependency-graph.md` §2.4)
- **Owner:** Dev-4 (Data and migration backend) · Review: TL
- **Sources:** decisions.md (open ADR #5), `docs/engineering/persistence.md`, `docs/architecture/domain.md`, `system.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** close before M2 (SQLite migrations, event store)

## Context
The spec calls for SQLite with a single writer and no database on shared NAS storage. It allows a PostgreSQL adapter "when the deployment requires it." Use SQLx, migrations per dialect, and shared contract tests. The MVP control plane is a single point of failure, with no HA commitment. Scoped FTS5, an outbox, WAL, and backup/restore are required.

SQLx/SQLite versions and FTS5 support through SQLx remain **UNKNOWN** until M0-T04/P14.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | SQLite (WAL) for both local use and the MVP control plane, with Postgres after MVP | No database server to operate, file backup, enough for 1 writer | Single writer, no HA, FTS5 differs from Postgres FTS |
| B | Postgres for the control plane from MVP, SQLite for local use | Ready for scaling and HA | Additional operations on the Mac Mini, with two dialects from M2 doubling migrations and tests |
| C | Postgres only | One dialect | Heavy for local-first use, conflicts with R09 |

## Trade-offs
A reduces MVP costs and fits the local-first model. If Postgres is needed later, FTS and migrations must be ported. A dialect-agnostic storage port and contract tests from M2 mitigate that risk.

## Proposed decision
1. **A**: SQLite is the authoritative DB for local use and the MVP control plane. A single writer service owns the file. WAL, busy timeout, and foreign keys are enabled on every connection (P14 verifies this).
2. Defer the PostgreSQL adapter beyond MVP. Reopen the question in a new ADR when HA or multiple writers are needed (M12-03).
3. Write the M2 storage port and contract tests to be dialect-agnostic so Postgres can be added without changing the application.
4. ID: UUIDv7 is a candidate (time ordering for indexes). P14 will settle the SQLite representation (16-byte BLOB or TEXT) and timestamp representation (INTEGER epoch or TEXT RFC 3339).
5. Store large blobs outside the DB (content-addressed). The DB stores only references.

## Consequences
There is no HA commitment. Backup consists of a consistent snapshot (backup API/VACUUM INTO, to be selected in P14) and the blob store. Test fresh migrations, upgrades, failures, and backup/restore from M2.

## POCs required for closure
- **P14**: migration, backup/restore, FTS5 scoped search, durable events/outbox, WAL/busy timeout, ID/timestamp representation.
- **P12**: mid-transaction crash and recovery.
- **P11**: control plane on a Mac Mini under load from two nodes.
- M2 requires only **P14** (P14 includes a local mid-transaction crash test). P12/P11 are verification steps for M5 (`ADR-0005.remote`) and do not gate M2.

## POC evidence / risks (M1, updated 2026-12-01)
Status remains **proposed · needs-POC**. P14 results are recorded, and the items below remain open.
- **P14** (Dev-4, `docs/poc/results/P14.md`), **PASS**, non-critical:
  - N→N+1 migration rolls back on failure. Backup/restore uses the Online Backup API and includes rows present only in the WAL.
  - FTS is scoped, and events are durable after a mid-transaction `kill -9`.
  - The dummy secret is absent from the DB/WAL/log/backup.

  Crate used: rusqlite 0.43.0 + bundled SQLite 3.54.1. **sqlx 0.9.1 has not been tested**, so the crate choice remains open (Context currently specifies SQLx). The ID/timestamp representation (#4) is still undecided. The POC used `INTEGER`.
- **Finding:** FTS isolation by vault **depends on the gateway**.
  - Negative control: a raw `MATCH` on `docs_fts` returned 60 rows from another vault.
  - The gateway prevents this in two ways. It uses `fts_quote` to force each token to be a phrase, disabling the column filter `col:` and FTS5 operators (syntax at https://www.sqlite.org/fts5.html §3.6 Column Filters, checked 2026-12-01). It also always adds `WHERE vault_id = ?`.
- **Proposed additions to the decision** (TL/PO to finalize at ADR closure):
  - (a) Only the storage port may issue FTS commands, and no API may accept a raw `MATCH` string.
  - (b) `fts_scope_no_cross_vault_leak` and the 7 adversarial queries from P14 become contract tests in M2.
  - (c) An alternative for physical isolation is a separate FTS table or DB file per vault. This increases the number of files and makes migrations and backups scale with the number of vaults. It is unnecessary for MVP.
- **Not yet tested:** concurrency/`SQLITE_BUSY`, WAL checkpoint, power loss / OS crash, large databases, Vietnamese tokenizer.

## Evidence
Based on the internal spec and `docs/poc/results/P14.md` (2026-12-01). SQLx remains UNKNOWN.
