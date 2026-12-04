//! Port of the account store (M3-T04, ADR-0031).
//!
//! An account is a **reference**: which provider, a label the person typed, whether it is paid by
//! subscription or by API key, where its profile directory is (a path relative to the data
//! directory) and what the last status check said. No column and no field here holds a token, an
//! API key or any credential content; the credentials live in the profile directory, written by
//! the provider's own CLI, and this store never sees them.
//!
//! Removing an account removes the record and **not** the profile directory (ADR-0031 section 8).
//! An account that a membership uses cannot be removed: the port says so with
//! `E_ACCOUNT_IN_USE`, which the service maps to the typed wire error `account_in_use`.
//! Creating and removing are audited in the same transaction (`audit_event`).

use crate::ports::PortError;
use std::fmt;

/// Longest id, in bytes.
pub const ACCOUNT_MAX_ID_BYTES: usize = 64;
/// Longest provider name, in bytes.
pub const ACCOUNT_MAX_PROVIDER_BYTES: usize = 64;
/// Longest label, in bytes. A label is what the person typed and may be an e-mail address: it is
/// never copied into an audit row.
pub const ACCOUNT_MAX_LABEL_BYTES: usize = 128;
/// Longest `profile_ref`, in bytes.
pub const ACCOUNT_MAX_PROFILE_REF_BYTES: usize = 255;
/// Largest page of [`AccountRepository::list_accounts`]. PROVISIONAL.
pub const ACCOUNT_MAX_PAGE: u32 = 100;
/// Largest page of [`AccountRepository::list_models`]. PROVISIONAL.
pub const ACCOUNT_MODEL_MAX_PAGE: u32 = 200;
/// Most models one account may keep. PROVISIONAL.
pub const ACCOUNT_MAX_MODELS: usize = 500;

fn invalid(message: &str) -> PortError {
    PortError {
        code: "E_INVALID_INPUT",
        message: message.to_owned(),
        retryable: false,
    }
}

/// How the account is paid for. M3 creates `Subscription` only (ADR-0031 section 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountMode {
    Subscription,
    ApiKey,
}

impl AccountMode {
    /// Stable name, as stored: `subscription` or `api_key`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Subscription => "subscription",
            Self::ApiKey => "api_key",
        }
    }

    /// Inverse of [`AccountMode::as_str`].
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "subscription" => Some(Self::Subscription),
            "api_key" => Some(Self::ApiKey),
            _ => None,
        }
    }
}

/// What the last status check found. `Unknown` is the safe answer when the check could not run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountStatus {
    Unknown,
    Ready,
    AuthRequired,
    Error,
}

impl AccountStatus {
    /// Stable name, as stored: `unknown | ready | auth_required | error`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Ready => "ready",
            Self::AuthRequired => "auth_required",
            Self::Error => "error",
        }
    }

    /// Inverse of [`AccountStatus::as_str`].
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "unknown" => Some(Self::Unknown),
            "ready" => Some(Self::Ready),
            "auth_required" => Some(Self::AuthRequired),
            "error" => Some(Self::Error),
            _ => None,
        }
    }
}

impl fmt::Display for AccountStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An account as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// Not guessable (the service makes it); `[A-Za-z0-9_-]`, at most [`ACCOUNT_MAX_ID_BYTES`].
    pub id: String,
    /// The provider package's provider name (lowercase kebab-case).
    pub provider: String,
    pub label: String,
    pub mode: AccountMode,
    /// Path of the profile directory **relative** to the data directory: never starts with `/`,
    /// never has `..`. The service joins it to the data directory and checks the result.
    pub profile_ref: String,
    pub status: AccountStatus,
    /// UTC epoch milliseconds of the last check, `None` before the first.
    pub status_checked_ms: Option<i64>,
    pub created_ms: i64,
    /// Compare-and-swap counter: 1 at creation, +1 with every status change.
    pub version: u64,
}

/// An account to create. It starts `Unknown`, never checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAccount {
    pub id: String,
    pub provider: String,
    pub label: String,
    pub mode: AccountMode,
    pub profile_ref: String,
}

