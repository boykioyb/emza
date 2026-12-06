//! The seam between the UDS adapter and the rest of the daemon. `apps/server/src/wiring.rs`
//! (Dev-3, M2-T08b) implements [`Backend`] on top of storage + runtime + plugin-host; this crate
//! only moves frames. All methods are synchronous and called from connection threads, so an
//! implementation must be cheap or internally queued, and must never block for long.

use emza_protocol::{
    AccountCommand, AccountResult, AttachmentLimits, AttachmentSummary, ErrorBody, EventEnvelope,
    Health, LeaderCommand, LeaderResult, PackageCommand, PackageResult, SettingResult,
    SettingsCommand, ThreadHistory, UploadTicket, error_code,
};

/// Thread as the sidebar needs it: the protocol wire DTO.
pub type ThreadDto = emza_protocol::ThreadSummary;

/// One thread of a [`ThreadListPage`] with the cursor that continues right after it. The cursor
/// is the backend's own (transport never reads it): it is what `next_before` becomes when the
/// frame budget ends the page at this thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadListEntry {
    pub thread: ThreadDto,
    pub next_before: String,
}

/// A page of `thread.list` in the sidebar order. `more` says threads exist after the last entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThreadListPage {
    pub entries: Vec<ThreadListEntry>,
    pub more: bool,
}

/// Group as `group.list` needs it: the protocol wire DTO.
pub type GroupDto = emza_protocol::GroupSummary;

/// One group of a [`GroupListPage`] with the cursor that continues right after it (see
/// [`ThreadListEntry`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupListEntry {
    pub group: GroupDto,
    pub next_before: String,
}

/// A page of `group.list`, most recently active first. `more` says groups exist after the last
/// entry. `project_id` is the project the groups belong to, which transport echoes in the ack
/// (contract 11); a backend that knows no projects leaves it `None` and the ack has no echo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroupListPage {
    pub entries: Vec<GroupListEntry>,
    pub more: bool,
    pub project_id: Option<String>,
}

/// A group just made and the project it was made in (echoed in the ack, contract 11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupCreated {
    pub group: GroupDto,
    pub project_id: Option<String>,
}

/// Project as `project.list` needs it: the protocol wire DTO.
pub type ProjectDto = emza_protocol::ProjectSummary;

/// One project of a [`ProjectListPage`] with the cursor that continues right after it (see
/// [`ThreadListEntry`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectListEntry {
    pub project: ProjectDto,
    pub next_before: String,
}

/// A page of `project.list`, most recently active first. `more` says projects exist after the
/// last entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectListPage {
    pub entries: Vec<ProjectListEntry>,
    pub more: bool,
}

/// What a feed (`thread.list` with `kind` `roots` or `children`) lists, already checked for shape:
/// the combination of ids is right, whether they name anything is the backend's to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadFeedScope<'a> {
    /// The root threads of a group.
    Roots { group_id: &'a str },
    /// The child threads of a root thread; `group_id`, when given, must be the parent's group.
    Children {
        parent_id: &'a str,
        group_id: Option<&'a str>,
    },
}

impl ThreadListPage {
    /// The threads of the page, in order, without their cursors.
    pub fn into_threads(self) -> Vec<ThreadDto> {
        self.entries.into_iter().map(|e| e.thread).collect()
    }
}

/// Whether a run can still produce events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunEnd {
    /// Not finished: keep the subscription and keep polling.
    Running,
    /// Finished and its log ends with a terminal event: nothing more will come.
    Ended,
    /// Finished without ever logging a terminal event (the daemon stopped mid-run). The
    /// subscriber is told with an error reply, not an invented event (T16c).
    Lost,
}

/// A page of a run's events plus where the run currently stands.
#[derive(Debug, Clone, PartialEq)]
pub struct RunEvents {
    /// Events with `seq > since_seq`, ascending, at most `limit`.
    pub events: Vec<EventEnvelope>,
    /// Highest `seq` the run has right now (0 = no events yet). Lets transport reject a
    /// cursor from the future instead of answering "caught up" (P10 review finding).
    pub last_seq: u64,
    /// Lets transport end a subscription that has caught up with a finished run.
    pub end: RunEnd,
}

/// Attachment as the attachment commands need it: the protocol wire DTO.
pub type AttachmentDto = emza_protocol::AttachmentSummary;

/// A run just started and the attachments now on its message (echoed in the ack, contract 12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunStarted {
    pub run_id: String,
    pub attachments: Vec<AttachmentSummary>,
}

