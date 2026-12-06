use std::borrow::Cow;
use std::collections::BTreeSet;
use std::time::Duration;

use unicode_normalization::UnicodeNormalization;

use emza_design_system::components::Reported;
use emza_protocol::{
    ErrorBody, Event, EventEnvelope, INVALID_ATTACHMENT, MAX_FRAME_BYTES, RunStatus, RunSummary,
    UsageSource,
};
use rune::{TextEdit, Tx};

use crate::attach::SentFile;
#[cfg(debug_assertions)]
use crate::dev_source::{Dedupe, Playback, Scenario};
use crate::i18n::{t, t_args};

const STOP_TIMEOUT: f64 = 5.0;
#[cfg(debug_assertions)]
const POLL_INTERVAL: f64 = 1.0 / 60.0;
/// JSON-encoded prompt budget: one `run.start` frame must stay under `MAX_FRAME_BYTES`.
const MAX_PROMPT_JSON_BYTES: usize = MAX_FRAME_BYTES - 1024;
/// A reply keeps at most this many bytes of text (T14-F02: a provider that never stops used to fill
/// memory, 64 MiB in the QA case). The rest is dropped and the bubble says so (`Run::truncated`);
/// the inspector keeps its own 64 KiB bound.
pub(super) const MAX_REPLY_BYTES: usize = 512 * 1024;
#[cfg(debug_assertions)]
pub(super) const FIXTURE_PROMPT: &str = "Show me the progress and a sample result.";

#[derive(Debug, PartialEq, Eq)]
pub(super) enum RunState {
    Starting,
    Streaming,
    ToolRunning,
    Interrupting,
    StopUnconfirmed,
    Interrupted,
    Completed,
    Failed(ErrorBody),
}

impl RunState {
    /// The words said over the reply, in the language of the screen when it is drawn (not kept).
    pub(super) fn status(&self) -> &'static str {
        t(match self {
            Self::Starting => "chat.state.status.starting",
            Self::Streaming => "chat.state.status.streaming",
            Self::ToolRunning => "chat.state.status.tool_running",
            Self::Interrupting => "chat.state.status.interrupting",
            Self::StopUnconfirmed => "chat.state.status.stop_unconfirmed",
            Self::Interrupted => "chat.state.status.interrupted",
            Self::Completed => "chat.state.status.completed",
            Self::Failed(_) => "chat.state.status.failed",
        })
    }

    pub(super) fn terminal(&self) -> bool {
        matches!(self, Self::Interrupted | Self::Completed | Self::Failed(_))
    }
}

#[derive(Debug)]
pub(super) struct Run {
    pub(super) id: usize,
    pub(super) inspection: crate::inspector::state::Run,
    pub(super) state: RunState,
    /// User message shown above this attempt; `None` for a retry of the previous message.
    pub(super) prompt: Option<String>,
    pub(super) text: String,
    /// `text` hit [`MAX_REPLY_BYTES`] and later deltas were dropped (T14-F02).
    pub(super) truncated: bool,
    pub(super) can_interrupt: bool,
    /// `provider.capabilities` arrived (so `can_interrupt == false` is known, not missing).
    pub(super) capabilities_known: bool,
    pub(super) tokens: Reported<String>,
    /// Source of the last accepted `usage` event; provider numbers are authoritative (T15-F02).
    usage_source: Option<UsageSource>,
    pub(super) duration: Option<Duration>,
    pub(super) steps: u32,
    pub(super) last_tool: Option<(String, Option<bool>)>,
    /// The tool summary under the reply is expanded (UI only, T20).
    pub(super) tools_open: bool,
    /// Daemon `run_id` once `run.start` is acknowledged (live mode only).
    pub(super) wire_id: Option<String>,
    /// Send time shown on the bubbles (live mode, `HH:MM UTC`); fixtures keep their own.
    pub(super) time: Option<String>,
    started_at: Option<f64>,
    pending_tools: BTreeSet<String>,
    stop_deadline: Option<f64>,
    /// A run loaded from `thread.history` whose events are being replayed (T16c): the state came
    /// from the summary and is final, so replayed events only add content (text, tools, usage,
    /// the detail of `run.failed`); they never change the state.
    replay: Option<Replay>,
    /// A finished history run whose reply was not replayed (Lô 7): the last event `seq` to load
    /// it up to. The row says so and offers "Load content" instead of an empty bubble.
    reply_unloaded: Option<u64>,
    /// "Load content" was pressed; `chat::live` replays this run once it can.
    load_requested: bool,
    /// History run stored before the schema kept its message: Retry would resend another run's
    /// text, so it is off.
    retry_blocked: bool,
    /// RFC 3339 `created_at` of a history run; `None` for runs sent in this session.
    pub(super) created_at: Option<String>,
    /// The files of the message (Lô 18): the ones that were sent with it, or those of a history run
    /// (name and size only, nothing to upload again).
    pub(super) files: Vec<SentFile>,
    /// What the provider said about attachments (`capabilities.attachments`): `None` is unknown.
    pub(super) provider_attachments: Option<bool>,
}

/// Progress of the replay of one history run.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Replay {
    /// Last event `seq` that exists; the replay is over once it was applied.
    until: u64,
    /// Clock when the subscription was sent; `None` until then.
    started: Option<f64>,
    /// The watchdog gave up waiting (Lô 7). Events that still come are taken as content (the
    /// client's cursor has moved past them, so no later subscription would send them again), and
    /// the one with `until` ends it; nothing waits on it any more.
    stalled: bool,
}

