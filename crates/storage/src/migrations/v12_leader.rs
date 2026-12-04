//! v12 (M3-T05, ADR-0032, ADR-0028 #7): `bot_definition`, `membership` and
//! `project.primary_leader_membership_id`.
//!
//! **No table is rebuilt** (`rebuilds_tables` stays false). SQLite cannot add a foreign key to an
//! existing table by `ALTER`, except as a column constraint with a NULL default, and that is
//! exactly this column: `ALTER TABLE project ADD COLUMN primary_leader_membership_id TEXT
//! REFERENCES membership(id)`. Existing projects get NULL (ADR-0032 #8: no Leader is made for
//! them). What a plain foreign key cannot say, that the membership belongs to **this** project and
//! is a leader, is a pair of `BEFORE` triggers on `project` (insert and update of the column) and
//! one on `membership` (it cannot move to another project or stop being a leader while a project
//! points at it). A rebuild of `project` was the alternative: it would carry a composite foreign
//! key `(id, primary_leader_membership_id)` to `membership(project_id, id)`, at the price of the
//! foreign-key-off procedure of ADR-0024 #4 over the table everything points at, for the same
//! guarantee.
//!
//! `membership_one_leader_per_project` (a partial unique index) is the "no two leaders in a solo
//! project" rule; M4 teams replace it. `membership.account_id` is NULL or an `account` (v11), with
//! **no cascade**: removing an account a membership uses is refused. Whether a NULL account is
//! allowed for a given package is the service's rule (ADR-0032 #10), not the store's. Rolling back
//! drops the column (the leaders chosen are lost), the triggers and both tables.

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "leader",
    version: 12,
    rebuilds_tables: false,
    up: "
CREATE TABLE bot_definition (
    id            TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 64),
    name          TEXT NOT NULL CHECK (length(name) > 0),
    provider      TEXT NOT NULL CHECK (length(provider) > 0),
    default_model TEXT,
    avatar_key    TEXT,
    version       INTEGER NOT NULL CHECK (version >= 1)
) STRICT;
CREATE TABLE membership (
    id                TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 64),
    project_id        TEXT NOT NULL REFERENCES project(id),
    bot_definition_id TEXT NOT NULL REFERENCES bot_definition(id),
    account_id        TEXT REFERENCES account(id),
    role              TEXT NOT NULL CHECK (length(role) > 0),
    created_ms        INTEGER NOT NULL
) STRICT;
CREATE INDEX membership_by_project ON membership(project_id, created_ms, id);
CREATE INDEX membership_by_account ON membership(account_id) WHERE account_id IS NOT NULL;
CREATE UNIQUE INDEX membership_one_leader_per_project ON membership(project_id)
    WHERE role = 'leader';
ALTER TABLE project ADD COLUMN primary_leader_membership_id TEXT REFERENCES membership(id);
CREATE TRIGGER project_primary_leader_insert BEFORE INSERT ON project
WHEN NEW.primary_leader_membership_id IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'primary leader must be a leader membership of this project')
     WHERE NOT EXISTS (SELECT 1 FROM membership m
                        WHERE m.id = NEW.primary_leader_membership_id
                          AND m.project_id = NEW.id AND m.role = 'leader');
END;
CREATE TRIGGER project_primary_leader_update BEFORE UPDATE OF primary_leader_membership_id ON project
WHEN NEW.primary_leader_membership_id IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'primary leader must be a leader membership of this project')
     WHERE NOT EXISTS (SELECT 1 FROM membership m
                        WHERE m.id = NEW.primary_leader_membership_id
                          AND m.project_id = NEW.id AND m.role = 'leader');
END;
CREATE TRIGGER membership_primary_leader_stays BEFORE UPDATE OF project_id, role ON membership
WHEN (NEW.project_id <> OLD.project_id OR NEW.role <> 'leader')
 AND EXISTS (SELECT 1 FROM project p WHERE p.primary_leader_membership_id = OLD.id)
BEGIN
    SELECT RAISE(ABORT, 'membership is the primary leader of its project');
END;
",
    down: "
DROP TRIGGER membership_primary_leader_stays;
DROP TRIGGER project_primary_leader_update;
DROP TRIGGER project_primary_leader_insert;
ALTER TABLE project DROP COLUMN primary_leader_membership_id;
DROP INDEX membership_one_leader_per_project;
DROP INDEX membership_by_account;
DROP INDEX membership_by_project;
DROP TABLE membership;
DROP TABLE bot_definition;
",
};
