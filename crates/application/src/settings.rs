//! Port of the settings store (M2-R2-21, ADR-0011, ADR-0018).
//!
//! The store keeps one **opaque** JSON text per `(scope, key)`. It does not parse it, check its
//! type or its range, and does not know which keys are sensitive: all of that is the business of
//! `emza-settings` (declarations, validation, the resolver), which does not depend on storage
//! either (capability crates never depend on each other, F3). The composition root joins them.
//!
//! Every method names its scope: there is no call that reads or writes "everywhere". A scope is a
//! [`ScopeKind`] plus a `scope_id`. The kinds are the stable strings of ADR-0011 (`user`, `vault`,
//! `project`, `team_instance`, `membership`, `thread`, `task_run`, `device`); `Default` is never
//! stored, it is the declaration's own default.
//!
//! Writes are compare-and-swap on `version` and are audited **in the same transaction** as the
//! change (`audit_event`, ADR-0018): either both are stored or neither. The caller redacts
//! `before_json` and `after_json`; the store refuses text that looks like a secret but cannot know
//! a secret that has no shape.

use crate::ports::PortError;
use std::fmt;

/// Longest key, in bytes. PROVISIONAL.
pub const SETTING_MAX_KEY_BYTES: usize = 128;
/// Longest `scope_id`, in bytes. PROVISIONAL.
pub const SETTING_MAX_SCOPE_ID_BYTES: usize = 128;
/// Largest `value_json`, in bytes (the audit payload limit, so a value can always be audited).
pub const SETTING_MAX_VALUE_BYTES: usize = 16 * 1024;
/// Longest `lock_reason`, in bytes. PROVISIONAL.
pub const SETTING_MAX_LOCK_REASON_BYTES: usize = 256;
/// Largest page of [`SettingsRepository::list_page`]. PROVISIONAL.
pub const SETTING_MAX_PAGE: u32 = 200;
/// Most scopes one [`SettingsRepository::layers`] call may name (the chain has 8 plus `device`).
pub const SETTING_MAX_LAYERS: usize = 16;

fn invalid(message: &str) -> PortError {
    PortError {
        code: "E_INVALID_INPUT",
        message: message.to_owned(),
        retryable: false,
    }
}

/// The kind of a scope, as a stable string (`as_str`). Mirrors the scopes of ADR-0011; kept here
/// so storage needs no dependency on `emza-settings`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ScopeKind {
    User,
    Vault,
    Project,
    TeamInstance,
    Membership,
    Thread,
    TaskRun,
    Device,
}

impl ScopeKind {
    /// Every kind.
    pub const ALL: [Self; 8] = [
        Self::User,
        Self::Vault,
        Self::Project,
        Self::TeamInstance,
        Self::Membership,
        Self::Thread,
        Self::TaskRun,
        Self::Device,
    ];

    /// The stable string stored in `setting_value.scope_kind`: `user | vault | project |
    /// team_instance | membership | thread | task_run | device`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Vault => "vault",
            Self::Project => "project",
            Self::TeamInstance => "team_instance",
            Self::Membership => "membership",
            Self::Thread => "thread",
            Self::TaskRun => "task_run",
            Self::Device => "device",
        }
    }

    /// Inverse of [`ScopeKind::as_str`].
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.as_str() == s)
    }
}

impl fmt::Display for ScopeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One scope: a kind and the id of the thing of that kind (the local user's id, a vault id, a
/// thread id, a device id...). The id is opaque to the store.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ScopeRef {
    kind: ScopeKind,
    id: String,
}

impl ScopeRef {
    /// Validates `id`: 1 to [`SETTING_MAX_SCOPE_ID_BYTES`] bytes, no control character.
    pub fn new(kind: ScopeKind, id: &str) -> Result<Self, PortError> {
        if id.is_empty()
            || id.len() > SETTING_MAX_SCOPE_ID_BYTES
            || id.chars().any(char::is_control)
        {
            return Err(invalid(
                "scope id is empty, too long or has a control character",
            ));
        }
        Ok(Self {
            kind,
            id: id.to_owned(),
        })
    }

    /// The kind.
    pub fn kind(&self) -> ScopeKind {
        self.kind
    }

