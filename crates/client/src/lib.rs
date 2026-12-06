//! Client library shared by desktop and CLI. Talks `emza-protocol` only (F9).
//!
//! M2 slice content: per-run sequence tracking for `since_seq` replay and gap detection (S6).

mod account;
mod attachment;
mod health;
mod leader;
mod oneshot;
mod package;
mod settings;
mod thread_pager;
pub mod uds;

pub use account::{
    AccountError, account_check, account_create, account_list, account_models, account_remove,
};
pub use attachment::{
    AttachmentUpload, UPLOAD_LINK_LOST, UPLOAD_WINDOW, UploadFailure, UploadStatus,
};
pub use health::{HealthError, system_health};
pub use leader::{LeaderError, LeaderSet, leader_get, leader_set};
pub use package::{
    PackageError, package_disable, package_enable, package_install, package_list, package_uninstall,
};
pub use settings::{SettingsError, settings_get_effective, settings_reset, settings_set};
pub use thread_pager::{
    GroupPager, MAX_LIST_PAGES, PagerError, PagerStep, ProjectPager, ThreadPager,
};

pub use emza_protocol::PROTO_VERSION;

/// Result of observing one event sequence number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeqCheck {
    /// Next expected event; apply it.
    InOrder,
    /// Already applied (at-least-once delivery); drop it.
    Duplicate,
    /// Events were missed; resubscribe with `since_seq = expected - 1` or resync a snapshot.
    Gap { expected: u64, got: u64 },
}

/// Tracks the last applied `seq` of one run stream. Sequence numbers start at 1.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SeqTracker {
    last: Option<u64>,
}

impl SeqTracker {
    /// Starts from a known cursor (events up to and including `last` already applied).
    pub fn from_last(last: u64) -> Self {
        Self { last: Some(last) }
    }

    /// Last applied sequence number, or `None` before the first event.
    pub fn last(&self) -> Option<u64> {
        self.last
    }

    /// Checks `seq` and advances only when it is in order. After `u64::MAX` nothing can follow
    /// (T09-F04: `saturating_add` once made `MAX` in order twice), so everything is a duplicate.
    pub fn observe(&mut self, seq: u64) -> SeqCheck {
        let Some(expected) = self.last.map_or(Some(1), |l| l.checked_add(1)) else {
            return SeqCheck::Duplicate;
        };
        if seq < expected {
            return SeqCheck::Duplicate;
        }
        if seq > expected {
            return SeqCheck::Gap { expected, got: seq };
        }
        self.last = Some(seq);
        SeqCheck::InOrder
    }
}

// ---------------------------------------------------------------------------
// Connection driver (M2-T09). Sans-IO: time is injected, transport is a trait,
// `poll` never blocks, so the UI thread can call it every frame.
// ---------------------------------------------------------------------------

use emza_protocol::{
    AccountCommand, AccountMode, Command, ErrorBody, EventEnvelope, LeaderCommand, PackageCommand,
    Reply, ThreadCommand, ThreadListKind, UNKNOWN_COMMAND_TYPE, error_code,
};
use std::collections::{BTreeMap, VecDeque};

/// Bytes of chunk frames a client lets stay unanswered, over all its uploads together. The UDS
/// transport holds at most 1 MiB of bytes the socket has not taken yet and calls the link dead
/// beyond that; ten files dragged in at once, each with a window of eight chunks, would ask it to
/// hold three times that the moment the daemon is busy or the kernel grants a small buffer. A
/// single upload's window (eight chunks, 350 000 bytes) fits with room to spare, so one file goes
/// as fast as before; several take turns.
pub const ATTACHMENT_SEND_BUDGET_BYTES: usize = 640 * 1024;

/// What one chunk of `raw` bytes costs on the wire: its base64, and the JSON around it.
pub(crate) const fn chunk_cost(raw: usize) -> usize {
    raw.div_ceil(3) * 4 + 512
}

/// Reconnect delays in ms (slice-1-screens §7): 1, 2, 4, 8, 15 s, then 15 s forever.
pub const BACKOFF_MS: [u64; 5] = [1_000, 2_000, 4_000, 8_000, 15_000];
/// Events drained per `poll`, so a burst cannot stall a frame.
pub const POLL_BUDGET: usize = 256;
/// Resubscribes per run without progress before the run is reported `Lost`.
pub const MAX_RESYNC: u32 = 3;
/// Out-of-order events tolerated before resubscribing again.
pub const GAP_RETRY_EVENTS: u32 = 16;

/// Transport failure. Carries no payload on purpose (no secrets in logs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransportError;

/// Non-blocking transport (UDS in T08; mock in tests).
pub trait Transport {
    /// Queues one command. `Err` means the link is down.
    fn send(&mut self, cmd: Command) -> Result<(), TransportError>;
    /// Next received event, `Ok(None)` when nothing is ready, `Err` when the link dropped.
    fn try_recv(&mut self) -> Result<Option<EventEnvelope>, TransportError>;
    /// Tries to re-establish the link once, without blocking.
    fn reconnect(&mut self) -> Result<(), TransportError>;

    /// Queues one `thread.*` command (T09b). Default: unsupported, reported as link down.
    fn send_thread(&mut self, _cmd: ThreadCommand) -> Result<(), TransportError> {
        Err(TransportError)
    }
    /// Queues one `account.*` command (M3-T20). Default: unsupported, reported as link down.
    fn send_account(&mut self, _cmd: AccountCommand) -> Result<(), TransportError> {
        Err(TransportError)
    }
    /// Queues one `leader.*` command (M3-T20). Default: unsupported, reported as link down.
    fn send_leader(&mut self, _cmd: LeaderCommand) -> Result<(), TransportError> {
        Err(TransportError)
    }
    /// Queues one `package.*` command. Default: unsupported, reported as link down.
    fn send_package(&mut self, _cmd: PackageCommand) -> Result<(), TransportError> {
        Err(TransportError)
    }
    /// Takes the replies (`ack` / `error`) decoded so far. Additive default: none. Replies are
    /// never returned by `try_recv`, never drop the link and are never mistaken for events.
    fn take_replies(&mut self) -> Vec<Reply> {
        Vec::new()
    }
}

