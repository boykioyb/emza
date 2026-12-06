//! Request/response frames beside the event stream (M2-T02b, TL decision 2026-12-01).
//!
//! Client → server: a [`crate::Command`] (`run.*`) or a [`ThreadCommand`] (`thread.*`), one JSON
//! object per frame. Server → client: a [`ServerFrame`], which is either a streamed
//! [`crate::EventEnvelope`] or a [`Reply`] answering one command by `request_id`:
//!
//! ```json
//! {"type":"ack","request_id":"q-1","result":{"run_id":"r-1"}}
//! {"type":"error","request_id":"q-2","error":{"code":"invalid_request","message":"unknown thread","retryable":false}}
//! ```
//!
//! The `type` names `ack` and `error` are reserved: no event may use them. Thread commands are a
//! separate enum so code that matches [`crate::Command`] exhaustively keeps compiling (additive).

use crate::{
    AccountModelPage, AccountPage, AccountSummary, AttachmentLimits, AttachmentSummary, ErrorBody,
    EventEnvelope, Health, LeaderAnswer, PackagePage, PackageSummary, SettingResult, UploadTicket,
};
use serde::{Deserialize, Serialize};

/// Thread commands the sidebar sends (S2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", tag = "type")]
pub enum ThreadCommand {
    /// Threads of `group_id`, or of every group when absent, one page per request (contract 9).
    /// `before` is the `next_before` the previous page's ack carried; `limit` defaults to
    /// [`THREAD_LIST_DEFAULT_LIMIT`] and the server caps it at [`THREAD_LIST_MAX_LIMIT`]. A daemon
    /// that predates paging ignores both and answers with its one and only page.
    ///
    /// `kind` (contract 10) chooses what is listed: absent or `all` is the list above, unchanged;
    /// `roots` the root threads of `group_id` (required), `children` the child threads of
    /// `parent_id` (required; `group_id`, when given, must be the parent's group). Both of the
    /// latter come newest created first, carry the card fields of [`ThreadSummary`] and are
    /// answered with `list_kind` set. A daemon that predates `kind` ignores it and answers the
    /// `all` list without `list_kind`: that missing echo is how a client tells.
    #[serde(rename = "thread.list")]
    List {
        request_id: String,
        #[serde(default)]
        group_id: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<ThreadListKind>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parent_id: Option<String>,
    },
    /// Creates a thread. With `parent_id` it becomes a child of that root thread of the same
    /// group (ADR-0022, two levels at most). A daemon that predates `parent_id` ignores it and
    /// creates a root: the reply's `parent_id` is how a client tells (`Client::create_thread_in`).
    #[serde(rename = "thread.create")]
    Create {
        request_id: String,
        group_id: String,
        title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parent_id: Option<String>,
    },
    /// Runs of one thread, newest first, one page per request (T16c, contract 7). `before` is the
    /// `run_id` the previous page ended with (`next_before`); `limit` defaults to
    /// [`HISTORY_DEFAULT_LIMIT`] and the server caps it at [`HISTORY_MAX_LIMIT`].
    #[serde(rename = "thread.history")]
    History {
        request_id: String,
        thread_id: String,
        #[serde(default)]
        before: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    },
    /// Groups, most recently active first, one page per request (contract 10). `before` is the
    /// previous ack's `next_before`; `limit` defaults to [`GROUP_LIST_DEFAULT_LIMIT`] and the
    /// server caps it at [`GROUP_LIST_MAX_LIMIT`]. A daemon that predates groups answers
    /// `invalid_request` "unknown command type" (`Client::list_groups` turns that into
    /// `unsupported`).
    ///
    /// `project_id` (contract 11) picks the project whose groups are listed; absent is the default
    /// project. The ack echoes the project in `result.project_id`: a daemon that predates
    /// projects ignores the field and lists every group, which only the missing echo shows.
    #[serde(rename = "group.list")]
    GroupList {
        request_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        project_id: Option<String>,
    },
    /// Creates a group titled `title` (NFC, not empty, at most 512 bytes); the daemon makes the
    /// `group_id`. Any refusal of the title is one `invalid_request` with one sentence.
    ///
    /// `project_id` (contract 11) is the project the group is made in; absent is the default
    /// project. The ack's `result.project_id` says where it went.
    #[serde(rename = "group.create")]
    GroupCreate {
        request_id: String,
        title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        project_id: Option<String>,
    },
    /// Projects, most recently active first, one page per request (contract 11). `before` is the
    /// previous ack's `next_before`; `limit` defaults to [`PROJECT_LIST_DEFAULT_LIMIT`] and the
    /// server caps it at [`PROJECT_LIST_MAX_LIMIT`]. A daemon that predates projects answers
    /// `invalid_request` "unknown command type" (`Client::list_projects` turns that into
    /// `unsupported`).
    #[serde(rename = "project.list")]
    ProjectList {
        request_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u32>,
    },
    /// Creates a project titled `title` (NFC, not empty, at most 512 bytes); the daemon makes the
    /// `project_id`. Any refusal of the title is one `invalid_request` with one sentence.
    #[serde(rename = "project.create")]
    ProjectCreate { request_id: String, title: String },
    /// Renames `project_id` to `title` (contract 11), so the owner can rename the default project
    /// without a schema change. The title is checked like `project.create`'s
    /// ([`INVALID_PROJECT_TITLE`]); an id that is not a project, or is not even an id, is
    /// [`INVALID_PROJECT`] (the project is checked first). The `ack` carries `project` as stored;
    /// its `last_activity_at` is not moved by a rename. A daemon that has projects but predates
    /// rename answers `invalid_request` "unknown command type" (`Client::rename_project` turns
    /// that into `unsupported`).
    #[serde(rename = "project.rename")]
    ProjectRename {
        request_id: String,
        project_id: String,
        title: String,
    },
    /// What the daemon takes as attachments (contract 12). The `ack` carries `attachment_limits`.
    /// A daemon that predates attachments answers `invalid_request` "unknown command type"
    /// (`Client::attachment_limits` turns that into `unsupported`): this is the call a UI makes
    /// before it offers attachments at all.
    #[serde(rename = "attachment.limits")]
    AttachmentLimits { request_id: String },
    /// Opens an upload of a file called `name` of `size` bytes. The size is checked here, before
    /// any byte is written: over the limit is [`crate::ATTACHMENT_TOO_LARGE`], zero is
    /// [`crate::ATTACHMENT_EMPTY`]. `name` is only a name: the daemon cleans it (NFC, no control
    /// characters, no path) and a name that is nothing afterwards is
    /// [`crate::INVALID_ATTACHMENT_NAME`]. `media_type` is a hint, dropped when malformed. The
    /// `ack` carries `upload`.
    #[serde(rename = "attachment.begin")]
    AttachmentBegin {
        request_id: String,
        name: String,
        size: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        media_type: Option<String>,
    },
    /// The next bytes of an upload: `data` is base64 (standard, padded) of at most
    /// [`UploadTicket::chunk_bytes`] raw bytes, and `offset` is exactly the number of bytes the
    /// upload has received so far. The `ack` carries `received` (the offset the next chunk must
    /// have). A client may send several chunks before the first ack: the connection keeps their
    /// order, and the first refusal makes every later one refuse too (their offsets are wrong).
    #[serde(rename = "attachment.chunk")]
    AttachmentChunk {
        request_id: String,
        upload_id: String,
        offset: u64,
        data: String,
    },
    /// Closes an upload once all `size` bytes have arrived. `sha256` is the hash of the whole
    /// file, lowercase hex; one that does not match is [`crate::ATTACHMENT_CHECKSUM_MISMATCH`] and
    /// nothing is kept. The `ack` carries `attachment`.
    #[serde(rename = "attachment.finish")]
    AttachmentFinish {
        request_id: String,
        upload_id: String,
        sha256: String,
    },
    /// Drops an open upload and what it received. Idempotent: an upload that is already gone is
    /// acked too (the state asked for is the state it is in). The `ack` is empty.
    #[serde(rename = "attachment.cancel")]
    AttachmentCancel {
        request_id: String,
        upload_id: String,
    },
}

