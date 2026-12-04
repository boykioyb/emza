//! v2 (T16c): which message started which run, and the index history pages read.
//! `message.run_id` has no FOREIGN KEY: `create_run` writes the run and its message in one
//! transaction (no orphan), and the unique index allows one user message per run.
//! Rolling back drops the run link (the messages stay): emergency use only, with a backup.

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "message_run_id",
    version: 2,
    rebuilds_tables: false,
    up: "
ALTER TABLE message ADD COLUMN run_id TEXT;
CREATE UNIQUE INDEX message_by_run ON message(run_id) WHERE run_id IS NOT NULL;
CREATE INDEX run_by_thread_created ON run(thread_id, created_ms DESC, id DESC);
",
    down: "
DROP INDEX run_by_thread_created;
DROP INDEX message_by_run;
ALTER TABLE message DROP COLUMN run_id;
",
};
