//! v8 (M2-R2-21, ADR-0011, ADR-0018, ADR-0028 #7): `setting_value`, one opaque JSON value per
//! `(scope_kind, scope_id, key)` with a `version` for compare-and-swap and a lock. The store does
//! not parse `value_json`: kinds, ranges and which keys are sensitive belong to `emza-settings`.
//! `scope_kind` is a closed list of the stable names of ADR-0011 (a new scope needs a new step).
//! `WITHOUT ROWID`: the primary key is the only index every query needs (one scope's keys in
//! order, one key in one scope). Rolling back drops the table and every stored value; the audit
//! rows of the changes stay in `audit_event` (v7).

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "settings",
    version: 8,
    rebuilds_tables: false,
    up: "
CREATE TABLE setting_value (
    scope_kind  TEXT NOT NULL CHECK (scope_kind IN ('user', 'vault', 'project', 'team_instance',
                                                    'membership', 'thread', 'task_run', 'device')),
    scope_id    TEXT NOT NULL CHECK (length(scope_id) > 0),
    key         TEXT NOT NULL CHECK (length(key) > 0),
    value_json  TEXT NOT NULL,
    version     INTEGER NOT NULL CHECK (version >= 1),
    locked      INTEGER NOT NULL DEFAULT 0 CHECK (locked IN (0, 1)),
    lock_reason TEXT CHECK (lock_reason IS NULL OR locked = 1),
    updated_ms  INTEGER NOT NULL,
    PRIMARY KEY (scope_kind, scope_id, key)
) STRICT, WITHOUT ROWID;
",
    down: "
DROP TABLE setting_value;
",
};
