//! Port of the goal store (M4-T02).
//!
//! A goal is the versioned contract a Leader works toward. Storage keeps the contract as opaque
//! JSON text: parsing and acceptance evaluation belong to governance. No field here is a secret
//! reference or credential.

use crate::ports::PortError;
use emza_domain::ids::{ProjectId, ThreadId};

pub const GOAL_MAX_ID_BYTES: usize = 64;
pub const GOAL_MAX_TITLE_BYTES: usize = 256;
pub const GOAL_MAX_REQUEST_BYTES: usize = 4 * 1024;
pub const GOAL_MAX_CONTRACT_BYTES: usize = 16 * 1024;
pub const GOAL_MAX_PAGE: u32 = 100;

fn invalid(message: &str) -> PortError {
    PortError {
        code: "E_INVALID_INPUT",
        message: message.to_owned(),
        retryable: false,
    }
}

/// Lifecycle of a goal contract. `Verified` means acceptance evidence was checked, not merely
/// that tasks report completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalStatus {
    Draft,
    Active,
    Paused,
    Verified,
    Failed,
    Cancelled,
}

impl GoalStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Verified => "verified",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "draft" => Some(Self::Draft),
            "active" => Some(Self::Active),
            "paused" => Some(Self::Paused),
            "verified" => Some(Self::Verified),
            "failed" => Some(Self::Failed),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Verified | Self::Failed | Self::Cancelled)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewGoal {
    pub id: String,
    pub project: ProjectId,
    pub thread: Option<ThreadId>,
    pub title: String,
    pub original_request: String,
    pub contract_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goal {
    pub id: String,
    pub project: ProjectId,
    pub thread: Option<ThreadId>,
    pub title: String,
    pub original_request: String,
    pub contract_json: String,
    pub status: GoalStatus,
    pub version: u64,
    pub created_ms: i64,
    pub updated_ms: i64,
}

/// Who did it, for the audit row. Taken from the connection/control plane, never from a bot's
/// self-description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalAudit {
    pub actor: String,
    pub correlation_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalPage {
    pub items: Vec<Goal>,
    pub next_after_id: Option<String>,
}

pub fn check_goal_id(id: &str) -> Result<(), PortError> {
    if id.is_empty()
        || id.len() > GOAL_MAX_ID_BYTES
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(invalid("goal id is not 1 to 64 of [A-Za-z0-9_-]"));
    }
    Ok(())
}

pub fn check_goal_text(name: &str, text: &str, max: usize) -> Result<(), PortError> {
    let bad = text.trim().is_empty()
        || text.len() > max
        || text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'));
    if bad {
        return Err(invalid(&format!(
            "goal {name} is empty, too long or has a control character"
        )));
    }
    Ok(())
}

/// Goal storage. Errors: `E_INVALID_INPUT`, `E_NOT_FOUND`, `E_ALREADY_EXISTS`,
/// `E_STALE_VERSION`, `E_STORAGE`.
pub trait GoalRepository {
    /// Creates a draft goal at version 1 and appends its audit row in the same transaction.
    fn create_goal(&mut self, new: &NewGoal, audit: &GoalAudit) -> Result<Goal, PortError>;

    fn get_goal(&self, id: &str) -> Result<Option<Goal>, PortError>;

    /// Goals of one project ordered by id. `limit` is 1 to [`GOAL_MAX_PAGE`].
    fn list_goals(
        &self,
        project: &ProjectId,
        after_id: Option<&str>,
        limit: u32,
    ) -> Result<GoalPage, PortError>;

    /// Replaces title/contract when the stored version is `expected_version`; appends audit in
    /// the same transaction. The original request is immutable.
    fn revise_goal(
        &mut self,
        id: &str,
        expected_version: u64,
        title: &str,
        contract_json: &str,
        audit: &GoalAudit,
    ) -> Result<Goal, PortError>;

    /// Sets lifecycle status with compare-and-swap and audit in the same transaction.
    fn set_goal_status(
        &mut self,
        id: &str,
        expected_version: u64,
        status: GoalStatus,
        audit: &GoalAudit,
    ) -> Result<Goal, PortError>;
}
