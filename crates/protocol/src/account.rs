//! `account.*` (M3-T11, ADR-0031): accounts are references to provider profiles, never credentials.
//!
//! A command family of its own, like `settings.*`. Replies travel in new optional fields of the ack
//! (`accounts`, `account`, `account_removed`, `account_models`).
//!
//! Rules:
//! - **No secret or path travels on this wire.** An account summary has no profile path, token, key, or credential
//!   reference. `profile_ref` stays inside the daemon.
//! - **The actor is never on the wire.** The daemon takes it from the connection; a field named `actor` in a
//!   request is ignored like any other field this build does not know.
//! - **Unknown is explicit.** Status and model entitlement are data, never guessed; a newer value decodes to
//!   `Unknown` where the enum is open.
//! - **Bounded.** Pages have caps; the daemon may further trim a page to fit a frame.

use serde::{Deserialize, Serialize};

/// Accounts in a page when the request names no `limit`.
pub const ACCOUNT_LIST_DEFAULT_LIMIT: u32 = 20;
/// Most accounts a page may hold (matches the storage port).
pub const ACCOUNT_LIST_MAX_LIMIT: u32 = 100;
/// Models in a page when the request names no `limit`.
pub const ACCOUNT_MODEL_LIST_DEFAULT_LIMIT: u32 = 50;
/// Most models a page may hold (matches the storage port).
pub const ACCOUNT_MODEL_LIST_MAX_LIMIT: u32 = 200;

/// Stable codes of `error.code` for account commands. The set is open.
pub mod account_error {
    /// No account has this id.
    pub const NOT_FOUND: &str = "account_not_found";
    /// The id, provider, label, mode, page, or version is not acceptable.
    pub const INVALID: &str = "account_invalid";
    /// A membership still uses the account, so it cannot be removed.
    pub const IN_USE: &str = "account_in_use";
    /// The selected provider needs an account and none is bound.
    pub const REQUIRED: &str = "account_required";
    /// Someone changed the account in between (`retryable = true`): read it again.
    pub const CONFLICT: &str = "account_conflict";
    /// The provider package or account storage cannot answer right now.
    pub const UNAVAILABLE: &str = "account_unavailable";
}

fn default_mode() -> AccountMode {
    AccountMode::Subscription
}

/// How the account is paid for. M3 creates subscription accounts only; `api_key` is in the contract so an older
/// client can show a newer daemon's data without losing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountMode {
    Subscription,
    ApiKey,
    /// A mode this build does not know.
    #[serde(other)]
    Unknown,
}

/// What the last provider account check found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountStatus {
    /// The provider says the account is signed in.
    Ready,
    /// The provider says sign-in is required.
    AuthRequired,
    /// A check ran and failed for another typed reason.
    Error,
    /// No successful check yet, the provider cannot say, or a newer build used a state this build does not know.
    #[serde(other)]
    Unknown,
}

/// Commands of the `account.*` family.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", tag = "type")]
pub enum AccountCommand {
    /// One page of accounts ordered by id. The ack carries `accounts`.
    #[serde(rename = "account.list")]
    List {
        request_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u32>,
    },
    /// Creates an account reference and its private profile directory. `mode` defaults to `subscription`; M3
    /// refuses `api_key` without an owner-approved budget. The ack carries `account`.
    #[serde(rename = "account.create")]
    Create {
        request_id: String,
        provider: String,
        label: String,
        #[serde(default = "default_mode")]
        mode: AccountMode,
    },
    /// Asks the provider for the current sign-in state and stores that check. The ack carries `account`.
    #[serde(rename = "account.check")]
    Check {
        request_id: String,
        account_id: String,
    },
    /// Removes the account record, never the profile directory. The ack carries `account_removed`.
    #[serde(rename = "account.remove")]
    Remove {
        request_id: String,
        account_id: String,
        expected_version: u64,
    },
    /// One page of models of an account. `refresh` first asks the provider again; without it the daemon answers
    /// from the stored discovery snapshot. The ack carries `account_models`.
    #[serde(rename = "account.models")]
    Models {
        request_id: String,
        account_id: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        refresh: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u32>,
    },
}

strict_tag!(AccountCommand);

impl AccountCommand {
    /// The `request_id` of the command.
    pub fn request_id(&self) -> &str {
        match self {
            Self::List { request_id, .. }
            | Self::Create { request_id, .. }
            | Self::Check { request_id, .. }
            | Self::Remove { request_id, .. }
            | Self::Models { request_id, .. } => request_id,
        }
    }

    /// The wire name of the command, for logs (never the payload).
    pub fn kind(&self) -> &'static str {
        match self {
            Self::List { .. } => "account.list",
            Self::Create { .. } => "account.create",
            Self::Check { .. } => "account.check",
            Self::Remove { .. } => "account.remove",
            Self::Models { .. } => "account.models",
        }
    }
}

/// One account as the client may see it. No profile path and no credential material.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountSummary {
    pub id: String,
    /// Provider name of the package (`claude-code`, `codex`, `mock`, ...), not a package id.
    pub provider: String,
    /// User-entered label. It may be an email address; the daemon must not copy it to logs or audit payloads.
    pub label: String,
    pub mode: AccountMode,
    pub status: AccountStatus,
    /// UTC epoch milliseconds of the last completed check; absent before the first one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_checked_ms: Option<i64>,
    /// Compare-and-swap version for `account.remove`.
    pub version: u64,
}

/// A page of [`AccountSummary`] (`AckResult::accounts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountPage {
    pub items: Vec<AccountSummary>,
    /// Pass as `after` for the next page; absent on the last one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_after: Option<String>,
}

/// One model discovered or configured for an account. `entitlement` is text the provider or user supplied;
/// `"unknown"` remains explicit and is never treated as entitlement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountModel {
    pub model_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Where the entry came from (`discovered`, `configured`, ...).
    pub source: String,
    /// UTC epoch milliseconds when this snapshot was fetched or configured.
    pub fetched_ms: i64,
    pub entitlement: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing_note: Option<String>,
}

/// A page of [`AccountModel`] (`AckResult::account_models`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountModelPage {
    /// The account this page belongs to. The echo also tells a client when an older daemon ignored the command.
    pub account_id: String,
    /// True when the provider was asked again for this answer; false for the stored snapshot.
    pub refreshed: bool,
    pub items: Vec<AccountModel>,
    /// Pass as `after` for the next page; absent on the last one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_after: Option<String>,
}

/// What an `account.*` command answers inside the daemon before transport maps it to an ack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountResult {
    Page(AccountPage),
    One(AccountSummary),
    Removed(String),
    Models(AccountModelPage),
}
