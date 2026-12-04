//! v13 (M3-T06, ADR-0032 #3, #4, #11, ADR-0028 #7): `thread_session` and `run_snapshot`.
//!
//! - `thread_session`: the provider's own session id of a (thread, membership). The primary key
//!   `(thread_id, membership_id)` is also the index by thread (thread first) and allows one row
//!   per pair. `native_session` is opaque text with a length bound; it is never parsed.
//! - `run_snapshot`: what a run was made with, stored as **values**. `run_id` is the primary key
//!   and the only foreign key (to `run`): there is **none** to `account`, `membership` or
//!   `bot_definition`, so changing or removing those cannot touch history. No account label is
//!   stored (it is user text and may be an e-mail address). `BEFORE UPDATE` raises `ABORT`: a
//!   snapshot never changes. There is deliberately **no** trigger against `DELETE`, so the
//!   delete-thread path of the future can clean it up. A run without a snapshot is allowed (runs
//!   from before this step, and runs a test inserts directly).
//!
//! The delete-thread path does not exist yet. When it does it must delete the `thread_session` and
//! `run_snapshot` rows of the thread in the same transaction (`thread_session.thread_id` and
//! `run.thread_id` carry no cascade). Rolling back drops both tables and their rows.

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "thread_session_and_run_snapshot",
    version: 13,
    rebuilds_tables: false,
    up: "
CREATE TABLE thread_session (
    thread_id      TEXT NOT NULL REFERENCES thread(id),
    membership_id  TEXT NOT NULL REFERENCES membership(id),
    native_session TEXT NOT NULL CHECK (length(native_session) BETWEEN 1 AND 1024),
    bound_ms       INTEGER NOT NULL,
    PRIMARY KEY (thread_id, membership_id)
) STRICT, WITHOUT ROWID;
CREATE TABLE run_snapshot (
    run_id          TEXT PRIMARY KEY REFERENCES run(id),
    package_id      TEXT NOT NULL CHECK (length(package_id) > 0),
    package_version TEXT,
    account_id      TEXT,
    model_id        TEXT,
    bot_name        TEXT NOT NULL CHECK (length(bot_name) > 0),
    membership_id   TEXT,
    created_ms      INTEGER NOT NULL
) STRICT;
CREATE TRIGGER run_snapshot_no_update BEFORE UPDATE ON run_snapshot
BEGIN
    SELECT RAISE(ABORT, 'run_snapshot is immutable');
END;
",
    down: "
DROP TABLE run_snapshot;
DROP TABLE thread_session;
",
};
