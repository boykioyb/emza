//! Package lifecycle and the registry port (M2-R2-42, ADR-0021 section 3).
//!
//! [`transition`] is the lifecycle as a **pure function** over a closed set of states and events:
//! no boolean combination stands for a state, and every pair not in the table of ADR-0021 is an
//! error that changes nothing. The registry adapter (`emza-storage`) calls it for every change,
//! so the table lives in one place. `uninstalled` is not a state: the package row is removed
//! ([`Next::Removed`]).
//!
//! The registry stores what a package *is* (versions by digest, granted capabilities, pins, a
//! bounded failure counter); it never starts, stops or reads a package (that is `plugin-host`,
//! which does not depend on storage). Every change is compare-and-swap on the package `version`
//! and is audited in the same transaction as the change.

use crate::ports::PortError;
use std::fmt;

/// Longest package id (`<publisher>/<name>`: 32 + 1 + 32), in bytes.
pub const PACKAGE_MAX_ID_BYTES: usize = 65;
/// Longest version text or SDK range, in bytes.
pub const PACKAGE_MAX_TEXT_BYTES: usize = 64;
/// Most capabilities one version or grant may name (as in the manifest).
pub const PACKAGE_MAX_CAPABILITIES: usize = 64;
/// Largest page of [`PackageRegistry::list_page`]. PROVISIONAL.
pub const PACKAGE_MAX_PAGE: u32 = 100;
/// Most pins one package may have. PROVISIONAL.
pub const PACKAGE_MAX_PINS: u32 = 200;

/// What a pending update goes back to on approve or reject.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Resume {
    Enabled,
    Disabled,
}

impl Resume {
    /// Stable name, as stored.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
        }
    }
}

/// Where a package is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PackageState {
    /// Copied and hashed; not authorized to run.
    Installed,
    /// Authorized and allowed to run.
    Enabled,
    /// Turned off by the user; grants are kept.
    Disabled,
    /// An update wants more capabilities than were approved; the old version is kept and the
    /// package does not run until the user decides. `Resume` is what it goes back to.
    PendingApproval(Resume),
    /// Too many provider failures in a row; never turns itself back on.
    Quarantined,
}

impl PackageState {
    /// Stable name, as stored in `package.state`: `installed | enabled | disabled |
    /// pending_approval | quarantined`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Installed => "installed",
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::PendingApproval(_) => "pending_approval",
            Self::Quarantined => "quarantined",
        }
    }

    /// What a pending approval resumes to; `None` for every other state.
    pub const fn resume(self) -> Option<Resume> {
        match self {
            Self::PendingApproval(r) => Some(r),
            _ => None,
        }
    }

    /// Inverse of `(as_str, resume)`; `None` for a pair that is not a state.
    pub fn from_parts(state: &str, resume: Option<&str>) -> Option<Self> {
        let resume = match resume {
            None => None,
            Some("enabled") => Some(Resume::Enabled),
            Some("disabled") => Some(Resume::Disabled),
            Some(_) => return None,
        };
        match (state, resume) {
            ("installed", None) => Some(Self::Installed),
            ("enabled", None) => Some(Self::Enabled),
            ("disabled", None) => Some(Self::Disabled),
            ("pending_approval", Some(r)) => Some(Self::PendingApproval(r)),
            ("quarantined", None) => Some(Self::Quarantined),
            _ => None,
        }
    }
}

impl fmt::Display for PackageState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What happens to a package. The two flags are facts the caller computed from data, not states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PackageEvent {
    /// A valid package is installed (the package does not exist yet).
    Install,
    /// The user enables it; `granted` is true when the grants cover the capabilities of the
    /// version that would run.
    Enable {
        granted: bool,
    },
    Disable,
    /// A new version arrives; `adds_capabilities` is true when its capabilities are not a subset
    /// of the approved ones.
    Update {
        adds_capabilities: bool,
    },
    /// The user approves a pending update.
    Approve,
    /// The user rejects a pending update; the old version stays.
    Reject,
    /// The failure threshold was reached.
    Quarantine,
    /// The user releases a quarantined package.
    Release,
    Uninstall,
}

impl PackageEvent {
    /// Stable name for audit actions.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Enable { .. } => "enable",
            Self::Disable => "disable",
            Self::Update { .. } => "update",
            Self::Approve => "approve",
            Self::Reject => "reject",
            Self::Quarantine => "quarantine",
            Self::Release => "release",
            Self::Uninstall => "uninstall",
        }
    }
}

/// The result of a legal transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// The package is in this state now.
    State(PackageState),
    /// The package and its rows are gone.
    Removed,
}

/// Why an event was refused. Nothing changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionError {
    /// The pair (state, event) is not in the table.
    NotAllowed,
    /// `Enable` without grants that cover the capabilities.
    GrantRequired,
}

impl fmt::Display for TransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAllowed => f.write_str("event is not allowed in this state"),
            Self::GrantRequired => f.write_str("grants do not cover the capabilities"),
        }
    }
}

