use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "threads_and_messages",
    version: 1,
    rebuilds_tables: false,
    up: "
CREATE TABLE grp (
    id         TEXT PRIMARY KEY,
    title      TEXT NOT NULL,
    created_ms INTEGER NOT NULL
) STRICT;
CREATE TABLE thread (
    id               TEXT PRIMARY KEY,
    group_id         TEXT NOT NULL REFERENCES grp(id),
    title            TEXT NOT NULL,
    created_ms       INTEGER NOT NULL,
    last_activity_ms INTEGER NOT NULL
) STRICT;
CREATE INDEX thread_by_group ON thread(group_id, last_activity_ms DESC, id);
CREATE TABLE message (
    n          INTEGER PRIMARY KEY AUTOINCREMENT,
    id         TEXT GENERATED ALWAYS AS ('m' || n) VIRTUAL,
    thread_id  TEXT NOT NULL REFERENCES thread(id),
    author     TEXT NOT NULL CHECK (author IN ('user', 'bot')),
    body       TEXT NOT NULL,
    created_ms INTEGER NOT NULL
) STRICT;
CREATE INDEX message_by_thread ON message(thread_id, n);
CREATE TABLE run (
    id         TEXT PRIMARY KEY,
    thread_id  TEXT NOT NULL REFERENCES thread(id),
    state      TEXT NOT NULL CHECK (state IN ('queued','starting','streaming','tool_running',
                 'interrupting','interrupted','completed','failed','disconnected','lost')),
    created_ms INTEGER NOT NULL,
    updated_ms INTEGER NOT NULL
) STRICT;
CREATE INDEX run_by_thread ON run(thread_id);
CREATE TABLE run_event (
    run_id  TEXT NOT NULL REFERENCES run(id),
    seq     INTEGER NOT NULL CHECK (seq > 0),
    kind    TEXT NOT NULL,
    payload TEXT NOT NULL,
    at_ms   INTEGER NOT NULL,
    PRIMARY KEY (run_id, seq)
) STRICT, WITHOUT ROWID;
",
    down: "
DROP TABLE run_event;
DROP TABLE run;
DROP TABLE message;
DROP TABLE thread;
DROP TABLE grp;
",
};
