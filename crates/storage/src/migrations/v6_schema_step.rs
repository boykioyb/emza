//! v6 (M2-R2-01, ADR-0018): the ledger of applied steps. `user_version` says how many steps ran;
//! `schema_step` says which ones, by name, so a database whose step N was another step than this
//! build's N (a number reissued between branches, a hand-edited file) is refused instead of
//! getting the later steps applied on a wrong base. The runner fills it: this step creates the
//! table, and the runner then records every step up to this one (`applied_ms` 0 for v1 to v5,
//! which ran before the ledger existed and have no recorded time), and one row per later step in
//! the step's own transaction. Rolling back drops the table (the ledger is lost, the schema
//! stays); emergency use only, with a backup.

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "schema_step",
    version: 6,
    rebuilds_tables: false,
    up: "
CREATE TABLE schema_step (
    version    INTEGER PRIMARY KEY CHECK (version > 0),
    name       TEXT NOT NULL CHECK (length(name) > 0),
    applied_ms INTEGER NOT NULL
) STRICT;
",
    down: "
DROP TABLE schema_step;
",
};
