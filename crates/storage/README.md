# emza-storage

- **Purpose:** SQLite adapter for `application::ports::ThreadRepository` (M2-T03).
- **Public API:** `SqliteStore` (`open`, `open_with_clock`, `open_in_memory`, `schema_version`, `migrate_down_to`), `Clock`/`SystemClock`, `SCHEMA_VERSION` (= 1), size limits.
- **Schema v1:** `grp`, `thread`, `message`, `run`, `run_event` (`PRIMARY KEY (run_id, seq)` = the unique append key). Times are UTC epoch ms. Message ids are `m<n>` (generated from the rowid).
- **Allowed deps:** internal: application, domain (F4); external: rusqlite `=0.43.0` bundled (only crate allowed SQL) (`docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** open applies pending migrations (one transaction per step, `PRAGMA user_version`); a DB newer than this build is refused with `E_SCHEMA_NEWER` and left untouched; every step has a `down`; WAL + `synchronous=FULL` + `foreign_keys=ON`; every read is bound to a group or thread; a terminal run state cannot be overwritten; errors never include SQL text or paths; plugins never get a DB handle.
- **Replay:** `replay_run_events(thread, run, since_seq)` returns events with `seq > since_seq` (exclusive), ordered by `seq`; `None` = from the start.
- **Attachments (contract 12, ADR-0025):** schema v5 table `attachment` (one way for older builds, like v4) and `BlobStore`/`BlobReader`: `<db>.attachments/uploads/<id>.part` (open uploads, appended with an exact offset, hashed as they arrive) and `blobs/<aa>/<sha256>` (renamed in after size and hash are checked; the same content is one blob; directories `0700`, files `0600`; no client-given name is ever part of a path). `SqliteStore`: `create_attachment`, `attachment`, `attachments_of_run`, `create_run_with_attachments` (the files go onto the message in the transaction that makes the run), `expire_attachments`, `blob_in_use`.
- **Tests:** `cargo test -p emza-storage`.
- **Not here:** FTS, vault ACL, at-rest encryption, PostgreSQL.
