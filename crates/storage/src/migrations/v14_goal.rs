//! v14 (M4-T02): `goal`.
//!
//! A goal belongs to exactly one project and may be anchored to one thread. `original_request` is
//! immutable at the port level; revisions replace `title`/`contract_json` through compare-and-swap
//! so concurrent writers fail explicitly. The contract is opaque JSON text at this layer; parsing
//! and acceptance evaluation belong to governance. There are no secret/credential columns. Rolling
//! back drops only the goal table.

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "goal",
    version: 14,
    rebuilds_tables: false,
    up: "
CREATE TABLE goal (
    id               TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 64),
    project_id       TEXT NOT NULL REFERENCES project(id),
    thread_id        TEXT REFERENCES thread(id),
    title            TEXT NOT NULL CHECK (length(title) > 0),
    original_request TEXT NOT NULL CHECK (length(original_request) > 0),
    contract_json    TEXT NOT NULL CHECK (length(contract_json) > 0),
    status           TEXT NOT NULL DEFAULT 'draft'
                          CHECK (status IN ('draft','active','paused','verified','failed','cancelled')),
    version          INTEGER NOT NULL CHECK (version >= 1),
    created_ms       INTEGER NOT NULL,
    updated_ms       INTEGER NOT NULL
) STRICT;
CREATE INDEX goal_by_project ON goal(project_id, id);
CREATE INDEX goal_by_thread ON goal(thread_id) WHERE thread_id IS NOT NULL;
",
    down: "
DROP INDEX goal_by_thread;
DROP INDEX goal_by_project;
DROP TABLE goal;
",
};