/// Replies kept in `Client` until the UI takes them; oldest dropped first.
pub const MAX_PENDING_REPLIES: usize = 256;
/// Commands whose answer `Client` still waits for (`run.start`, `run.subscribe`); oldest dropped
/// first.
pub const MAX_PENDING_REQUESTS: usize = 256;

/// Connection state shown by the S6 banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Connected,
    /// Link just dropped; `Reconnecting` follows in the same poll.
    Disconnected,
    /// `attempt` starts at 1; next try in `retry_in_ms`.
    Reconnecting {
        attempt: u32,
        retry_in_ms: u64,
    },
}

/// Output of `Client::poll`, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientEvent {
    /// A new, in-order event to apply (duplicates and gaps never appear here).
    Applied(EventEnvelope),
    State(ConnectionState),
    /// Reconnected and every run resubscribed with its cursor (banner "restored").
    Resumed,
    /// A run could not be resynced, or the server says it cannot replay it (`replay_unavailable`,
    /// or `invalid_request` for the `run.subscribe`); show Lost + Retry, never fake Completed.
    /// Reported once: the run then stays `Lost` and its events are ignored until the UI calls
    /// [`Client::subscribe`] again (Retry). The connection itself never becomes lost: it retries
    /// forever (`slice-1-screens.md` §7); only runs can be.
    RunLost {
        run_id: String,
    },
}

/// Errors from `Client` commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientError {
    /// Link is down; the UI locks Send (S6-1) but keeps the draft.
    Disconnected,
}

#[derive(Debug, Default)]
struct RunCursor {
    seq: SeqTracker,
    resyncs: u32,
    /// Out-of-order events seen since the last resubscribe.
    gap_events: u32,
    /// Reported `RunLost`: its events are ignored until `subscribe` (T09-F02).
    lost: bool,
    /// A terminal event was applied: nothing more will come, so reconnect need not resubscribe.
    done: bool,
}

/// What the ack of a request that named a project must say about it (contract 11).
#[derive(Debug)]
enum Scope {
    /// `group.list` for this project: `result.project_id` must be it.
    ListedIn(String),
    /// `group.create` in this project: `result.project_id` must be it.
    CreatedIn(String),
}

