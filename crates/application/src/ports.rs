//! Port traits for the M2 vertical slice. Signatures are intentionally small; tasks M2-T03
//! (storage), M2-T05 (provider session) and M2-T07 (run service) extend them with tests.

use crate::session::NewRunSnapshot;
use emza_domain::ids::{AttachmentId, GroupId, MessageId, ProjectId, RunId, ThreadId};
use emza_domain::run::RunState;
use std::fmt;

/// Stable, machine-readable failure of a port call. The message is safe to show to a user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortError {
    /// Stable code, e.g. `E_NOT_FOUND`, `E_STALE_VERSION`, `E_PROVIDER_EXITED`.
    pub code: &'static str,
    /// Safe message without secrets, paths of other vaults or stack traces.
    pub message: String,
    /// Whether retrying the same call can succeed.
    pub retryable: bool,
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for PortError {}

/// Who wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Author {
    User,
    Bot,
}

/// Persisted thread summary for the sidebar (S2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadSummary {
    pub id: ThreadId,
    pub group: GroupId,
    pub title: String,
    /// Parent thread of a child thread (ADR-0022); `None` for a root thread.
    pub parent: Option<ThreadId>,
    /// UTC epoch milliseconds of the last activity. A parent is never older than its child
    /// (they move in one transaction), so it sorts first, also on a tie.
    pub last_activity_ms: i64,
    /// UTC epoch milliseconds of creation. Never changes.
    pub created_ms: i64,
}

impl ThreadSummary {
    /// The place of this thread in the sidebar order: the cursor of the page that continues
    /// right after it.
    pub fn cursor(&self) -> ThreadCursor {
        ThreadCursor {
            last_activity_ms: self.last_activity_ms,
            is_child: self.parent.is_some(),
            id: self.id.clone(),
        }
    }
}

/// A position in the sidebar order: `last_activity_ms` newest first, then a root before a child,
/// then `id`. It carries the whole sort key of the thread it was taken from, so it keeps its place
/// when that thread later moves (resolving it by id alone would jump to the top of the list) and
/// when newer threads appear (they sort before it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadCursor {
    pub last_activity_ms: i64,
    pub is_child: bool,
    pub id: ThreadId,
}

/// A page of the sidebar order. `more` says threads exist after the last one returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadPage {
    pub threads: Vec<ThreadSummary>,
    pub more: bool,
}

/// A thread with what a feed card shows (contract 10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadCard {
    pub summary: ThreadSummary,
    /// Runs started in this thread (not in its children).
    pub run_count: u64,
    /// Child threads; 0 for a child.
    pub child_count: u64,
    /// State of the newest run of the thread; `None` when it has none.
    pub last_run_state: Option<RunState>,
}

impl ThreadCard {
    /// The place of this card in the feed order: the cursor of the page that continues after it.
    pub fn cursor(&self) -> CreatedCursor {
        CreatedCursor {
            created_ms: self.summary.created_ms,
            id: self.summary.id.clone(),
        }
    }
}

/// Which threads a feed page lists (contract 10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThreadScope {
    /// The root threads of a group.
    Roots(GroupId),
    /// The child threads of a root thread. `group`, when given, must be the parent's group.
    Children {
        parent: ThreadId,
        group: Option<GroupId>,
    },
}

/// A position in the feed order: `created_ms` newest first, then `id` descending (the exact
/// reverse of the order a feed shows, oldest at the top). Creation time never changes, so unlike
/// [`ThreadCursor`] nothing can move a thread across it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedCursor {
    pub created_ms: i64,
    pub id: ThreadId,
}

/// A page of [`ThreadCard`] in the feed order. `more` says cards exist after the last one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadCardPage {
    pub cards: Vec<ThreadCard>,
    pub more: bool,
}

/// A group as the sidebar shows it (contract 10). Until M3 a group stands for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupSummary {
    pub id: GroupId,
    pub title: String,
    pub created_ms: i64,
    /// The newest activity of any thread of the group; `created_ms` for a group without threads.
    pub last_activity_ms: i64,
    /// Root threads of the group.
    pub thread_count: u64,
    /// Title of the root thread with the newest activity (which is the thread whose activity
    /// last moved, since a child's activity lifts its parent); `None` without threads.
    pub latest_thread_title: Option<String>,
}

impl GroupSummary {
    /// The place of this group in the group order: the cursor of the page that continues after it.
    pub fn cursor(&self) -> GroupCursor {
        GroupCursor {
            last_activity_ms: self.last_activity_ms,
            id: self.id.clone(),
        }
    }
}

/// A position in the group order: `last_activity_ms` newest first, then `id`. Like
/// [`ThreadCursor`] it carries the whole sort key, so it keeps its place when its group moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupCursor {
    pub last_activity_ms: i64,
    pub id: GroupId,
}

/// A project as the switcher shows it (contract 11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectSummary {
    pub id: ProjectId,
    pub title: String,
    pub created_ms: i64,
    /// The newest activity of any group or thread of the project; `created_ms` for one that has
    /// none. Kept in step by every write that touches a thread or creates a group.
    pub last_activity_ms: i64,
    /// Groups of the project.
    pub group_count: u64,
}