strict_tag!(ThreadCommand);

/// What a `thread.list` lists (contract 10). An unknown name from a newer client decodes to
/// [`ThreadListKind::Unknown`] and is refused like any other wrong combination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThreadListKind {
    /// Every thread, flat, by last activity (contracts 8 and 9). The default.
    All,
    /// The root threads of one group, newest created first.
    Roots,
    /// The child threads of one root thread, newest created first.
    Children,
    #[serde(other)]
    Unknown,
}

/// What a daemon answers (as `invalid_request`) to a command type it does not know, `group.*`
/// included before contract 10. A client that sent a `group.*` command and gets exactly this back
/// knows the daemon is older than the command (`unsupported`), as opposed to a refusal of its
/// content.
pub const UNKNOWN_COMMAND_TYPE: &str = "unknown command type";

/// The one sentence for every `thread.list` request that asks for something that cannot be listed:
/// an unknown `kind`, a `group_id` or `parent_id` missing or not allowed for it, a group or parent
/// that does not exist, a parent that is a child or lives in another group. The caller learns
/// nothing about which it was.
pub const INVALID_LIST_REQUEST: &str = "invalid list request";

/// The one sentence for every `before` that is not the `next_before` of a page of that listing.
pub const INVALID_CURSOR: &str = "invalid cursor";