/// Requests in flight that [`Client`] vets when their answer arrives (contracts 10 and 11).
#[derive(Debug, Default)]
struct Vetting {
    /// `group.*` / `project.*`: a daemon that predates the command answers it with "unknown
    /// command type"; the message is what the `unsupported` reply says.
    commands: VecDeque<(String, &'static str)>,
    /// `thread.list` with a `kind` other than `all`, and the kind asked for: the ack must say it
    /// answered that kind.
    list_kinds: VecDeque<(String, ThreadListKind)>,
    /// `group.*` requests that named a project: a daemon that knows groups but not projects
    /// ignores the field, so the ack must say which project it served.
    scopes: VecDeque<(String, Scope)>,
    /// `run.start` requests that carried attachment ids, with those ids: a daemon that predates
    /// attachments ignores them, so the ack must echo exactly these.
    attachments: VecDeque<(String, Vec<String>)>,
    /// Chunk frames sent and not yet answered, with the bytes each is charged: the budget every
    /// upload of this client shares (ADR-0025 item 5).
    chunks: BTreeMap<String, usize>,
    chunk_bytes: usize,
    /// Times the link dropped, so something that waits for acks (an upload) can tell they are gone.
    link_drops: u64,
}

/// Reconnecting client over any `Transport`.
#[derive(Debug)]
pub struct Client<T: Transport> {
    transport: T,
    state: ConnectionState,
    runs: BTreeMap<String, RunCursor>,
    next_retry_at: u64,
    next_id: u64,
    replies: VecDeque<Reply>,
    /// `run.start` requests not yet answered: their `ack` names the run to track.
    starts: VecDeque<String>,
    /// `thread.create` requests in flight with the `parent_id` that was asked for (ADR-0022).
    creates: VecDeque<(String, Option<String>)>,
    /// Contract 10 requests whose answer is checked for "this daemon is too old". Boxed so the
    /// client stays the size it was (the desktop holds it in an enum next to a small variant).
    vetting: Box<Vetting>,
    /// `run.subscribe` requests not yet answered, as (request id, run id): an error answer ends
    /// the run as lost.
    subscribes: VecDeque<(String, String)>,
    /// Envelopes refused by `EventEnvelope::validate`.
    rejected: u64,
}

impl<T: Transport> Client<T> {
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            state: ConnectionState::Connected,
            runs: BTreeMap::new(),
            next_retry_at: 0,
            next_id: 0,
            replies: VecDeque::new(),
            starts: VecDeque::new(),
            creates: VecDeque::new(),
            vetting: Box::default(),
            subscribes: VecDeque::new(),
            rejected: 0,
        }
    }

    /// Replies (`ack`/`error`) received so far, oldest first. The UI matches them by the
    /// `request_id` returned from `start_run` / `list_threads` / `create_thread`:
    /// sidebar reads `result.threads`, chat reads `result.run_id`.
    pub fn take_replies(&mut self) -> Vec<Reply> {
        self.replies.drain(..).collect()
    }

    /// Moves the replies the transport has decoded to the UI's queue, and acts on the ones the
    /// client itself waits for: the `ack` of a `run.start` starts tracking its run (the server
    /// subscribes the connection to it), an error for a `run.subscribe` ends the run as lost.
    fn collect_replies(&mut self, out: &mut Vec<ClientEvent>) {
        for r in self.transport.take_replies() {
            if let Reply::Ack { request_id, .. }
            | Reply::Error {
                request_id: Some(request_id),
                ..
            } = &r
            {
                let request_id = request_id.clone();
                self.release_chunk(&request_id);
            }
            let r = self.vet_create(r);
            let r = self.vet_commands(r);
            let r = self.vet_scope(r);
            let r = self.vet_list_kind(r);
            let r = self.vet_attachments(r);
            match &r {
                Reply::Ack { request_id, result } => {
                    if let Some(i) = self.starts.iter().position(|id| id == request_id) {
                        self.starts.remove(i);
                        if let Some(run_id) = &result.run_id {
                            self.runs.entry(run_id.clone()).or_default();
                        }
                    }
                    // A subscribe's request id is kept after its ack: the server answers a run it
                    // lost with an error that arrives later (T16c). Dropped when the run ends.
                }
                Reply::Error {
                    request_id: Some(request_id),
                    error,
                } => {
                    self.starts.retain(|id| id != request_id);
                    if let Some(i) = self.subscribes.iter().position(|(id, _)| id == request_id) {
                        let (_, run_id) = self.subscribes.remove(i).unwrap_or_default();
                        let unreplayable = matches!(
                            error.code.as_str(),
                            error_code::REPLAY_UNAVAILABLE | error_code::INVALID_REQUEST
                        );
                        if unreplayable
                            && let Some(cursor) = self.runs.get_mut(&run_id)
                            && !cursor.lost
                        {
                            cursor.lost = true;
                            out.push(ClientEvent::RunLost { run_id });
                        }
                    }
                }
                Reply::Error { .. } => {}
            }
            if self.replies.len() >= MAX_PENDING_REPLIES {
                self.replies.pop_front();
            }
            self.replies.push_back(r);
        }
    }

    /// A daemon that predates child threads ignores `parent_id` and creates a root thread, then
    /// answers with a perfectly good ack. Comparing the `parent_id` it reports with the one that
    /// was asked for is the only way to notice, so such an ack becomes an `unsupported` error and
    /// the caller never mistakes a root for the child it wanted (ADR-0022).
    fn vet_create(&mut self, reply: Reply) -> Reply {
        match &reply {
            Reply::Ack { request_id, result } => {
                if let Some(i) = self.creates.iter().position(|(id, _)| id == request_id)
                    && let Some((_, asked)) = self.creates.remove(i)
                    && let Some(thread) = &result.thread
                    && thread.parent_id != asked
                {
                    return Reply::Error {
                        request_id: Some(request_id.clone()),
                        error: ErrorBody {
                            code: error_code::UNSUPPORTED.to_owned(),
                            message: "the daemon does not support child threads".to_owned(),
                            retryable: false,
                        },
                    };
                }
            }
            Reply::Error {
                request_id: Some(request_id),
                ..
            } => self.creates.retain(|(id, _)| id != request_id),
            Reply::Error { .. } => {}
        }
        reply
    }

    /// A daemon that predates groups or projects answers `group.*` or `project.*` with
    /// `invalid_request` "unknown command type". That exact answer to such a request becomes
    /// `unsupported`, so the UI says the daemon is too old instead of showing a generic refusal.
    /// Any other refusal (a bad title, a bad cursor) passes through unchanged: it is about the
    /// content, not the daemon.
    fn vet_commands(&mut self, reply: Reply) -> Reply {
        let id = match &reply {
            Reply::Ack { request_id, .. } => Some(request_id),
            Reply::Error {
                request_id: Some(request_id),
                ..
            } => Some(request_id),
            Reply::Error { .. } => None,
        };
        let Some(i) = id.and_then(|id| self.vetting.commands.iter().position(|(g, _)| g == id))
        else {
            return reply;
        };
        let Some((_, what)) = self.vetting.commands.remove(i) else {
            return reply;
        };
        match reply {
            Reply::Error {
                request_id,
                error:
                    ErrorBody {
                        ref code,
                        ref message,
                        ..
                    },
            } if code == error_code::INVALID_REQUEST && message == UNKNOWN_COMMAND_TYPE => {
                Reply::Error {
                    request_id,
                    error: ErrorBody {
                        code: error_code::UNSUPPORTED.to_owned(),
                        message: what.to_owned(),
                        retryable: false,
                    },
                }
            }
            other => other,
        }
    }

    /// A daemon that knows groups but not projects ignores `project_id` and answers about every
    /// group (list) or makes the group in no project (create): a perfectly good ack. Only a daemon
    /// that knows projects says which one it served, so an ack that does not name the project
    /// asked for becomes an `unsupported` error and the UI never shows another project's groups
    /// as this one's. (A create has then already happened on the old daemon; it cannot be undone
    /// from here, which is why the UI asks `project.list` before it offers projects.)
    fn vet_scope(&mut self, reply: Reply) -> Reply {
        match &reply {
            Reply::Ack { request_id, result } => {
                if let Some(i) = self
                    .vetting
                    .scopes
                    .iter()
                    .position(|(id, _)| id == request_id)
                    && let Some((_, scope)) = self.vetting.scopes.remove(i)
                {
                    let (Scope::ListedIn(asked) | Scope::CreatedIn(asked)) = &scope;
                    if result.project_id.as_deref() != Some(asked.as_str()) {
                        return Reply::Error {
                            request_id: Some(request_id.clone()),
                            error: ErrorBody {
                                code: error_code::UNSUPPORTED.to_owned(),
                                message: "the daemon does not support projects".to_owned(),
                                retryable: false,
                            },
                        };
                    }
                }
            }
            Reply::Error {
                request_id: Some(request_id),
                ..
            } => self.vetting.scopes.retain(|(id, _)| id != request_id),
            Reply::Error { .. } => {}
        }
        reply
    }

    /// A daemon that predates `kind` ignores it and answers the flat `all` list, a perfectly good
    /// ack. Only a daemon that knows the kind says so (`list_kind`), so an ack without that echo
    /// to a `roots` or `children` request is not a list of roots or children: it becomes an
    /// `unsupported` error and the UI never shows children of everything as one group's feed.
    fn vet_list_kind(&mut self, reply: Reply) -> Reply {
        match &reply {
            Reply::Ack { request_id, result } => {
                if let Some(i) = self
                    .vetting
                    .list_kinds
                    .iter()
                    .position(|(id, _)| id == request_id)
                    && let Some((_, asked)) = self.vetting.list_kinds.remove(i)
                    && result.list_kind != Some(asked)
                {
                    return Reply::Error {
                        request_id: Some(request_id.clone()),
                        error: ErrorBody {
                            code: error_code::UNSUPPORTED.to_owned(),
                            message: "the daemon cannot list threads by group or parent".to_owned(),
                            retryable: false,
                        },
                    };
                }
            }
            Reply::Error {
                request_id: Some(request_id),
                ..
            } => self.vetting.list_kinds.retain(|(id, _)| id != request_id),
            Reply::Error { .. } => {}
        }
        reply
    }

    /// A daemon that predates attachments ignores `attachment_ids` and starts the run without
    /// them, answering with a perfectly good ack. Only a daemon that knows them echoes which it
    /// attached, so an ack that does not list exactly the ids asked for, in that order, becomes an
    /// `unsupported` error and the UI never shows a message as sent with files it does not have.
    /// (The run has then already started on the old daemon and cannot be undone from here, which
    /// is why the UI asks `attachment.limits` before it offers attachments at all.)
    fn vet_attachments(&mut self, reply: Reply) -> Reply {
        match &reply {
            Reply::Ack { request_id, result } => {
                if let Some(i) = self
                    .vetting
                    .attachments
                    .iter()
                    .position(|(id, _)| id == request_id)
                    && let Some((_, asked)) = self.vetting.attachments.remove(i)
                {
                    let echoed: Option<Vec<&str>> = result
                        .attachments
                        .as_ref()
                        .map(|list| list.iter().map(|a| a.attachment_id.as_str()).collect());
                    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
                    if echoed.as_deref() != Some(asked.as_slice()) {
                        return Reply::Error {
                            request_id: Some(request_id.clone()),
                            error: ErrorBody {
                                code: error_code::UNSUPPORTED.to_owned(),
                                message: "the daemon does not support attachments".to_owned(),
                                retryable: false,
                            },
                        };
                    }
                }
            }
            Reply::Error {
                request_id: Some(request_id),
                ..
            } => self.vetting.attachments.retain(|(id, _)| id != request_id),
            Reply::Error { .. } => {}
        }
        reply
    }

    fn remember<I>(queue: &mut VecDeque<I>, item: I) {
        if queue.len() >= MAX_PENDING_REQUESTS {
            queue.pop_front();
        }
        queue.push_back(item);
    }

    /// Envelopes dropped because they failed validation (`seq` 0, empty id, impossible time).
    pub fn rejected_events(&self) -> u64 {
        self.rejected
    }

    /// Whether the run was reported `RunLost` and is waiting for `subscribe` (Retry).
    pub fn is_lost(&self, run_id: &str) -> bool {
        self.runs.get(run_id).is_some_and(|c| c.lost)
    }

    /// Runs whose events are applied (T09-F01: only those the UI subscribed to or started).
    pub fn tracked_runs(&self) -> usize {
        self.runs.len()
    }

    pub fn state(&self) -> ConnectionState {
        self.state
    }

    /// Mutable access for tests and for T08 wiring.
    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    /// Bytes of attachment chunks sent whose answer has not arrived yet, over every upload of
    /// this client (estimated as sent: base64 and JSON included). Uploads send only while this
    /// stays under [`ATTACHMENT_SEND_BUDGET_BYTES`].
    pub fn attachment_bytes_in_flight(&self) -> usize {
        self.vetting.chunk_bytes
    }

    /// What is left of the budget for chunk frames not answered yet.
    pub(crate) fn chunk_budget_left(&self) -> usize {
        ATTACHMENT_SEND_BUDGET_BYTES.saturating_sub(self.vetting.chunk_bytes)
    }

    fn release_chunk(&mut self, request_id: &str) {
        if let Some(bytes) = self.vetting.chunks.remove(request_id) {
            self.vetting.chunk_bytes = self.vetting.chunk_bytes.saturating_sub(bytes);
        }
    }

    /// How many times the link has dropped since this client was made; an upload compares it with
    /// the value it began under to know the acks it waits for are gone.
    pub fn link_drops(&self) -> u64 {
        self.vetting.link_drops
    }

    /// Last applied seq of a tracked run.
    pub fn last_seq(&self, run_id: &str) -> Option<u64> {
        self.runs.get(run_id).and_then(|r| r.seq.last())
    }

    fn request_id(&mut self) -> String {
        self.next_id += 1;
        format!("req-{}", self.next_id)
    }

    /// Starts tracking `run_id` and asks for events after `since_seq`. This is the only way to
    /// track a run besides `start_run` (T09-F01): events of any other run are ignored. A cursor
    /// never moves back (T09-F04): `since_seq` below what was applied keeps the applied one, so
    /// replayed events are not applied twice. Calling it again on a lost run is the Retry: the run
    /// is tracked again from its cursor (T09-F02).
    pub fn subscribe(&mut self, run_id: &str, since_seq: Option<u64>) -> Result<(), ClientError> {
        let cursor = self.runs.entry(run_id.to_owned()).or_default();
        if let Some(s) = since_seq
            && cursor.seq.last().is_none_or(|last| s > last)
        {
            cursor.seq = SeqTracker::from_last(s);
        }
        cursor.lost = false;
        cursor.done = false;
        cursor.resyncs = 0;
        cursor.gap_events = 0;
        let last = cursor.seq.last();
        let rid = self.send(|rid| Command::RunSubscribe {
            request_id: rid,
            run_id: run_id.to_owned(),
            since_seq: last,
        })?;
        Self::remember(&mut self.subscribes, (rid, run_id.to_owned()));
        Ok(())
    }

    /// Returns the `request_id` of the command; its `ack` carries `run_id`, and the client starts
    /// tracking that run when the `ack` arrives (the server subscribes the connection itself).
    pub fn start_run(&mut self, thread_id: &str, text: &str) -> Result<String, ClientError> {
        let rid = self.send(|rid| Command::RunStart {
            request_id: rid,
            thread_id: thread_id.to_owned(),
            text: text.to_owned(),
            attachment_ids: Vec::new(),
        })?;
        Self::remember(&mut self.starts, rid.clone());
        Ok(rid)
    }

    /// `thread.list`, first page with the daemon's default size; the `ack` carries `threads` and,
    /// when more remain, `next_before` (use [`Client::list_threads_page`] and a [`ThreadPager`] to
    /// go on). Returns the `request_id`.
    pub fn list_threads(&mut self, group_id: Option<&str>) -> Result<String, ClientError> {
        self.list_threads_page(group_id, None, None)
    }

    /// One page of `thread.list` (contract 9). `before` is the previous ack's `next_before`
    /// (`None` = the newest threads); `limit` `None` = the daemon's default. Returns the
    /// `request_id`; the `ack` is read from [`Client::take_replies`]. A daemon that predates paging
    /// ignores both and answers its whole list without `next_before`: one page, nothing to follow.
    pub fn list_threads_page(
        &mut self,
        group_id: Option<&str>,
        before: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        self.send_thread(|rid| ThreadCommand::List {
            request_id: rid,
            group_id: group_id.map(str::to_owned),
            before: before.map(str::to_owned),
            limit,
            kind: None,
            parent_id: None,
        })
    }

    /// One page of the root threads of `group_id`, newest created first, with the card fields
    /// (contract 10). The ack carries `list_kind` `roots`; an ack without it (a daemon that
    /// predates `kind`) is turned into an `unsupported` error reply. `before` is the previous
    /// ack's `next_before`; `limit` `None` = the daemon's default for feeds.
    pub fn list_root_threads(
        &mut self,
        group_id: &str,
        before: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        self.list_threads_of_kind(ThreadListKind::Roots, Some(group_id), None, before, limit)
    }

    /// One page of the child threads of the root thread `parent_id`, newest created first, with
    /// the card fields (contract 10). `group_id`, when given, must be the parent's group. Same
    /// ack rules as [`Client::list_root_threads`] (`list_kind` `children`).
    pub fn list_child_threads(
        &mut self,
        parent_id: &str,
        group_id: Option<&str>,
        before: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        self.list_threads_of_kind(
            ThreadListKind::Children,
            group_id,
            Some(parent_id),
            before,
            limit,
        )
    }

    fn list_threads_of_kind(
        &mut self,
        kind: ThreadListKind,
        group_id: Option<&str>,
        parent_id: Option<&str>,
        before: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        let rid = self.send_thread(|rid| ThreadCommand::List {
            request_id: rid,
            group_id: group_id.map(str::to_owned),
            before: before.map(str::to_owned),
            limit,
            kind: Some(kind),
            parent_id: parent_id.map(str::to_owned),
        })?;
        Self::remember(&mut self.vetting.list_kinds, (rid.clone(), kind));
        Ok(rid)
    }

    /// One page of `group.list` for the default project, most recently active first (contract
    /// 10). The `ack` carries `groups` and, while more remain, `next_before`. A daemon that
    /// predates groups answers an `unsupported` error reply. `limit` `None` = the daemon's
    /// default. With projects (contract 11) "the default project" is the one the daemon made
    /// first; use [`Client::list_groups_in`] for another.
    pub fn list_groups(
        &mut self,
        before: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        self.send_group_list(None, before, limit)
    }

    /// One page of `group.list` for `project_id` (contract 11). The `ack` echoes the project in
    /// `result.project_id`; one that does not name `project_id` (a daemon that predates projects
    /// listed every group) becomes an `unsupported` error reply. `before` must come from a page
    /// of the same project.
    pub fn list_groups_in(
        &mut self,
        project_id: &str,
        before: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        self.send_group_list(Some(project_id), before, limit)
    }

    fn send_group_list(
        &mut self,
        project_id: Option<&str>,
        before: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        let rid = self.send_thread(|rid| ThreadCommand::GroupList {
            request_id: rid,
            before: before.map(str::to_owned),
            limit,
            project_id: project_id.map(str::to_owned),
        })?;
        Self::remember(
            &mut self.vetting.commands,
            (rid.clone(), "the daemon does not support groups"),
        );
        if let Some(project) = project_id {
            Self::remember(
                &mut self.vetting.scopes,
                (rid.clone(), Scope::ListedIn(project.to_owned())),
            );
        }
        Ok(rid)
    }

    /// `group.create` in the default project; the `ack` carries `group` (the title as stored, in
    /// NFC). A refusal of the title is an `invalid_request` reply; a daemon that predates groups
    /// answers `unsupported`.
    pub fn create_group(&mut self, title: &str) -> Result<String, ClientError> {
        self.send_group_create(None, title)
    }

    /// `group.create` in `project_id` (contract 11). The ack's `result.project_id` must be that
    /// project; otherwise (a daemon that predates projects made the group in none) it becomes an
    /// `unsupported` error reply. An unknown project is `invalid_request` "invalid project".
    pub fn create_group_in(
        &mut self,
        project_id: &str,
        title: &str,
    ) -> Result<String, ClientError> {
        self.send_group_create(Some(project_id), title)
    }

    fn send_group_create(
        &mut self,
        project_id: Option<&str>,
        title: &str,
    ) -> Result<String, ClientError> {
        let rid = self.send_thread(|rid| ThreadCommand::GroupCreate {
            request_id: rid,
            title: title.to_owned(),
            project_id: project_id.map(str::to_owned),
        })?;
        Self::remember(
            &mut self.vetting.commands,
            (rid.clone(), "the daemon does not support groups"),
        );
        if let Some(project) = project_id {
            Self::remember(
                &mut self.vetting.scopes,
                (rid.clone(), Scope::CreatedIn(project.to_owned())),
            );
        }
        Ok(rid)
    }

    /// One page of `project.list`, most recently active first (contract 11). The `ack` carries
    /// `projects` and, while more remain, `next_before`. A daemon that predates projects answers
    /// an `unsupported` error reply; the UI calls this before it offers projects at all.
    pub fn list_projects(
        &mut self,
        before: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        let rid = self.send_thread(|rid| ThreadCommand::ProjectList {
            request_id: rid,
            before: before.map(str::to_owned),
            limit,
        })?;
        Self::remember(
            &mut self.vetting.commands,
            (rid.clone(), "the daemon does not support projects"),
        );
        Ok(rid)
    }

    /// `project.create`; the `ack` carries `project` (the title as stored, in NFC). A refusal of
    /// the title is `invalid_request` "invalid project title"; a daemon that predates projects
    /// answers `unsupported`.
    pub fn create_project(&mut self, title: &str) -> Result<String, ClientError> {
        let rid = self.send_thread(|rid| ThreadCommand::ProjectCreate {
            request_id: rid,
            title: title.to_owned(),
        })?;
        Self::remember(
            &mut self.vetting.commands,
            (rid.clone(), "the daemon does not support projects"),
        );
        Ok(rid)
    }

    /// `project.rename`; the `ack` carries `project` as stored (title in NFC, `last_activity_at`
    /// unchanged: a rename is not activity). A title the daemon refuses is `invalid_request`
    /// "invalid project title", an id that is not a project is "invalid project" (both pass through
    /// as the daemon's own error). A daemon that has projects but predates rename answers
    /// "unknown command type", and the UI sees `unsupported`; check that before offering it.
    pub fn rename_project(&mut self, project_id: &str, title: &str) -> Result<String, ClientError> {
        let rid = self.send_thread(|rid| ThreadCommand::ProjectRename {
            request_id: rid,
            project_id: project_id.to_owned(),
            title: title.to_owned(),
        })?;
        Self::remember(
            &mut self.vetting.commands,
            (rid.clone(), "the daemon cannot rename projects"),
        );
        Ok(rid)
    }

    /// `attachment.limits` (contract 12); the `ack` carries `attachment_limits`: the largest file,
    /// the most files per message, the largest chunk. A daemon that predates attachments answers
    /// `unsupported` ("the daemon does not take attachments"): call this before offering
    /// attachments at all, and again after a reconnect to a daemon that may have changed.
    pub fn attachment_limits(&mut self) -> Result<String, ClientError> {
        let rid = self.send_thread(|rid| ThreadCommand::AttachmentLimits { request_id: rid })?;
        self.remember_attachment_command(&rid);
        Ok(rid)
    }

    /// [`Client::start_run`] with attachments: `attachment_ids` are what `AttachmentUpload`
    /// finished, in the order they show. The `ack` carries `run_id` and `attachments` (the echo);
    /// one that does not list exactly these ids becomes `unsupported` (see
    /// [`Client::attachment_limits`]). One id that cannot be attached fails the whole call with
    /// the daemon's "invalid attachment" and no run starts. An empty list is [`Client::start_run`].
    pub fn start_run_with(
        &mut self,
        thread_id: &str,
        text: &str,
        attachment_ids: &[String],
    ) -> Result<String, ClientError> {
        let rid = self.send(|rid| Command::RunStart {
            request_id: rid,
            thread_id: thread_id.to_owned(),
            text: text.to_owned(),
            attachment_ids: attachment_ids.to_vec(),
        })?;
        Self::remember(&mut self.starts, rid.clone());
        if !attachment_ids.is_empty() {
            Self::remember(
                &mut self.vetting.attachments,
                (rid.clone(), attachment_ids.to_vec()),
            );
        }
        Ok(rid)
    }

    pub(crate) fn send_attachment_begin(
        &mut self,
        name: &str,
        size: u64,
        media_type: Option<&str>,
    ) -> Result<String, ClientError> {
        let rid = self.send_thread(|rid| ThreadCommand::AttachmentBegin {
            request_id: rid,
            name: name.to_owned(),
            size,
            media_type: media_type.map(str::to_owned),
        })?;
        self.remember_attachment_command(&rid);
        Ok(rid)
    }

    /// `bytes` must be at most [`emza_protocol::ATTACHMENT_CHUNK_MAX_BYTES`]; the upload helper
    /// cuts them so.
    pub(crate) fn send_attachment_chunk(
        &mut self,
        upload_id: &str,
        offset: u64,
        bytes: &[u8],
    ) -> Result<String, ClientError> {
        debug_assert!(bytes.len() <= emza_protocol::ATTACHMENT_CHUNK_MAX_BYTES);
        let rid = self.send_thread(|rid| ThreadCommand::AttachmentChunk {
            request_id: rid,
            upload_id: upload_id.to_owned(),
            offset,
            data: emza_protocol::encode_chunk(bytes),
        })?;
        self.remember_attachment_command(&rid);
        let cost = chunk_cost(bytes.len());
        self.vetting.chunks.insert(rid.clone(), cost);
        self.vetting.chunk_bytes += cost;
        Ok(rid)
    }

    pub(crate) fn send_attachment_finish(
        &mut self,
        upload_id: &str,
        sha256: &str,
    ) -> Result<String, ClientError> {
        let rid = self.send_thread(|rid| ThreadCommand::AttachmentFinish {
            request_id: rid,
            upload_id: upload_id.to_owned(),
            sha256: sha256.to_owned(),
        })?;
        self.remember_attachment_command(&rid);
        Ok(rid)
    }

    pub(crate) fn send_attachment_cancel(
        &mut self,
        upload_id: &str,
    ) -> Result<String, ClientError> {
        let rid = self.send_thread(|rid| ThreadCommand::AttachmentCancel {
            request_id: rid,
            upload_id: upload_id.to_owned(),
        })?;
        self.remember_attachment_command(&rid);
        Ok(rid)
    }

    /// An `attachment.*` answered "unknown command type" is a daemon that predates attachments.
    fn remember_attachment_command(&mut self, rid: &str) {
        Self::remember(
            &mut self.vetting.commands,
            (rid.to_owned(), "the daemon does not take attachments"),
        );
    }

    /// `thread.create`; the `ack` carries `thread`. Returns the `request_id`.
    /// One page of `thread_id`'s runs, newest first (T16c). The answer is an `ack` whose
    /// `result.history` is read from [`Client::take_replies`]; `before` is the previous page's
    /// `next_before`.
    pub fn thread_history(
        &mut self,
        thread_id: &str,
        before: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        self.send_thread(|rid| ThreadCommand::History {
            request_id: rid,
            thread_id: thread_id.to_owned(),
            before: before.map(str::to_owned),
            limit,
        })
    }

    pub fn create_thread(&mut self, group_id: &str, title: &str) -> Result<String, ClientError> {
        self.create_thread_in(group_id, None, title)
    }

    /// Creates a thread, a child of `parent_id` when given (ADR-0022). The reply is read from
    /// [`Client::take_replies`]; an ack whose `thread.parent_id` is not what was asked (a daemon
    /// that predates child threads) comes back as an `unsupported` error reply instead.
    pub fn create_thread_in(
        &mut self,
        group_id: &str,
        parent_id: Option<&str>,
        title: &str,
    ) -> Result<String, ClientError> {
        let rid = self.send_thread(|rid| ThreadCommand::Create {
            request_id: rid,
            group_id: group_id.to_owned(),
            title: title.to_owned(),
            parent_id: parent_id.map(str::to_owned),
        })?;
        Self::remember(
            &mut self.creates,
            (rid.clone(), parent_id.map(str::to_owned)),
        );
        Ok(rid)
    }

    fn send_thread(
        &mut self,
        build: impl FnOnce(String) -> ThreadCommand,
    ) -> Result<String, ClientError> {
        if !matches!(self.state, ConnectionState::Connected) {
            return Err(ClientError::Disconnected);
        }
        let rid = self.request_id();
        self.transport
            .send_thread(build(rid.clone()))
            .map(|()| rid)
            .map_err(|_| ClientError::Disconnected)
    }

    /// One page of account references over the live connection (M3-T20). The answer is read from
    /// [`Client::take_replies`].
    pub fn account_list(
        &mut self,
        after: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        if !matches!(self.state, ConnectionState::Connected) {
            return Err(ClientError::Disconnected);
        }
        let rid = self.request_id();
        self.transport
            .send_account(AccountCommand::List {
                request_id: rid.clone(),
                after: after.map(str::to_owned),
                limit,
            })
            .map(|()| rid)
            .map_err(|_| ClientError::Disconnected)
    }

    /// The primary Leader of `project_id` over the live connection (M3-T20). The answer is read
    /// from [`Client::take_replies`].
    pub fn leader_get(&mut self, project_id: &str) -> Result<String, ClientError> {
        if !matches!(self.state, ConnectionState::Connected) {
            return Err(ClientError::Disconnected);
        }
        let rid = self.request_id();
        self.transport
            .send_leader(LeaderCommand::Get {
                request_id: rid.clone(),
                project_id: project_id.to_owned(),
            })
            .map(|()| rid)
            .map_err(|_| ClientError::Disconnected)
    }

    fn send_account(
        &mut self,
        build: impl FnOnce(String) -> AccountCommand,
    ) -> Result<String, ClientError> {
        if !matches!(self.state, ConnectionState::Connected) {
            return Err(ClientError::Disconnected);
        }
        let rid = self.request_id();
        self.transport
            .send_account(build(rid.clone()))
            .map(|()| rid)
            .map_err(|_| ClientError::Disconnected)
    }

    /// Creates an account reference over the live connection. The ack is read from
    /// [`Client::take_replies`].
    pub fn account_create(
        &mut self,
        provider: &str,
        label: &str,
        mode: AccountMode,
    ) -> Result<String, ClientError> {
        self.send_account(|rid| AccountCommand::Create {
            request_id: rid,
            provider: provider.to_owned(),
            label: label.to_owned(),
            mode,
        })
    }

    /// Rechecks one account over the live connection.
    pub fn account_check(&mut self, account_id: &str) -> Result<String, ClientError> {
        self.send_account(|rid| AccountCommand::Check {
            request_id: rid,
            account_id: account_id.to_owned(),
        })
    }

    /// Removes one account record with compare-and-swap over the live connection.
    pub fn account_remove(
        &mut self,
        account_id: &str,
        expected_version: u64,
    ) -> Result<String, ClientError> {
        self.send_account(|rid| AccountCommand::Remove {
            request_id: rid,
            account_id: account_id.to_owned(),
            expected_version,
        })
    }

    /// One page of models of an account; `refresh` asks the provider again first.
    pub fn account_models(
        &mut self,
        account_id: &str,
        refresh: bool,
        after: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        self.send_account(|rid| AccountCommand::Models {
            request_id: rid,
            account_id: account_id.to_owned(),
            refresh,
            after: after.map(str::to_owned),
            limit,
        })
    }

    fn send_leader(
        &mut self,
        build: impl FnOnce(String) -> LeaderCommand,
    ) -> Result<String, ClientError> {
        if !matches!(self.state, ConnectionState::Connected) {
            return Err(ClientError::Disconnected);
        }
        let rid = self.request_id();
        self.transport
            .send_leader(build(rid.clone()))
            .map(|()| rid)
            .map_err(|_| ClientError::Disconnected)
    }

    /// One page of registry packages over the live connection. The ack is read from
    /// [`Client::take_replies`].
    pub fn package_list(
        &mut self,
        after: Option<&str>,
        limit: Option<u32>,
    ) -> Result<String, ClientError> {
        if !matches!(self.state, ConnectionState::Connected) {
            return Err(ClientError::Disconnected);
        }
        let rid = self.request_id();
        self.transport
            .send_package(PackageCommand::List {
                request_id: rid.clone(),
                after: after.map(str::to_owned),
                limit,
            })
            .map(|()| rid)
            .map_err(|_| ClientError::Disconnected)
    }

    /// Creates or edits the solo Leader over the live connection.
    pub fn leader_set(
        &mut self,
        project_id: &str,
        set: &crate::LeaderSet,
    ) -> Result<String, ClientError> {
        self.send_leader(|rid| LeaderCommand::Set {
            request_id: rid,
            project_id: project_id.to_owned(),
            name: set.name.clone(),
            provider: set.provider.clone(),
            account_id: set.account_id.clone(),
            default_model: set.default_model.clone(),
            avatar_key: set.avatar_key.clone(),
            expected_bot_version: set.expected_bot_version,
        })
    }

    /// Asks the daemon to interrupt `run_id`. Returns the `request_id`: an `error` reply with that
    /// id (`interrupt_unsupported`, ...) is the refusal; the run reports `run.interrupted` itself.
    pub fn interrupt(&mut self, run_id: &str) -> Result<String, ClientError> {
        self.send(|rid| Command::RunInterrupt {
            request_id: rid,
            run_id: run_id.to_owned(),
        })
    }

    fn send(&mut self, build: impl FnOnce(String) -> Command) -> Result<String, ClientError> {
        if !matches!(self.state, ConnectionState::Connected) {
            return Err(ClientError::Disconnected);
        }
        let rid = self.request_id();
        self.transport
            .send(build(rid.clone()))
            .map(|()| rid)
            .map_err(|_| ClientError::Disconnected)
    }

    /// "Thử ngay": resets backoff and retries on the next `poll`.
    pub fn retry_now(&mut self, now_ms: u64) {
        if let ConnectionState::Reconnecting { .. } = self.state {
            self.state = ConnectionState::Reconnecting {
                attempt: 1,
                retry_in_ms: 0,
            };
            self.next_retry_at = now_ms;
        }
    }

    fn backoff(attempt: u32) -> u64 {
        let i = (attempt.saturating_sub(1) as usize).min(BACKOFF_MS.len() - 1);
        BACKOFF_MS[i]
    }

    fn drop_link(&mut self, now_ms: u64, out: &mut Vec<ClientEvent>) {
        // The answers to what was in flight will never come on a new connection.
        self.starts.clear();
        self.subscribes.clear();
        self.vetting.commands.clear();
        self.vetting.list_kinds.clear();
        self.vetting.scopes.clear();
        self.vetting.attachments.clear();
        self.vetting.chunks.clear();
        self.vetting.chunk_bytes = 0;
        self.vetting.link_drops += 1;
        let delay = Self::backoff(1);
        self.next_retry_at = now_ms + delay;
        out.push(ClientEvent::State(ConnectionState::Disconnected));
        self.state = ConnectionState::Reconnecting {
            attempt: 1,
            retry_in_ms: delay,
        };
        out.push(ClientEvent::State(self.state));
    }

    /// Drives the client; never blocks. Call once per frame/tick.
    pub fn poll(&mut self, now_ms: u64) -> Vec<ClientEvent> {
        let mut out = Vec::new();
        if let ConnectionState::Reconnecting { attempt, .. } = self.state {
            if now_ms >= self.next_retry_at {
                self.try_reconnect(attempt, now_ms, &mut out);
            }
            return out;
        }
        for _ in 0..POLL_BUDGET {
            match self.transport.try_recv() {
                Ok(Some(env)) => {
                    // The transport decodes frames in order, so an `ack` that came before this
                    // event is already waiting: it may be the one that starts tracking its run.
                    self.collect_replies(&mut out);
                    self.on_event(env, now_ms, &mut out);
                }
                Ok(None) => break,
                Err(TransportError) => {
                    self.drop_link(now_ms, &mut out);
                    break;
                }
            }
        }
        self.collect_replies(&mut out);
        out
    }

    fn try_reconnect(&mut self, attempt: u32, now_ms: u64, out: &mut Vec<ClientEvent>) {
        if self.transport.reconnect().is_err() {
            let attempt = attempt + 1;
            let delay = Self::backoff(attempt);
            self.next_retry_at = now_ms + delay;
            self.state = ConnectionState::Reconnecting {
                attempt,
                retry_in_ms: delay,
            };
            out.push(ClientEvent::State(self.state));
            return;
        }
        self.state = ConnectionState::Connected;
        let ids: Vec<(String, Option<u64>)> = self
            .runs
            .iter()
            .filter(|(_, c)| !c.lost && !c.done)
            .map(|(id, c)| (id.clone(), c.seq.last()))
            .collect();
        for (run_id, last) in ids {
            let request_id = self.request_id();
            Self::remember(&mut self.subscribes, (request_id.clone(), run_id.clone()));
            let cmd = Command::RunSubscribe {
                request_id,
                run_id,
                since_seq: last,
            };
            if self.transport.send(cmd).is_err() {
                self.drop_link(now_ms, out);
                return;
            }
        }
        out.push(ClientEvent::State(self.state));
        out.push(ClientEvent::Resumed);
    }

    fn on_event(&mut self, env: EventEnvelope, now_ms: u64, out: &mut Vec<ClientEvent>) {
        if env.validate().is_err() {
            self.rejected += 1;
            return;
        }
        // Only runs the UI subscribed to or started have a cursor (T09-F01), and a lost run
        // stays quiet until it is subscribed again (T09-F02).
        let Some(cursor) = self.runs.get_mut(&env.run_id) else {
            return;
        };
        if cursor.lost {
            return;
        }
        match cursor.seq.observe(env.seq) {
            SeqCheck::InOrder => {
                cursor.resyncs = 0;
                cursor.gap_events = 0;
                if matches!(
                    env.event,
                    emza_protocol::Event::RunCompleted
                        | emza_protocol::Event::RunFailed { .. }
                        | emza_protocol::Event::RunInterrupted
                ) {
                    cursor.done = true;
                    self.subscribes.retain(|(_, run)| *run != env.run_id);
                }
                out.push(ClientEvent::Applied(env));
            }
            SeqCheck::Duplicate => {}
            SeqCheck::Gap { .. } => {
                // One resubscribe per gap episode; retry only if the server stays silent.
                if cursor.resyncs > 0 && cursor.gap_events < GAP_RETRY_EVENTS {
                    cursor.gap_events += 1;
                    return;
                }
                cursor.gap_events = 0;
                cursor.resyncs += 1;
                if cursor.resyncs > MAX_RESYNC {
                    cursor.lost = true;
                    out.push(ClientEvent::RunLost { run_id: env.run_id });
                    return;
                }
                let last = cursor.seq.last();
                let run_id = env.run_id;
                let cmd = Command::RunSubscribe {
                    request_id: self.request_id(),
                    run_id: run_id.clone(),
                    since_seq: last,
                };
                if let Command::RunSubscribe { request_id, .. } = &cmd {
                    Self::remember(&mut self.subscribes, (request_id.clone(), run_id));
                }
                if self.transport.send(cmd).is_err() {
                    self.drop_link(now_ms, out);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_in_order_drops_duplicates_and_flags_gaps() {
        let mut t = SeqTracker::default();
        assert_eq!(t.observe(1), SeqCheck::InOrder);
        assert_eq!(t.observe(2), SeqCheck::InOrder);
        assert_eq!(t.observe(2), SeqCheck::Duplicate);
        assert_eq!(
            t.observe(5),
            SeqCheck::Gap {
                expected: 3,
                got: 5
            }
        );
        assert_eq!(t.last(), Some(2), "a gap must not advance the cursor");
    }

    #[test]
    fn nothing_follows_u64_max() {
        // T09-F04: `saturating_add` made `MAX` in order again and again.
        let mut t = SeqTracker::from_last(u64::MAX - 1);
        assert_eq!(t.observe(u64::MAX), SeqCheck::InOrder);
        assert_eq!(t.observe(u64::MAX), SeqCheck::Duplicate);
        assert_eq!(t.observe(1), SeqCheck::Duplicate);
        assert_eq!(t.last(), Some(u64::MAX));
    }
}
