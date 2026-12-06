//! M2-T16c: live desktop mode. The UI talks to the local daemon over UDS through `emza-client`
//! (`live_source::EventSource`) instead of fixture playback.
//!
//! Group feed (contract 10, Lô 12): at the start `group.list` fills the sidebar; opening a group
//! asks for its root threads (`thread.list` kind `roots`, newest page first, older pages on a
//! scroll to the top); opening a root thread asks for all its child threads (kind `children`) and
//! for its runs (`thread.history`, T16c). The chat belongs to the thread on screen: it is
//! `State::chat`, the chats of the threads the user has left are parked here with their runs, draft
//! and history, so a run that goes on in a thread the user left keeps taking its events and is as
//! it really is when the user comes back. `run.start` acks bind a chat attempt to the daemon
//! `run_id`; the daemon subscribes the connection, so events follow the ack.
//!
//! What this keeps is protocol state; what is shown lives in `workspace::state::Workspace`. A
//! daemon that predates contract 10 answers `unsupported`, and the screens say so: nothing is
//! made up. Non-goal: starting the daemon from the UI ("Start" only retries the link).

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use emza_client::uds::UdsTransport;
use emza_client::{Client, ConnectionState, LeaderSet, Transport, TransportError};
use emza_protocol::{
    AckResult, Command as Wire, ErrorBody, EventEnvelope, GroupSummary, ProjectSummary, Reply,
    RunStatus, ThreadCommand,
};
use rune::Tx;

use super::state::{Chat, Outgoing, RunState};
use crate::attach::Support;
use crate::live_source::{EventSource, Notice};
use crate::shell::state::{Command, Connection, Phase, State};
use crate::workspace::state::{Load, Page, Request};
use crate::workspace::title;

/// The name the sidebar shows over the groups when the daemon has no projects (one that predates
/// them) and until it has listed them. It was "Local runtime", the
/// name of the daemon connection, which is not a project (Lô 13).
pub(crate) const PROJECT: &str = "Emza";
/// Envelopes whose `run.start` ack has not been read yet (safety net; normally empty).
const MAX_ORPHANS: usize = 256;
const RESTORED_FOR: f64 = 3.0;
/// Runs per `thread.history` page.
const HISTORY_PAGE: u32 = 20;
/// Finished runs whose reply is replayed straight away; older ones load on request (T16c).
const INITIAL_REPLAY_RUNS: usize = 3;
/// Finished runs replayed per `load_older` call.
const REPLAY_BATCH: usize = 3;
/// A `thread.history` that is not answered by then is given up (no retry loop).
const HISTORY_TIMEOUT: f64 = 10.0;
/// A `thread.create` or `group.create` that is not answered by then is given up: the dialog (or
/// the composer) says so, and the user looks at the feed before asking again (the daemon may have
/// made it; a late answer still adds its thread).
const CREATE_TIMEOUT: f64 = 10.0;
/// Pages one list may take (groups, the child threads of one thread): far beyond what a person
/// has, and a bound for a daemon that never says it is done.
const MAX_PAGES: usize = 20;
pub(super) const FAST_WAKE: Duration = Duration::from_millis(33);
pub(super) const IDLE_WAKE: Duration = Duration::from_millis(250);

// The sentences below are catalog keys, not text. The screens keep them in state (`Load::Failed`, the
// feed's note, the error line of a dialog or a composer) and say them with `t` when they draw, so a
// change of language shows in them.

/// What a daemon older than contract 10 is told: the thing asked for does not exist there.
pub(crate) const OLD_DAEMON: &str = "chat.live.old_daemon";
/// A daemon that predates projects: the sidebar is the one project's, and there is no switcher.
const OLD_DAEMON_PROJECTS: &str = "chat.live.old_daemon_projects";
/// A daemon that has projects but cannot rename them (the first with contract 11).
const OLD_DAEMON_RENAME: &str = "chat.live.old_daemon_rename";
const NOT_CONNECTED: &str = "chat.live.not_connected";
const LINK_DROPPED: &str = "chat.live.link_dropped";
const NO_ANSWER: &str = "chat.live.no_answer";
/// An answer that is not the shape the desktop asked for (the key of `safe_error`'s "protocol").
const PROTOCOL: &str = "error.run.protocol";

/// Object-safe transport so `State` stays non-generic (UDS in the app, a mock in tests).
pub(crate) struct AnyTransport(Box<dyn Transport + Send>);

impl Transport for AnyTransport {
    fn send(&mut self, cmd: Wire) -> Result<(), TransportError> {
        self.0.send(cmd)
    }

    fn try_recv(&mut self) -> Result<Option<EventEnvelope>, TransportError> {
        self.0.try_recv()
    }

    fn reconnect(&mut self) -> Result<(), TransportError> {
        self.0.reconnect()
    }

    fn send_thread(&mut self, cmd: ThreadCommand) -> Result<(), TransportError> {
        self.0.send_thread(cmd)
    }

    fn send_account(&mut self, cmd: emza_protocol::AccountCommand) -> Result<(), TransportError> {
        self.0.send_account(cmd)
    }

    fn send_leader(&mut self, cmd: emza_protocol::LeaderCommand) -> Result<(), TransportError> {
        self.0.send_leader(cmd)
    }

    fn send_package(&mut self, cmd: emza_protocol::PackageCommand) -> Result<(), TransportError> {
        self.0.send_package(cmd)
    }

    fn take_replies(&mut self) -> Vec<Reply> {
        self.0.take_replies()
    }
}

/// Requests whose reply is waited for, by `request_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Pending {
    /// `attachment.limits` (contract 12): what the daemon takes, asked once the link is up.
    AttachLimits,
    /// A page of `project.list` (contract 11).
    Projects,
    /// `leader.get` of `project` (contract 16): the solo Leader shown by the UI.
    Leader { project: String },
    /// First page of account references for Settings.
    Accounts,
    /// First page of package metadata for provider discovery in Settings.
    Packages,
    /// Create or edit the project's solo bot.
    LeaderSet,
    /// Create an account from Settings.
    AccountCreate,
    /// Recheck one account.
    AccountCheck { account: String },
    /// Refresh the model snapshot of one account.
    AccountModels { account: String },
    /// Remove one account with compare-and-swap.
    AccountRemove { account: String },
    /// First-run onboarding: create the solo project.
    OnboardingProject,
    /// First-run onboarding: create its solo Leader in `project`.
    OnboardingLeader { project: String },
    /// First-run onboarding: create the first group in `project`.
    OnboardingGroup { project: String },
    /// First-run onboarding: create the first thread of `group`.
    OnboardingThread { project: String, group: String },
    /// `project.create` of the dialog submit `ticket`.
    CreateProject { ticket: u64 },
    /// `project.rename` of the dialog submit `ticket`.
    RenameProject { ticket: u64 },
    /// A page of `group.list` of `project` (`None`: the daemon's default project, as before projects).
    Groups { project: Option<String> },
    /// A page of the root threads of `group`; `older` = a page older than the first.
    Roots { group: String, older: bool },
    /// A page of the child threads of `parent`; `older` = asked with a cursor, so it goes before
    /// the ones listed (else it is the newest page: the first load, or a refresh).
    Children { parent: String, older: bool },
    /// `run.start` of attempt `run` in the chat of `thread`.
    Start { thread: String, run: usize },
    /// `thread.history` of `thread`; `older` = an older page than the first.
    History { thread: String, older: bool },
    /// `group.create` of the dialog submit `ticket` (`workspace::state::Request`) in `project`
    /// (`None`: no project named, a daemon that predates them).
    CreateGroup {
        ticket: u64,
        project: Option<String>,
    },
    /// `thread.create` from the dialog: a root of `group`.
    CreateThread { ticket: u64 },
    /// The `thread.create` of the composer of the feed of `group`; `text` is the first message.
    Compose {
        group: String,
        text: String,
        ticket: u64,
    },
}

/// Loading of the earlier runs of one daemon thread (T16c).
#[derive(Debug)]
struct History {
    /// The first page is wanted (when the thread is first shown, and after every reconnect).
    wanted: bool,
    /// The next older page or batch of replays is wanted (the user scrolled to the top).
    older_wanted: bool,
    loaded: bool,
    next_before: Option<String>,
    /// Finished runs on loaded pages whose reply is not loaded yet, newest first.
    unloaded: VecDeque<(String, u64)>,
}

impl Default for History {
    fn default() -> Self {
        Self {
            wanted: true,
            older_wanted: false,
            loaded: false,
            next_before: None,
            unloaded: VecDeque::new(),
        }
    }
}

/// What the link knows about one thread the user has opened.
#[derive(Debug, Default)]
struct ThreadLive {
    history: History,
    /// Pages of child threads fetched so far.
    child_pages: usize,
}

/// The one `thread.history` in flight, whatever the thread.
#[derive(Debug, Default)]
struct Gate {
    /// Thread and give-up time of the request in flight.
    in_flight: Option<(String, f64)>,
}

/// Counters for the T16c evidence: what opening the UI costs the daemon.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stats {
    pub(crate) history_requests: usize,
    pub(crate) subscribes: usize,
    pub(crate) events: usize,
}

pub(crate) struct Live {
    source: EventSource<AnyTransport>,
    /// The threads the user has opened.
    threads: BTreeMap<String, ThreadLive>,
    /// The thread whose chat is `State::chat`.
    shown: Option<String>,
    /// The chats of the threads the user has left (their runs, draft and history).
    parked: BTreeMap<String, Chat>,
    /// Daemon run id → the thread it belongs to: its events go to that thread's chat.
    owners: BTreeMap<String, String>,
    pending: BTreeMap<String, Pending>,
    orphans: VecDeque<EventEnvelope>,
    origin: Option<f64>,
    bootstrap_error: Option<ErrorBody>,
    /// Projects of the pages so far.
    projects: Vec<ProjectSummary>,
    /// Latest `leader.get` answer per project: `Some(name)`, or `None` when the project has no Leader.
    leaders: BTreeMap<String, Option<emza_protocol::LeaderSummary>>,
    project_pages: usize,
    /// `project.list` was asked for (answered or refused: a refusal means no projects).
    projects_asked: bool,
    /// List the projects again: the link came back, or "Retry" was pressed.
    relist_projects: bool,
    /// A stale cursor made the daemon refuse a later page of the projects or the groups, and the
    /// listing started again from the first page (once: a daemon that always refuses must not loop).
    cursor_retried: bool,
    /// Groups of the pages so far.
    groups: Vec<GroupSummary>,
    group_pages: usize,
    /// `group.list` was asked for (and not failed).
    groups_asked: bool,
    /// List again: the link came back, or "Retry" was pressed.
    relist: bool,
    /// The feed on screen asks for its newest page again (the link came back).
    refresh_feed: bool,
    /// The first group opened by itself: its composer takes focus once it shows, so keys typed
    /// from the first frame go somewhere (T16c: before, nothing had focus after launch).
    focus_composer: bool,
    /// `attachment.limits` was asked on this connection (answered or not): asked again after the
    /// link dropped and came back, never twice on one connection.
    attach_asked: bool,
    /// Give-up time of each creation a dialog or composer waits on, by request id. Giving up only
    /// tells the screen; the request stays in `pending` (a late answer still adds what it made).
    create_deadlines: BTreeMap<String, f64>,
    gate: Gate,
    stats: Stats,
}