/// The one sentence for every `group.create` title that is refused (empty, too long).
pub const INVALID_GROUP_TITLE: &str = "invalid group title";

/// The one sentence for every `project.create` title that is refused (empty, too long).
pub const INVALID_PROJECT_TITLE: &str = "invalid project title";

/// The one sentence for a `group.create` whose `project_id` is not a project (malformed or unknown).
/// Not the title sentence: the title was not the problem. `group.list` says the same thing with
/// [`INVALID_LIST_REQUEST`], like every other listing that cannot be listed.
pub const INVALID_PROJECT: &str = "invalid project";

/// Page size when `project.list` carries no `limit`.
pub const PROJECT_LIST_DEFAULT_LIMIT: u32 = 100;
/// Largest `project.list` page; the byte budget of the frame may trim it further.
pub const PROJECT_LIST_MAX_LIMIT: u32 = 256;

/// Page size when `group.list` carries no `limit`.
pub const GROUP_LIST_DEFAULT_LIMIT: u32 = 100;
/// Largest `group.list` page; the byte budget of the frame may trim it further.
pub const GROUP_LIST_MAX_LIMIT: u32 = 256;
/// Page size when `thread.list` with `kind` `roots` or `children` carries no `limit`.
pub const THREAD_FEED_DEFAULT_LIMIT: u32 = 50;
/// Largest page of those two kinds; the byte budget of the frame may trim it further.
pub const THREAD_FEED_MAX_LIMIT: u32 = 256;

/// Page size when `thread.list` carries no `limit`. It is the whole list the daemon served before
/// paging existed (256), so a client that never sends `limit` sees what it always saw.
pub const THREAD_LIST_DEFAULT_LIMIT: u32 = 256;
/// Largest `thread.list` page the server serves; the byte budget of the frame may trim it further.
pub const THREAD_LIST_MAX_LIMIT: u32 = 256;

/// Page size when `thread.history` carries no `limit`.
pub const HISTORY_DEFAULT_LIMIT: u32 = 20;
/// Largest page the server serves; the byte budget of the frame may trim it further.
pub const HISTORY_MAX_LIMIT: u32 = 50;

/// Where a run stands, as stored. Unknown strings decode to [`RunStatus::Unknown`] so an older UI
/// keeps working when the server learns a new state; the UI must not read `Unknown` as "done".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Queued,
    Starting,
    Streaming,
    ToolRunning,
    Interrupting,
    Interrupted,
    Completed,
    Failed,
    Disconnected,
    /// The daemon stopped while the run was unfinished and never saw its end. No event says so:
    /// this value is the only place the wire carries it.
    Lost,
    #[serde(other)]
    Unknown,
}

impl RunStatus {
    /// True when the run can no longer change.
    pub fn is_final(self) -> bool {
        matches!(
            self,
            RunStatus::Interrupted | RunStatus::Completed | RunStatus::Failed | RunStatus::Lost
        )
    }
}

