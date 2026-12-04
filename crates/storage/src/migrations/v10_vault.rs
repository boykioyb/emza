//! v10 (M2-R2-32, ADR-0020, ADR-0028 #7): the vault, its documents, its grants and the full-text
//! index.
//!
//! - `vault`: a tenant and data boundary. Every other vault table names one.
//! - `vault_project`, `vault_thread`: which projects and threads a vault holds. Until a project
//!   or thread belongs to a vault in the main tree (M3), this link is the vault side of that
//!   relation (ADR-0020 option A). A document's foreign keys run through it, so a document of
//!   vault A cannot point at a project or thread attached to vault B only.
//! - `vault_doc`: `vault_id` NOT NULL, `project_id` and `thread_id` optional, and `thread_id` only
//!   with a `project_id` (CHECK). The composite foreign keys are not enforced while a column of
//!   them is NULL (SQLite `MATCH SIMPLE`), which is what makes the narrower scopes optional.
//!   `n` is the rowid and the FTS rowid; the id is `vd<n>` (the same device as `message`).
//! - `vault_acl`: grants `(principal, scope, action, effect)`. A unique index over the scope with
//!   `COALESCE` makes a grant idempotent although `project_id` and `thread_id` may be NULL.
//! - `vault_doc_fts`: FTS5 over title and body, external content (the text lives once, in
//!   `vault_doc`), kept by triggers. The tokenizer is `unicode61 remove_diacritics 0`; how it treats
//!   Vietnamese is not measured (Unknown, plan 5.3). Scope is never a column of the index: every
//!   search joins `vault_doc` on `rowid` and filters there.
//!
//! Rolling back drops all of it with its documents and grants; `audit_event` rows stay.

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "vault",
    version: 10,
    rebuilds_tables: false,
    up: "
CREATE TABLE vault (
    id         TEXT PRIMARY KEY CHECK (length(id) > 0),
    created_ms INTEGER NOT NULL
) STRICT;
CREATE TABLE vault_project (
    vault_id   TEXT NOT NULL REFERENCES vault(id),
    project_id TEXT NOT NULL REFERENCES project(id),
    PRIMARY KEY (vault_id, project_id)
) STRICT, WITHOUT ROWID;
CREATE TABLE vault_thread (
    vault_id   TEXT NOT NULL,
    project_id TEXT NOT NULL,
    thread_id  TEXT NOT NULL REFERENCES thread(id),
    PRIMARY KEY (vault_id, project_id, thread_id),
    FOREIGN KEY (vault_id, project_id) REFERENCES vault_project(vault_id, project_id)
) STRICT, WITHOUT ROWID;
CREATE TABLE vault_doc (
    n          INTEGER PRIMARY KEY AUTOINCREMENT,
    id         TEXT GENERATED ALWAYS AS ('vd' || n) VIRTUAL,
    vault_id   TEXT NOT NULL REFERENCES vault(id),
    project_id TEXT,
    thread_id  TEXT,
    title      TEXT NOT NULL,
    body       TEXT NOT NULL,
    version    INTEGER NOT NULL CHECK (version >= 1),
    created_ms INTEGER NOT NULL,
    updated_ms INTEGER NOT NULL,
    CHECK (thread_id IS NULL OR project_id IS NOT NULL),
    FOREIGN KEY (vault_id, project_id) REFERENCES vault_project(vault_id, project_id),
    FOREIGN KEY (vault_id, project_id, thread_id)
        REFERENCES vault_thread(vault_id, project_id, thread_id)
) STRICT;
CREATE INDEX vault_doc_by_scope ON vault_doc(vault_id, created_ms, n);
CREATE INDEX vault_doc_by_project ON vault_doc(vault_id, project_id, thread_id, created_ms, n);
CREATE TABLE vault_acl (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    principal_id TEXT NOT NULL CHECK (length(principal_id) > 0),
    vault_id     TEXT NOT NULL REFERENCES vault(id),
    project_id   TEXT,
    thread_id    TEXT,
    action       TEXT NOT NULL CHECK (action IN ('read', 'search', 'list', 'create', 'update',
                                                 'grant')),
    effect       TEXT NOT NULL CHECK (effect IN ('allow', 'deny')),
    created_ms   INTEGER NOT NULL,
    CHECK (thread_id IS NULL OR project_id IS NOT NULL)
) STRICT;
CREATE UNIQUE INDEX vault_acl_unique ON vault_acl(principal_id, vault_id,
    COALESCE(project_id, ''), COALESCE(thread_id, ''), action, effect);
CREATE VIRTUAL TABLE vault_doc_fts USING fts5(
    title, body,
    content = 'vault_doc', content_rowid = 'n',
    tokenize = 'unicode61 remove_diacritics 0'
);
CREATE TRIGGER vault_doc_fts_insert AFTER INSERT ON vault_doc
BEGIN
    INSERT INTO vault_doc_fts(rowid, title, body) VALUES (new.n, new.title, new.body);
END;
CREATE TRIGGER vault_doc_fts_delete AFTER DELETE ON vault_doc
BEGIN
    INSERT INTO vault_doc_fts(vault_doc_fts, rowid, title, body)
    VALUES ('delete', old.n, old.title, old.body);
END;
CREATE TRIGGER vault_doc_fts_update AFTER UPDATE OF title, body ON vault_doc
BEGIN
    INSERT INTO vault_doc_fts(vault_doc_fts, rowid, title, body)
    VALUES ('delete', old.n, old.title, old.body);
    INSERT INTO vault_doc_fts(rowid, title, body) VALUES (new.n, new.title, new.body);
END;
",
    down: "
DROP TRIGGER vault_doc_fts_update;
DROP TRIGGER vault_doc_fts_delete;
DROP TRIGGER vault_doc_fts_insert;
DROP TABLE vault_doc_fts;
DROP TABLE vault_acl;
DROP TABLE vault_doc;
DROP TABLE vault_thread;
DROP TABLE vault_project;
DROP TABLE vault;
",
};