impl fmt::Debug for Live {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Live")
            .field("state", &self.source.state())
            .field("threads", &self.threads.len())
            .field("shown", &self.shown)
            .field("parked", &self.parked.len())
            .field("pending", &self.pending)
            .field("orphans", &self.orphans.len())
            .field("bootstrap_error", &self.bootstrap_error)
            .finish_non_exhaustive()
    }
}

/// `$EMZA_SOCKET`, else `$HOME/.emza/run/emza.sock` (same default as `emza-server`).
pub(crate) fn socket_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("EMZA_SOCKET") {
        return Some(PathBuf::from(path));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".emza/run/emza.sock"))
}

/// The chat of `thread`: `active` when it is the one shown, else the parked one. A function of the
/// fields, not a method, so the link can be used while a chat is borrowed.
/// Calls `f` with the attachment list of every composer: the chat shown, the chats of the threads
/// left, and the group feeds.
fn each_attach(
    chat: &mut Option<Chat>,
    parked: &mut BTreeMap<String, Chat>,
    ws: &mut crate::workspace::state::Workspace,
    mut f: impl FnMut(&mut crate::attach::Attach),
) {
    if let Some(chat) = chat {
        f(&mut chat.attach);
    }
    for chat in parked.values_mut() {
        f(&mut chat.attach);
    }
    ws.each_attach(f);
}

fn chat_in<'a>(
    shown: &Option<String>,
    active: &'a mut Option<Chat>,
    parked: &'a mut BTreeMap<String, Chat>,
    thread: &str,
) -> Option<&'a mut Chat> {
    if shown.as_deref() == Some(thread) {
        active.as_mut()
    } else {
        parked.get_mut(thread)
    }
}

/// The wire state of the newest run of a chat, for the card of its thread.
fn chat_status(chat: &Chat) -> Option<RunStatus> {
    Some(match &chat.runs.last()?.state {
        RunState::Starting => RunStatus::Starting,
        RunState::Streaming => RunStatus::Streaming,
        RunState::ToolRunning => RunStatus::ToolRunning,
        RunState::Interrupting | RunState::StopUnconfirmed => RunStatus::Interrupting,
        RunState::Completed => RunStatus::Completed,
        RunState::Interrupted => RunStatus::Interrupted,
        RunState::Failed(_) => RunStatus::Failed,
    })
}

fn error(code: &str, message: &str, retryable: bool) -> ErrorBody {
    ErrorBody {
        code: code.to_owned(),
        message: message.to_owned(),
        retryable,
    }
}

/// The safe text of a refusal of a group or a list. The daemon refuses a bad group title, a wrong
/// list request and a stale cursor with one `invalid_request` each, told apart by a fixed sentence
/// (`emza_protocol::INVALID_*`): those get their own Vietnamese sentence. Nothing else from the wire
/// message reaches the screen.
fn refusal_text(error: &ErrorBody) -> &'static str {
    use emza_protocol::{INVALID_CURSOR, INVALID_GROUP_TITLE, INVALID_LIST_REQUEST};
    if error.code == emza_protocol::error_code::INVALID_REQUEST {
        match error.message.as_str() {
            INVALID_GROUP_TITLE => {
                return "chat.live.group_title_invalid";
            }
            INVALID_LIST_REQUEST => {
                return "chat.live.list_refused";
            }
            INVALID_CURSOR => {
                return "chat.live.cursor_stale";
            }
            _ => {}
        }
    }
    list_text(&error.code)
}

/// The safe text of a refusal of a project: the sentence for a bad title, else a daemon that
/// predates projects, else the generic one for the code.
fn project_refusal(error: &ErrorBody) -> &'static str {
    if error.code == emza_protocol::error_code::INVALID_REQUEST
        && error.message == emza_protocol::INVALID_PROJECT_TITLE
    {
        return "chat.live.project_title_invalid";
    }
    if error.code == emza_protocol::error_code::UNSUPPORTED {
        return OLD_DAEMON_PROJECTS;
    }
    crate::safe_error::safe_error(&error.code).1
}

/// The safe text of a refusal of a rename: a bad title, a project that is gone, a daemon that
/// cannot rename, else the generic one for the code.
fn rename_refusal(error: &ErrorBody) -> &'static str {
    if error.code == emza_protocol::error_code::INVALID_REQUEST {
        match error.message.as_str() {
            emza_protocol::INVALID_PROJECT_TITLE => return project_refusal(error),
            emza_protocol::INVALID_PROJECT => {
                return "chat.live.project_gone";
            }
            _ => {}
        }
    }
    if error.code == emza_protocol::error_code::UNSUPPORTED {
        return OLD_DAEMON_RENAME;
    }
    crate::safe_error::safe_error(&error.code).1
}

/// The safe text of a refusal of a feed or a list: an old daemon says it does not know groups.
fn list_text(code: &str) -> &'static str {
    if code == emza_protocol::error_code::UNSUPPORTED {
        OLD_DAEMON
    } else {
        crate::safe_error::safe_error(code).1
    }
}

/// Fixed catalog key for an account refusal. The wire message is never shown.
fn account_error_key(error: &ErrorBody) -> &'static str {
    use emza_protocol::account_error as account;
    match error.code.as_str() {
        account::NOT_FOUND => "error.account.not_found",
        account::INVALID => "error.account.invalid",
        account::IN_USE => "error.account.in_use",
        account::CONFLICT => "error.account.conflict",
        account::UNAVAILABLE => "error.account.unavailable",
        emza_protocol::error_code::UNSUPPORTED => "error.run.unsupported",
        _ => "error.run.unknown_error",
    }
}

/// Fixed catalog key for a solo-bot refusal. The wire message is never shown.
fn leader_error_key(error: &ErrorBody) -> &'static str {
    use emza_protocol::leader_error as leader;
    match error.code.as_str() {
        leader::NOT_FOUND => "error.bot.not_found",
        leader::INVALID => "error.bot.invalid",
        leader::ACCOUNT_REQUIRED => "error.bot.account_required",
        leader::CONFLICT => "error.bot.conflict",
        leader::UNAVAILABLE => "error.bot.unavailable",
        leader::NO_LEADER => "error.bot.missing",
        emza_protocol::error_code::UNSUPPORTED => "error.run.unsupported",
        _ => "error.run.unknown_error",
    }
}

impl Live {
    /// Never blocks on a missing daemon: the client starts reconnecting with backoff.
    pub(crate) fn connect(path: &Path) -> Self {
        Self::new(UdsTransport::connect(path).unwrap_or_else(|_| UdsTransport::disconnected(path)))
    }

