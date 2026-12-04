//! v5 (contract 12, ADR-0025): attachments. A row is a file the daemon stored (its bytes live in
//! the blob store under the file's SHA-256, not here) and is on no message until a run starts
//! with it: `run_id` and `position` are NULL together, set together, and a file is on at most
//! one message. A row nobody attached is dropped when it gets old (the blob with it, unless
//! another row has the same content). `run_id` is the user message's run: a message is
//! identified by its run since migration v2. Rolling back drops the table: the files in the
//! blob store stay on disk, unreferenced, and a later build sweeps them. One way for older
//! builds, like v4: they refuse the file (`E_SCHEMA_NEWER`).

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "attachments",
    version: 5,
    rebuilds_tables: false,
    up: "
CREATE TABLE attachment (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL CHECK (length(name) > 0),
    size       INTEGER NOT NULL CHECK (size > 0),
    media_type TEXT,
    sha256     TEXT NOT NULL CHECK (length(sha256) = 64),
    created_ms INTEGER NOT NULL,
    run_id     TEXT REFERENCES run(id),
    position   INTEGER CHECK (position >= 0),
    CHECK ((run_id IS NULL) = (position IS NULL))
) STRICT;
CREATE INDEX attachment_by_run ON attachment(run_id, position) WHERE run_id IS NOT NULL;
CREATE INDEX attachment_unattached ON attachment(created_ms) WHERE run_id IS NULL;
CREATE INDEX attachment_by_sha ON attachment(sha256);
",
    down: "
DROP INDEX attachment_by_sha;
DROP INDEX attachment_unattached;
DROP INDEX attachment_by_run;
DROP TABLE attachment;
",
};
