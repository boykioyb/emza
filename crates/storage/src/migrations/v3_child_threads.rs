//! v3 (ADR-0022): a thread may have a parent thread, at most two levels, same group. The
//! triggers keep that true for every writer, not only for this crate's `create_child_thread`:
//! the parent must exist, be a root (`parent_id IS NULL`) and share the group; a thread that
//! has children cannot become a child; a group cannot change under a parent/child pair. One
//! message for all of it: callers must not learn which rule failed.
//! Rolling back makes every child a root (messages and runs are untouched).

use super::Migration;

pub(super) const STEP: Migration = Migration {
        name: "child_threads",
        version: 3,
        rebuilds_tables: false,
        up: "
ALTER TABLE thread ADD COLUMN parent_id TEXT REFERENCES thread(id);
CREATE INDEX thread_by_parent ON thread(parent_id, last_activity_ms DESC, id);
CREATE TRIGGER thread_parent_insert BEFORE INSERT ON thread
WHEN NEW.parent_id IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'invalid parent thread') WHERE NOT EXISTS (
        SELECT 1 FROM thread p
         WHERE p.id = NEW.parent_id AND p.parent_id IS NULL AND p.group_id = NEW.group_id);
END;
CREATE TRIGGER thread_parent_update BEFORE UPDATE OF parent_id, group_id ON thread
BEGIN
    SELECT RAISE(ABORT, 'invalid parent thread') WHERE NEW.parent_id IS NOT NULL AND (
        NEW.parent_id = NEW.id
        OR EXISTS (SELECT 1 FROM thread c WHERE c.parent_id = OLD.id)
        OR NOT EXISTS (
            SELECT 1 FROM thread p
             WHERE p.id = NEW.parent_id AND p.parent_id IS NULL AND p.group_id = NEW.group_id));
    SELECT RAISE(ABORT, 'invalid parent thread')
     WHERE NEW.group_id <> OLD.group_id
       AND EXISTS (SELECT 1 FROM thread c WHERE c.parent_id = OLD.id AND c.group_id <> NEW.group_id);
END;
",
        down: "
DROP TRIGGER thread_parent_update;
DROP TRIGGER thread_parent_insert;
DROP INDEX thread_by_parent;
ALTER TABLE thread DROP COLUMN parent_id;
",
    };
