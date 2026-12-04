//! v11 (M3-T04, ADR-0031, ADR-0028 #7): `account` and `account_model`.
//!
//! An account row is a **reference** to a profile directory plus bookkeeping; no column holds a
//! token, an API key or credential content (the structure test `account_schema.rs` lists the
//! columns). `profile_ref` is relative to the data directory: the CHECK refuses a leading `/`, a
//! `..`, a backslash and a NUL, and a `UNIQUE` index keeps two accounts from sharing one profile
//! directory (which would mix their credentials). `status` and `mode` are closed lists. Models are
//! a cache of what discovery found and go with their account (`ON DELETE CASCADE`); the account
//! itself is never deleted by a cascade: a membership that uses it (v12, no cascade) blocks the
//! delete. Rolling back drops both tables; the profile directories on disk are untouched.

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "account",
    version: 11,
    rebuilds_tables: false,
    up: "
CREATE TABLE account (
    id                TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 64),
    provider          TEXT NOT NULL CHECK (length(provider) > 0),
    label             TEXT NOT NULL,
    mode              TEXT NOT NULL CHECK (mode IN ('subscription', 'api_key')),
    profile_ref       TEXT NOT NULL CHECK (length(profile_ref) > 0
                                           AND substr(profile_ref, 1, 1) <> '/'
                                           AND instr(profile_ref, '..') = 0
                                           AND instr(profile_ref, char(92)) = 0
                                           AND instr(profile_ref, char(0)) = 0),
    status            TEXT NOT NULL DEFAULT 'unknown'
                           CHECK (status IN ('unknown', 'ready', 'auth_required', 'error')),
    status_checked_ms INTEGER,
    created_ms        INTEGER NOT NULL,
    version           INTEGER NOT NULL CHECK (version >= 1)
) STRICT;
CREATE UNIQUE INDEX account_profile_ref_unique ON account(profile_ref);
CREATE TABLE account_model (
    account_id   TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    model_id     TEXT NOT NULL CHECK (length(model_id) > 0),
    source       TEXT NOT NULL CHECK (length(source) > 0),
    fetched_ms   INTEGER NOT NULL,
    entitlement  TEXT NOT NULL DEFAULT 'unknown',
    billing_note TEXT,
    PRIMARY KEY (account_id, model_id)
) STRICT, WITHOUT ROWID;
",
    down: "
DROP TABLE account_model;
DROP TABLE account;
",
};