/// Immutable execution identity of one run, as much as the daemon may expose to the local client.
/// `account_id` is a reference only; the client resolves its current label through `account.list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunSnapshotSummary {
    pub package_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    pub bot_name: String,
}

/// One run of a thread as `thread.history` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunSummary {
    /// Same handle `run.start` returned and events carry.
    pub run_id: String,
    pub state: RunStatus,
    /// The user's message; absent for runs stored before migration v2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_text: Option<String>,
    /// RFC 3339 UTC.
    pub created_at: String,
    /// Highest event `seq` stored (0 = none yet); replay with `run.subscribe` reaches this.
    pub last_seq: u64,
    /// Only for runs that ended with an event; `None` is "not known", never 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// The attachments of the user's message (contract 12), in the order they were attached;
    /// empty for a run without any, and from a daemon that predates attachments.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<AttachmentSummary>,
    /// Execution identity stored when the run was created; absent from old daemons and old rows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<RunSnapshotSummary>,
}

/// A page of [`RunSummary`], newest first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadHistory {
    pub runs: Vec<RunSummary>,
    /// Pass as `before` for the next (older) page; absent on the last page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_before: Option<String>,
}

/// One thread as the sidebar shows it (wire DTO, not a domain type).
///
/// Build it with `..Default::default()`: fields are only ever added, as optional ones.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadSummary {
    pub thread_id: String,
    pub group_id: String,
    pub title: String,
    /// Parent thread of a child thread (ADR-0022); absent for a root thread and from a daemon
    /// that predates it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    /// The card fields below (contract 10) come with `thread.list` `kind` `roots`/`children` and
    /// with the ack of `thread.create`; the `all` list leaves them out, so its frames stay the
    /// size an older client was written for. `None` is "not told", never zero.
    ///
    /// RFC 3339 UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// RFC 3339 UTC. For a root thread this includes the activity of its children.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_activity_at: Option<String>,
    /// Runs started in this thread (not in its children).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_count: Option<u64>,
    /// Child threads of a root thread; 0 for a thread that has none, and for a child.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub child_count: Option<u64>,
    /// State of the newest run of this thread; absent when it has no run (or is not told).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_run_state: Option<RunStatus>,
}

/// One group as the sidebar shows it (contract 10). A group belongs to one project (contract 11);
/// the ack of `group.list` and `group.create` says which (`AckResult::project_id`).
///
/// Build it with `..Default::default()`: fields are only ever added, as optional ones.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupSummary {
    pub group_id: String,
    pub title: String,
    /// RFC 3339 UTC.
    pub created_at: String,
    /// RFC 3339 UTC: the newest activity of any thread of the group, or `created_at` for a group
    /// without threads.
    pub last_activity_at: String,
    /// Root threads of the group (children are not counted).
    pub thread_count: u64,
    /// Title of the thread with the newest activity: the preview line of the sidebar row. Absent
    /// for a group without threads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_thread_title: Option<String>,
}

/// One project as the project switcher shows it (contract 11): the top of the tree
/// project, group, thread, child thread.
///
/// Build it with `..Default::default()`: fields are only ever added, as optional ones.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub project_id: String,
    pub title: String,
    /// RFC 3339 UTC.
    pub created_at: String,
    /// RFC 3339 UTC: the newest activity of any group or thread of the project, or `created_at`
    /// for a project that has none.
    pub last_activity_at: String,
    /// Groups of the project.
    pub group_count: u64,
}