/// Why a run's tokens are unknown, as the catalog keys that `Run::tokens` keeps: the footer says them in
/// the language of the screen when it is drawn (`view::footer_tokens`).
pub(super) const USAGE_NOT_REPORTED: &str = "chat.state.usage.not_reported";
pub(super) const USAGE_INCOMPLETE: &str = "chat.state.usage.incomplete";

/// A replay not finished this long after its subscription is given up on (measured from the
/// subscription, not from the last event): the run keeps its summary state and the content that
/// did arrive, later events are still taken, and a run with no text offers "Load content" (Lô 7).
const REPLAY_WATCHDOG: f64 = 10.0;

impl Run {
    pub(super) fn new(id: usize) -> Self {
        Self {
            id,
            inspection: Default::default(),
            state: RunState::Starting,
            prompt: None,
            text: String::new(),
            truncated: false,
            can_interrupt: false,
            capabilities_known: false,
            tokens: Reported::unknown(USAGE_NOT_REPORTED),
            usage_source: None,
            duration: None,
            steps: 0,
            last_tool: None,
            tools_open: false,
            wire_id: None,
            time: None,
            started_at: None,
            pending_tools: BTreeSet::new(),
            stop_deadline: None,
            replay: None,
            reply_unloaded: None,
            load_requested: false,
            retry_blocked: false,
            created_at: None,
            files: Vec::new(),
            provider_attachments: None,
        }
    }

    /// A run read from `thread.history`. A finished one is built in its final state (taken from the
    /// summary, which is the truth about how it ended) and, when `replay`, receives its content
    /// from the replayed events; an unfinished one starts as `Starting` and goes on live.
    fn from_history(id: usize, summary: &RunSummary, replay: bool) -> Self {
        let state = match summary.state {
            RunStatus::Completed => RunState::Completed,
            RunStatus::Interrupted => RunState::Interrupted,
            RunStatus::Failed => RunState::Failed(ErrorBody {
                code: "failed".to_owned(),
                message: "The run ended with an error.".to_owned(),
                retryable: false,
            }),
            // No event says it: the daemon stopped before the run ended.
            RunStatus::Lost => RunState::Failed(ErrorBody {
                code: "run_lost".to_owned(),
                message: "The daemon stopped while the run was going; its final state is unknown."
                    .to_owned(),
                retryable: true,
            }),
            RunStatus::Unknown => RunState::Failed(ErrorBody {
                code: "unknown_state".to_owned(),
                message: "Unrecognized run state.".to_owned(),
                retryable: false,
            }),
            _ => RunState::Starting,
        };
        Self {
            prompt: summary.user_text.clone(),
            retry_blocked: summary.user_text.is_none(),
            files: summary
                .attachments
                .iter()
                .map(|file| SentFile {
                    name: file.name.clone(),
                    size: file.size,
                    id: Some(file.attachment_id.clone()),
                    source: None,
                })
                .collect(),
            time: summary.created_at.get(11..16).map(|hm| format!("{hm} UTC")),
            wire_id: Some(summary.run_id.clone()),
            duration: summary.duration_ms.map(Duration::from_millis),
            created_at: Some(summary.created_at.clone()),
            replay: replay.then_some(Replay {
                until: summary.last_seq,
                started: None,
                stalled: false,
            }),
            // Same rule as the list `apply_history` hands to `chat::live` for loading on request.
            reply_unloaded: (!replay && summary.state.is_final() && summary.last_seq > 0)
                .then_some(summary.last_seq),
            state,
            ..Self::new(id)
        }
    }

    /// The reply of this finished history run was not loaded (no text yet) and no load is asked
    /// for.
    pub(super) fn reply_unloaded(&self) -> bool {
        self.reply_unloaded.is_some() && !self.load_requested && self.text.is_empty()
    }

    /// A replay is under way and not given up by the watchdog.
    fn replay_running(&self) -> bool {
        self.replay.as_ref().is_some_and(|replay| !replay.stalled)
    }

    /// The reply is on its way: asked for, or being replayed, and no text has arrived yet.
    pub(super) fn loading_reply(&self) -> bool {
        self.text.is_empty() && (self.load_requested || self.replay_running())
    }

    fn sent(id: usize, prompt: Option<String>, clock: f64) -> Self {
        Self {
            prompt,
            started_at: Some(clock),
            ..Self::new(id)
        }
    }

    /// Appends reply text up to [`MAX_REPLY_BYTES`]; the rest is dropped and `truncated` says so.
    fn push_text(&mut self, text: &str) {
        if self.truncated {
            return;
        }
        let room = MAX_REPLY_BYTES.saturating_sub(self.text.len());
        if text.len() <= room {
            self.text.push_str(text);
        } else {
            // Cut on a character boundary; nothing after this point is kept.
            let mut end = room;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            self.text.push_str(&text[..end]);
            self.truncated = true;
        }
    }

    /// Event of a history run being replayed: adds content, never moves the state (T16c).
    fn apply_replayed(&mut self, event: Event) -> bool {
        match event {
            Event::MessageDelta { text } => self.push_text(&text),
            Event::ToolStarted { name, .. } => {
                self.steps = self.steps.saturating_add(1);
                self.last_tool = Some((name, None));
            }
            Event::ToolFinished { name, ok, .. } => self.last_tool = Some((name, Some(ok))),
            // The summary said the run failed; the event knows why.
            Event::RunFailed { error } if matches!(self.state, RunState::Failed(_)) => {
                self.state = RunState::Failed(error);
            }
            _ => return false,
        }
        true
    }