impl ProjectSummary {
    /// The place of this project in the project order: the cursor of the page that continues
    /// right after it.
    pub fn cursor(&self) -> ProjectCursor {
        ProjectCursor {
            last_activity_ms: self.last_activity_ms,
            id: self.id.clone(),
        }
    }
}

/// A position in the project order: `last_activity_ms` newest first, then `id`. Like
/// [`GroupCursor`] it carries the whole sort key, so it keeps its place when its project moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectCursor {
    pub last_activity_ms: i64,
    pub id: ProjectId,
}

/// A page of [`ProjectSummary`]. `more` says projects exist after the last one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectPage {
    pub projects: Vec<ProjectSummary>,
    pub more: bool,
}

/// A page of [`GroupSummary`]. `more` says groups exist after the last one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupPage {
    pub groups: Vec<GroupSummary>,
    pub more: bool,
}

/// One persisted message (S3 history). `created_ms` is UTC epoch milliseconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredMessage {
    pub id: MessageId,
    pub thread: ThreadId,
    pub author: Author,
    pub body: String,
    pub created_ms: i64,
}

/// One persisted run event. `kind` and `payload` are opaque to storage (the wire mapping lives in
/// `protocol`/`runtime`); `seq` is per run and starts at 1 for the first event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredEvent {
    pub run: RunId,
    pub seq: u64,
    pub kind: String,
    pub payload: String,
    pub at_ms: i64,
}

/// One stored attachment (contract 12): what the file is, not where it lives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredAttachment {
    pub id: AttachmentId,
    /// Only a name; cleaned before it was stored.
    pub name: String,
    pub size: u64,
    pub media_type: Option<String>,
    /// SHA-256 of the bytes, lowercase hex.
    pub sha256: String,
    /// UTC epoch milliseconds the upload finished.
    pub created_ms: i64,
}

/// One run of a thread for the history view (T16c). `user_text` is `None` for runs stored before
/// the schema linked a message to its run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredRun {
    pub run: RunId,
    pub state: RunState,
    pub user_text: Option<String>,
    pub created_ms: i64,
    pub updated_ms: i64,
    /// Highest event `seq` stored; 0 = no event.
    pub last_seq: u64,
    /// The log's last event is a terminal one (`run.completed|failed|interrupted`).
    pub ended_by_event: bool,
    /// The attachments of the user's message, in the order they were attached (contract 12).
    pub attachments: Vec<StoredAttachment>,
    /// Immutable execution identity written with the run; absent for rows before schema v13.
    pub snapshot: Option<NewRunSnapshot>,
}

/// A newest-first page of [`StoredRun`]. `more` says older runs exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunPage {
    pub runs: Vec<StoredRun>,
    pub more: bool,
}

/// Thread, message, run and run-event persistence (implemented by `emza-storage`).
///
/// Every read takes the owning group or thread, so a caller can never read another scope's rows by
/// guessing an id. Stable error codes: `E_NOT_FOUND`, `E_DUPLICATE_SEQ`, `E_INVALID_STATE`,
/// `E_INVALID_INPUT`, `E_ALREADY_EXISTS`, `E_SEQ_GAP`, `E_INVALID_PARENT`, `E_INVALID_CURSOR`,
/// `E_INVALID_SCOPE`, `E_INVALID_PROJECT`, `E_INVALID_ATTACHMENT`, `E_STORAGE`.
pub trait ThreadRepository {
    fn create_group(&mut self, group: &GroupId, title: &str) -> Result<(), PortError>;
    fn create_thread(
        &mut self,
        group: &GroupId,
        thread: &ThreadId,
        title: &str,
    ) -> Result<(), PortError>;
    /// Creates a thread under `parent` (ADR-0022). `parent` must exist, be a root thread (two
    /// levels at most) and belong to `group`; any of those failing is the same `E_INVALID_PARENT`
    /// with the same message, so a caller cannot tell which one it was. The parent's
    /// `last_activity_ms` moves with the child's, in the same transaction.
    fn create_child_thread(
        &mut self,
        group: &GroupId,
        parent: &ThreadId,
        thread: &ThreadId,
        title: &str,
    ) -> Result<(), PortError>;
    /// The first `limit` threads of `group` in the sidebar order (`limit` is 1 to
    /// [`MAX_LIST_THREADS`], else `E_INVALID_INPUT`). Later pages: the cursor methods of the
    /// adapter (`list_local_thread_page`).
    fn list_threads(&self, group: &GroupId, limit: u32) -> Result<Vec<ThreadSummary>, PortError>;
    fn append_message(
        &mut self,
        thread: &ThreadId,
        author: Author,
        body: &str,
    ) -> Result<MessageId, PortError>;
    /// Up to `limit` messages of `thread` in insertion order (`limit` is 1 to
    /// [`MAX_LIST_MESSAGES`], else `E_INVALID_INPUT`). `after` is the id of the last message of
    /// the previous page: only later messages are returned; a page shorter than `limit` is the
    /// last one. An `after` that is not a message id is `E_INVALID_CURSOR`.
    fn list_messages(
        &self,
        thread: &ThreadId,
        after: Option<&MessageId>,
        limit: u32,
    ) -> Result<Vec<StoredMessage>, PortError>;
    /// Registers a run of `thread` in state `Queued` together with the user's message that
    /// started it, in one transaction: either both exist or neither does (T16c).
    fn create_run(
        &mut self,
        thread: &ThreadId,
        run: &RunId,
        user_text: &str,
    ) -> Result<(), PortError>;
    /// [`ThreadRepository::create_run`] with attachments (contract 12): `attachments` were stored
    /// with `create_attachment` and are on no message yet; they become the attachments of this
    /// run's user message in this order, in the same transaction as the run and the message. One
    /// that cannot be attached (unknown, already attached, expired: older than `max_age_ms`, or
    /// listed twice) is `E_INVALID_ATTACHMENT` and nothing at all is written. Returns them as
    /// attached. The default is a repository that knows no attachments: it refuses a non-empty
    /// list rather than drop it.
    fn create_run_with_attachments(
        &mut self,
        thread: &ThreadId,
        run: &RunId,
        user_text: &str,
        attachments: &[AttachmentId],
        _max_age_ms: i64,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        if !attachments.is_empty() {
            return Err(PortError {
                code: "E_INVALID_ATTACHMENT",
                message: "invalid attachment".to_owned(),
                retryable: false,
            });
        }
        self.create_run(thread, run, user_text).map(|()| Vec::new())
    }