/// Payload of an [`Reply::Ack`]. Which field is set depends on the command answered:
/// `run.start` → `run_id`; `thread.list` → `threads` (+ `next_before` while more pages remain);
/// `thread.create` → `thread`; `thread.history` → `history`; `group.list` → `groups` (+ `next_before`);
/// `group.create` → `group`; `project.list` → `projects` (+ `next_before`); `project.create` →
/// `project`; `attachment.limits` → `attachment_limits`; `attachment.begin` → `upload`;
/// `attachment.chunk` → `received`; `attachment.finish` → `attachment`; `run.start` with
/// `attachment_ids` → `run_id` and `attachments`; `run.interrupt` / `run.subscribe` → none (the run's own events carry the outcome).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AckResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threads: Option<Vec<ThreadSummary>>,
    /// `thread.list` → pass as `before` for the next page; absent on the last page, and from a
    /// daemon that predates paging (then `threads` is the whole list). Opaque to the client.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<ThreadSummary>,
    /// `thread.history` → one page of runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<ThreadHistory>,
    /// `group.list` → one page of groups, most recently active first; `next_before` as for threads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<GroupSummary>>,
    /// `group.create` → the group as stored (the title is the NFC form).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<GroupSummary>,
    /// `thread.list` with `kind` `roots` or `children`: the kind the daemon answered. Absent from
    /// a daemon that predates `kind`, which answered the `all` list instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_kind: Option<ThreadListKind>,
    /// `project.list` → one page of projects, most recently active first; `next_before` as for
    /// threads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projects: Option<Vec<ProjectSummary>>,
    /// `project.create` → the project as stored (the title is the NFC form).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<ProjectSummary>,
    /// `group.list` → the project whose groups these are, `group.create` → the project the group
    /// was made in; also when the request named none (the default project). Absent from a daemon
    /// that predates projects: it listed every group, and made the group in no project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// `attachment.limits` → what the daemon takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_limits: Option<AttachmentLimits>,
    /// `attachment.begin` → the open upload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload: Option<UploadTicket>,
    /// `attachment.chunk` → bytes the upload has now; the offset of the next chunk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub received: Option<u64>,
    /// `attachment.finish` → the attachment as stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<AttachmentSummary>,
    /// `system.health` → the daemon's own report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<Health>,
    /// `settings.get_effective`, `settings.set`, `settings.reset` → the setting as the daemon resolves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setting: Option<SettingResult>,
    /// `package.list` → one page of packages, ordered by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packages: Option<PackagePage>,
    /// `package.install`, `package.enable`, `package.disable` → the package as the registry holds it now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<PackageSummary>,
    /// `package.uninstall` → the id of the package that is gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_removed: Option<String>,
    /// `account.list` → one page of accounts, ordered by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accounts: Option<AccountPage>,
    /// `account.create` and `account.check` → the account as stored or checked now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<AccountSummary>,
    /// `account.remove` → the id of the account record that is gone (the profile directory remains).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_removed: Option<String>,
    /// `account.models` → one page of models for one account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_models: Option<AccountModelPage>,
    /// `leader.get` and `leader.set` → the project's solo Leader, or explicit null inside the wrapper.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leader: Option<LeaderAnswer>,
    /// `run.start` with `attachment_ids` → the attachments now on the message, in that order. The
    /// echo is how a client tells a daemon that predates attachments: it ignored the ids, so the
    /// ack has none (`Client::start_run_with` turns that into `unsupported`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<AttachmentSummary>>,
}

/// Answer to exactly one command.
// An ack carries whichever optional field of `AckResult` the command answers, and they only ever
// grow (contract 10 added three). Boxing them would change the public shape the UI matches on, for
// a value that is decoded, moved once and dropped.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", tag = "type")]
pub enum Reply {
    #[serde(rename = "ack")]
    Ack {
        request_id: String,
        #[serde(default)]
        result: AckResult,
    },
    /// `request_id` is `None` only when the frame was so malformed that it could not be read.
    #[serde(rename = "error")]
    Error {
        request_id: Option<String>,
        error: ErrorBody,
    },
}

strict_tag!(Reply);

