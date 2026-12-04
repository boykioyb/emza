//! v7 (M2-R2-02, ADR-0018): `audit_event`, the append-only record of who did what to which
//! resource (settings changes, vault decisions, package grants). One table for every capability
//! instead of a log per feature. The two triggers make UPDATE and DELETE fail for every writer;
//! they are a fence against mistakes and against code in this process, not against someone
//! holding the database file (that is the job of the file permissions and, later, M4-03a).
//! `id` is `AUTOINCREMENT`, so an id is never reused and the order of ids is the order of
//! appends. `before_json` and `after_json` arrive already redacted by the caller. Rolling back
//! drops the table and its history.

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "audit_event",
    version: 7,
    rebuilds_tables: false,
    up: "
CREATE TABLE audit_event (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    at_ms          INTEGER NOT NULL,
    actor          TEXT NOT NULL CHECK (length(actor) > 0),
    scope          TEXT NOT NULL CHECK (length(scope) > 0),
    action         TEXT NOT NULL CHECK (length(action) > 0),
    resource       TEXT NOT NULL,
    result         TEXT NOT NULL CHECK (result IN ('allowed', 'denied', 'failed')),
    before_json    TEXT,
    after_json     TEXT,
    schema_version INTEGER NOT NULL,
    correlation_id TEXT
) STRICT;
CREATE INDEX audit_event_by_scope ON audit_event(scope, id DESC);
CREATE TRIGGER audit_event_no_update BEFORE UPDATE ON audit_event
BEGIN
    SELECT RAISE(ABORT, 'audit_event is append-only');
END;
CREATE TRIGGER audit_event_no_delete BEFORE DELETE ON audit_event
BEGIN
    SELECT RAISE(ABORT, 'audit_event is append-only');
END;
",
    down: "
DROP TABLE audit_event;
",
};