    pub(crate) fn new(transport: impl Transport + Send + 'static) -> Self {
        Self {
            source: EventSource::live(Client::new(AnyTransport(Box::new(transport)))),
            threads: BTreeMap::new(),
            shown: None,
            parked: BTreeMap::new(),
            owners: BTreeMap::new(),
            pending: BTreeMap::new(),
            orphans: VecDeque::new(),
            origin: None,
            bootstrap_error: None,
            projects: Vec::new(),
            leaders: BTreeMap::new(),
            project_pages: 0,
            projects_asked: false,
            relist_projects: false,
            cursor_retried: false,
            groups: Vec::new(),
            group_pages: 0,
            groups_asked: false,
            relist: false,
            refresh_feed: false,
            focus_composer: false,
            attach_asked: false,
            create_deadlines: BTreeMap::new(),
            gate: Gate::default(),
            stats: Stats::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn stats(&self) -> Stats {
        self.stats
    }

    /// Asks for the next older runs of the thread shown: first the replay of finished runs already
    /// listed, then the next page. The view calls it when the user scrolls to the top
    /// (`Chat::request_older`).
    pub(crate) fn load_older(&mut self) {
        if let Some(history) = self
            .shown
            .as_ref()
            .and_then(|thread| self.threads.get_mut(thread))
            .map(|thread| &mut thread.history)
            && (!history.unloaded.is_empty() || history.next_before.is_some())
        {
            history.older_wanted = true;
        }
    }

    /// The chat on screen belongs to the thread the route names.
    pub(crate) fn shows(&self, open: Option<&str>) -> bool {
        open.is_some() && open == self.shown.as_deref()
    }

    fn client(&mut self) -> Option<&mut Client<AnyTransport>> {
        self.source.live_client()
    }

    /// Puts the chat of the thread the route names in `State::chat`, parking the one that was
    /// there (a feed has no chat). A chat is made the first time a thread is opened. What belongs
    /// to one chat does not go with it: the inspector (its run ids are the chat's own) is pointed
    /// at the new chat's latest run or shows nothing, and a "Stop and send" question or send waiting
    /// on a run does not outlive the visit.
    fn sync_shown(&mut self, s: &mut State) -> bool {
        let open = s.ws.open_thread_id().map(str::to_owned);
        if self.shown == open {
            return false;
        }
        if let Some(left) = self.shown.take() {
            // A scroll to the top that nobody finished must not load a page on the next visit.
            if let Some(thread) = self.threads.get_mut(&left) {
                thread.history.older_wanted = false;
            }
            if let Some(mut chat) = s.chat.take() {
                chat.park();
                self.parked.insert(left, chat);
            }
        }
        s.chat = open.as_ref().map(|thread| {
            self.threads.entry(thread.clone()).or_default();
            self.parked.remove(thread).unwrap_or_else(Chat::live)
        });
        self.shown = open;
        if matches!(s.inspector.target, crate::inspector::state::Target::Chat(_)) {
            s.inspector.target = s
                .chat
                .as_ref()
                .and_then(Chat::latest_attempt)
                .map_or(crate::inspector::state::Target::Sidebar, |id| {
                    crate::inspector::state::Target::Chat(id)
                });
            s.inspector.selected_seq = None;
            s.inspector.tool_details = None;
        }
        true
    }

    fn step(&mut self, s: &mut State, clock: f64, tx: &mut Tx) -> bool {
        let origin = *self.origin.get_or_insert(clock);
        let elapsed = Duration::from_secs_f64((clock - origin).max(0.0));
        let now_ms = elapsed.as_millis().min(u128::from(u64::MAX / 2)) as u64;
        let mut changed = self.banner_commands(s, now_ms);

        let envelopes = self.source.poll(elapsed);
        // Answers that were decoded before the link dropped are read first: `notices` gives up on
        // what is still pending, and an ack that already came must not be thrown away with it (it
        // would leave a started run unbound, a made thread unlisted, a sent message unsent).
        let replies = self.client().map(Client::take_replies).unwrap_or_default();
        changed |= !replies.is_empty();
        for reply in replies {
            // Every reply goes to every upload first: the ack of a chunk nobody took would leave
            // its upload standing still (contract 12).
            if self.attach_accept(s, &reply) {
                continue;
            }
            self.reply(s, reply, clock);
        }
        changed |= self.notices(s, clock);
        if let Some(state) = self.source.state() {
            let connection = Some(match state {
                ConnectionState::Connected => Connection::Connected,
                ConnectionState::Disconnected => Connection::Disconnected,
                ConnectionState::Reconnecting { .. } => Connection::Reconnecting,
            });
            changed |= s.connection != connection;
            s.connection = connection;
        }
        changed |= self.attach_probe(s);
        self.leader_probe(s);
        self.accounts_probe(s);
        self.bootstrap(s);
        if std::mem::take(&mut self.focus_composer) {
            // Keys go to the feed's composer from the first frame it shows, without a ring (no key
            // asked for it).
            tx.focus_when_shown(crate::workspace::feed::COMPOSER, false);
        }
        changed |= self.sync_shown(s);
        changed |= self.feed_requests(s);
        changed |= self.children_requests(s);
        changed |= self.history_step(s, clock);
        self.sync_older(s);
        changed |= self.requests(s, clock, tx);
        changed |= self.send_outbox(s);
        changed |= self.attach_step(s);
        changed |= self.apply(s, envelopes, clock);
        if let Some(chat) = &mut s.chat {
            changed |= chat.poll_shown(clock, tx);
        }
        // A thread the user left keeps its stop timeouts and replay watchdogs.
        for chat in self.parked.values_mut() {
            chat.poll(clock, tx);
        }
        if s.notice
            .restored_at
            .is_some_and(|at| clock - at >= RESTORED_FOR)
        {
            s.notice.restored_at = None;
            changed = true;
        }
        tx.wake_after(self.next_wake(s));
        changed
    }

    /// How long the poll may wait. While a file goes up it is every frame (`Duration::ZERO` asks for
    /// the next frame): the client sends one window of chunks per poll, so a poll every 33 ms would
    /// make a 20 MiB file take about 3.4 s where the contract measured 1.7 s at 60 Hz.
    pub(super) fn next_wake(&self, s: &State) -> Duration {
        let flowing = s.chat.as_ref().is_some_and(|chat| chat.attach.flowing())
            || self.parked.values().any(|chat| chat.attach.flowing())
            || s.ws.attach_flowing();
        if flowing && s.connection == Some(Connection::Connected) {
            Duration::ZERO
        } else if self.active(s) {
            FAST_WAKE
        } else {
            IDLE_WAKE
        }
    }

    /// Something is going on that needs the poll to come often: a request in flight, the link down,
    /// a run going, a file being read or going up.
    pub(super) fn active(&self, s: &State) -> bool {
        !self.pending.is_empty()
            || s.connection != Some(Connection::Connected)
            || self.attach_busy(s)
            || s.chat
                .as_ref()
                .is_some_and(|chat| chat.in_flight() || chat.replaying())
            || self
                .parked
                .values()
                .any(|chat| chat.in_flight() || chat.replaying())
    }

    /// Asks the daemon what it takes as attachments once the link is up (and again after every
    /// reconnect): nothing is offered and no id is sent before it answered. Returns whether the
    /// screens change.
    fn attach_probe(&mut self, s: &mut State) -> bool {
        if s.connection != Some(Connection::Connected) {
            // (`attach_asked` is reset where the link's loss is noticed, `notices`: a drop and a
            // reconnect inside one poll never shows as not connected here.)
            return std::mem::take(&mut s.attach) != Support::Unknown;
        }
        if self.attach_asked {
            return false;
        }
        let Some(rid) = self
            .client()
            .and_then(|client| client.attachment_limits().ok())
        else {
            return false;
        };
        self.attach_asked = true;
        self.pending.insert(rid, Pending::AttachLimits);
        false
    }

    /// Every poll: the files that finished reading start uploading, every upload sends what it can,
    /// and every composer knows what the daemon said.
    pub(super) fn attach_step(&mut self, s: &mut State) -> bool {
        let support = s.attach;
        let mut changed = false;
        let mut client = self.source.live_client();
        each_attach(&mut s.chat, &mut self.parked, &mut s.ws, |attach| {
            attach.support = support;
            changed |= attach.poll();
            if let Some(client) = &mut client {
                changed |= attach.drive(client);
            }
        });
        changed
    }

    /// Offers one reply to every upload of every composer: `true` when one of them took it.
    fn attach_accept(&mut self, s: &mut State, reply: &Reply) -> bool {
        let mut taken = false;
        each_attach(&mut s.chat, &mut self.parked, &mut s.ws, |attach| {
            taken |= attach.accept(reply);
        });
        taken
    }

    /// A file is being read or an upload is going up (or being cancelled): the poll keeps coming.
    pub(super) fn attach_busy(&self, s: &State) -> bool {
        s.chat.as_ref().is_some_and(|chat| chat.attach.busy())
            || self.parked.values().any(|chat| chat.attach.busy())
            || s.ws.attach_busy()
    }

    /// Banner "Retry now" / "Retry" / "Start": retry the link and the bootstrap now.
    fn banner_commands(&mut self, s: &mut State, now_ms: u64) -> bool {
        let retry = |command: &Command| {
            matches!(command, Command::RetryConnection | Command::RestartRuntime)
        };
        if !s.outbox.iter().any(retry) {
            return false;
        }
        s.outbox.retain(|command| !retry(command));
        s.notice.details_open = false;
        // "Retry" also lists again what failed: the projects, the groups and the feed on screen.
        self.relist = true;
        self.relist_projects = true;
        self.refresh_feed = true;
        if let Some(client) = self.client() {
            client.retry_now(now_ms);
        }
        if self.bootstrap_error.take().is_some() {
            s.phase = Phase::Loading;
        }
        true
    }

    fn notices(&mut self, s: &mut State, clock: f64) -> bool {
        let mut dropped = false;
        let mut resumed = false;
        let mut lost = Vec::new();
        for notice in self.source.notices() {
            match notice {
                Notice::State(ConnectionState::Disconnected) => dropped = true,
                Notice::State(_) => {}
                Notice::Resumed => resumed = true,
                Notice::RunLost { run_id } => lost.push(run_id.clone()),
            }
        }
        if dropped {
            self.gate.in_flight = None;
            self.create_deadlines.clear();
            // What the daemon said about attachments belonged to the connection that is gone.
            self.attach_asked = false;
            self.leaders.clear();
            s.leader_name = None;
            s.accounts.load = Load::Idle;
            s.accounts.packages_load = Load::Idle;
            s.accounts.busy = false;
            s.accounts.models_busy = None;
            s.leader_config = crate::shell::state::LeaderConfig::default();
            s.attach = Support::Unknown;
            // Replies to requests in flight are gone with the link: their outcome is unknown.
            for (_, pending) in std::mem::take(&mut self.pending) {
                match pending {
                    Pending::AttachLimits | Pending::Leader { .. } => {}
                    Pending::Accounts => {
                        s.accounts.load = Load::Idle;
                    }
                    Pending::Packages => {
                        s.accounts.packages_load = Load::Idle;
                    }
                    Pending::LeaderSet => {
                        s.leader_config.busy = false;
                        s.leader_config.error = Some("error.run.disconnected");
                    }
                    Pending::AccountCreate
                    | Pending::AccountCheck { .. }
                    | Pending::AccountRemove { .. } => {
                        s.accounts.busy = false;
                        s.accounts.error = Some("error.run.disconnected");
                    }
                    Pending::AccountModels { account } => {
                        if s.accounts.models_busy.as_deref() == Some(account.as_str()) {
                            s.accounts.models_busy = None;
                        }
                        s.accounts.error = Some("error.run.disconnected");
                    }
                    Pending::OnboardingProject
                    | Pending::OnboardingLeader { .. }
                    | Pending::OnboardingGroup { .. }
                    | Pending::OnboardingThread { .. } => {
                        s.onboarding.busy = false;
                        s.onboarding.error = Some("error.run.disconnected");
                    }
                    Pending::Start { thread, run } => {
                        if let Some(chat) =
                            chat_in(&self.shown, &mut s.chat, &mut self.parked, &thread)
                        {
                            chat.fail(
                                run,
                                error(
                                    "disconnected",
                                    "Lost the connection before the runtime confirmed; it is unknown whether the run started.",
                                    true,
                                ),
                            );
                        }
                    }
                    Pending::CreateProject { ticket }
                    | Pending::RenameProject { ticket }
                    | Pending::CreateGroup { ticket, .. }
                    | Pending::CreateThread { ticket, .. } => {
                        s.ws.dialog_failed(ticket, LINK_DROPPED);
                    }
                    Pending::Compose { group, ticket, .. } => {
                        s.ws.composer_failed(&group, ticket, LINK_DROPPED);
                    }
                    Pending::Roots { group, older } => {
                        let feed = s.ws.feed_mut(&group);
                        if older {
                            feed.loading_older = false;
                        } else if feed.load == Load::Loading {
                            feed.load = Load::Idle;
                        }
                    }
                    Pending::Children { parent, .. } => {
                        let list = s.ws.children_mut(&parent);
                        if list.load == Load::Loading {
                            list.load = Load::Idle;
                        }
                    }
                    Pending::Groups { .. } => {
                        // Asked again when the link is back.
                        self.groups_asked = false;
                        self.groups.clear();
                        self.group_pages = 0;
                        self.cursor_retried = false;
                    }
                    Pending::Projects => {
                        self.projects_asked = false;
                        self.projects.clear();
                        self.project_pages = 0;
                        self.cursor_retried = false;
                    }
                    Pending::History { .. } => {}
                }
            }
        }
        if resumed {
            s.notice.restored_at = Some(clock);
            // Runs, threads and groups may have changed while the link was down (a restarted
            // daemon marks the unfinished runs lost): list the groups again, the newest page of the
            // feed on screen, and each thread's runs when it is shown (the one shown now at once).
            // Known runs and cards are left as they are.
            self.relist = true;
            self.relist_projects = true;
            self.refresh_feed = true;
            for thread in self.threads.values_mut() {
                thread.history.wanted = true;
                thread.child_pages = 0;
            }
            if let Some(parent) = s.ws.open_thread_id().map(str::to_owned) {
                s.ws.children_mut(&parent).load = Load::Idle;
            }
        }
        for wire_id in lost {
            let Some(thread) = self.owners.get(&wire_id).cloned() else {
                continue;
            };
            if let Some(chat) = chat_in(&self.shown, &mut s.chat, &mut self.parked, &thread)
                && let Some(id) = chat.run_for(&wire_id)
            {
                chat.fail(
                    id,
                    error(
                        "run_lost",
                        "Lost sync with the run's events; its final state is unknown.",
                        true,
                    ),
                );
            }
        }
        dropped || resumed
    }

    fn reply(&mut self, s: &mut State, reply: Reply, clock: f64) {
        // An answer to what a dialog or the composer waits on ends the wait, whatever it says.
        let answered = match &reply {
            Reply::Ack { request_id, .. } => Some(request_id),
            Reply::Error { request_id, .. } => request_id.as_ref(),
        };
        if let Some(rid) = answered {
            self.create_deadlines.remove(rid);
        }
        match reply {
            Reply::Ack { request_id, result } => {
                let Some(pending) = self.pending.remove(&request_id) else {
                    // Interrupt/subscribe acks carry nothing: the run's own events say how it ended.
                    return;
                };
                self.answered(s, pending, result, clock);
            }
            Reply::Error { request_id, error } => {
                match request_id.and_then(|rid| self.pending.remove(&rid)) {
                    Some(pending) => self.refused(s, pending, &error),
                    // A refused interrupt is shown by the stop timeout ("Stop not confirmed").
                    None => emza_telemetry::emit(
                        "WARN",
                        "daemon request failed",
                        &[("code", error.code)],
                    ),
                }
            }
        }
    }

    /// The daemon answered `pending` with an ack.
    fn answered(&mut self, s: &mut State, pending: Pending, result: AckResult, clock: f64) {
        match pending {
            Pending::AttachLimits => {
                s.attach = result
                    .attachment_limits
                    .map_or(Support::Unsupported, Support::Limits);
            }
            Pending::Projects => self.projects_page(s, result),
            Pending::Leader { project } => {
                let leader = result.leader.and_then(|answer| answer.leader);
                let has_account = leader
                    .as_ref()
                    .and_then(|leader| leader.account_id.as_ref())
                    .is_some();
                self.leaders.insert(project.clone(), leader.clone());
                if s.ws.project.as_deref() == Some(project.as_str()) {
                    s.leader_name = leader.as_ref().map(|leader| leader.bot.name.clone());
                    s.leader_config.fill(leader);
                }
                if has_account {
                    self.accounts_identity_probe(s);
                }
            }
            Pending::LeaderSet => {
                s.leader_config.busy = false;
                match result.leader.and_then(|answer| answer.leader) {
                    Some(leader) => {
                        if let Some(project) = s.ws.project.clone() {
                            self.leaders.insert(project, Some(leader.clone()));
                        }
                        s.leader_name = Some(leader.bot.name.clone());
                        s.leader_config.fill(Some(leader));
                        s.leader_config.error = None;
                    }
                    None => s.leader_config.error = Some(PROTOCOL),
                }
            }
            Pending::Accounts => match result.accounts {
                Some(page) => {
                    s.accounts.items = page.items;
                    s.accounts.load = Load::Loaded;
                    s.accounts.error = None;
                }
                None => {
                    s.accounts.load = Load::Failed(PROTOCOL);
                }
            },
            Pending::Packages => match result.packages {
                Some(page) => {
                    s.accounts.packages = page.items;
                    s.accounts.packages_load = Load::Loaded;
                }
                None => {
                    s.accounts.packages_load = Load::Failed(PROTOCOL);
                }
            },
            Pending::AccountCreate => {
                s.accounts.busy = false;
                match result.account {
                    Some(account) => {
                        if s.phase == Phase::Empty && s.onboarding.busy {
                            s.onboarding.account = Some(account.clone());
                            s.onboarding.busy = false;
                            s.onboarding.error = None;
                        }
                        s.accounts.items.retain(|item| item.id != account.id);
                        s.accounts.items.push(account);
                        s.accounts.items.sort_by(|a, b| a.id.cmp(&b.id));
                        s.accounts.label.clear();
                        s.accounts.error = None;
                    }
                    None => {
                        s.accounts.error = Some(PROTOCOL);
                        if s.phase == Phase::Empty {
                            s.onboarding.busy = false;
                            s.onboarding.error = Some(PROTOCOL);
                        }
                    }
                }
            }
            Pending::AccountCheck { account } => {
                s.accounts.busy = false;
                let mut refresh = None;
                match result.account {
                    Some(checked) if checked.id == account => {
                        if s.phase == Phase::Empty
                            && s.onboarding
                                .account
                                .as_ref()
                                .is_some_and(|current| current.id == checked.id)
                        {
                            refresh = (checked.status == emza_protocol::AccountStatus::Ready)
                                .then(|| checked.id.clone());
                            s.onboarding.account = Some(checked.clone());
                            s.onboarding.busy = false;
                            s.onboarding.error = None;
                        }
                        if let Some(item) =
                            s.accounts.items.iter_mut().find(|item| item.id == account)
                        {
                            *item = checked;
                        }
                        s.accounts.error = None;
                    }
                    _ => {
                        s.accounts.error = Some(PROTOCOL);
                        if s.phase == Phase::Empty {
                            s.onboarding.busy = false;
                            s.onboarding.error = Some(PROTOCOL);
                        }
                    }
                }
                if let Some(account) = refresh
                    && self.account_models_refresh(&account)
                {
                    s.onboarding.busy = true;
                }
            }
            Pending::AccountModels { account } => {
                if s.accounts.models_busy.as_deref() == Some(account.as_str()) {
                    s.accounts.models_busy = None;
                }
                match result.account_models {
                    Some(page) => {
                        if s.phase == Phase::Empty
                            && s.onboarding
                                .account
                                .as_ref()
                                .is_some_and(|current| current.id == account)
                        {
                            if s.onboarding.model.text.trim().is_empty()
                                && let Some(first) = page.items.first()
                            {
                                s.onboarding.model.replace_text(first.model_id.clone());
                            }
                            s.onboarding.models = page.items.clone();
                            s.onboarding.models_loaded = true;
                            s.onboarding.busy = false;
                            s.onboarding.error = None;
                        }
                        s.accounts.models.insert(account, page.items);
                        s.accounts.error = None;
                    }
                    None => {
                        s.accounts.error = Some(PROTOCOL);
                        if s.phase == Phase::Empty {
                            s.onboarding.busy = false;
                            s.onboarding.error = Some(PROTOCOL);
                        }
                    }
                }
            }
            Pending::AccountRemove { account } => {
                s.accounts.busy = false;
                if result.account_removed.as_deref() == Some(account.as_str()) {
                    s.accounts.items.retain(|item| item.id != account);
                    s.accounts.error = None;
                } else {
                    s.accounts.error = Some(PROTOCOL);
                }
            }
            Pending::OnboardingProject => match result.project {
                Some(project) => {
                    s.ws.add_project(&project);
                    let project_id = project.project_id.clone();
                    let set = LeaderSet {
                        name: s.onboarding.leader_name.text.trim().to_owned(),
                        provider: s.onboarding.provider.text.trim().to_owned(),
                        account_id: s
                            .onboarding
                            .account
                            .as_ref()
                            .map(|account| account.id.clone()),
                        default_model: (!s.onboarding.model.text.trim().is_empty())
                            .then(|| s.onboarding.model.text.trim().to_owned()),
                        avatar_key: None,
                        expected_bot_version: None,
                    };
                    if !self.onboarding_leader(&project_id, set) {
                        s.onboarding.busy = false;
                        s.onboarding.error = Some("error.run.disconnected");
                    }
                }
                None => {
                    s.onboarding.busy = false;
                    s.onboarding.error = Some(PROTOCOL);
                }
            },
            Pending::OnboardingLeader { project } => {
                match result.leader.and_then(|answer| answer.leader) {
                    Some(leader) => {
                        self.leaders.insert(project.clone(), Some(leader));
                        let title = s.onboarding.group_title.clone();
                        if !self.onboarding_group(&project, &title) {
                            s.onboarding.busy = false;
                            s.onboarding.error = Some("error.run.disconnected");
                        }
                    }
                    None => {
                        s.onboarding.busy = false;
                        s.onboarding.error = Some(PROTOCOL);
                    }
                }
            }
            Pending::OnboardingGroup { project } => match result.group {
                Some(group) => {
                    s.ws.add_group_to(Some(&project), &group);
                    let group_id = group.group_id.clone();
                    let title = s.onboarding.thread_title.clone();
                    if !self.onboarding_thread(&project, &group_id, &title) {
                        s.onboarding.busy = false;
                        s.onboarding.error = Some("error.run.disconnected");
                    }
                }
                None => {
                    s.onboarding.busy = false;
                    s.onboarding.error = Some(PROTOCOL);
                }
            },
            Pending::OnboardingThread { project, .. } => match result.thread {
                Some(thread) => {
                    let thread_id = thread.thread_id.clone();
                    s.ws.add_created(&thread);
                    s.ws.select_project(&project);
                    s.ws.open_thread(&thread_id);
                    s.phase = Phase::Ready;
                    s.onboarding.busy = false;
                    s.onboarding.error = None;
                    s.sync_prefs();
                }
                None => {
                    s.onboarding.busy = false;
                    s.onboarding.error = Some(PROTOCOL);
                }
            },
            Pending::Groups { project } => self.groups_page(s, project, result),
            Pending::RenameProject { ticket } => match result.project {
                Some(project) => {
                    // Renamed whether or not the dialog is still there: what the daemon did is real.
                    s.ws.project_renamed(&project);
                    s.ws.dialog_answered(ticket);
                }
                None => s.ws.dialog_failed(ticket, PROTOCOL),
            },
            Pending::CreateProject { ticket } => match result.project {
                Some(project) => {
                    s.ws.add_project(&project);
                    // The new project opens only for the dialog that asked, still open: an answer
                    // that came late must not pull the user off what they are doing.
                    if s.ws.dialog_answered(ticket) {
                        s.ws.select_project(&project.project_id);
                        s.sync_prefs();
                    }
                }
                None => s.ws.dialog_failed(ticket, PROTOCOL),
            },
            Pending::Roots { group, older } => match result.threads {
                Some(threads) => {
                    let kind = if older { Page::Older } else { Page::Newest };
                    s.ws.apply_roots(&group, &threads, result.next_before, kind);
                }
                None => {
                    let feed = s.ws.feed_mut(&group);
                    feed.loading_older = false;
                    if older {
                        // The cards listed stay, and the page is not asked for again by itself.
                        feed.older_wanted = false;
                    } else {
                        feed.load = Load::Failed(PROTOCOL);
                    }
                }
            },
            Pending::Children { parent, older } => match result.threads {
                Some(threads) => {
                    let kind = if older { Page::Older } else { Page::Newest };
                    s.ws.apply_children(&parent, &threads, result.next_before, kind);
                    let pages = self.threads.entry(parent.clone()).or_default();
                    pages.child_pages += 1;
                    let list = s.ws.children_mut(&parent);
                    if list.next_before.is_some() && pages.child_pages < MAX_PAGES {
                        list.load = Load::Idle;
                    } else {
                        // Done, or capped: what is listed is what there is.
                        list.load = Load::Loaded;
                    }
                }
                None => {
                    s.ws.children_mut(&parent).load = Load::Failed(PROTOCOL);
                }
            },
            Pending::Start { thread, run } => {
                let shown = self.shown.clone();
                match result.run_id {
                    Some(run_id) if self.owner_known(s, &thread) => {
                        self.owners.insert(run_id.clone(), thread.clone());
                        let now = (s.ws.now)().to_string();
                        if let Some(chat) = chat_in(&shown, &mut s.chat, &mut self.parked, &thread)
                        {
                            chat.bind(run, run_id);
                            // A run sent here has no time from the daemon: it is made now, so a
                            // child thread made after it stands after it (`chat::rows`).
                            chat.stamp(run, &now);
                        }
                        // The card has one more reply, going; its group moves up.
                        s.ws.note_run_started(&thread, &now);
                    }
                    // The thread is gone from the screens (nobody can see it): nobody to tell.
                    Some(_) => {}
                    None => {
                        if let Some(chat) = chat_in(&shown, &mut s.chat, &mut self.parked, &thread)
                        {
                            chat.fail(run, error("protocol", "run.start ack has no run_id", false));
                        }
                    }
                }
            }
            Pending::History { thread, older } => {
                self.history_reply(s, &thread, older, result, clock);
            }
            Pending::CreateGroup { ticket, project } => match result.group {
                Some(group) => {
                    // The group goes to the project it was made in: one the user has left since
                    // keeps it, and the sidebar on screen does not get another project's group.
                    s.ws.add_group_to(project.as_deref(), &group);
                    let here = project == self.listed_project(s);
                    // The group opens only for the dialog that asked, still open: an answer that
                    // came late must not pull the user off what they are doing.
                    if s.ws.dialog_answered(ticket) && here {
                        s.ws.open_group(&group.group_id);
                    }
                }
                None => s.ws.dialog_failed(ticket, PROTOCOL),
            },
            Pending::CreateThread { ticket, .. } => match result.thread {
                // The new card is at the end of its feed, not opened.
                Some(thread) => {
                    s.ws.add_created(&thread);
                    s.ws.dialog_answered(ticket);
                }
                None => s.ws.dialog_failed(ticket, PROTOCOL),
            },
            Pending::Compose {
                group,
                text,
                ticket,
            } => match result.thread {
                Some(thread) => {
                    s.ws.add_created(&thread);
                    // The files of the first message go to the new thread's chat, which sends them.
                    let files = s.ws.take_composer_files(&group);
                    s.ws.composer_done(&group, ticket, &text);
                    // The message goes to the new thread as its first run, from a chat that is
                    // parked: the card is not opened.
                    let id = thread.thread_id;
                    self.threads.entry(id.clone()).or_default().history.wanted = false;
                    let chat = self.parked.entry(id).or_insert_with(Chat::live);
                    chat.mark_history_loaded();
                    chat.draft.replace_text(text);
                    chat.attach.support = s.attach;
                    chat.attach.restore(files, true);
                    chat.submit(true, clock);
                }
                None => s.ws.composer_failed(&group, ticket, PROTOCOL),
            },
        }
    }

    /// `error` is the daemon saying the cursor of page `pages` + 1 is not any more (contract 11:
    /// "invalid cursor", then list again from the first page). Once per listing.
    fn stale_cursor(&mut self, error: &ErrorBody, pages: usize) -> bool {
        let stale = pages > 0
            && !self.cursor_retried
            && error.code == emza_protocol::error_code::INVALID_REQUEST
            && error.message == emza_protocol::INVALID_CURSOR;
        if stale {
            self.cursor_retried = true;
        }
        stale
    }

    /// The daemon refused `pending`.
    fn refused(&mut self, s: &mut State, pending: Pending, error: &ErrorBody) {
        let unsupported = error.code == emza_protocol::error_code::UNSUPPORTED;
        match pending {
            // `unsupported`: a daemon that predates contract 12. Any other refusal says nothing about
            // what it takes: nothing is offered on this connection.
            Pending::AttachLimits => {
                s.attach = if unsupported {
                    Support::Unsupported
                } else {
                    Support::Unknown
                };
            }
            Pending::Leader { project } => {
                // Refusal is an unknown Leader, not a fabricated one; it is asked again after reconnect/retry.
                self.leaders.remove(&project);
                if s.ws.project.as_deref() == Some(project.as_str()) {
                    s.leader_name = None;
                }
            }
            Pending::Packages => {
                s.accounts.packages_load = Load::Failed(if unsupported {
                    "error.run.unsupported"
                } else {
                    "error.run.unknown_error"
                });
            }
            Pending::LeaderSet => {
                s.leader_config.busy = false;
                s.leader_config.error = Some(leader_error_key(error));
            }
            Pending::Accounts => {
                s.accounts.load = Load::Failed(account_error_key(error));
            }
            Pending::AccountModels { account } => {
                if s.accounts.models_busy.as_deref() == Some(account.as_str()) {
                    s.accounts.models_busy = None;
                }
                let key = account_error_key(error);
                s.accounts.error = Some(key);
                if s.phase == Phase::Empty {
                    s.onboarding.busy = false;
                    s.onboarding.error = Some(key);
                }
            }
            Pending::AccountCreate
            | Pending::AccountCheck { .. }
            | Pending::AccountRemove { .. } => {
                s.accounts.busy = false;
                let key = account_error_key(error);
                s.accounts.error = Some(key);
                if s.phase == Phase::Empty {
                    s.onboarding.busy = false;
                    s.onboarding.error = Some(key);
                }
                if error.code == emza_protocol::account_error::CONFLICT {
                    s.accounts.load = Load::Idle;
                }
            }
            Pending::OnboardingProject => {
                s.onboarding.busy = false;
                s.onboarding.error = Some(project_refusal(error));
            }
            Pending::OnboardingLeader { .. } => {
                s.onboarding.busy = false;
                s.onboarding.error = Some(leader_error_key(error));
            }
            Pending::OnboardingGroup { .. } | Pending::OnboardingThread { .. } => {
                s.onboarding.busy = false;
                s.onboarding.error = Some(refusal_text(error));
            }
            Pending::Projects if self.stale_cursor(error, self.project_pages) => {
                // A later page was refused as stale: list again from the first.
                self.relist_projects = true;
                self.projects.clear();
                self.project_pages = 0;
            }
            Pending::Groups { .. } if self.stale_cursor(error, self.group_pages) => {
                self.relist = true;
                self.groups_asked = false;
                self.groups.clear();
                self.group_pages = 0;
            }
            Pending::Projects => {
                emza_telemetry::emit(
                    "WARN",
                    "project list failed",
                    &[("code", error.code.clone())],
                );
                self.projects_asked = true;
                if unsupported {
                    // The daemon predates projects (or was downgraded since it listed them): no
                    // switcher, and the groups are listed and made as before, with no project named.
                    if s.ws.forget_projects() {
                        self.relist = true;
                    }
                    s.ws.projects_load = Load::Failed(OLD_DAEMON_PROJECTS);
                } else if s.ws.projects.is_empty() {
                    // Refused for another reason before any listing: no switcher for now, the
                    // groups as before. The next resume or "Retry" lists the projects again.
                    s.ws.projects_load = Load::Failed(crate::safe_error::safe_error(&error.code).1);
                }
                // A listing refused for another reason after one succeeded keeps the switcher.
            }
            Pending::RenameProject { ticket } => {
                // A project that is not one any more: the list is out of date, list it again.
                if error.code == emza_protocol::error_code::INVALID_REQUEST
                    && error.message == emza_protocol::INVALID_PROJECT
                {
                    self.relist_projects = true;
                }
                s.ws.dialog_failed(ticket, rename_refusal(error));
            }
            Pending::CreateProject { ticket } => {
                s.ws.dialog_failed(ticket, project_refusal(error));
            }
            Pending::Groups { project } if project != self.listed_project(s) => {}
            Pending::Groups { .. } => {
                emza_telemetry::emit("WARN", "group list failed", &[("code", error.code.clone())]);
                s.phase = Phase::Ready;
                s.project.get_or_insert_with(|| PROJECT.to_owned());
                if s.ws.groups.is_empty() {
                    s.ws.groups_load = Load::Failed(refusal_text(error));
                } else {
                    // A refused refresh: the groups listed are kept.
                    s.ws.groups_load = Load::Loaded;
                }
                self.groups_asked = true;
            }
            Pending::Roots { group, older } => {
                let feed = s.ws.feed_mut(&group);
                if older {
                    feed.loading_older = false;
                    feed.older_wanted = false;
                } else if feed.cards.is_empty() {
                    feed.load = Load::Failed(refusal_text(error));
                } else {
                    // A refused refresh: the cards listed are kept, and a line says so.
                    feed.load = Load::Loaded;
                    feed.note = Some(refusal_text(error));
                }
            }
            Pending::Children { parent, .. } => {
                s.ws.children_mut(&parent).load = Load::Failed(refusal_text(error));
            }
            Pending::Start { thread, run } => {
                if let Some(chat) = chat_in(&self.shown, &mut s.chat, &mut self.parked, &thread) {
                    chat.fail(run, error.clone());
                }
            }
            // An older daemon has no `thread.history`: the chat works as before, without it.
            Pending::History { thread, .. } => {
                if self
                    .gate
                    .in_flight
                    .as_ref()
                    .is_some_and(|(t, _)| *t == thread)
                {
                    self.gate.in_flight = None;
                }
                if let Some(live) = self.threads.get_mut(&thread) {
                    live.history.wanted = false;
                    live.history.older_wanted = false;
                }
                // Given up: what is listed is all there is, and the thread's child cards show.
                if let Some(chat) = chat_in(&self.shown, &mut s.chat, &mut self.parked, &thread) {
                    chat.mark_history_loaded();
                }
                emza_telemetry::emit(
                    "WARN",
                    "thread history unavailable",
                    &[("code", error.code.clone())],
                );
            }
            Pending::CreateGroup { ticket, .. } => s.ws.dialog_failed(ticket, refusal_text(error)),
            Pending::CreateThread { ticket } => s.ws.dialog_failed(ticket, refusal_text(error)),
            Pending::Compose { group, ticket, .. } => {
                s.ws.composer_failed(&group, ticket, crate::safe_error::safe_error(&error.code).1);
            }
        }
    }

    /// The thread is still known to the screens (a card), so its events have somewhere to go.
    fn owner_known(&self, s: &State, thread: &str) -> bool {
        s.ws.card(thread).is_some() || self.threads.contains_key(thread)
    }

    /// The project whose groups are listed and made now: the one on screen while the daemon has
    /// projects (it listed them, contract 11), else none. `None` makes the plain calls: a daemon
    /// that predates projects would make a group in no project for `create_group_in`, so the
    /// `*_in` calls are only ever used with a project the daemon itself listed.
    pub(super) fn listed_project(&self, s: &State) -> Option<String> {
        s.ws.has_projects().then(|| s.ws.project.clone()).flatten()
    }

    /// Loads the bounded account page once a project Leader references an account, so the composer
    /// identity can display the account label rather than a raw id. Unknown stays unknown when the
    /// daemon has not answered.
    fn accounts_identity_probe(&mut self, s: &mut State) {
        if s.connection != Some(Connection::Connected)
            || s.accounts.load != Load::Idle
            || self
                .pending
                .values()
                .any(|pending| matches!(pending, Pending::Accounts))
        {
            return;
        }
        if let Some(rid) = self
            .client()
            .and_then(|client| client.account_list(None, Some(100)).ok())
        {
            self.pending.insert(rid, Pending::Accounts);
            s.accounts.load = Load::Loading;
        }
    }

    /// Loads the first bounded page of accounts when Settings is open. Reconnect resets it to idle,
    /// so it is asked again rather than shown as fresh stale data.
    fn accounts_probe(&mut self, s: &mut State) {
        if !(s.settings_open || s.phase == Phase::Empty)
            || s.connection != Some(Connection::Connected)
        {
            return;
        }
        if s.accounts.load != Load::Idle
            || self
                .pending
                .values()
                .any(|pending| matches!(pending, Pending::Accounts))
        {
            return;
        }
        if let Some(rid) = self
            .client()
            .and_then(|client| client.account_list(None, Some(100)).ok())
        {
            self.pending.insert(rid, Pending::Accounts);
            s.accounts.load = Load::Loading;
        }
        if s.accounts.packages_load == Load::Idle
            && !self
                .pending
                .values()
                .any(|pending| matches!(pending, Pending::Packages))
            && let Some(rid) = self
                .client()
                .and_then(|client| client.package_list(None, Some(100)).ok())
        {
            self.pending.insert(rid, Pending::Packages);
            s.accounts.packages_load = Load::Loading;
        }
    }

    /// The last daemon answer for one project's solo Leader, when one exists. `None` covers both
    /// an unanswered/absent Leader and a project the daemon has not answered about; callers must
    /// show unknown rather than inventing provider data.
    pub(crate) fn leader_summary(&self, project: &str) -> Option<&emza_protocol::LeaderSummary> {
        self.leaders.get(project).and_then(Option::as_ref)
    }

    /// Saves the solo bot of the project on screen with the version last read.
    pub(crate) fn leader_save(&mut self, project: &str, set: LeaderSet) -> bool {
        let Some(rid) = self
            .client()
            .and_then(|client| client.leader_set(project, &set).ok())
        else {
            return false;
        };
        self.pending.insert(rid, Pending::LeaderSet);
        true
    }

    /// Creates an account from the Settings form. Returns false when the request cannot be sent.
    pub(crate) fn account_create(&mut self, provider: &str, label: &str) -> bool {
        let Some(rid) = self.client().and_then(|client| {
            client
                .account_create(provider, label, emza_protocol::AccountMode::Subscription)
                .ok()
        }) else {
            return false;
        };
        self.pending.insert(rid, Pending::AccountCreate);
        true
    }

    /// Rechecks one account from Settings.
    pub(crate) fn account_check(&mut self, account: &str) -> bool {
        let Some(rid) = self
            .client()
            .and_then(|client| client.account_check(account).ok())
        else {
            return false;
        };
        self.pending.insert(
            rid,
            Pending::AccountCheck {
                account: account.to_owned(),
            },
        );
        true
    }

    /// Refreshes the model snapshot of one account from its provider.
    pub(crate) fn account_models_refresh(&mut self, account: &str) -> bool {
        let Some(rid) = self
            .client()
            .and_then(|client| client.account_models(account, true, None, Some(100)).ok())
        else {
            return false;
        };
        self.pending.insert(
            rid,
            Pending::AccountModels {
                account: account.to_owned(),
            },
        );
        true
    }

    /// Removes one account from Settings with the version last shown.
    pub(crate) fn account_remove(&mut self, account: &str, version: u64) -> bool {
        let Some(rid) = self
            .client()
            .and_then(|client| client.account_remove(account, version).ok())
        else {
            return false;
        };
        self.pending.insert(
            rid,
            Pending::AccountRemove {
                account: account.to_owned(),
            },
        );
        true
    }

    /// First-run onboarding: creates the solo project that the rest of the chain then fills.
    pub(crate) fn onboarding_create_project(&mut self, title: &str) -> bool {
        let Some(rid) = self
            .client()
            .and_then(|client| client.create_project(title).ok())
        else {
            return false;
        };
        self.pending.insert(rid, Pending::OnboardingProject);
        true
    }

    fn onboarding_leader(&mut self, project: &str, set: LeaderSet) -> bool {
        let Some(rid) = self
            .client()
            .and_then(|client| client.leader_set(project, &set).ok())
        else {
            return false;
        };
        self.pending.insert(
            rid,
            Pending::OnboardingLeader {
                project: project.to_owned(),
            },
        );
        true
    }

    fn onboarding_group(&mut self, project: &str, title: &str) -> bool {
        let Some(rid) = self
            .client()
            .and_then(|client| client.create_group_in(project, title).ok())
        else {
            return false;
        };
        self.pending.insert(
            rid,
            Pending::OnboardingGroup {
                project: project.to_owned(),
            },
        );
        true
    }

    fn onboarding_thread(&mut self, project: &str, group: &str, title: &str) -> bool {
        let Some(rid) = self
            .client()
            .and_then(|client| client.create_thread_in(group, None, title).ok())
        else {
            return false;
        };
        self.pending.insert(
            rid,
            Pending::OnboardingThread {
                project: project.to_owned(),
                group: group.to_owned(),
            },
        );
        true
    }

    /// Asks for the solo Leader of the project on screen once per fresh answer cycle. Missing or
    /// refused data stays unknown; the UI must not invent the historical "Leader" name.
    fn leader_probe(&mut self, s: &mut State) {
        if s.connection != Some(Connection::Connected) {
            self.leaders.clear();
            return;
        }
        let Some(project) = s.ws.project.clone() else {
            return;
        };
        if self.leaders.contains_key(&project)
            || self
                .pending
                .values()
                .any(|pending| matches!(pending, Pending::Leader { project: p } if p == &project))
        {
            return;
        }
        if let Some(rid) = self
            .client()
            .and_then(|client| client.leader_get(&project).ok())
        {
            self.pending.insert(rid, Pending::Leader { project });
        }
    }

    fn bootstrap(&mut self, s: &mut State) {
        // The project on screen changed (the switcher, a new project, or the list came back with
        // another first): what was asked of the old one is forgotten, and the new one's groups are.
        if std::mem::take(&mut s.ws.project_switched) {
            self.pending
                .retain(|_, pending| !matches!(pending, Pending::Groups { .. }));
            self.groups.clear();
            self.group_pages = 0;
            self.relist = true;
            self.cursor_retried = false;
            s.sync_prefs();
        }
        let waiting_projects = self
            .pending
            .values()
            .any(|pending| matches!(pending, Pending::Projects));
        if waiting_projects
            || self.bootstrap_error.is_some()
            || s.connection != Some(Connection::Connected)
        {
            return;
        }
        // Projects first (contract 11): the sidebar lists the groups of one of them. A daemon that
        // predates them refuses, and the groups are listed as before, with no switcher.
        if !self.projects_asked || self.relist_projects {
            if let Some(rid) = self
                .client()
                .and_then(|client| client.list_projects(None, None).ok())
            {
                self.pending.insert(rid, Pending::Projects);
                self.projects_asked = true;
                self.relist_projects = false;
                self.projects.clear();
                self.project_pages = 0;
                if s.ws.projects_load == Load::Idle {
                    s.ws.projects_load = Load::Loading;
                }
            }
            return;
        }
        // A project-aware daemon with no projects has nothing whose groups could be listed: the
        // first-run screen is the product surface, and it needs account/package metadata instead.
        if s.ws.projects_load == Load::Loaded && s.phase == Phase::Empty && s.ws.project.is_none() {
            s.phase = Phase::Empty;
            self.accounts_probe(s);
            return;
        }
        let waiting = self
            .pending
            .values()
            .any(|pending| matches!(pending, Pending::Groups { .. }));
        if (self.groups_asked && !self.relist) || waiting {
            return;
        }
        let project = self.listed_project(s);
        if let Some(rid) = self.client().and_then(|client| match &project {
            Some(project) => client.list_groups_in(project, None, None).ok(),
            None => client.list_groups(None, None).ok(),
        }) {
            self.pending.insert(rid, Pending::Groups { project });
            self.groups_asked = true;
            self.relist = false;
            self.groups.clear();
            self.group_pages = 0;
            if s.ws.groups_load == Load::Idle {
                s.ws.groups_load = Load::Loading;
            }
        }
    }

    /// One page of projects. More pages are asked for until the daemon says that was the last;
    /// then the switcher has them, and the project the user had last time (or the most recent one)
    /// is on screen.
    fn projects_page(&mut self, s: &mut State, result: AckResult) {
        let Some(page) = result.projects else {
            self.refused(
                s,
                Pending::Projects,
                &error("protocol", "project.list ack has no projects", false),
            );
            return;
        };
        self.project_pages += 1;
        self.projects.extend(page);
        if let Some(before) = result.next_before
            && self.project_pages < MAX_PAGES
            && let Some(rid) = self
                .client()
                .and_then(|client| client.list_projects(Some(&before), None).ok())
        {
            self.pending.insert(rid, Pending::Projects);
            return;
        }
        self.cursor_retried = false;
        let prefer = s.prefs.last_project.clone();
        s.ws.set_projects(&self.projects, prefer.as_deref());
        // Contract 11 answers the empty list explicitly: this is first-run onboarding, not an
        // old daemon (an old daemon refuses `project.list` instead).
        if s.ws.projects.is_empty() {
            s.phase = Phase::Empty;
        }
    }

    /// One page of groups. More pages are asked for until the daemon says that was the last; then
    /// the sidebar has them, and the most recent group opens when nothing is open.
    fn groups_page(&mut self, s: &mut State, project: Option<String>, result: AckResult) {
        // An answer for a project the user has left (the pick and the answer can land in the same
        // poll, the answers being read before the pick is seen) is nobody's now.
        if project != self.listed_project(s) {
            return;
        }
        let Some(page) = result.groups else {
            self.refused(
                s,
                Pending::Groups { project },
                &error("protocol", "group.list ack has no groups", false),
            );
            return;
        };
        self.group_pages += 1;
        self.groups.extend(page);
        if let Some(before) = result.next_before
            && self.group_pages < MAX_PAGES
            && let Some(rid) = self.client().and_then(|client| match &project {
                Some(project) => client.list_groups_in(project, Some(&before), None).ok(),
                None => client.list_groups(Some(&before), None).ok(),
            })
        {
            self.pending.insert(rid, Pending::Groups { project });
            return;
        }
        self.cursor_retried = false;
        s.ws.set_groups(&self.groups);
        s.phase = Phase::Ready;
        s.project.get_or_insert_with(|| PROJECT.to_owned());
        if s.ws.route.is_none()
            && let Some(first) = s.ws.groups.first().map(|row| row.id.clone())
        {
            s.ws.open_group(&first);
            self.focus_composer = true;
        }
    }

    /// The feed on screen: its first page when nothing is loaded, an older page when the user
    /// scrolled to the top, the newest page again after the link came back.
    fn feed_requests(&mut self, s: &mut State) -> bool {
        if s.connection != Some(Connection::Connected) {
            return false;
        }
        let Some(group) = s.ws.route.as_ref().and_then(|route| match route {
            crate::workspace::state::Route::Feed(group) => Some(group.clone()),
            crate::workspace::state::Route::Thread(_) => None,
        }) else {
            return false;
        };
        let feed = s.ws.feed_mut(&group);
        let (load, older, before, refresh) = (
            feed.load.clone(),
            feed.older_wanted && !feed.loading_older,
            feed.next_before.clone(),
            self.refresh_feed && matches!(feed.load, Load::Loaded | Load::Failed(_)),
        );
        let busy = self
            .pending
            .values()
            .any(|p| matches!(p, Pending::Roots { group: g, older: false } if *g == group));
        if (load == Load::Idle || refresh) && !busy {
            let sent = self
                .client()
                .and_then(|client| client.list_root_threads(&group, None, None).ok());
            if let Some(rid) = sent {
                self.pending.insert(
                    rid,
                    Pending::Roots {
                        group: group.clone(),
                        older: false,
                    },
                );
                self.refresh_feed = false;
                let feed = s.ws.feed_mut(&group);
                if feed.load == Load::Idle {
                    feed.load = Load::Loading;
                }
                return true;
            }
            return false;
        }
        if older && let Some(before) = before {
            let sent = self
                .client()
                .and_then(|client| client.list_root_threads(&group, Some(&before), None).ok());
            if let Some(rid) = sent {
                self.pending.insert(
                    rid,
                    Pending::Roots {
                        group: group.clone(),
                        older: true,
                    },
                );
                s.ws.feed_mut(&group).loading_older = true;
                return true;
            }
        }
        false
    }

    /// The child threads of the root thread on screen, every page (a day has few).
    fn children_requests(&mut self, s: &mut State) -> bool {
        if s.connection != Some(Connection::Connected) {
            return false;
        }
        let Some(parent) = s.ws.open_thread_id().map(str::to_owned) else {
            return false;
        };
        let Some(card) = s.ws.card(&parent) else {
            return false;
        };
        let group = card.group_id.clone();
        // A child has no children; a root told to have none is not asked.
        if card.parent_id.is_some() || card.child_count == Some(0) {
            return false;
        }
        let list = s.ws.children_mut(&parent);
        let (idle, before) = (list.load == Load::Idle, list.next_before.clone());
        if !idle
            || self
                .pending
                .values()
                .any(|p| matches!(p, Pending::Children { parent: q, .. } if *q == parent))
        {
            return false;
        }
        let sent = self.client().and_then(|client| {
            client
                .list_child_threads(&parent, Some(&group), before.as_deref(), None)
                .ok()
        });
        if let Some(rid) = sent {
            self.pending.insert(
                rid,
                Pending::Children {
                    parent: parent.clone(),
                    older: before.is_some(),
                },
            );
            s.ws.children_mut(&parent).load = Load::Loading;
            return true;
        }
        false
    }

    /// What the dialogs and the composer of the feed asked for: sent once, then waited on.
    fn requests(&mut self, s: &mut State, clock: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        // A creation not answered in time: the dialog (or composer) says so and can be submitted
        // again; the request stays, so a late answer still adds its thread.
        let now = clock;
        let expired: Vec<String> = self
            .create_deadlines
            .iter()
            .filter(|(_, deadline)| **deadline <= now)
            .map(|(rid, _)| rid.clone())
            .collect();
        for rid in expired {
            self.create_deadlines.remove(&rid);
            match self.pending.get(&rid) {
                Some(
                    Pending::CreateProject { ticket }
                    | Pending::RenameProject { ticket }
                    | Pending::CreateGroup { ticket, .. }
                    | Pending::CreateThread { ticket, .. },
                ) => {
                    s.ws.dialog_failed(*ticket, NO_ANSWER);
                }
                Some(Pending::Compose { group, ticket, .. }) => {
                    s.ws.composer_failed(group, *ticket, NO_ANSWER);
                }
                _ => {}
            }
            changed = true;
        }
        if let Some(next) = self
            .create_deadlines
            .values()
            .copied()
            .min_by(f64::total_cmp)
        {
            tx.wake_at(next);
        }
        // A dialog and the composer of the feed may both have asked in the same poll.
        while let Some(request) = s.ws.take_request() {
            let project = self.listed_project(s);
            let sent = match &request {
                Request::Project { title, ticket } => self
                    .client()
                    .and_then(|client| client.create_project(title).ok())
                    .map(|rid| (rid, Pending::CreateProject { ticket: *ticket })),
                Request::RenameProject {
                    project,
                    title,
                    ticket,
                } => self
                    .client()
                    .and_then(|client| client.rename_project(project, title).ok())
                    .map(|rid| (rid, Pending::RenameProject { ticket: *ticket })),
                // A group is made in the project on screen (the daemon's default one when there is
                // no switcher).
                Request::Group { title, ticket } => self
                    .client()
                    .and_then(|client| match &project {
                        Some(project) => client.create_group_in(project, title).ok(),
                        None => client.create_group(title).ok(),
                    })
                    .map(|rid| {
                        (
                            rid,
                            Pending::CreateGroup {
                                ticket: *ticket,
                                project: project.clone(),
                            },
                        )
                    }),
                Request::Thread {
                    group,
                    title,
                    ticket,
                } => self
                    .client()
                    .and_then(|client| client.create_thread_in(group, None, title).ok())
                    .map(|rid| (rid, Pending::CreateThread { ticket: *ticket })),
                Request::Compose {
                    group,
                    text,
                    ticket,
                } => title::from_message(text)
                    .and_then(|name| {
                        self.client()
                            .and_then(|client| client.create_thread_in(group, None, &name).ok())
                    })
                    .map(|rid| {
                        (
                            rid,
                            Pending::Compose {
                                group: group.clone(),
                                text: text.clone(),
                                ticket: *ticket,
                            },
                        )
                    }),
            };
            match sent {
                Some((rid, pending)) => {
                    self.create_deadlines
                        .insert(rid.clone(), clock + CREATE_TIMEOUT);
                    self.pending.insert(rid, pending);
                }
                None => match request {
                    Request::Compose { group, ticket, .. } => {
                        s.ws.composer_failed(&group, ticket, NOT_CONNECTED);
                    }
                    Request::Project { ticket, .. }
                    | Request::RenameProject { ticket, .. }
                    | Request::Group { ticket, .. }
                    | Request::Thread { ticket, .. } => {
                        s.ws.dialog_failed(ticket, NOT_CONNECTED);
                    }
                },
            }
            changed = true;
        }
        changed
    }

    /// Sends what the chats ask for: the chat shown and those of threads left a moment ago (an
    /// Enter just before the user moved to another screen must still go out).
    fn send_outbox(&mut self, s: &mut State) -> bool {
        let mut threads: Vec<String> = self
            .shown
            .clone()
            .filter(|_| s.chat.as_ref().is_some_and(|chat| !chat.outbox.is_empty()))
            .into_iter()
            .collect();
        threads.extend(
            self.parked
                .iter()
                .filter(|(_, chat)| !chat.outbox.is_empty())
                .map(|(thread, _)| thread.clone()),
        );
        let mut changed = false;
        for thread in threads {
            let Some(chat) = chat_in(&self.shown, &mut s.chat, &mut self.parked, &thread) else {
                continue;
            };
            let outgoing = std::mem::take(&mut chat.outbox);
            changed |= !outgoing.is_empty();
            for item in outgoing {
                self.dispatch(s, &thread, item);
            }
        }
        changed
    }

    fn dispatch(&mut self, s: &mut State, thread: &str, item: Outgoing) {
        match item {
            Outgoing::Start { run, text, files } => {
                // No id goes to a daemon that has not said it takes attachments: one that predates
                // them would start the run without the files, and a run cannot be undone.
                if !files.is_empty() && s.attach.limits().is_none() {
                    if let Some(chat) = chat_in(&self.shown, &mut s.chat, &mut self.parked, thread)
                    {
                        chat.fail(
                            run,
                            error(
                                "unsupported",
                                "Not sent: the runtime has not confirmed it supports attachments. The text and files are still in the composer.",
                                false,
                            ),
                        );
                    }
                    return;
                }
                let sent = self
                    .source
                    .live_client()
                    .and_then(|client| client.start_run_with(thread, &text, &files).ok());
                match sent {
                    Some(rid) => {
                        self.pending.insert(
                            rid,
                            Pending::Start {
                                thread: thread.to_owned(),
                                run,
                            },
                        );
                    }
                    None => {
                        if let Some(chat) =
                            chat_in(&self.shown, &mut s.chat, &mut self.parked, thread)
                        {
                            chat.fail(
                                run,
                                error(
                                    "disconnected",
                                    "Not sent: the runtime is not connected. The text is still in the composer.",
                                    true,
                                ),
                            );
                        }
                    }
                }
            }
            Outgoing::Interrupt { run } => {
                let Some(chat) = chat_in(&self.shown, &mut s.chat, &mut self.parked, thread) else {
                    return;
                };
                let wire_id = chat.wire_id(run).map(str::to_owned);
                let sent = wire_id.is_some_and(|wire_id| {
                    self.source
                        .live_client()
                        .is_some_and(|client| client.interrupt(&wire_id).is_ok())
                });
                if !sent {
                    chat.stop_rejected(run);
                }
            }
        }
    }

    /// Tells the chat shown whether older runs can be loaded and whether a load is in progress.
    fn sync_older(&self, s: &mut State) {
        let Some(shown) = &self.shown else {
            return;
        };
        let history = self.threads.get(shown).map(|thread| &thread.history);
        let more_pages = history.is_some_and(|h| h.next_before.is_some());
        let available = more_pages || history.is_some_and(|h| !h.unloaded.is_empty());
        let busy = history.is_some_and(|h| h.older_wanted)
            || self
                .gate
                .in_flight
                .as_ref()
                .is_some_and(|(thread, _)| thread == shown);
        if let Some(chat) = &mut s.chat {
            chat.set_older(available, more_pages, busy);
        }
    }

    /// Decides whether a `thread.history` (or the replay of older finished runs) goes out now, for
    /// the thread shown. One request at a time across threads. Opening a thread is deliberate (a
    /// card pressed), so there is nothing to wait for.
    fn history_step(&mut self, s: &mut State, clock: f64) -> bool {
        let mut changed = false;
        if let Some((thread, deadline)) = self.gate.in_flight.clone()
            && clock >= deadline
        {
            // No answer (lost, or not understood): go on without history; never loop.
            self.pending
                .retain(|_, pending| !matches!(pending, Pending::History { .. }));
            self.gate.in_flight = None;
            if let Some(live) = self.threads.get_mut(&thread) {
                live.history.wanted = false;
                live.history.older_wanted = false;
            }
            if let Some(chat) = chat_in(&self.shown, &mut s.chat, &mut self.parked, &thread) {
                chat.mark_history_loaded();
            }
            changed = true;
        }
        if s.chat
            .as_mut()
            .is_some_and(|chat| std::mem::take(&mut chat.request_older))
        {
            self.load_older();
        }
        changed |= self.replay_requested(s, clock);
        let Some(thread) = self.shown.clone() else {
            return changed;
        };
        let Some(live) = self.threads.get(&thread) else {
            return changed;
        };
        if !(live.history.wanted || live.history.older_wanted)
            || self.gate.in_flight.is_some()
            || s.connection != Some(Connection::Connected)
        {
            return changed;
        }
        if live.history.older_wanted {
            if let Some(live) = self.threads.get_mut(&thread) {
                live.history.older_wanted = false;
            }
            if self.replay_unloaded(s, &thread, clock) {
                return true;
            }
            let before = self
                .threads
                .get(&thread)
                .and_then(|live| live.history.next_before.clone());
            if let Some(before) = before {
                changed |= self.request_history(&thread, Some(&before), true, clock);
            }
        } else {
            if let Some(live) = self.threads.get_mut(&thread) {
                live.history.wanted = false;
            }
            changed |= self.request_history(&thread, None, false, clock);
        }
        changed
    }

    fn request_history(
        &mut self,
        thread: &str,
        before: Option<&str>,
        older: bool,
        clock: f64,
    ) -> bool {
        let sent = self.client().and_then(|client| {
            client
                .thread_history(thread, before, Some(HISTORY_PAGE))
                .ok()
        });
        match sent {
            Some(rid) => {
                self.pending.insert(
                    rid,
                    Pending::History {
                        thread: thread.to_owned(),
                        older,
                    },
                );
                self.gate.in_flight = Some((thread.to_owned(), clock + HISTORY_TIMEOUT));
                self.stats.history_requests += 1;
                true
            }
            None => {
                // Link down: ask again when it is back (`Resumed` sets `wanted`).
                if let Some(live) = self.threads.get_mut(thread) {
                    if older {
                        live.history.older_wanted = true;
                    } else {
                        live.history.wanted = true;
                    }
                }
                false
            }
        }
    }

    fn history_reply(
        &mut self,
        s: &mut State,
        thread: &str,
        older: bool,
        result: AckResult,
        clock: f64,
    ) {
        if self
            .gate
            .in_flight
            .as_ref()
            .is_some_and(|(t, _)| t == thread)
        {
            self.gate.in_flight = None;
        }
        let Some(history) = result.history else {
            return;
        };
        let (Some(live), Some(chat)) = (
            self.threads.get_mut(thread),
            chat_in(&self.shown, &mut s.chat, &mut self.parked, thread),
        ) else {
            return;
        };
        let first_load = !older && !live.history.loaded;
        let limit = if older { 0 } else { INITIAL_REPLAY_RUNS };
        let (subscribe, unloaded) = chat.apply_history(&history.runs, limit);
        if older || first_load {
            live.history.next_before = history.next_before;
        }
        live.history.unloaded.extend(unloaded);
        live.history.loaded = true;
        self.subscribe_all(s, thread, &subscribe, clock);
    }

    /// Subscribes from the start to each daemon run of `thread` (replay, then live for unfinished
    /// ones); its events go to that thread's chat.
    fn subscribe_all(&mut self, s: &mut State, thread: &str, wire_ids: &[String], clock: f64) {
        for wire_id in wire_ids {
            let sent = self
                .client()
                .is_some_and(|client| client.subscribe(wire_id, None).is_ok());
            if sent {
                self.stats.subscribes += 1;
                if self.threads.contains_key(thread) {
                    self.owners.insert(wire_id.clone(), thread.to_owned());
                }
                if let Some(chat) = chat_in(&self.shown, &mut s.chat, &mut self.parked, thread) {
                    chat.replay_started(wire_id, clock);
                }
            }
        }
    }

    /// "Load content" (Lô 7): replays exactly the runs the user asked for, ahead of the scroll
    /// batches and whether or not a page request is in flight. While the link is down the request
    /// waits on the run (its row says it is loading).
    fn replay_requested(&mut self, s: &mut State, clock: f64) -> bool {
        let Some(thread) = self.shown.clone() else {
            return false;
        };
        if s.connection != Some(Connection::Connected) {
            return false;
        }
        let Some(chat) = s.chat.as_mut() else {
            return false;
        };
        let mut ids = Vec::new();
        for (wire_id, last_seq) in chat.requested_replies() {
            if let Some(live) = self.threads.get_mut(&thread) {
                live.history.unloaded.retain(|(id, _)| *id != wire_id);
            }
            if chat.begin_replay(&wire_id, last_seq) {
                ids.push(wire_id);
            }
        }
        self.subscribe_all(s, &thread, &ids, clock);
        !ids.is_empty()
    }

    /// Loads the reply of up to [`REPLAY_BATCH`] finished runs already on screen.
    fn replay_unloaded(&mut self, s: &mut State, thread: &str, clock: f64) -> bool {
        let mut ids = Vec::new();
        while ids.len() < REPLAY_BATCH {
            let Some((wire_id, last_seq)) = self
                .threads
                .get_mut(thread)
                .and_then(|live| live.history.unloaded.pop_front())
            else {
                break;
            };
            if chat_in(&self.shown, &mut s.chat, &mut self.parked, thread)
                .is_some_and(|chat| chat.begin_replay(&wire_id, last_seq))
            {
                ids.push(wire_id);
            }
        }
        self.subscribe_all(s, thread, &ids, clock);
        !ids.is_empty()
    }

    /// Hands each envelope to the chat of the thread its run belongs to, the one shown or one the
    /// user left; one whose run is not known yet (before the `run.start` ack) waits. The card of
    /// the thread follows its run, and a group whose run ended out of sight lights its dot.
    fn apply(&mut self, s: &mut State, envelopes: Vec<EventEnvelope>, clock: f64) -> bool {
        let mut changed = false;
        let mut touched: Vec<(String, Option<RunStatus>)> = Vec::new();
        let waiting = std::mem::take(&mut self.orphans);
        for envelope in waiting.into_iter().chain(envelopes) {
            let owner = self.owners.get(&envelope.run_id).cloned();
            let chat = owner
                .as_ref()
                .and_then(|thread| chat_in(&self.shown, &mut s.chat, &mut self.parked, thread))
                .filter(|chat| chat.knows(&envelope.run_id));
            match chat {
                Some(chat) => {
                    self.stats.events += 1;
                    changed |= chat.apply_live(envelope, clock);
                    if let Some(thread) = owner {
                        touched.push((thread, chat_status(chat)));
                    }
                }
                None => {
                    if self.orphans.len() >= MAX_ORPHANS {
                        self.orphans.pop_front();
                    }
                    self.orphans.push_back(envelope);
                }
            }
        }
        for (thread, status) in touched {
            let Some(status) = status else {
                continue;
            };
            let was = s.ws.card(&thread).and_then(|card| card.last_run_state);
            s.ws.note_run_state(&thread, status);
            if status.is_final() && was.is_some_and(|was| !was.is_final()) {
                // A run ended: the group has news (a dot, unless it is the group open).
                if let Some(group) = s.ws.card(&thread).map(|card| card.group_id.clone()) {
                    let now = (s.ws.now)().to_string();
                    s.ws.touch_group(&group, &now, None);
                }
            }
        }
        changed
    }
}

/// Live-mode poll: drives the client and the chats. Returns whether the view changed.
pub(crate) fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    let Some(mut live) = s.live.take() else {
        return false;
    };
    let changed = live.step(s, clock, tx);
    s.live = Some(live);
    changed
}