/// Anything the server writes to a client. Decode every server frame with this type: replies are
/// tried first (by their reserved `type`), everything else is an event, and unknown event types
/// still decode to [`crate::Event::Unknown`] with their envelope.
// Same reason as `Reply`: it wraps it.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ServerFrame {
    Reply(Reply),
    Event(EventEnvelope),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Event, error_code};

    fn decode(s: &str) -> ServerFrame {
        serde_json::from_str(s).unwrap()
    }

    #[test]
    fn ack_for_run_start_has_the_agreed_shape() {
        let frame = ServerFrame::Reply(Reply::Ack {
            request_id: "q-1".into(),
            result: AckResult {
                run_id: Some("r-1".into()),
                ..AckResult::default()
            },
        });
        let json = serde_json::to_string(&frame).unwrap();
        assert_eq!(
            json,
            r#"{"type":"ack","request_id":"q-1","result":{"run_id":"r-1"}}"#
        );
        assert_eq!(decode(&json), frame);
    }

    #[test]
    fn ack_without_result_decodes_to_empty_result() {
        assert_eq!(
            decode(r#"{"type":"ack","request_id":"q-2"}"#),
            ServerFrame::Reply(Reply::Ack {
                request_id: "q-2".into(),
                result: AckResult::default()
            })
        );
    }

    #[test]
    fn error_reply_with_and_without_request_id() {
        let e = r#"{"type":"error","request_id":null,"error":{"code":"invalid_request","message":"frame is not valid JSON","retryable":false}}"#;
        match decode(e) {
            ServerFrame::Reply(Reply::Error { request_id, error }) => {
                assert_eq!(request_id, None);
                assert_eq!(error.code, error_code::INVALID_REQUEST);
            }
            other => panic!("expected error reply, got {other:?}"),
        }
        let e = r#"{"type":"error","request_id":"q-3","error":{"code":"internal","message":"x","retryable":true}}"#;
        assert!(matches!(
            decode(e),
            ServerFrame::Reply(Reply::Error {
                request_id: Some(_),
                ..
            })
        ));
    }

    #[test]
    fn events_still_decode_as_events_including_unknown_types() {
        let delta = r#"{"event_id":"e-1","run_id":"r-1","seq":2,"occurred_at":"2026-12-01T09:00:01.250Z","type":"message.delta","text":"xin chào"}"#;
        match decode(delta) {
            ServerFrame::Event(env) => {
                assert_eq!(env.seq, 2);
                assert_eq!(
                    env.event,
                    Event::MessageDelta {
                        text: "xin chào".into()
                    }
                );
            }
            other => panic!("expected event, got {other:?}"),
        }
        let unknown = r#"{"event_id":"e-9","run_id":"r-1","seq":9,"occurred_at":"2026-12-01T09:00:02Z","type":"future.thing","x":1}"#;
        assert!(matches!(
            decode(unknown),
            ServerFrame::Event(EventEnvelope {
                event: Event::Unknown,
                seq: 9,
                ..
            })
        ));
    }

    #[test]
    fn frame_that_is_neither_reply_nor_event_is_rejected() {
        assert!(serde_json::from_str::<ServerFrame>(r#"{"type":"ack"}"#).is_err());
        assert!(
            serde_json::from_str::<ServerFrame>(r#"{"type":"message.delta","text":"x"}"#).is_err()
        );
    }

    #[test]
    fn thread_commands_round_trip_in_transport_shape() {
        let list: ThreadCommand =
            serde_json::from_str(r#"{"type":"thread.list","request_id":"q-4"}"#).unwrap();
        assert_eq!(
            list,
            ThreadCommand::List {
                request_id: "q-4".into(),
                group_id: None,
                before: None,
                limit: None,
                kind: None,
                parent_id: None,
            }
        );
        let create = ThreadCommand::Create {
            request_id: "q-5".into(),
            group_id: "g-1".into(),
            title: "Thử tiếng Việt".into(),
            parent_id: None,
        };
        let json = serde_json::to_string(&create).unwrap();
        assert_eq!(
            json,
            r#"{"type":"thread.create","request_id":"q-5","group_id":"g-1","title":"Thử tiếng Việt"}"#
        );
        assert_eq!(
            serde_json::from_str::<ThreadCommand>(&json).unwrap(),
            create
        );
        let ack = ServerFrame::Reply(Reply::Ack {
            request_id: "q-4".into(),
            result: AckResult {
                threads: Some(vec![ThreadSummary {
                    thread_id: "t-1".into(),
                    group_id: "g-1".into(),
                    title: "a".into(),
                    ..Default::default()
                }]),
                ..AckResult::default()
            },
        });
        let json = serde_json::to_string(&ack).unwrap();
        assert_eq!(decode(&json), ack);
    }
}