/// A model an account can use, as discovered or configured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountModel {
    pub account_id: String,
    pub model_id: String,
    /// Where the entry came from (`discovered`, `configured`, ...): free text, at most 64 bytes.
    pub source: String,
    pub fetched_ms: i64,
    /// What the account is entitled to, as the source said; `unknown` when it did not say.
    pub entitlement: String,
    /// A note about cost, shown to the person; at most 256 bytes.
    pub billing_note: Option<String>,
}

/// Who did it, for the audit row. Taken from the connection, never from a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountAudit {
    pub actor: String,
    pub correlation_id: Option<String>,
}

/// A page of accounts ordered by id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountPage {
    pub items: Vec<Account>,
    pub next_after_id: Option<String>,
}

/// A page of the models of one account, ordered by model id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountModelPage {
    pub items: Vec<AccountModel>,
    pub next_after_model_id: Option<String>,
}

/// Checks an id: 1 to [`ACCOUNT_MAX_ID_BYTES`] bytes of `[A-Za-z0-9_-]`.
pub fn check_account_id(id: &str) -> Result<(), PortError> {
    if id.is_empty()
        || id.len() > ACCOUNT_MAX_ID_BYTES
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(invalid("account id is not 1 to 64 of [A-Za-z0-9_-]"));
    }
    Ok(())
}

/// Checks a `profile_ref`: relative, no `..`, no backslash, no NUL or control character.
pub fn check_profile_ref(profile_ref: &str) -> Result<(), PortError> {
    let bad = profile_ref.is_empty()
        || profile_ref.len() > ACCOUNT_MAX_PROFILE_REF_BYTES
        || profile_ref.starts_with('/')
        || profile_ref.contains("..")
        || profile_ref.contains('\\')
        || profile_ref.chars().any(char::is_control);
    if bad {
        return Err(invalid("profile ref must be a relative path without `..`"));
    }
    Ok(())
}

/// The account store. Errors: `E_INVALID_INPUT`, `E_NOT_FOUND`, `E_ALREADY_EXISTS` (the id or the
/// `profile_ref` is taken: two accounts never share a profile directory), `E_STALE_VERSION`,
/// `E_ACCOUNT_IN_USE`, `E_STORAGE`.
pub trait AccountRepository {
    /// Creates an account (status `Unknown`, version 1) and appends the audit row in the same
    /// transaction. The audit row carries provider and mode, never the label.
    fn create_account(
        &mut self,
        new: &NewAccount,
        audit: &AccountAudit,
    ) -> Result<Account, PortError>;

    /// One account.
    fn get_account(&self, id: &str) -> Result<Option<Account>, PortError>;

    /// Accounts with an id after `after_id`, ordered by id, at most `limit` (1 to
    /// [`ACCOUNT_MAX_PAGE`]).
    fn list_accounts(&self, after_id: Option<&str>, limit: u32) -> Result<AccountPage, PortError>;

    /// Records the result of a status check at `checked_ms` when the stored version is
    /// `expected_version`; returns the account as stored.
    fn set_account_status(
        &mut self,
        id: &str,
        expected_version: u64,
        status: AccountStatus,
        checked_ms: i64,
    ) -> Result<Account, PortError>;

    /// Removes the account (and its models) when the stored version is `expected_version` and no
    /// membership uses it, else `E_ACCOUNT_IN_USE`; appends the audit row in the same
    /// transaction. The profile directory is not touched.
    fn remove_account(
        &mut self,
        id: &str,
        expected_version: u64,
        audit: &AccountAudit,
    ) -> Result<(), PortError>;

    /// Replaces the model list of an account with `models` (at most [`ACCOUNT_MAX_MODELS`], every
    /// `account_id` equal to `id`, no duplicate `model_id`) in one transaction.
    fn replace_models(&mut self, id: &str, models: &[AccountModel]) -> Result<(), PortError>;

    /// Models of an account with an id after `after_model_id`, ordered by model id, at most
    /// `limit` (1 to [`ACCOUNT_MODEL_MAX_PAGE`]).
    fn list_models(
        &self,
        id: &str,
        after_model_id: Option<&str>,
        limit: u32,
    ) -> Result<AccountModelPage, PortError>;
}