    pub(super) fn apply(&mut self, event: Event) -> bool {
        if self.replay.is_some() && !matches!(event, Event::Usage { .. }) {
            return self.apply_replayed(event);
        }
        match event {
            Event::Usage {
                input,
                output,
                source,
            } => {
                // Provider-reported usage is authoritative: a later estimate or unknown
                // must not overwrite it (same rule as the inspector, T15-F02).
                if self.usage_source == Some(UsageSource::Provider)
                    && source != UsageSource::Provider
                {
                    return false;
                }
                self.usage_source = Some(source);
                let total = input.zip(output).and_then(|(i, o)| i.checked_add(o));
                self.tokens = match (total, source) {
                    (Some(value), UsageSource::Provider) => Reported::Observed(value.to_string()),
                    (Some(value), UsageSource::Estimate) => Reported::Estimated(value.to_string()),
                    _ => Reported::unknown(USAGE_INCOMPLETE),
                };
            }
            // Terminal text is frozen. Usage may still arrive after the terminal envelope.
            _ if self.state.terminal() => return false,
            Event::RunStarted { .. } | Event::Unknown => return false,
            Event::ProviderCapabilities { capabilities } => {
                self.can_interrupt = capabilities.interrupt;
                self.provider_attachments = capabilities.attachments;
                self.capabilities_known = true;
            }
            Event::MessageDelta { text } => {
                self.push_text(&text);
                match self.state {
                    RunState::Starting => self.state = RunState::Streaming,
                    // T14-F04: text after a tool means the tool is over even when its
                    // `tool.finished` never came (a gap, a provider that omits it): leave
                    // "running a tool" instead of staying there until the run ends.
                    RunState::ToolRunning => {
                        self.pending_tools.clear();
                        self.state = RunState::Streaming;
                    }
                    _ => {}
                }
            }
            Event::ToolStarted {
                tool_call_id, name, ..
            } => {
                self.steps = self.steps.saturating_add(1);
                self.pending_tools.insert(tool_call_id);
                self.last_tool = Some((name, None));
                if self.stop_deadline.is_none() && self.state != RunState::StopUnconfirmed {
                    self.state = RunState::ToolRunning;
                }
            }
            Event::ToolFinished {
                tool_call_id,
                name,
                ok,
                ..
            } => {
                self.pending_tools.remove(&tool_call_id);
                self.last_tool = Some((name, Some(ok)));
                if self.state == RunState::ToolRunning && self.pending_tools.is_empty() {
                    self.state = RunState::Streaming;
                }
            }
            Event::RunInterrupted => self.state = RunState::Interrupted,
            Event::RunCompleted => self.state = RunState::Completed,
            Event::RunFailed { error } => self.state = RunState::Failed(error),
        }
        true
    }

    pub(super) fn can_stop(&self) -> bool {
        self.can_interrupt
            && matches!(
                self.state,
                RunState::Starting | RunState::Streaming | RunState::ToolRunning
            )
    }

    pub(super) fn can_retry(&self) -> bool {
        // A message with files that cannot be read again (a history run: only their names are
        // known) cannot be sent again.
        !self.retry_blocked
            && self.files.iter().all(|file| file.source.is_some())
            && matches!(
                &self.state,
                RunState::Interrupted
                    | RunState::Failed(ErrorBody {
                        retryable: true,
                        ..
                    })
            )
    }

    /// A failed native resume may be started again as a new session once the daemon removed the
    /// stale binding. This is a user action, never an automatic retry.
    pub(super) fn can_start_new_session(&self) -> bool {
        !self.retry_blocked
            && self.files.iter().all(|file| file.source.is_some())
            && matches!(
                &self.state,
                RunState::Failed(ErrorBody { code, .. }) if code == "session_not_found"
            )
    }

    /// Applies one envelope; records the duration and clears the stop timer on the terminal one.
    pub(super) fn apply_envelope(
        &mut self,
        envelope: EventEnvelope,
        duration: impl FnOnce() -> Duration,
    ) -> bool {
        // T14-F03: a run bound to a daemon run ignores another run's events (the live router
        // already picks by `wire_id`; this keeps the rule with the state that depends on it).
        if self
            .wire_id
            .as_deref()
            .is_some_and(|id| id != envelope.run_id)
        {
            return false;
        }
        let was_terminal = self.state.terminal();
        let seq = envelope.seq;
        let mut changed = self.inspection.apply(&envelope);
        changed |= self.apply(envelope.event);
        if self
            .replay
            .as_ref()
            .is_some_and(|replay| seq >= replay.until)
        {
            // The whole log is in (also after a stall): nothing is left to load.
            self.replay = None;
            self.reply_unloaded = None;
            self.load_requested = false;
            changed = true;
        }
        if !was_terminal && self.state.terminal() {
            self.duration = Some(duration());
            self.stop_deadline = None;
        }
        changed
    }
}

/// Commands the chat asks its source to send (live mode); drained by `chat::live::poll`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outgoing {
    /// `files`: the ids of the stored attachments of the message (Lô 18), in chip order.
    Start {
        run: usize,
        text: String,
        files: Vec<String>,
    },
    Interrupt {
        run: usize,
    },
}

/// Debug-only fixture replay (M2-T14 preview); the live chat has none.
#[cfg(debug_assertions)]
#[derive(Debug)]
struct Fixture {
    scenario: Scenario,
    speed: f64,
    playback: Playback,
    dedupe: Dedupe,
    elapsed: Duration,
    anchor: Option<f64>,
}

/// What "Stop and send" confirmed: the run it stops and the text it will send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PendingSend {
    pub(super) run: usize,
    pub(super) text: String,
}