impl std::error::Error for TransitionError {}

/// The table of ADR-0021 section 3. `from` is `None` for a package that does not exist.
pub fn transition(
    from: Option<PackageState>,
    event: PackageEvent,
) -> Result<Next, TransitionError> {
    use PackageEvent as E;
    use PackageState as S;
    let state = |s| Ok(Next::State(s));
    match (from, event) {
        (None, E::Install) => state(S::Installed),
        (Some(S::Installed), E::Enable { granted })
        | (Some(S::Disabled), E::Enable { granted }) => {
            if granted {
                state(S::Enabled)
            } else {
                Err(TransitionError::GrantRequired)
            }
        }
        (Some(S::Enabled), E::Disable) => state(S::Disabled),
        (Some(S::Enabled), E::Update { adds_capabilities }) => state(if adds_capabilities {
            S::PendingApproval(Resume::Enabled)
        } else {
            S::Enabled
        }),
        (Some(S::Disabled), E::Update { adds_capabilities }) => state(if adds_capabilities {
            S::PendingApproval(Resume::Disabled)
        } else {
            S::Disabled
        }),
        (Some(S::PendingApproval(r)), E::Approve | E::Reject) => state(match r {
            Resume::Enabled => S::Enabled,
            Resume::Disabled => S::Disabled,
        }),
        (Some(S::Enabled), E::Quarantine) => state(S::Quarantined),
        (Some(S::Quarantined), E::Release) => state(S::Disabled),
        (
            Some(S::Installed | S::Enabled | S::Disabled | S::PendingApproval(_) | S::Quarantined),
            E::Uninstall,
        ) => Ok(Next::Removed),
        _ => Err(TransitionError::NotAllowed),
    }
}

/// One version of a package, as the registry knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionInfo {
    /// Package digest (ADR-0021 section 2): 64 lowercase hex characters.
    pub digest: String,
    /// SemVer text of the package version.
    pub version: String,
    /// The SemVer range the package declares for the SDK.
    pub sdk_range: String,
    /// Capabilities the version needs (dotted lowercase names), without duplicates.
    pub capabilities: Vec<String>,
}

/// Role of a stored version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionStatus {
    /// The version that runs (or would run).
    Current,
    /// An update waiting for approval.
    Pending,
    /// Replaced by a newer one; kept for pins and history.
    Retired,
}

impl VersionStatus {
    /// Stable name, as stored.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Pending => "pending",
            Self::Retired => "retired",
        }
    }
}

/// A stored version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionRecord {
    pub info: VersionInfo,
    pub status: VersionStatus,
    pub installed_ms: i64,
}

/// A package as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageRecord {
    /// `<publisher>/<name>`.
    pub id: String,
    pub state: PackageState,
    /// Compare-and-swap counter: 1 at install, +1 with every change of state, version or grants.
    pub version: u64,
    /// The version that runs, always present.
    pub current: VersionRecord,
    /// The update waiting for approval, present exactly in `PendingApproval`.
    pub pending: Option<VersionRecord>,
    /// Capabilities the user granted, sorted.
    pub granted: Vec<String>,
    /// Provider failures in a row, kept across restarts.
    pub failure_count: u32,
    pub created_ms: i64,
    pub updated_ms: i64,
}

/// Who did it and how to find it again, for the audit row. `actor` is a principal taken from the
/// connection, never a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageAudit {
    pub actor: String,
    pub correlation_id: Option<String>,
}

/// A change the user or the host asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageAction {
    /// A new package at this version. `expected_version` must be 0.
    Install(VersionInfo),
    /// Enable. `grant` is the capability set the user approved (as shown to them); empty means
    /// "keep the existing grants". It must cover the capabilities of the current version.
    Enable {
        grant: Vec<String>,
    },
    Disable,
    /// A new version. Capabilities not covered by the grants send the package to
    /// `PendingApproval` and the version waits as `Pending`; otherwise it replaces the current one.
    Update(VersionInfo),
    /// Approves the pending version; `grant` is the set the user saw and must cover it.
    Approve {
        grant: Vec<String>,
    },
    /// Drops the pending version; the old one stays.
    Reject,
    /// Quarantined to `Disabled` (the user then enables it explicitly).
    Release,
    /// Removes the package, its versions, grants and pins.
    Uninstall,
}

/// A change with its compare-and-swap guard and its audit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageCommand {
    pub package_id: String,
    /// The `version` the caller read; 0 only for `Install`.
    pub expected_version: u64,
    pub action: PackageAction,
    pub audit: PackageAudit,
}

/// A page of packages ordered by id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagePage {
    pub items: Vec<PackageRecord>,
    pub next_after_id: Option<String>,
}

/// What a failure report did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FailureOutcome {
    /// Failures in a row now.
    pub count: u32,
    /// The package was quarantined by this report.
    pub quarantined: bool,
}