    /// [`ThreadRepository::create_run_with_attachments`] that also writes the run's snapshot
    /// ([`crate::session::NewRunSnapshot`], M3-T06, ADR-0032 #11) in the **same transaction**: the
    /// run, its message, its attachments and its snapshot exist together or not at all. An invalid
    /// snapshot is `E_INVALID_INPUT` and nothing is written. The default is a repository with no
    /// snapshots: it refuses (`E_UNSUPPORTED`) rather than create a run and drop the snapshot.
    fn create_run_with_snapshot(
        &mut self,
        _thread: &ThreadId,
        _run: &RunId,
        _user_text: &str,
        _attachments: &[AttachmentId],
        _max_age_ms: i64,
        _snapshot: &crate::session::NewRunSnapshot,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        Err(PortError {
            code: "E_UNSUPPORTED",
            message: "this repository keeps no run snapshots".to_owned(),
            retryable: false,
        })
    }

    /// Rejects any change out of a terminal state (`E_INVALID_STATE`).
    fn record_run_state(&mut self, run: &RunId, state: RunState) -> Result<(), PortError>;
    fn run_state(&self, thread: &ThreadId, run: &RunId) -> Result<RunState, PortError>;
    /// Durable append of the next event of a run: its log is gapless from `seq` 1. A `seq` that is
    /// already stored fails with `E_DUPLICATE_SEQ`, one that skips ahead with `E_SEQ_GAP`, and a run
    /// already in a terminal state takes no more events (`E_INVALID_STATE`; the terminal event is
    /// appended before the state is recorded).
    fn append_run_event(&mut self, event: &StoredEvent) -> Result<(), PortError>;
    /// Up to `limit` events of `run` (which must belong to `thread`) with `seq > since_seq`,
    /// ordered by `seq` (`limit` is 1 to [`MAX_REPLAY_EVENTS`], else `E_INVALID_INPUT`). `None`
    /// replays from the start; the next page continues from the last `seq` returned.
    fn replay_run_events(
        &self,
        thread: &ThreadId,
        run: &RunId,
        since_seq: Option<u64>,
        limit: u32,
    ) -> Result<Vec<StoredEvent>, PortError>;
}

/// Largest `limit` of [`ThreadRepository::list_threads`] (and of the adapter's
/// `list_local_threads`). A thread summary is small (a title of at most 512 bytes), so this is
/// a few MiB at most (PROVISIONAL, ADR-0018).
pub const MAX_LIST_THREADS: u32 = 10_000;
/// Largest `limit` of [`ThreadRepository::list_messages`]. A body can be 1 MiB, so the page is
/// small (PROVISIONAL).
pub const MAX_LIST_MESSAGES: u32 = 100;
/// Largest `limit` of [`ThreadRepository::replay_run_events`]: the replay page of the transport
/// (a payload is at most 64 KiB, so 16 MiB at most) (PROVISIONAL).
pub const MAX_REPLAY_EVENTS: u32 = 256;

/// What a provider session can do. `Unknown` must be shown as unknown, never as supported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    Supported,
    Unsupported,
    Unknown,
}

/// Capability flags the UI reads before offering steer / queue / resume (slice §9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionCapabilities {
    pub interrupt: Support,
    pub steer: Support,
    pub queue: Support,
    pub resume: Support,
    /// Whether the provider reads attached files (contract 12). `Unknown` is not "no".
    pub attachments: Support,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_error_display_has_code_and_safe_message() {
        let e = PortError {
            code: "E_NOT_FOUND",
            message: "thread not found".to_owned(),
            retryable: false,
        };
        assert_eq!(e.to_string(), "E_NOT_FOUND: thread not found");
    }
}