#[derive(Debug)]
pub(crate) struct Chat {
    #[cfg(debug_assertions)]
    fixture: Option<Fixture>,
    pub(super) runs: Vec<Run>,
    pub(super) at_bottom: bool,
    pub(super) retry_error: bool,
    /// S4 composer draft. Kept on send failure and while a run is busy or the link is down.
    pub(crate) draft: TextEdit,
    /// The files of the message being composed (Lô 18).
    pub(crate) attach: crate::attach::Attach,
    pub(crate) outbox: Vec<Outgoing>,
    /// The composer's error line. A `Borrowed` text is a catalog key, said in the language of the screen
    /// when it is drawn ([`Chat::composer_error_text`]); an `Owned` one is a sentence already made (it
    /// has a number in it) and stays as it was written.
    pub(crate) composer_error: Option<Cow<'static, str>>,
    /// Bumped whenever history rows are inserted before existing ones, so the transcript list
    /// (`virtual_rows_append_only`) knows its rows are no longer only appended (T16c).
    pub(crate) rows_epoch: u64,
    /// The view sets this when the top row is visible and `wants_older()` (T16c, Lô 5).
    pub(crate) request_older: bool,
    /// Older runs, or replays of runs already listed, are available (kept by `chat::live`).
    pub(super) older_available: bool,
    /// An older page of the thread's runs exists (not just replays of runs already listed): runs
    /// older than the oldest listed may still come.
    pub(super) more_pages: bool,
    /// The first page of the thread's runs was applied (a fixture chat has no history to wait for):
    /// until then the transcript does not know whether older runs, and so older child-thread
    /// cards, are still to come.
    pub(super) history_loaded: bool,
    /// A load is already under way, so the view must not ask again.
    older_busy: bool,
    /// S4 "Running" (T13): Enter on a busy composer asked whether to stop the run and send the
    /// draft; the dialog is open.
    pub(super) confirm_stop_send: bool,
    /// The user chose "Stop and send": send exactly this text once that run has ended. Tied to the
    /// run it was confirmed on and to the confirmed text (an edited draft is not sent).
    pub(super) send_after_stop: Option<PendingSend>,
}

impl Default for Chat {
    fn default() -> Self {
        Self::live()
    }
}

impl Chat {
    /// Empty chat fed by the daemon (`chat::live`).
    pub(crate) fn live() -> Self {
        Self {
            #[cfg(debug_assertions)]
            fixture: None,
            runs: Vec::new(),
            at_bottom: true,
            retry_error: false,
            draft: TextEdit::new(""),
            attach: crate::attach::Attach::default(),
            outbox: Vec::new(),
            composer_error: None,
            rows_epoch: 0,
            request_older: false,
            older_available: false,
            more_pages: false,
            history_loaded: false,
            older_busy: false,
            confirm_stop_send: false,
            send_after_stop: None,
        }
    }

    #[cfg(debug_assertions)]
    pub(super) fn new(scenario: Scenario, speed: f64) -> Result<Self, String> {
        let mut run = Run::new(0);
        run.prompt = Some(FIXTURE_PROMPT.to_owned());
        Ok(Self {
            fixture: Some(Fixture {
                scenario,
                speed,
                playback: Playback::new(scenario, speed)?,
                dedupe: Dedupe::default(),
                elapsed: Duration::ZERO,
                anchor: None,
            }),
            runs: vec![run],
            ..Self::live()
        })
    }

    /// A fixture chat with no run at all (the empty thread of the owner's screen, Lô 21 snaps).
    #[cfg(debug_assertions)]
    pub(super) fn new_empty() -> Self {
        Self {
            fixture: Some(Fixture {
                scenario: Scenario::Normal,
                speed: 1.0,
                playback: Playback::empty(),
                dedupe: Dedupe::default(),
                elapsed: Duration::ZERO,
                anchor: None,
            }),
            runs: Vec::new(),
            ..Self::live()
        }
    }

    /// Dev snap hook (`EMZA_DEV_ATTACH`): the first message went with these files.
    #[cfg(debug_assertions)]
    pub(super) fn seed_files(&mut self, files: Vec<SentFile>) {
        if let Some(run) = self.runs.first_mut() {
            run.files = files;
        }
    }

    /// Dev snap hook (`EMZA_DEV_REPLY_MD`): the first run starts with `text` already in its reply.
    #[cfg(debug_assertions)]
    pub(super) fn seed_reply(&mut self, text: &str) {
        if let Some(run) = self.runs.first_mut() {
            run.text = text.to_owned();
        }
    }

    /// Fixture preview (labelled "Simulated data") rather than the daemon.
    #[cfg(debug_assertions)]
    pub(crate) fn is_fixture(&self) -> bool {
        self.fixture.is_some()
    }

    #[cfg(not(debug_assertions))]
    pub(crate) fn is_fixture(&self) -> bool {
        false
    }

    /// The last attempt has not reached a terminal event.
    pub(super) fn in_flight(&self) -> bool {
        self.runs.last().is_some_and(|run| !run.state.terminal())
    }

    /// Send is locked (typing never is) while the last run is in flight. An unconfirmed stop
    /// does not keep it locked forever: the runtime is the judge and refuses a busy thread,
    /// which comes back as a run error with the draft restored.
    pub(super) fn busy(&self) -> bool {
        self.runs
            .last()
            .is_some_and(|run| !run.state.terminal() && run.state != RunState::StopUnconfirmed)
    }

    /// Whether Enter / Gửi would send now. IME composition never sends (S4 rule).
    pub(super) fn can_send(&self, connected: bool) -> bool {
        connected
            && !self.busy()
            && !self.draft.is_composing()
            && !self.draft.text.trim().is_empty()
            && self.files_allow_send()
    }