/// A pin of a package to one version for one user scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackagePin {
    pub package_id: String,
    /// Id of the user scope (`package_pin.scope_kind` is always `user`).
    pub user_id: String,
    pub digest: String,
    pub pinned_ms: i64,
}

/// Checks `<publisher>/<name>`: lowercase kebab labels, 1 to 32 bytes each, one `/`.
pub fn check_package_id(id: &str) -> Result<(), PortError> {
    let ok = id.split_once('/').is_some_and(|(p, n)| {
        let label = |s: &str| {
            !s.is_empty()
                && s.len() <= 32
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        };
        label(p) && label(n) && !n.contains('/')
    });
    if ok {
        Ok(())
    } else {
        Err(PortError {
            code: "E_INVALID_INPUT",
            message: "package id is not <publisher>/<name>".to_owned(),
            retryable: false,
        })
    }
}

/// The package registry. Errors: `E_INVALID_INPUT`, `E_NOT_FOUND`, `E_ALREADY_EXISTS` (install of
/// an id that exists, or an update to a digest the package already has), `E_STALE_VERSION`,
/// `E_INVALID_TRANSITION` (the pair is not in the table), `E_GRANT_REQUIRED`, `E_STORAGE`.
pub trait PackageRegistry {
    /// One package.
    fn get(&self, id: &str) -> Result<Option<PackageRecord>, PortError>;

    /// Packages with an id after `after_id`, ordered by id, at most `limit` (1 to
    /// [`PACKAGE_MAX_PAGE`]).
    fn list_page(&self, after_id: Option<&str>, limit: u32) -> Result<PackagePage, PortError>;

    /// Applies one change: runs [`transition`], compares `expected_version`, writes the rows and
    /// the audit row in one transaction. `Next::Removed` is returned as `Ok(None)`.
    fn apply(&mut self, command: &PackageCommand) -> Result<Option<PackageRecord>, PortError>;

    /// Counts one provider failure in a row. When the count reaches `threshold` (at least 1) and
    /// the package is `Enabled`, it is quarantined in the same transaction and the change is
    /// audited as `actor`. Counting alone is not audited. Any other state only counts.
    fn record_provider_failure(
        &mut self,
        id: &str,
        threshold: u32,
        audit: &PackageAudit,
    ) -> Result<FailureOutcome, PortError>;

    /// A provider run that worked: the failures in a row go back to 0.
    fn record_provider_success(&mut self, id: &str) -> Result<(), PortError>;

    /// Pins `user_id` to the `digest` of a current or retired version of the package, replacing
    /// an earlier pin. `E_NOT_FOUND` when the package or the version is not there.
    fn put_pin(
        &mut self,
        id: &str,
        user_id: &str,
        digest: &str,
        audit: &PackageAudit,
    ) -> Result<PackagePin, PortError>;

    /// Removes a pin; `Ok(false)` when there was none.
    fn clear_pin(
        &mut self,
        id: &str,
        user_id: &str,
        audit: &PackageAudit,
    ) -> Result<bool, PortError>;

    /// The pins of a package, ordered by user id, at most [`PACKAGE_MAX_PINS`].
    fn pins(&self, id: &str) -> Result<Vec<PackagePin>, PortError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_of_adr_0021_section_3() {
        use PackageEvent as E;
        use PackageState as S;
        let st = |s| Ok(Next::State(s));
        assert_eq!(transition(None, E::Install), st(S::Installed));
        assert_eq!(
            transition(Some(S::Installed), E::Enable { granted: true }),
            st(S::Enabled)
        );
        assert_eq!(
            transition(Some(S::Installed), E::Enable { granted: false }),
            Err(TransitionError::GrantRequired)
        );
        assert_eq!(
            transition(
                Some(S::Enabled),
                E::Update {
                    adds_capabilities: true
                }
            ),
            st(S::PendingApproval(Resume::Enabled))
        );
        assert_eq!(
            transition(Some(S::PendingApproval(Resume::Disabled)), E::Reject),
            st(S::Disabled)
        );
        assert_eq!(
            transition(Some(S::Quarantined), E::Release),
            st(S::Disabled)
        );
        assert_eq!(
            transition(Some(S::Quarantined), E::Disable),
            Err(TransitionError::NotAllowed)
        );
        assert_eq!(
            transition(Some(S::Disabled), E::Uninstall),
            Ok(Next::Removed)
        );
        assert_eq!(
            transition(None, E::Uninstall),
            Err(TransitionError::NotAllowed)
        );
    }

    #[test]
    fn state_parts_round_trip() {
        for s in [
            PackageState::Installed,
            PackageState::Enabled,
            PackageState::Disabled,
            PackageState::PendingApproval(Resume::Enabled),
            PackageState::PendingApproval(Resume::Disabled),
            PackageState::Quarantined,
        ] {
            assert_eq!(
                PackageState::from_parts(s.as_str(), s.resume().map(Resume::as_str)),
                Some(s)
            );
        }
        assert_eq!(PackageState::from_parts("enabled", Some("enabled")), None);
    }
}
