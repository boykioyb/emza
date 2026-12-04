//! v4 (contract 11, ADR-0024): projects. `grp.project_id` is NOT NULL and a foreign key, which
//! SQLite will not add to an existing table (`ADD COLUMN` takes `NOT NULL` only with a
//! non-null default, and `REFERENCES` only with a null one), so `grp` is rebuilt: the new table
//! is filled and swapped in, the old one dropped (`rebuilds_tables`). Every group that exists
//! moves into the default project, which the step creates; it is dated from the data (its oldest
//! group, its newest thread) and `0` when there is none, which `SqliteStore` stamps with its
//! clock the first time it opens the database. Rolling back drops the project column (which
//! project a group was in is lost) and the table. The two partial indexes on `thread` serve the
//! feeds of contract 10 (the root threads of a group and the child threads of a parent, newest
//! created first): without them each page sorted the whole group (see ADR-0024, "Đo hiệu năng").

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "projects",
    version: 4,
    rebuilds_tables: true,
    up: concat!(
        "
CREATE TABLE project (
    id               TEXT PRIMARY KEY,
    title            TEXT NOT NULL,
    created_ms       INTEGER NOT NULL,
    last_activity_ms INTEGER NOT NULL
) STRICT;
CREATE INDEX project_by_activity ON project(last_activity_ms DESC, id);
INSERT INTO project(id, title, created_ms, last_activity_ms)
SELECT '",
        default_project_id!(),
        "', '",
        default_project_title!(),
        "', c.created,
       MAX(c.created, COALESCE((SELECT MAX(last_activity_ms) FROM thread), c.created))
  FROM (SELECT COALESCE((SELECT MIN(created_ms) FROM grp), 0) AS created) c;
CREATE TABLE grp_v4 (
    id         TEXT PRIMARY KEY,
    title      TEXT NOT NULL,
    created_ms INTEGER NOT NULL,
    project_id TEXT NOT NULL REFERENCES project(id)
) STRICT;
INSERT INTO grp_v4(id, title, created_ms, project_id)
SELECT id, title, created_ms, '",
        default_project_id!(),
        "' FROM grp;
DROP TABLE grp;
ALTER TABLE grp_v4 RENAME TO grp;
CREATE INDEX grp_by_project ON grp(project_id, created_ms DESC, id);
CREATE INDEX thread_roots_by_created ON thread(group_id, created_ms DESC, id DESC)
    WHERE parent_id IS NULL;
CREATE INDEX thread_children_by_created ON thread(parent_id, created_ms DESC, id DESC)
    WHERE parent_id IS NOT NULL;
"
    ),
    down: "
DROP INDEX thread_children_by_created;
DROP INDEX thread_roots_by_created;
DROP INDEX grp_by_project;
ALTER TABLE grp DROP COLUMN project_id;
DROP INDEX project_by_activity;
DROP TABLE project;
",
};
