//! Port of the solo Leader store: bot definitions, memberships and the primary leader of a project
//! (M3-T05, ADR-0032).
//!
//! A project has at most one membership with role `leader` (a solo project; teams are M4) and its
//! `primary_leader_membership_id` is NULL or names that membership. Existing projects have no
//! Leader: nothing here makes one (ADR-0032 section 8).
//!
//! **Rule of the service, not of the store (ADR-0032 section 10).** A membership may have no
//! `account_id`, and the store keeps it so. Whether that is allowed depends on the provider
//! package: only a package whose manifest says it needs no account (the mock, on the `dev` and
//! `test` channels) may run without one. For any other package the **service must** answer
//! `account_required` in `leader.set` (which sets or changes a membership) and again in
//! `run.start` (which must not spawn): spawning without an account's profile directory would run
//! the CLI on the machine owner's own credentials. The store cannot check this: it does not know
//! packages.

use crate::ports::PortError;
use emza_domain::ids::ProjectId;

/// Longest id of a bot definition or a membership, in bytes.
pub const LEADER_MAX_ID_BYTES: usize = 64;
/// Longest bot name, in bytes.
pub const BOT_MAX_NAME_BYTES: usize = 256;
/// Longest provider, model or avatar key, in bytes.
pub const BOT_MAX_FIELD_BYTES: usize = 128;
/// The only role of M3. M4 adds more.
pub const ROLE_LEADER: &str = "leader";
/// Largest page of [`LeaderRepository::list_memberships`]. PROVISIONAL.
pub const MEMBERSHIP_MAX_PAGE: u32 = 100;

/// What a bot definition says, apart from its id and version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BotFields {
    pub name: String,
    /// The provider package's provider name (lowercase kebab-case).
    pub provider: String,
    pub default_model: Option<String>,
    /// A key for the avatar, never a path or a URL.
    pub avatar_key: Option<String>,
}

/// A bot definition to create (version 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewBotDefinition {
    pub id: String,
    pub fields: BotFields,
}

/// A stored bot definition. It holds no account and no credential reference (ADR-0032 #2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BotDefinition {
    pub id: String,
    pub fields: BotFields,
    /// Compare-and-swap counter: 1 at creation, +1 with every replace.
    pub version: u64,
}

/// A membership to create.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMembership {
    pub id: String,
    pub project: ProjectId,
    pub bot_definition_id: String,
    /// NULL or an account. See the module doc for who checks what.
    pub account_id: Option<String>,
    /// [`ROLE_LEADER`] in M3.
    pub role: String,
}

/// A stored membership.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Membership {
    pub id: String,
    pub project: ProjectId,
    pub bot_definition_id: String,
    pub account_id: Option<String>,
    pub role: String,
    pub created_ms: i64,
}

/// The primary leader of a project with the bot definition it uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrimaryLeader {
    pub membership: Membership,
    pub bot: BotDefinition,
}

/// A page of the memberships of one project, ordered by `(created_ms, id)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MembershipPage {
    pub items: Vec<Membership>,
    /// `(created_ms, id)` of the last item when more follow.
    pub next_after: Option<(i64, String)>,
}

/// Checks an id of a bot definition or a membership: 1 to 64 bytes of `[A-Za-z0-9_-]`.
pub fn check_leader_id(id: &str) -> Result<(), PortError> {
    if id.is_empty()
        || id.len() > LEADER_MAX_ID_BYTES
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(PortError {
            code: "E_INVALID_INPUT",
            message: "id is not 1 to 64 of [A-Za-z0-9_-]".to_owned(),
            retryable: false,
        });
    }
    Ok(())
}

/// The Leader store. Errors: `E_INVALID_INPUT`, `E_NOT_FOUND` (a project, bot definition, account
/// or membership that does not exist), `E_ALREADY_EXISTS`, `E_STALE_VERSION`, `E_LEADER_EXISTS`
/// (the project has a leader membership already), `E_INVALID_LEADER` (the membership is not a
/// leader membership of this project), `E_STORAGE`.
pub trait LeaderRepository {
    /// Creates a bot definition at version 1.
    fn create_bot_definition(&mut self, new: &NewBotDefinition)
    -> Result<BotDefinition, PortError>;

    /// One bot definition.
    fn get_bot_definition(&self, id: &str) -> Result<Option<BotDefinition>, PortError>;

    /// Replaces the fields of a bot definition when the stored version is `expected_version`;
    /// returns it at the next version. Runs already made keep their own snapshot.
    fn replace_bot_definition(
        &mut self,
        id: &str,
        expected_version: u64,
        fields: &BotFields,
    ) -> Result<BotDefinition, PortError>;

    /// Creates a membership. `E_NOT_FOUND` when the project, the bot definition or the account
    /// does not exist; a second membership with role `leader` in one project is
    /// `E_LEADER_EXISTS`.
    fn create_membership(&mut self, new: &NewMembership) -> Result<Membership, PortError>;

    /// One membership.
    fn get_membership(&self, id: &str) -> Result<Option<Membership>, PortError>;

    /// The memberships of `project` after `after` (`(created_ms, id)`), at most `limit` (1 to
    /// [`MEMBERSHIP_MAX_PAGE`]).
    fn list_memberships(
        &self,
        project: &ProjectId,
        after: Option<(i64, &str)>,
        limit: u32,
    ) -> Result<MembershipPage, PortError>;

    /// Sets or clears the account of a membership. `E_NOT_FOUND` when the membership or the
    /// account does not exist. The service checks the account rule of the module doc first.
    fn set_membership_account(
        &mut self,
        membership: &str,
        account_id: Option<&str>,
    ) -> Result<Membership, PortError>;

    /// Points the project at its primary leader, or clears it with `None`. The membership must be
    /// a `leader` membership of this very project, else `E_INVALID_LEADER`; the store enforces it
    /// itself, whoever calls.
    fn set_primary_leader(
        &mut self,
        project: &ProjectId,
        membership: Option<&str>,
    ) -> Result<(), PortError>;

    /// The primary leader of a project with its bot definition; `None` when the project has none
    /// (every project made before M3 has none) or does not exist.
    fn primary_leader(&self, project: &ProjectId) -> Result<Option<PrimaryLeader>, PortError>;
}
