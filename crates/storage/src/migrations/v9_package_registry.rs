//! v9 (M2-R2-42, ADR-0021, ADR-0028 #7): the package registry.
//!
//! - `package`: one row per installed package, its lifecycle state (a closed list; the machine is
//!   `emza_application::package::transition`), the compare-and-swap `version` and the provider
//!   failure counter, which lives here so it survives a restart of the daemon. `resume_state` is
//!   set exactly in `pending_approval` (what the package goes back to on approve or reject).
//! - `package_version`: the versions the registry knows, by content digest. At most one is
//!   `current` and one `pending` (partial unique indexes). A `retired` version is kept for pins.
//! - `package_version_capability`: what each version needs. Relational, not a JSON blob.
//! - `package_grant`: what the user approved. Installing a package grants nothing.
//! - `package_pin`: a user's pin to one version of a package (`scope_kind` is `user` only).
//!
//! Deleting a package cascades to everything above; the audit rows stay in `audit_event`.
//! Rolling back drops the registry and its history.

use super::Migration;

pub(super) const STEP: Migration = Migration {
    name: "package_registry",
    version: 9,
    rebuilds_tables: false,
    up: "
CREATE TABLE package (
    id            TEXT PRIMARY KEY CHECK (length(id) BETWEEN 3 AND 65),
    state         TEXT NOT NULL CHECK (state IN ('installed', 'enabled', 'disabled',
                                                 'pending_approval', 'quarantined')),
    resume_state  TEXT CHECK (resume_state IN ('enabled', 'disabled')),
    version       INTEGER NOT NULL CHECK (version >= 1),
    failure_count INTEGER NOT NULL DEFAULT 0 CHECK (failure_count >= 0),
    created_ms    INTEGER NOT NULL,
    updated_ms    INTEGER NOT NULL,
    CHECK ((state = 'pending_approval') = (resume_state IS NOT NULL))
) STRICT;
CREATE TABLE package_version (
    package_id   TEXT NOT NULL REFERENCES package(id) ON DELETE CASCADE,
    digest       TEXT NOT NULL CHECK (length(digest) = 64),
    version_text TEXT NOT NULL CHECK (length(version_text) > 0),
    sdk_range    TEXT NOT NULL CHECK (length(sdk_range) > 0),
    status       TEXT NOT NULL CHECK (status IN ('current', 'pending', 'retired')),
    installed_ms INTEGER NOT NULL,
    PRIMARY KEY (package_id, digest)
) STRICT;
CREATE UNIQUE INDEX package_version_one_current ON package_version(package_id)
    WHERE status = 'current';
CREATE UNIQUE INDEX package_version_one_pending ON package_version(package_id)
    WHERE status = 'pending';
CREATE TABLE package_version_capability (
    package_id TEXT NOT NULL,
    digest     TEXT NOT NULL,
    capability TEXT NOT NULL CHECK (length(capability) > 0),
    PRIMARY KEY (package_id, digest, capability),
    FOREIGN KEY (package_id, digest) REFERENCES package_version(package_id, digest)
        ON DELETE CASCADE
) STRICT, WITHOUT ROWID;
CREATE TABLE package_grant (
    package_id TEXT NOT NULL REFERENCES package(id) ON DELETE CASCADE,
    capability TEXT NOT NULL CHECK (length(capability) > 0),
    granted_ms INTEGER NOT NULL,
    granted_by TEXT NOT NULL CHECK (length(granted_by) > 0),
    PRIMARY KEY (package_id, capability)
) STRICT, WITHOUT ROWID;
CREATE TABLE package_pin (
    package_id TEXT NOT NULL,
    scope_kind TEXT NOT NULL CHECK (scope_kind = 'user'),
    scope_id   TEXT NOT NULL CHECK (length(scope_id) > 0),
    digest     TEXT NOT NULL,
    pinned_ms  INTEGER NOT NULL,
    PRIMARY KEY (package_id, scope_kind, scope_id),
    FOREIGN KEY (package_id, digest) REFERENCES package_version(package_id, digest)
        ON DELETE CASCADE
) STRICT, WITHOUT ROWID;
",
    down: "
DROP TABLE package_pin;
DROP TABLE package_grant;
DROP TABLE package_version_capability;
DROP TABLE package_version;
DROP TABLE package;
",
};
