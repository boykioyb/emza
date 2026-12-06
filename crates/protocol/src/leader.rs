//! `leader.*` (M3-T11, ADR-0032): read and set the solo Leader of a project.
//!
//! A command family of its own. Replies travel in the new optional `leader` field of the ack. The field is a
//! wrapper because `null` is meaningful: an old daemon omits the field entirely, while a new daemon can explicitly
//! say that the project has no Leader.
//!
//! Rules:
//! - **No invented bot.** `leader.get` for a project without a Leader answers `leader: null` inside the wrapper;
//!   it does not fabricate the historical constant name.
//! - **No credentials.** The summary names an account id only as a reference; no label, token, key or profile path.
//! - **Solo only.** M3 has at most one membership with role `leader` per project. Teams and multiple Leaders are M4.
//! - **Compare-and-swap when editing.** `expected_bot_version` is required to change an existing definition, so two
//!   clients cannot silently overwrite each other. It is omitted when creating the first Leader.

use serde::{Deserialize, Serialize};

/// Stable codes of `error.code` for leader commands. The set is open.
pub mod leader_error {
    /// The project, account, or Leader does not exist.
    pub const NOT_FOUND: &str = "leader_not_found";
    /// The name, provider, model, avatar key, account, or version is not acceptable.
    pub const INVALID: &str = "leader_invalid";
    /// The provider needs an account and the request or membership has none.
    pub const ACCOUNT_REQUIRED: &str = "account_required";
    /// Someone changed the Leader in between (`retryable = true`): read it again.
    pub const CONFLICT: &str = "leader_conflict";
    /// The leader store cannot answer right now.
    pub const UNAVAILABLE: &str = "leader_unavailable";
    /// The project has no Leader. Used by run creation; `leader.get` itself answers `leader: null`.
    pub const NO_LEADER: &str = "no_leader";
}

/// Commands of the `leader.*` family.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", tag = "type")]
pub enum LeaderCommand {
    /// The project's primary Leader, or an explicit null inside `leader`. The ack carries `leader`.
    #[serde(rename = "leader.get")]
    Get {
        request_id: String,
        project_id: String,
    },
    /// Creates or edits the solo Leader of a project. The same command creates the bot definition and leader
    /// membership on first use, then edits that one definition/membership later. `account_id = null` is allowed
    /// only for a package that needs no account; providers that need one are refused with `account_required`.
    /// The ack carries `leader`.
    #[serde(rename = "leader.set")]
    Set {
        request_id: String,
        project_id: String,
        name: String,
        /// Provider name of the package (`claude-code`, `codex`, `mock`, ...), not a package id.
        provider: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        account_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default_model: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        avatar_key: Option<String>,
        /// Version read by `leader.get` when editing an existing bot definition. Absent only when creating the
        /// first Leader of the project; the daemon rejects an absent version for an existing one as a conflict.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expected_bot_version: Option<u64>,
    },
}

strict_tag!(LeaderCommand);

impl LeaderCommand {
    /// The `request_id` of the command.
    pub fn request_id(&self) -> &str {
        match self {
            Self::Get { request_id, .. } | Self::Set { request_id, .. } => request_id,
        }
    }

    /// The wire name of the command, for logs (never the payload).
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Get { .. } => "leader.get",
            Self::Set { .. } => "leader.set",
        }
    }
}

/// The bot definition behind a Leader membership.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaderBot {
    pub id: String,
    pub name: String,
    pub provider: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_key: Option<String>,
    /// Compare-and-swap version for later `leader.set` edits.
    pub version: u64,
}

/// The solo Leader as data. `account_id` is a reference only; clients resolve its label through `account.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaderSummary {
    pub membership_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    pub role: String,
    pub created_ms: i64,
    pub bot: LeaderBot,
}

/// Answer of `leader.get` and `leader.set` (`AckResult::leader`). `leader: null` means the project exists but has
/// no Leader. The wrapper itself being absent means the daemon does not know the command family.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaderAnswer {
    pub project_id: String,
    pub leader: Option<LeaderSummary>,
}

/// What a `leader.*` command answers inside the daemon before transport maps it to an ack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaderResult {
    State(LeaderAnswer),
}