    /// What the composer's error line says now: a key is read in the current language, a sentence
    /// already made stays as it was written. `None` when there is no error.
    pub(crate) fn composer_error_text(&self) -> Option<String> {
        self.composer_error.as_ref().map(|error| match error {
            Cow::Borrowed(key) => t(key).to_owned(),
            Cow::Owned(text) => text.clone(),
        })
    }

    /// What the provider said about attachments, from the newest run that heard its capabilities:
    /// `None` is "never said" (a thread with no run yet is that too).
    pub(crate) fn provider_attachments(&self) -> Option<bool> {
        self.runs
            .iter()
            .rev()
            .find(|run| run.capabilities_known)
            .and_then(|run| run.provider_attachments)
    }

    /// The files let the message go: all stored, and the provider did not say it takes none.
    pub(crate) fn files_allow_send(&self) -> bool {
        self.attach.send_ready()
            && (self.attach.is_empty() || self.provider_attachments() != Some(false))
    }

    /// Sends the draft as a new run. Returns whether anything was sent.
    pub(super) fn submit(&mut self, connected: bool, clock: f64) -> bool {
        if !self.can_send(connected) {
            return false;
        }
        // NFC when sent (A-IME-4): what goes to the runtime is composed text, whatever the keyboard or
        // a paste produced. A refused start puts this NFC text back in the field (`fail`).
        let text: String = self.draft.text.trim().nfc().collect();
        let encoded = serde_json::to_string(&text).map_or(usize::MAX, |json| json.len());
        if encoded > MAX_PROMPT_JSON_BYTES {
            // Never cut silently (S4): the draft stays as typed.
            self.composer_error = Some(Cow::Owned(t_args(
                "chat.error.too_long",
                &[
                    ("size", &(encoded / 1024).to_string()),
                    ("max", &(MAX_PROMPT_JSON_BYTES / 1024).to_string()),
                ],
            )));
            return false;
        }
        let id = self.next_id();
        if !self.begin(id, Some(text), clock) {
            return false;
        }
        // `clear`/`replace_text` keep the field's focus; a fresh `TextEdit` would drop it.
        self.draft.clear();
        self.composer_error = None;
        self.at_bottom = true;
        true
    }

    /// Enter while a run can be stopped, with a draft to send and no IME composition (S4 "Running"):
    /// ask "Stop and send / Cancel" instead of ignoring the key. The provider has no queue or steer
    /// (slice 1, Q1), so stopping first is the only way to send now. Returns whether it asked.
    pub(super) fn ask_stop_and_send(&mut self, connected: bool) -> bool {
        let can_stop = self.runs.last().is_some_and(Run::can_stop);
        if connected
            && can_stop
            && self.send_after_stop.is_none()
            && !self.draft.is_composing()
            && !self.draft.text.trim().is_empty()
            && self.files_allow_send()
        {
            self.confirm_stop_send = true;
            return true;
        }
        false
    }

    /// "Stop and send": stop the run now (if it still runs) and remember the text to send once it has
    /// ended. If the run ended while the dialog was open, nothing is left to stop: the text goes
    /// out at the next poll.
    pub(super) fn confirm_stop_and_send(&mut self, clock: f64) {
        self.confirm_stop_send = false;
        let text = self.draft.text.trim().to_owned();
        let Some(run) = self.runs.last() else {
            return;
        };
        if text.is_empty() {
            return;
        }
        let id = run.id;
        if run.can_stop() {
            self.stop(clock, false);
        } else if self.in_flight() {
            // Already stopping (or an unconfirmed stop): the user decides with the controls shown.
            return;
        }
        self.send_after_stop = Some(PendingSend { run: id, text });
    }

    /// The user left this chat's thread: a "Stop and send" question or a send waiting on a run does
    /// not wait for them (the run is still going and the draft stays; coming back asks nothing and
    /// sends nothing the user did not just choose).
    pub(super) fn park(&mut self) {
        self.confirm_stop_send = false;
        self.send_after_stop = None;
        self.request_older = false;
    }

    /// "Cancel", Esc or the ✕: nothing stops, the draft stays.
    pub(super) fn cancel_stop_and_send(&mut self) {
        self.confirm_stop_send = false;
    }

    /// Dev snap hook (`EMZA_DEV_STOP_SEND`): the "Stop and send" dialog open over a draft, from the
    /// start (`--snap` cannot press Enter).
    #[cfg(debug_assertions)]
    pub(crate) fn dev_open_stop_send(&mut self, draft: &str) {
        self.draft.replace_text(draft);
        self.confirm_stop_send = true;
    }

    /// Whether the "Stop and send" question is open.
    pub(crate) fn asking_stop_and_send(&self) -> bool {
        self.confirm_stop_send
    }

    /// The question is moot once the run ended on its own: close it, the draft stays and Enter sends
    /// as usual.
    pub(super) fn close_moot_question(&mut self) {
        if self.confirm_stop_send && !self.in_flight() {
            self.confirm_stop_send = false;
        }
    }