/// The answer of a backend that does not serve a command: what a daemon older than the command
/// type says, so a client turns it into "unsupported" and nothing else.
fn not_served() -> ErrorBody {
    ErrorBody {
        code: error_code::INVALID_REQUEST.to_owned(),
        message: emza_protocol::UNKNOWN_COMMAND_TYPE.to_owned(),
        retryable: false,
    }
}

/// What the daemon core offers to connected clients. Errors use the protocol's stable codes
/// (`emza_protocol::error_code`): `invalid_request` for unknown ids/bad input, `internal` otherwise.
pub trait Backend: Send + Sync + 'static {
    /// What this backend says about itself to `system.health` (contract 13, ADR-0019). **No
    /// default, on purpose**: a supervisor restarts a daemon whose health says it is not ready, so
    /// a default of `starting` would have it kill a backend that is well, and a default of `ready`
    /// would hide one that is not. Every backend states what it knows and leaves the rest absent.
    ///
    /// It must answer at once and without waiting for anything the other methods wait for (the
    /// worker's inbox, a lock a command holds): transport calls it from the connection that
    /// asked, including the reserved one that exists so health still comes when every ordinary
    /// connection is taken.
    fn health(&self) -> Health;

    /// Threads of `group_id`, or of every group when `None`, in the sidebar order (last activity
    /// newest first, a parent before its child, then id), at most `limit` (already capped by
    /// transport) after `before`. `before` is the `next_before` of an earlier page; any value that
    /// is not one (malformed, unknown, from another group) is one and the same `invalid_request`
    /// ("invalid cursor"). Every entry carries the cursor that continues after it: transport
    /// enforces the frame budget, keeps a prefix of the page and answers that prefix's last cursor
    /// as `next_before` when it trimmed or `more` is set (contract 9).
    fn thread_list(
        &self,
        group_id: Option<&str>,
        before: Option<&str>,
        limit: usize,
    ) -> Result<ThreadListPage, ErrorBody>;

    /// One page of a feed (contract 10): the root threads of a group or the child threads of a root
    /// thread, newest created first, each entry carrying the card fields of [`ThreadDto`] and the
    /// cursor that continues after it; frame budget and `next_before` as for
    /// [`Backend::thread_list`]. A scope that names nothing listable (unknown group or parent, a
    /// parent that is a child or in another group) is `invalid_request` with
    /// [`emza_protocol::INVALID_LIST_REQUEST`]; a `before` that is not a cursor of this feed is
    /// `invalid_request` with [`emza_protocol::INVALID_CURSOR`]. The default is a backend that
    /// does not serve feeds: it answers as a daemon that predates the command type.
    fn thread_feed(
        &self,
        _scope: ThreadFeedScope<'_>,
        _before: Option<&str>,
        _limit: usize,
    ) -> Result<ThreadListPage, ErrorBody> {
        Err(not_served())
    }

    /// Groups of `project_id` (the default project when `None`), most recently active first, at
    /// most `limit` (already capped by transport) after `before`; entries carry their cursors as
    /// in [`Backend::thread_list`]. A `before` that is not a cursor of this listing (of this
    /// project) is `invalid_request` with [`emza_protocol::INVALID_CURSOR`]; a project that is not
    /// one is `invalid_request` with [`emza_protocol::INVALID_LIST_REQUEST`]. The page says which
    /// project it served (`project_id`).
    fn group_list(
        &self,
        _project_id: Option<&str>,
        _before: Option<&str>,
        _limit: usize,
    ) -> Result<GroupListPage, ErrorBody> {
        Err(not_served())
    }

    /// Creates a group titled `title` in `project_id` (the default project when `None`) and returns
    /// it as `group.list` shows it, with the project it went to. The backend makes the id and the
    /// title is stored in NFC; a title it refuses is `invalid_request` with
    /// [`emza_protocol::INVALID_GROUP_TITLE`], one sentence for every reason, and a project that is
    /// not one is `invalid_request` with [`emza_protocol::INVALID_PROJECT`].
    fn group_create(
        &self,
        _project_id: Option<&str>,
        _title: &str,
    ) -> Result<GroupCreated, ErrorBody> {
        Err(not_served())
    }

    /// Projects, most recently active first, at most `limit` (already capped by transport) after
    /// `before`; entries carry their cursors. A `before` that is not a cursor of this listing is
    /// `invalid_request` with [`emza_protocol::INVALID_CURSOR`].
    fn project_list(
        &self,
        _before: Option<&str>,
        _limit: usize,
    ) -> Result<ProjectListPage, ErrorBody> {
        Err(not_served())
    }

    /// Creates a project titled `title`. The backend makes the id and the title is stored in NFC;
    /// a title it refuses is `invalid_request` with [`emza_protocol::INVALID_PROJECT_TITLE`], one
    /// sentence for every reason.
    fn project_create(&self, _title: &str) -> Result<ProjectDto, ErrorBody> {
        Err(not_served())
    }

    /// Renames project `project_id` to `title` (stored in NFC) and returns it as stored. The
    /// project is checked first: an id that is not a project (or not an id at all) is
    /// `invalid_request` with [`emza_protocol::INVALID_PROJECT`]; then the title, with the same
    /// one sentence as [`Backend::project_create`]. A rename is not activity: the project's
    /// `last_activity_at` stays what it was.
    fn project_rename(&self, _project_id: &str, _title: &str) -> Result<ProjectDto, ErrorBody> {
        Err(not_served())
    }

    /// Creates a thread. With `parent_id` it is a child of that root thread of `group_id`
    /// (ADR-0022); an unknown, non-root or other-group parent is one and the same
    /// `invalid_request` ("invalid parent thread"), so the caller cannot tell which. The reply's
    /// `parent_id` echoes what was stored.
    fn thread_create(
        &self,
        group_id: &str,
        parent_id: Option<&str>,
        title: &str,
    ) -> Result<ThreadDto, ErrorBody>;

    /// Starts a run on `thread_id`; returns its `run_id`. Events then appear in `run_events`
    /// starting at `seq` 1. The caller's connection is subscribed automatically.
    fn run_start(&self, thread_id: &str, text: &str) -> Result<String, ErrorBody>;

    /// [`Backend::run_start`] with attachments (contract 12): `attachment_ids` were finished with
    /// [`Backend::attachment_finish`] and are on no message yet; they become the attachments of
    /// this run's user message, in this order. One id that cannot be attached (unknown, already
    /// attached, expired) fails the whole call with [`emza_protocol::INVALID_ATTACHMENT`], more
    /// ids than the limit with [`emza_protocol::TOO_MANY_ATTACHMENTS`], a provider that said it
    /// cannot take them with [`emza_protocol::ATTACHMENTS_UNSUPPORTED`]; in every case no run
    /// starts and nothing is attached. Transport calls this only with a non-empty list. The
    /// default is a backend that does not serve attachments: it answers as a daemon that predates
    /// the feature.
    fn run_start_attached(
        &self,
        _thread_id: &str,
        _text: &str,
        _attachment_ids: &[String],
    ) -> Result<RunStarted, ErrorBody> {
        Err(not_served())
    }

    /// What this backend takes as attachments. The default is a backend that does not serve
    /// attachments (see [`Backend::run_start_attached`]).
    fn attachment_limits(&self) -> Result<AttachmentLimits, ErrorBody> {
        Err(not_served())
    }

    /// Opens an upload (contract 12). The declared `size` is checked here, before anything is
    /// written: [`emza_protocol::ATTACHMENT_EMPTY`] for 0, [`emza_protocol::ATTACHMENT_TOO_LARGE`]
    /// over the limit; a `name` that is nothing once cleaned is
    /// [`emza_protocol::INVALID_ATTACHMENT_NAME`]; no room for another open upload is
    /// [`emza_protocol::TOO_MANY_UPLOADS`].
    fn attachment_begin(
        &self,
        _name: &str,
        _size: u64,
        _media_type: Option<&str>,
    ) -> Result<UploadTicket, ErrorBody> {
        Err(not_served())
    }

    /// The next bytes of an upload; transport has decoded the base64 and checked that `data` is
    /// not empty and not longer than [`emza_protocol::ATTACHMENT_CHUNK_MAX_BYTES`]. Returns the
    /// number of bytes the upload has now. An upload that is not open is
    /// [`emza_protocol::INVALID_UPLOAD`]; an `offset` that is not what was received so far
    /// [`emza_protocol::INVALID_UPLOAD_OFFSET`]; data past the declared size
    /// [`emza_protocol::UPLOAD_EXCEEDS_SIZE`]; data over this backend's own chunk limit
    /// [`emza_protocol::INVALID_UPLOAD_DATA`].
    fn attachment_chunk(
        &self,
        _upload_id: &str,
        _offset: u64,
        _data: &[u8],
    ) -> Result<u64, ErrorBody> {
        Err(not_served())
    }

    /// Closes an upload: all declared bytes must be there ([`emza_protocol::UPLOAD_INCOMPLETE`])
    /// and hash to `sha256` ([`emza_protocol::ATTACHMENT_CHECKSUM_MISMATCH`], nothing kept).
    fn attachment_finish(
        &self,
        _upload_id: &str,
        _sha256: &str,
    ) -> Result<AttachmentSummary, ErrorBody> {
        Err(not_served())
    }

    /// Drops an open upload; one that is already gone is `Ok`.
    fn attachment_cancel(&self, _upload_id: &str) -> Result<(), ErrorBody> {
        Err(not_served())
    }

    /// One `settings.*` command (contract 14, ADR-0011). `actor` is the principal transport took from the
    /// connection (the peer uid, M2-T08a), never anything the request carried. The reply is the setting as
    /// resolved after the call; a refusal uses the codes of [`emza_protocol::setting_error`]. The default is a
    /// backend that does not serve settings: it answers as a daemon that predates the command family.
    fn settings(
        &self,
        _actor: &str,
        _command: &SettingsCommand,
    ) -> Result<SettingResult, ErrorBody> {
        Err(not_served())
    }

    /// One `package.*` command (contract 15, ADR-0021). `actor` is the principal transport took from the
    /// connection (the peer uid), never anything the request carried; it is what the registry's audit names. A
    /// refusal uses the codes of [`emza_protocol::package_error`]. The default is a backend that does not serve
    /// packages: it answers as a daemon that predates the command family.
    fn package(&self, _actor: &str, _command: &PackageCommand) -> Result<PackageResult, ErrorBody> {
        Err(not_served())
    }

    /// One `account.*` command (contract 16, ADR-0031). `actor` is the principal transport took from
    /// the connection, never anything the request carried. No result may carry a profile path or
    /// credential material. The default answers as a daemon that predates the command family.
    fn account(&self, _actor: &str, _command: &AccountCommand) -> Result<AccountResult, ErrorBody> {
        Err(not_served())
    }

    /// One `leader.*` command (contract 16, ADR-0032). `actor` is the principal transport took from
    /// the connection. The default answers as a daemon that predates the command family.
    fn leader(&self, _actor: &str, _command: &LeaderCommand) -> Result<LeaderResult, ErrorBody> {
        Err(not_served())
    }

    /// Requests an interrupt. `Ok` only means "asked"; the run reports `run.interrupted` itself.
    fn run_interrupt(&self, run_id: &str) -> Result<(), ErrorBody>;

    /// Highest `seq` of the run, or `invalid_request` when the run is unknown.
    fn run_last_seq(&self, run_id: &str) -> Result<u64, ErrorBody>;

    /// Runs of `thread_id`, newest first, at most `limit` (already capped by transport). `before`
    /// is a run id of the same thread: only older runs are returned. Unknown thread or a
    /// `before` outside the thread is `invalid_request`. Transport enforces the frame budget and
    /// sets `next_before`; a backend only says whether older runs exist by filling
    /// `next_before` with the last run id when it returned a full `limit` and more remain.
    fn thread_history(
        &self,
        _thread_id: &str,
        _before: Option<&str>,
        _limit: usize,
    ) -> Result<ThreadHistory, ErrorBody> {
        Err(ErrorBody {
            code: error_code::INVALID_REQUEST.to_owned(),
            message: "history is not available".to_owned(),
            retryable: false,
        })
    }

    /// Events of `run_id` after `since_seq` (exclusive; `None` = from the first event).
    fn run_events(
        &self,
        run_id: &str,
        since_seq: Option<u64>,
        limit: usize,
    ) -> Result<RunEvents, ErrorBody>;
}

/// Sink for transport diagnostics. The server app implements it with redaction (`emza-telemetry`);
/// transport itself never formats user text into a log line, only ids, sizes and codes.
pub trait Log: Send + Sync + 'static {
    fn log(&self, level: Level, msg: &str, fields: &[(&str, String)]);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

/// Discards everything (tests, embedding).
#[derive(Debug, Default, Clone, Copy)]
pub struct NullLog;

impl Log for NullLog {
    fn log(&self, _: Level, _: &str, _: &[(&str, String)]) {}
}