    /// The id.
    pub fn id(&self) -> &str {
        &self.id
    }
}

/// Checks a key: 1 to [`SETTING_MAX_KEY_BYTES`] bytes, no control character.
pub fn check_setting_key(key: &str) -> Result<(), PortError> {
    if key.is_empty() || key.len() > SETTING_MAX_KEY_BYTES || key.chars().any(char::is_control) {
        return Err(invalid(
            "setting key is empty, too long or has a control character",
        ));
    }
    Ok(())
}

/// A stored value with its bookkeeping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSetting {
    pub scope: ScopeRef,
    pub key: String,
    /// Opaque JSON text, exactly as written.
    pub value_json: String,
    /// Starts at 1 and grows by 1 with every `set`. Clearing a value and setting it again starts
    /// again at 1 (known limit: a writer holding the version from before the clear and the
    /// re-set would not be told it is stale).
    pub version: u64,
    pub locked: bool,
    /// Why it is locked; only when `locked`.
    pub lock_reason: Option<String>,
    /// UTC epoch milliseconds of the last change, from the store's clock.
    pub updated_ms: i64,
}

/// What the audit row of a change carries. The caller has already redacted the payloads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingAudit {
    /// Who acted (a principal id taken from the connection, never a display name).
    pub actor: String,
    pub correlation_id: Option<String>,
    /// The value before, redacted; `None` when there was none.
    pub before_json: Option<String>,
    /// The value after, redacted; `None` for a clear.
    pub after_json: Option<String>,
}

/// A write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetSetting {
    pub scope: ScopeRef,
    pub key: String,
    /// Opaque JSON text, at most [`SETTING_MAX_VALUE_BYTES`], no NUL.
    pub value_json: String,
    /// The version the caller read: `0` means "there is no value yet". A different stored version
    /// is `E_STALE_VERSION` and nothing changes.
    pub expected_version: u64,
    pub locked: bool,
    /// Only with `locked`; at most [`SETTING_MAX_LOCK_REASON_BYTES`].
    pub lock_reason: Option<String>,
    pub audit: SettingAudit,
}

/// A page of one scope's values, ordered by key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsPage {
    pub items: Vec<StoredSetting>,
    /// Pass as `after_key` to continue; `None` at the end.
    pub next_after_key: Option<String>,
}

/// The settings store. Errors: `E_INVALID_INPUT` (bad key, scope id, size, page size, lock
/// reason without lock), `E_STALE_VERSION` (wrong `expected_version`), `E_NOT_FOUND` (clear of an
/// absent value), `E_STORAGE`.
pub trait SettingsRepository {
    /// One value of one scope.
    fn get(&self, scope: &ScopeRef, key: &str) -> Result<Option<StoredSetting>, PortError>;

    /// The values `key` has in each of `scopes` (at most [`SETTING_MAX_LAYERS`]), in the order of
    /// `scopes`; a scope with no value is absent from the result. The caller orders `scopes` by
    /// precedence.
    fn layers(&self, key: &str, scopes: &[ScopeRef]) -> Result<Vec<StoredSetting>, PortError>;

    /// Writes a value (compare-and-swap) and appends its audit row in the same transaction;
    /// returns what is now stored. An audit row the store refuses (it looks like a secret, a field
    /// is too long) fails the whole call and nothing is written.
    fn set(&mut self, write: &SetSetting) -> Result<StoredSetting, PortError>;

    /// Removes a value when its version is `expected_version` and appends the audit row in the
    /// same transaction. `E_NOT_FOUND` when there is none.
    fn clear(
        &mut self,
        scope: &ScopeRef,
        key: &str,
        expected_version: u64,
        audit: &SettingAudit,
    ) -> Result<(), PortError>;

    /// The values of `scope` with a key after `after_key`, ordered by key, at most `limit`
    /// (1 to [`SETTING_MAX_PAGE`]).
    fn list_page(
        &self,
        scope: &ScopeRef,
        after_key: Option<&str>,
        limit: u32,
    ) -> Result<SettingsPage, PortError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_names_round_trip() {
        for k in ScopeKind::ALL {
            assert_eq!(ScopeKind::parse(k.as_str()), Some(k));
        }
        assert_eq!(ScopeKind::parse("default"), None);
    }
}