    /// Poll hook after "Stop and send": the text to send now, if its run has ended and sending is
    /// safe. Sends only after a stop or a normal end (`Interrupted`, `Completed`); a failed or lost
    /// run, a stop the runtime did not confirm, an edited draft and a dropped link each send nothing
    /// and say so in the composer (the draft stays). While an IME composition is open it waits.
    pub(super) fn take_send_after_stop(&mut self, connected: bool) -> Option<String> {
        let pending = self.send_after_stop.clone()?;
        let Some(last) = self.runs.last() else {
            self.send_after_stop = None;
            return None;
        };
        if last.id != pending.run {
            // A newer run has started (the user sent by another way): the wish is void.
            self.send_after_stop = None;
            return None;
        }
        // `why` is the catalog key of a whole sentence, the draft's staying in the field included.
        let refuse = |chat: &mut Self, why: &'static str| {
            chat.send_after_stop = None;
            chat.composer_error = Some(Cow::Borrowed(why));
            None
        };
        match &last.state {
            RunState::StopUnconfirmed => {
                return refuse(self, "chat.refuse.stop_unconfirmed");
            }
            RunState::Failed(_) => {
                return refuse(self, "chat.refuse.run_failed");
            }
            state if !state.terminal() => return None,
            _ => {}
        }
        if self.draft.is_composing() {
            return None;
        }
        if self.draft.text.trim() != pending.text {
            return refuse(self, "chat.refuse.draft_changed");
        }
        if !connected {
            return refuse(self, "chat.refuse.not_connected");
        }
        self.send_after_stop = None;
        Some(pending.text)
    }

    /// History runs are inserted before the ones sent in this session, so ids no longer grow with
    /// position: take the largest in use.
    fn next_id(&self) -> usize {
        self.runs.iter().map(|run| run.id + 1).max().unwrap_or(0)
    }

    /// Starts attempt `id`: a fresh fixture replay in preview, a `run.start` command when live.
    fn begin(&mut self, id: usize, prompt: Option<String>, clock: f64) -> bool {
        #[cfg(debug_assertions)]
        if let Some(fixture) = &mut self.fixture {
            // The fixture keeps its wire IDs. A new preview attempt has its own row and dedupe scope.
            match Playback::new(fixture.scenario, fixture.speed) {
                Ok(playback) => {
                    fixture.playback = playback;
                    fixture.dedupe = Dedupe::default();
                    fixture.elapsed = Duration::ZERO;
                    fixture.anchor = Some(clock);
                    self.runs.push(Run::sent(id, prompt, clock));
                    self.retry_error = false;
                    return true;
                }
                Err(_) => {
                    self.retry_error = true;
                    return false;
                }
            }
        }
        let Some(text) = prompt.clone().or_else(|| self.last_prompt()) else {
            return false;
        };
        // The files go with the message that is sent; a retry (`prompt` is `None`) carries none:
        // a message with files is retried through the composer (`Chat::retry`).
        let files = if prompt.is_some() {
            self.attach.take_for_send()
        } else {
            Vec::new()
        };
        self.outbox.push(Outgoing::Start {
            run: id,
            text,
            files: files.iter().filter_map(|file| file.id.clone()).collect(),
        });
        self.runs.push(Run {
            time: Some(utc_label(std::time::SystemTime::now())),
            files,
            ..Run::sent(id, prompt, clock)
        });
        true
    }

    fn last_prompt(&self) -> Option<String> {
        self.runs.iter().rev().find_map(|run| run.prompt.clone())
    }

    #[cfg(debug_assertions)]
    pub(super) fn advance(&mut self, elapsed: Duration) -> bool {
        let Some(fixture) = &mut self.fixture else {
            return false;
        };
        fixture.elapsed = fixture.elapsed.max(elapsed);
        let Some(run) = self.runs.last_mut() else {
            return false;
        };
        let mut changed = false;
        let duration = fixture
            .elapsed
            .min(fixture.playback.total())
            .mul_f64(fixture.speed);
        for envelope in fixture.playback.poll(fixture.elapsed) {
            if fixture.dedupe.accept(&envelope) {
                changed |= run.apply_envelope(envelope, || duration);
            }
        }
        changed
    }

    /// [`Chat::poll`] of the chat on screen: also keeps the keyboard in the composer when Dừng goes.
    pub(super) fn poll_shown(&mut self, clock: f64, tx: &mut Tx) -> bool {
        super::composer::hand_focus_back(self, tx);
        self.poll(clock, tx)
    }

    pub(super) fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        #[cfg(debug_assertions)]
        if let Some(fixture) = &mut self.fixture {
            let anchor = *fixture
                .anchor
                .get_or_insert(clock - fixture.elapsed.as_secs_f64());
            changed |= self.advance(Duration::from_secs_f64((clock - anchor).max(0.0)));
        }
        for run in &mut self.runs {
            let Some(replay) = run.replay.as_mut().filter(|replay| !replay.stalled) else {
                continue;
            };
            let Some(started) = replay.started else {
                continue;
            };
            if clock - started >= REPLAY_WATCHDOG {
                // Stalled: keep the summary state and whatever content arrived; late events are
                // still taken (`Replay::stalled`). With no text, the row offers "Load content"
                // again (Lô 7) rather than an empty bubble; a press resumes from the cursor.
                replay.stalled = true;
                run.reply_unloaded = Some(replay.until);
                changed = true;
            } else {
                tx.wake_at(started + REPLAY_WATCHDOG);
            }
        }
        if let Some(run) = self.runs.last_mut()
            && let Some(deadline) = run.stop_deadline
        {
            if clock >= deadline {
                run.stop_deadline = None;
                run.state = RunState::StopUnconfirmed;
                changed = true;
            } else {
                tx.wake_at(deadline);
            }
        }
        #[cfg(debug_assertions)]
        if self
            .fixture
            .as_ref()
            .is_some_and(|fixture| !fixture.playback.is_done())
        {
            tx.wake_at(clock + POLL_INTERVAL);
        }
        changed
    }

    pub(super) fn stop(&mut self, clock: f64, retry: bool) {
        let live = !self.is_fixture();
        if let Some(run) = self.runs.last_mut()
            && (run.can_stop() || (retry && run.state == RunState::StopUnconfirmed))
        {
            // Only a real `run.interrupted` envelope confirms the stop.
            run.state = RunState::Interrupting;
            run.stop_deadline = Some(clock + STOP_TIMEOUT);
            if live {
                self.outbox.push(Outgoing::Interrupt { run: run.id });
            }
        }
    }

    pub(super) fn retry(&mut self, id: usize, clock: f64) {
        if self
            .runs
            .last()
            .is_some_and(|run| run.id == id && (run.can_retry() || run.can_start_new_session()))
        {
            if self.runs.last().is_some_and(|run| !run.files.is_empty()) {
                self.retry_through_composer();
                return;
            }
            let next = self.next_id();
            self.begin(next, None, clock);
        }
    }

    /// Retry of a message with files (Lô 18): once a run has started its files belong to that
    /// message, so the ids are spent. The text goes back to the composer and the files go up again
    /// from their sources; Gửi sends them when they are stored. Only into an empty composer: a
    /// draft or chips the user has are not overwritten.
    fn retry_through_composer(&mut self) {
        if !self.draft.text.trim().is_empty() || !self.attach.is_empty() {
            self.composer_error = Some(Cow::Borrowed("chat.error.retry_needs_empty"));
            return;
        }
        let Some(run) = self.runs.last() else {
            return;
        };
        let files = run.files.clone();
        let prompt = run.prompt.clone();
        if let Some(prompt) = prompt {
            self.draft.replace_text(prompt);
        }
        self.attach.restore(files, false);
        self.composer_error = None;
    }

    // ── Live source hooks (`chat::live`) ─────────────────────────────────────────────────────

    /// Adds a `thread.history` page (newest first). Runs already known (by daemon id) are left
    /// alone. Returns the daemon ids to subscribe to from the start: every unfinished run (it
    /// goes on live) and the `replay_limit` newest finished ones that have events (their reply
    /// text); older finished runs show their question and final state, and load on request
    /// (the second list: daemon id and last `seq`, newest first).
    pub(super) fn apply_history(
        &mut self,
        page: &[RunSummary],
        replay_limit: usize,
    ) -> (Vec<String>, Vec<(String, u64)>) {
        self.history_loaded = true;
        let mut subscribe = Vec::new();
        let mut unloaded = Vec::new();
        let mut replayed = 0usize;
        let mut chosen: Vec<(&RunSummary, bool)> = Vec::new();
        for summary in page {
            if self.run_for(&summary.run_id).is_some() {
                continue;
            }
            let live = !summary.state.is_final() && summary.state != RunStatus::Unknown;
            let replay = !live && summary.last_seq > 0 && replayed < replay_limit;
            if replay {
                replayed += 1;
            }
            if live || replay {
                subscribe.push(summary.run_id.clone());
            } else if summary.state.is_final() && summary.last_seq > 0 {
                unloaded.push((summary.run_id.clone(), summary.last_seq));
            }
            chosen.push((summary, replay));
        }
        // Oldest first, so each lands after the previous one.
        for (summary, replay) in chosen.into_iter().rev() {
            let at = self
                .runs
                .iter()
                .position(|run| {
                    run.created_at
                        .as_deref()
                        .is_none_or(|created| created > summary.created_at.as_str())
                })
                .unwrap_or(self.runs.len());
            let run = Run::from_history(self.next_id(), summary, replay);
            if at < self.runs.len() {
                self.rows_epoch += 1;
            }
            self.runs.insert(at, run);
        }
        (subscribe, unloaded)
    }

    /// Whether runs older than the ones listed may still come: the first page is not in yet, or
    /// an older page exists. (A finished run whose reply is unloaded is already listed: it is not
    /// an older run.) A child-thread card older than the oldest run listed waits for this to be
    /// false (`chat::rows`).
    pub(super) fn runs_may_come_before(&self) -> bool {
        !(self.history_loaded || self.is_fixture()) || self.more_pages
    }

    /// There is no history to wait for: the runs listed are all there are. A thread the composer
    /// of the feed made has one run and nothing before it; a history that was refused or did not
    /// answer is given up on. Without this its child-thread cards would wait for ever.
    pub(super) fn mark_history_loaded(&mut self) {
        self.history_loaded = true;
        self.more_pages = false;
    }

    /// The top of the transcript is on screen and there is more to load, with nothing loading.
    pub(crate) fn wants_older(&self) -> bool {
        self.older_available && !self.older_busy
    }

    /// `chat::live` tells the chat whether more can be loaded and whether a load is under way.
    pub(super) fn set_older(&mut self, available: bool, more_pages: bool, busy: bool) {
        self.older_available = available;
        self.more_pages = more_pages;
        self.older_busy = busy || self.replaying();
    }

    /// The subscription for history run `wire_id` was sent at `clock` (starts its watchdog).
    pub(super) fn replay_started(&mut self, wire_id: &str, clock: f64) {
        if let Some(replay) = self
            .runs
            .iter_mut()
            .find(|run| run.wire_id.as_deref() == Some(wire_id))
            .and_then(|run| run.replay.as_mut())
        {
            replay.started = Some(clock);
        }
    }

    /// Plays the fixture's timeline to its end and says whether every run is over (tests outside the
    /// chat module, such as the header's, read what a finished thread shows).
    #[cfg(test)]
    pub(crate) fn finish_fixture(&mut self) -> bool {
        self.advance(Duration::from_secs(60));
        self.runs.iter().all(|run| run.state.terminal())
    }

    /// The tokens the whole thread has used, for the header (Lô 17): the sum over its runs, only when
    /// every run reported its own (`Reported::Observed`) and nothing older is left to load. One run
    /// that is estimated, unknown or still going, or history not loaded yet, makes the sum a part of
    /// the truth, so there is none: an unknown is never drawn as a number.
    pub(crate) fn measured_tokens(&self) -> Option<u64> {
        if self.runs.is_empty() || self.older_available || self.replaying() {
            return None;
        }
        self.runs
            .iter()
            .try_fold(0u64, |total, run| match &run.tokens {
                Reported::Observed(tokens) => total.checked_add(tokens.parse::<u64>().ok()?),
                _ => None,
            })
    }

    /// A history run is still receiving its replay.
    pub(super) fn replaying(&self) -> bool {
        self.runs.iter().any(Run::replay_running)
    }

    /// Prepares an older finished run for loading its reply (`replay`), returns whether a
    /// subscription is needed. Only a run whose reply is still unloaded qualifies, so a run is
    /// never replayed twice (by the scroll batch and by its own "Load content").
    pub(super) fn begin_replay(&mut self, wire_id: &str, last_seq: u64) -> bool {
        match self
            .runs
            .iter_mut()
            .find(|run| run.wire_id.as_deref() == Some(wire_id))
        {
            Some(run)
                if !run.replay_running()
                    && run.reply_unloaded.is_some()
                    && run.state.terminal()
                    && last_seq > 0 =>
            {
                run.replay = Some(Replay {
                    until: last_seq,
                    started: None,
                    stalled: false,
                });
                run.reply_unloaded = None;
                run.load_requested = false;
                true
            }
            _ => false,
        }
    }

    /// "Load content" on run `id` (Lô 7). Returns whether the request was taken.
    pub(super) fn request_reply(&mut self, id: usize) -> bool {
        match self.run_mut(id) {
            Some(run) if run.reply_unloaded() => {
                run.load_requested = true;
                true
            }
            _ => false,
        }
    }

    /// Runs whose "Load content" was pressed and not served yet: daemon id and last `seq`.
    pub(super) fn requested_replies(&self) -> Vec<(String, u64)> {
        self.runs
            .iter()
            .filter(|run| run.load_requested)
            .filter_map(|run| Some((run.wire_id.clone()?, run.reply_unloaded?)))
            .collect()
    }

    fn run_mut(&mut self, id: usize) -> Option<&mut Run> {
        self.runs.iter_mut().find(|run| run.id == id)
    }

    pub(super) fn wire_id(&self, id: usize) -> Option<&str> {
        self.runs
            .iter()
            .find(|run| run.id == id)
            .and_then(|run| run.wire_id.as_deref())
    }

    /// `run.start` was acknowledged with the daemon's run id.
    pub(super) fn bind(&mut self, id: usize, wire_id: String) {
        if let Some(run) = self.run_mut(id) {
            run.wire_id = Some(wire_id);
        }
    }

    /// Gives a run sent in this session the time it was acknowledged (history runs have the
    /// daemon's).
    pub(super) fn stamp(&mut self, id: usize, at: &str) {
        if let Some(run) = self.run_mut(id)
            && run.created_at.is_none()
        {
            run.created_at = Some(at.to_owned());
        }
    }

    pub(super) fn knows(&self, wire_id: &str) -> bool {
        self.run_for(wire_id).is_some()
    }

    /// The run could not start or was lost. A message that never started goes back to the draft.
    pub(super) fn fail(&mut self, id: usize, error: ErrorBody) {
        let draft_empty = self.draft.text.is_empty();
        let Some(run) = self.run_mut(id) else {
            return;
        };
        if run.state.terminal() {
            return;
        }
        let restore = run
            .prompt
            .clone()
            .filter(|_| run.wire_id.is_none() && draft_empty);
        if let Some(prompt) = restore {
            self.draft.replace_text(prompt);
            // The files come back with the text. The daemon refused the start, so no run exists and
            // the ids are still free, unless the daemon said an id is no good, or the link was lost
            // (a run may have started): then they go up again.
            let stored = error.code != "disconnected" && error.message != INVALID_ATTACHMENT;
            let files = self
                .run_mut(id)
                .map(|run| std::mem::take(&mut run.files))
                .unwrap_or_default();
            self.attach.restore(files, stored);
        }
        if let Some(run) = self.run_mut(id) {
            run.state = RunState::Failed(error);
            run.stop_deadline = None;
        }
    }

    /// `run.interrupt` was refused or could not be sent: the stop is not confirmed.
    pub(super) fn stop_rejected(&mut self, id: usize) {
        if let Some(run) = self.run_mut(id)
            && run.state == RunState::Interrupting
        {
            run.state = RunState::StopUnconfirmed;
            run.stop_deadline = None;
        }
    }

    /// Applies one live envelope to the run it belongs to.
    pub(super) fn apply_live(&mut self, envelope: EventEnvelope, clock: f64) -> bool {
        let Some(run) = self
            .runs
            .iter_mut()
            .find(|run| run.wire_id.as_deref() == Some(envelope.run_id.as_str()))
        else {
            return false;
        };
        let started = run.started_at.unwrap_or(clock);
        run.apply_envelope(envelope, || {
            Duration::from_secs_f64((clock - started).max(0.0))
        })
    }

    /// Chat attempt bound to daemon run `wire_id`.
    pub(super) fn run_for(&self, wire_id: &str) -> Option<usize> {
        self.runs
            .iter()
            .find(|run| run.wire_id.as_deref() == Some(wire_id))
            .map(|run| run.id)
    }
}

/// `HH:MM UTC` without a timezone database; the suffix keeps it from passing as local time.
fn utc_label(now: std::time::SystemTime) -> String {
    let secs = now
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let minutes = (secs / 60) % (24 * 60);
    format!("{:02}:{:02} UTC", minutes / 60, minutes % 60)
}
