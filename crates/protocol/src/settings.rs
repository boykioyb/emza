//! `settings.*` (contract 14, ADR-0011): read the effective value of a setting, change it at one scope, clear it.
//!
//! A command family of its own, like `system.*`: the UI's exhaustive matches on [`crate::ThreadCommand`] and
//! [`crate::Command`] do not change. The reply of every command is [`SettingResult`] in `AckResult::setting`.
//!
//! Rules:
//! - **The actor is never on the wire.** The daemon takes it from the connection (the peer uid, M2-T08a); a field
//!   named `actor` in a request is ignored like any other field this build does not know.
//! - **A secret value never travels back.** For a key declared `secret` the reply has no `value` and says
//!   `redacted`; a request can only carry a reference, which the daemon checks and never echoes.
//! - **Not applied is explicit.** A key whose apply mode the daemon does not enforce yet is stored and answered
//!   with `apply = not_applied`.
//! - **Bounded.** A chain holds at most [`SETTING_CHAIN_MAX`] scopes, a value at most
//!   [`SETTING_VALUE_MAX_BYTES`] of JSON, and a reply that would not fit a frame is refused, not cut.
//! - **Additive.** `scope`, `source`, `reason`, `outcome` and `apply` are open sets on the wire: a value this build
//!   does not know decodes to `Unknown` (or stays a string) instead of failing.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Most scopes a request may name in `chain` (the chain has 8 plus `device`, with room for growth).
pub const SETTING_CHAIN_MAX: usize = 16;
/// Largest value of a `settings.set`, as JSON text, in bytes. A value is bounded by storage as well.
pub const SETTING_VALUE_MAX_BYTES: usize = 16 * 1024;

/// Stable codes of `error.code` for the settings commands. The set is open (clients tolerate codes they do not
/// know and fall back to `message` and `retryable`).
pub mod setting_error {
    /// The key is not declared.
    pub const UNKNOWN: &str = "setting_unknown";
    /// The key does not allow this scope.
    pub const SCOPE_NOT_ALLOWED: &str = "setting_scope_not_allowed";
    /// The chain is too long, names a scope twice, or holds a scope that does not exist.
    pub const INVALID_CHAIN: &str = "setting_invalid_chain";
    /// The value does not fit the declaration (type, range, length, variant, reference).
    pub const INVALID_VALUE: &str = "setting_invalid_value";
    /// Refused: the change would allow more or spend more, and nobody can approve it yet.
    pub const WIDENING_DENIED: &str = "setting_widening_denied";
    /// Refused: a lock holds the value.
    pub const LOCKED: &str = "setting_locked";
    /// Someone changed the value in between (`retryable = true`): read again.
    pub const CONFLICT: &str = "setting_conflict";
    /// The daemon failed; nothing is said about the value.
    pub const INTERNAL: &str = "setting_internal";
}

/// One scope of a chain: a kind (`user`, `vault`, `project`, `team_instance`, `membership`, `thread`, `task_run`,
/// `device`) and the id of the thing of that kind. `default` is never named: it is the declaration's own default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingScope {
    pub scope: String,
    pub id: String,
}

/// Commands of the `settings.*` family.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", tag = "type")]
pub enum SettingsCommand {
    /// The value in effect for `key` over `chain` (the scopes to read, at most one per kind), with where it comes
    /// from, any lock, and how to reset. The `ack` carries `setting`.
    #[serde(rename = "settings.get_effective")]
    GetEffective {
        request_id: String,
        key: String,
        #[serde(default)]
        chain: Vec<SettingScope>,
    },
    /// Sets `key` at `scope` to `value` (JSON of the declared type: bool, integer, string, array of strings; a
    /// reference string for a secret). `chain` is the rest of the scopes in play: locks and the value the change
    /// is judged against come from it; the target is always part of it.
    #[serde(rename = "settings.set")]
    Set {
        request_id: String,
        key: String,
        scope: SettingScope,
        value: Value,
        #[serde(default)]
        chain: Vec<SettingScope>,
    },
    /// Clears the value of `key` at `scope`. A value that was not set is not an error (`changed = false`).
    #[serde(rename = "settings.reset")]
    Reset {
        request_id: String,
        key: String,
        scope: SettingScope,
        #[serde(default)]
        chain: Vec<SettingScope>,
    },
}

strict_tag!(SettingsCommand);

impl SettingsCommand {
    /// The `request_id` of the command.
    pub fn request_id(&self) -> &str {
        match self {
            Self::GetEffective { request_id, .. }
            | Self::Set { request_id, .. }
            | Self::Reset { request_id, .. } => request_id,
        }
    }

    /// The wire name of the command, for logs (never the payload).
    pub fn kind(&self) -> &'static str {
        match self {
            Self::GetEffective { .. } => "settings.get_effective",
            Self::Set { .. } => "settings.set",
            Self::Reset { .. } => "settings.reset",
        }
    }
}

/// Where the effective value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    /// The declared default (or nothing, for a secret that is not set).
    Default,
    /// One scope.
    Scope,
    /// Several scopes combined (`intersect`, `union_deny`).
    Combined,
    /// A kind this build does not know.
    #[serde(other)]
    Unknown,
}

/// Source of the effective value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingSource {
    pub kind: SourceKind,
    /// The scope or scopes it comes from; empty for the default.
    #[serde(default)]
    pub scopes: Vec<String>,
}

/// Why the value is what it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingReason {
    Default,
    MostSpecific,
    Intersection,
    UnionOfDenials,
    #[serde(other)]
    Unknown,
}

/// A lock in effect.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingLock {
    pub scope: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// What became of one layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerOutcome {
    Used,
    Overridden,
    BlockedByLock,
    #[serde(other)]
    Unknown,
}

/// One line of the inspector: a scope that holds a value and what became of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingLayer {
    pub scope: String,
    pub outcome: LayerOutcome,
}

/// How to get back to the default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingReset {
    /// The lock to lift first, at this scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlock_at: Option<String>,
    /// Scopes whose stored value to clear, lowest first.
    #[serde(default)]
    pub clear: Vec<String>,
}

/// Whether the daemon enforces the key's apply mode yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApplyState {
    /// Enforced: the change took effect.
    Applied,
    /// Stored, not enforced yet.
    NotApplied,
    #[serde(other)]
    Unknown,
}

/// The reply of every `settings.*` command (`AckResult::setting`). Fields are only ever added, as optional ones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingResult {
    pub key: String,
    /// The effective value; absent for a `secret` key (see `redacted`) and for a secret that no scope sets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    /// True when the key is a secret and its value is withheld on purpose.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub redacted: bool,
    pub source: SettingSource,
    pub reason: SettingReason,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock: Option<SettingLock>,
    pub reset: SettingReset,
    /// One line per scope that holds a value, lowest precedence first.
    #[serde(default)]
    pub layers: Vec<SettingLayer>,
    /// `set` and `reset` only: the version stored at the target scope; absent when there is none now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<u64>,
    /// `set` and `reset` only: false when nothing was written (a reset of a value that was not set).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<bool>,
    /// `set` and `reset` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apply: Option<ApplyState>,
}
