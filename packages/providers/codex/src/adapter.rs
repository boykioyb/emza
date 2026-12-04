//! The adapter as a state machine without I/O: SDK commands and CLI lines go in, [`Action`]s come
//! out (lines for the CLI, events for the host). `main.rs` owns the processes and the clock; this
//! file owns every decision, so the fixture tests in `tests/` run the whole thing in memory.
//!
//! What is observed and what is not (M3-T13): the request names and params are from the schema
//! saved for 0.173.0; the framing, `account/read`, `account/rateLimits/read` (logged out),
//! `model/list` and `modelProvider/capabilities/read` were seen on 0.167.0 (P03) and again,
//! logged out, on 0.173.0 (docs/delivery/runs/M3/evidence/codex-pin-0.173.0). Everything
//! about `thread/*` and `turn/*` replies and notifications is **Unknown** (PROVISIONAL-mock): the
//! tests replay schema-valid fixtures, not a real run.

use crate::classify;
use crate::frame::{self, Frame, FrameError};
use crate::outbox::{Line, Outbox};
use crate::requests;
use emza_sdk::{
    Capabilities, Hello, HostCommand, LoginState, ModelInfo, ProviderErrorKind, ProviderEvent,
    SDK_PROTOCOL_VERSION, Support, UsageSource,
};
use serde_json::Value;
use std::collections::{BTreeMap, VecDeque};

/// `hello.provider`; `emza.toml` `provider_name` must be the same string.
pub const PROVIDER_NAME: &str = "codex";

/// Deadline for a read-only request, in ms of the adapter clock.
pub const REQUEST_TIMEOUT_MS: u64 = 30_000;
/// Deadline for `thread/*` and `turn/start`, which may load a thread from disk.
pub const THREAD_TIMEOUT_MS: u64 = 60_000;
/// Host commands held while the handshake is running.
pub const MAX_QUEUED: usize = 8;
/// Pages of `model/list` read for one answer, and models kept from them.
pub const MAX_MODEL_PAGES: u8 = 8;
pub const MAX_MODELS: usize = 256;
/// Distinct unhandled notification names counted; later ones share one bucket.
pub const MAX_UNHANDLED_KEYS: usize = 64;
/// Largest delta text in one SDK event (the stdio line limit is 64 KiB).
pub const MAX_DELTA_CHUNK: usize = 16 * 1024;
/// Threads whose token total is remembered across runs.
const MAX_BASELINES: usize = 64;
/// JSON-RPC "method not found", the answer to every request the CLI makes of us that we decline
/// by error.
const METHOD_NOT_FOUND: i64 = -32601;

/// The `hello` line. Only what holds without running anything real:
/// steer, queue and attachments are not implemented by this adapter (`unsupported`); interrupt,
/// resume and usage are named in the schema but nobody has seen them work (`unknown`, which is
/// never shown as supported).
pub fn hello() -> Hello {
    Hello {
        sdk: SDK_PROTOCOL_VERSION,
        provider: PROVIDER_NAME.to_owned(),
        capabilities: Capabilities {
            interrupt: Support::Unknown,
            steer: Support::Unsupported,
            queue: Support::Unsupported,
            resume: Support::Unknown,
            usage: Support::Unknown,
            attachments: Support::Unsupported,
        },
    }
}

/// What the loop must do next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Write this line to the CLI's stdin.
    Send(Line),
    /// Write this event to stdout.
    Emit(ProviderEvent),
    /// One line on stderr, fixed words (the host redacts and caps stderr anyway).
    Diag(&'static str),
    /// Close the CLI's stdin: it exits at its own end of input.
    CloseCodex,
}

/// `modelProvider/capabilities/read`: the provider's own flags, not an entitlement of the account
/// (P03). The SDK has no slot for them yet, so they are kept here and reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProviderFlags {
    pub image_generation: bool,
    pub web_search: bool,
}

/// One window of `account/rateLimits/read` (group 1 of the quota reads, plan 4.2). A number that is
/// not in the reply is `None`. Nothing here is a hard cap: it is what the backend says it used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuotaWindow {
    pub used_percent: Option<i64>,
    pub window_mins: Option<i64>,
    pub resets_at: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Quota {
    pub primary: Option<QuotaWindow>,
    pub secondary: Option<QuotaWindow>,
}

/// Counters for what the adapter did not understand or did not do. Kept, never silent.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Stats {
    /// Lines from the CLI that were not a frame.
    pub bad_lines: u64,
    /// Replies whose id matches no request of ours.
    pub unmatched_replies: u64,
    /// Requests of the CLI that we declined (approvals, tool calls, token refresh).
    pub declined_server_requests: u64,
    /// Notifications of a thread or turn that is not the active run's, or with no run.
    pub other_run: u64,
    /// Notifications by name that this adapter does not use.
    pub unhandled: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Initializing,
    Ready,
    Dead(ProviderErrorKind),
}

#[derive(Debug)]
enum Kind {
    Initialize,
    Capabilities,
    Account {
        request_id: String,
    },
    Quota,
    Models {
        request_id: String,
        models: Vec<ModelInfo>,
        pages: u8,
    },
    ThreadStart {
        run_id: String,
    },
    ThreadResume {
        run_id: String,
    },
    TurnStart {
        run_id: String,
    },
    Interrupt {
        run_id: String,
    },
}

#[derive(Debug)]
struct Pending {
    kind: Kind,
    deadline: u64,
}

/// A failed request: the CLI's error reply, a timeout or the CLI going away.
#[derive(Debug)]
struct Fail {
    code: i64,
    message: String,
    forced: Option<ProviderErrorKind>,
}

impl Fail {
    fn forced(kind: ProviderErrorKind) -> Self {
        Self {
            code: 0,
            message: String::new(),
            forced: Some(kind),
        }
    }

    fn kind(&self) -> ProviderErrorKind {
        self.forced
            .unwrap_or_else(|| classify::rpc_error(self.code, &self.message))
    }

    fn resume_kind(&self) -> ProviderErrorKind {
        self.forced
            .unwrap_or_else(|| classify::resume_error(self.code, &self.message))
    }
}

#[derive(Debug)]
struct Run {
    run_id: String,
    model: Option<String>,
    text: String,
    thread_id: Option<String>,
    turn_id: Option<String>,
    started: bool,
    interrupt_requested: bool,
    interrupt_sent: bool,
    last_error: Option<ProviderErrorKind>,
    usage_total: Option<(u64, u64)>,
}

/// The adapter.
#[derive(Debug)]
pub struct Adapter {
    out: Outbox,
    phase: Phase,
    pending: BTreeMap<u64, Pending>,
    queue: VecDeque<HostCommand>,
    run: Option<Run>,
    /// Token total of a thread at the end of its last run in this process (or 0 for a thread this
    /// process created). A resumed thread this process has not seen has no entry: its usage is
    /// then `None`, not a guess.
    baselines: BTreeMap<String, (u64, u64)>,
    flags: Option<ProviderFlags>,
    quota: Option<Quota>,
    stats: Stats,
    closing: bool,
}

fn at<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(value, |v, key| v.get(*key))
}

fn str_at<'a>(value: &'a Value, path: &[&str]) -> Option<&'a str> {
    at(value, path).and_then(Value::as_str)
}

fn failed(run_id: &str, now: u64, kind: ProviderErrorKind) -> ProviderEvent {
    ProviderEvent::Failed {
        run_id: run_id.to_owned(),
        at_ms: now,
        code: kind.code().to_owned(),
        message: kind.message().to_owned(),
        retryable: kind == ProviderErrorKind::Network,
        kind: Some(kind),
    }
}

/// A refusal by this adapter, not a CLI failure: no kind, a fixed code.
fn refused(run_id: &str, now: u64, code: &str, message: &str) -> ProviderEvent {
    ProviderEvent::Failed {
        run_id: run_id.to_owned(),
        at_ms: now,
        code: code.to_owned(),
        message: message.to_owned(),
        retryable: false,
        kind: None,
    }
}

impl Adapter {
    /// A new adapter and its first lines: the `initialize` request.
    pub fn start(now: u64) -> (Self, Vec<Action>) {
        let mut adapter = Self::new();
        let mut actions = Vec::new();
        adapter.request(
            &mut actions,
            "initialize",
            requests::initialize(),
            Kind::Initialize,
            now,
            REQUEST_TIMEOUT_MS,
        );
        (adapter, actions)
    }

    /// An adapter whose CLI could not be started: every command gets a typed failure.
    pub fn dead(kind: ProviderErrorKind) -> Self {
        let mut adapter = Self::new();
        adapter.phase = Phase::Dead(kind);
        adapter
    }

    fn new() -> Self {
        Self {
            out: Outbox::new(),
            phase: Phase::Initializing,
            pending: BTreeMap::new(),
            queue: VecDeque::new(),
            run: None,
            baselines: BTreeMap::new(),
            flags: None,
            quota: None,
            stats: Stats::default(),
            closing: false,
        }
    }

    pub fn stats(&self) -> &Stats {
        &self.stats
    }

    pub fn provider_flags(&self) -> Option<ProviderFlags> {
        self.flags
    }

    pub fn quota(&self) -> Option<Quota> {
        self.quota
    }

    pub fn is_dead(&self) -> bool {
        matches!(self.phase, Phase::Dead(_))
    }

    /// The earliest deadline of a request in flight.
    pub fn next_deadline(&self) -> Option<u64> {
        self.pending.values().map(|p| p.deadline).min()
    }

    fn request(
        &mut self,
        actions: &mut Vec<Action>,
        method: &str,
        params: Value,
        kind: Kind,
        now: u64,
        timeout: u64,
    ) -> bool {
        match self.out.request(method, params) {
            Ok((id, line)) => {
                self.pending.insert(
                    id,
                    Pending {
                        kind,
                        deadline: now.saturating_add(timeout),
                    },
                );
                actions.push(Action::Send(line));
                true
            }
            Err(_) => false,
        }
    }

    // ---- commands from the host --------------------------------------------------------

    pub fn on_command(&mut self, command: HostCommand, now: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        if self.closing {
            return actions;
        }
        match command {
            HostCommand::Tick { .. }
            | HostCommand::AttachmentData { .. }
            | HostCommand::AttachmentUnavailable { .. } => {}
            HostCommand::Shutdown => {
                self.closing = true;
                actions.push(Action::CloseCodex);
            }
            command => match self.phase {
                Phase::Initializing => {
                    if self.queue.len() < MAX_QUEUED {
                        self.queue.push_back(command);
                    } else {
                        self.refuse(command, now, ProviderErrorKind::Unknown, &mut actions);
                    }
                }
                Phase::Dead(kind) => self.refuse(command, now, kind, &mut actions),
                Phase::Ready => self.dispatch(command, now, &mut actions),
            },
        }
        actions
    }

    fn refuse(
        &mut self,
        command: HostCommand,
        now: u64,
        kind: ProviderErrorKind,
        actions: &mut Vec<Action>,
    ) {
        match command {
            HostCommand::Start { run_id, .. } => {
                actions.push(Action::Emit(failed(&run_id, now, kind)));
            }
            HostCommand::ReadAccount { request_id } => {
                actions.push(Action::Emit(ProviderEvent::AccountStatus {
                    request_id,
                    at_ms: now,
                    support: Support::Unknown,
                    login: LoginState::Unknown,
                    error: Some(kind),
                }));
            }
            HostCommand::ListModels { request_id } => {
                actions.push(Action::Emit(ProviderEvent::ModelList {
                    request_id,
                    at_ms: now,
                    support: Support::Unknown,
                    source: None,
                    fetched_at_ms: None,
                    models: Vec::new(),
                    error: Some(kind),
                }));
            }
            _ => {}
        }
    }

    fn dispatch(&mut self, command: HostCommand, now: u64, actions: &mut Vec<Action>) {
        match command {
            HostCommand::Start {
                run_id,
                text,
                attachments,
                model,
                resume,
            } => self.start_run(
                run_id,
                text,
                attachments.is_empty(),
                model,
                resume,
                now,
                actions,
            ),
            HostCommand::ReadAccount { request_id } => {
                let ok = self.request(
                    actions,
                    "account/read",
                    requests::account_read(),
                    Kind::Account {
                        request_id: request_id.clone(),
                    },
                    now,
                    REQUEST_TIMEOUT_MS,
                );
                if !ok {
                    self.refuse(
                        HostCommand::ReadAccount { request_id },
                        now,
                        ProviderErrorKind::Unknown,
                        actions,
                    );
                }
            }
            HostCommand::ListModels { request_id } => {
                let ok = self.request(
                    actions,
                    "model/list",
                    requests::model_list(None),
                    Kind::Models {
                        request_id: request_id.clone(),
                        models: Vec::new(),
                        pages: 1,
                    },
                    now,
                    REQUEST_TIMEOUT_MS,
                );
                if !ok {
                    self.refuse(
                        HostCommand::ListModels { request_id },
                        now,
                        ProviderErrorKind::Unknown,
                        actions,
                    );
                }
            }
            HostCommand::Interrupt { run_id } => self.interrupt(&run_id, now, actions),
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn start_run(
        &mut self,
        run_id: String,
        text: String,
        no_attachments: bool,
        model: Option<String>,
        resume: Option<String>,
        now: u64,
        actions: &mut Vec<Action>,
    ) {
        if !no_attachments {
            // The hello says `attachments: unsupported`; a run that needs them must not start
            // without them.
            actions.push(Action::Emit(refused(
                &run_id,
                now,
                "E_ATTACHMENTS_UNSUPPORTED",
                "this provider does not read attachments",
            )));
            return;
        }
        if self.run.is_some() {
            actions.push(Action::Emit(refused(
                &run_id,
                now,
                "E_RUN_ACTIVE",
                "this provider session already has a run",
            )));
            return;
        }
        let (method, params, kind) = match &resume {
            Some(thread) => (
                "thread/resume",
                requests::thread_resume(thread, model.as_deref()),
                Kind::ThreadResume {
                    run_id: run_id.clone(),
                },
            ),
            None => (
                "thread/start",
                requests::thread_start(model.as_deref()),
                Kind::ThreadStart {
                    run_id: run_id.clone(),
                },
            ),
        };
        self.run = Some(Run {
            run_id: run_id.clone(),
            model,
            text,
            thread_id: None,
            turn_id: None,
            started: false,
            interrupt_requested: false,
            interrupt_sent: false,
            last_error: None,
            usage_total: None,
        });
        if !self.request(actions, method, params, kind, now, THREAD_TIMEOUT_MS) {
            self.run = None;
            actions.push(Action::Emit(failed(
                &run_id,
                now,
                ProviderErrorKind::Unknown,
            )));
        }
    }

    fn interrupt(&mut self, run_id: &str, now: u64, actions: &mut Vec<Action>) {
        let Some(run) = self.run.as_mut().filter(|r| r.run_id == run_id) else {
            return;
        };
        if run.interrupt_requested {
            return;
        }
        run.interrupt_requested = true;
        self.send_interrupt_if_ready(now, actions);
    }

    /// The interrupt goes out once both ids are known. The run stays `inProgress` until the
    /// terminal notification (P03), whatever the reply to the interrupt says.
    fn send_interrupt_if_ready(&mut self, now: u64, actions: &mut Vec<Action>) {
        let Some(run) = self.run.as_mut() else {
            return;
        };
        if !run.interrupt_requested || run.interrupt_sent {
            return;
        }
        let (Some(thread), Some(turn)) = (run.thread_id.clone(), run.turn_id.clone()) else {
            return;
        };
        run.interrupt_sent = true;
        let run_id = run.run_id.clone();
        let ok = self.request(
            actions,
            "turn/interrupt",
            requests::turn_interrupt(&thread, &turn),
            Kind::Interrupt {
                run_id: run_id.clone(),
            },
            now,
            REQUEST_TIMEOUT_MS,
        );
        if !ok {
            self.unsupported_interrupt(&run_id, now, actions);
        }
    }

    fn unsupported_interrupt(&mut self, run_id: &str, now: u64, actions: &mut Vec<Action>) {
        if let Some(run) = self.run.as_mut().filter(|r| r.run_id == run_id) {
            run.interrupt_requested = false;
            run.interrupt_sent = false;
            actions.push(Action::Emit(ProviderEvent::InterruptUnsupported {
                run_id: run_id.to_owned(),
                at_ms: now,
            }));
        }
    }

    // ---- lines from the CLI ------------------------------------------------------------

    /// One line of the CLI's stdout (without the newline).
    pub fn on_line(&mut self, line: &str, now: u64) -> Vec<Action> {
        match frame::parse(line) {
            Ok(frame) => self.on_frame(frame, now),
            Err(error) => self.on_bad_line(error),
        }
    }

    /// A line that could not be read as a line at all (too long, not UTF-8).
    pub fn on_bad_line(&mut self, _error: FrameError) -> Vec<Action> {
        self.stats.bad_lines += 1;
        if self.stats.bad_lines == 1 {
            vec![Action::Diag(
                "codex wrote a line that is not a protocol frame",
            )]
        } else {
            Vec::new()
        }
    }

    fn on_frame(&mut self, frame: Frame, now: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        match frame {
            Frame::Response { id, result } => self.complete(id, Ok(result), now, &mut actions),
            Frame::Failure { id, code, message } => self.complete(
                id,
                Err(Fail {
                    code,
                    message,
                    forced: None,
                }),
                now,
                &mut actions,
            ),
            Frame::Notification { method, params } => {
                self.on_notification(&method, &params, now, &mut actions);
            }
            Frame::ServerRequest { id, method, params } => {
                self.on_server_request(&id, &method, &params, &mut actions);
            }
        }
        actions
    }

    /// Every request the CLI makes of us is declined. Approvals get the schema's own decline
    /// value, so the turn goes on without the action; everything else (user input, tool calls,
    /// token refresh, attestation, legacy approvals) gets a JSON-RPC error. Nothing is ever
    /// approved, and no token is ever handed over.
    fn on_server_request(
        &mut self,
        id: &Value,
        method: &str,
        _params: &Value,
        actions: &mut Vec<Action>,
    ) {
        self.stats.declined_server_requests += 1;
        let line = match method {
            "item/commandExecution/requestApproval" | "item/fileChange/requestApproval" => self
                .out
                .reply_result(id, serde_json::json!({"decision": "decline"})),
            "mcpServer/elicitation/request" => self
                .out
                .reply_result(id, serde_json::json!({"action": "decline"})),
            _ => self.out.reply_error(id, METHOD_NOT_FOUND),
        };
        actions.push(Action::Send(line));
    }

    fn count_unhandled(&mut self, method: &str) {
        let key = if self.stats.unhandled.contains_key(method)
            || self.stats.unhandled.len() < MAX_UNHANDLED_KEYS
        {
            method.to_owned()
        } else {
            "(other)".to_owned()
        };
        *self.stats.unhandled.entry(key).or_insert(0) += 1;
    }

    fn on_notification(
        &mut self,
        method: &str,
        params: &Value,
        now: u64,
        actions: &mut Vec<Action>,
    ) {
        let turn_of = match method {
            "turn/started" | "turn/completed" => str_at(params, &["turn", "id"]),
            "item/agentMessage/delta" | "thread/tokenUsage/updated" | "error" => {
                str_at(params, &["turnId"])
            }
            _ => {
                self.count_unhandled(method);
                return;
            }
        };
        let Some(run) = self.run.as_mut() else {
            self.stats.other_run += 1;
            return;
        };
        let same_thread = str_at(params, &["threadId"]).is_some()
            && str_at(params, &["threadId"]) == run.thread_id.as_deref();
        let same_turn = match (&run.turn_id, turn_of) {
            (Some(mine), Some(theirs)) => mine == theirs,
            (None, Some(_)) => true,
            (_, None) => false,
        };
        if !same_thread || !same_turn {
            self.stats.other_run += 1;
            return;
        }
        if run.turn_id.is_none() {
            run.turn_id = turn_of.map(str::to_owned);
        }
        if !run.started {
            run.started = true;
            actions.push(Action::Emit(ProviderEvent::Started {
                run_id: run.run_id.clone(),
                at_ms: now,
            }));
        }
        match method {
            "item/agentMessage/delta" => {
                if let Some(text) = str_at(params, &["delta"]) {
                    for chunk in chunks(text, MAX_DELTA_CHUNK) {
                        actions.push(Action::Emit(ProviderEvent::Delta {
                            run_id: run.run_id.clone(),
                            at_ms: now,
                            text: chunk.to_owned(),
                        }));
                    }
                }
            }
            "thread/tokenUsage/updated" => {
                let input =
                    at(params, &["tokenUsage", "total", "inputTokens"]).and_then(Value::as_u64);
                let output =
                    at(params, &["tokenUsage", "total", "outputTokens"]).and_then(Value::as_u64);
                if let (Some(i), Some(o)) = (input, output) {
                    run.usage_total = Some((i, o));
                }
            }
            "error" => {
                // `willRetry` true means the CLI is still trying; only a final error counts.
                if at(params, &["willRetry"]).and_then(Value::as_bool) == Some(false) {
                    run.last_error = Some(
                        at(params, &["error", "codexErrorInfo"])
                            .map_or(ProviderErrorKind::Unknown, classify::codex_error_info),
                    );
                }
            }
            "turn/completed" => self.finish_turn(params, now, actions),
            _ => {}
        }
        // `turn/started` (and any first sight of the turn id) may release a waiting interrupt.
        self.send_interrupt_if_ready(now, actions);
    }

    fn finish_turn(&mut self, params: &Value, now: u64, actions: &mut Vec<Action>) {
        let status = str_at(params, &["turn", "status"]);
        if !matches!(status, Some("completed" | "interrupted" | "failed")) {
            // `inProgress` here, or a status this schema does not have: not a terminal event.
            self.stats.bad_lines += 1;
            return;
        }
        let Some(run) = self.run.take() else {
            return;
        };
        let run_id = run.run_id.clone();
        if status == Some("failed") {
            let kind = at(params, &["turn", "error", "codexErrorInfo"])
                .map(classify::codex_error_info)
                .filter(|k| *k != ProviderErrorKind::Unknown)
                .or(run.last_error)
                .unwrap_or(ProviderErrorKind::Unknown);
            actions.push(Action::Emit(failed(&run_id, now, kind)));
            return;
        }
        if status == Some("interrupted") && !run.interrupt_requested {
            // The CLI stopped a turn nobody asked it to stop: not a completion, not our interrupt.
            actions.push(Action::Emit(failed(
                &run_id,
                now,
                ProviderErrorKind::Unknown,
            )));
            return;
        }
        let (input, output) = match (&run.thread_id, run.usage_total) {
            (Some(thread), Some(total)) => match self.baselines.get(thread) {
                Some(base) => (total.0.checked_sub(base.0), total.1.checked_sub(base.1)),
                None => (None, None),
            },
            _ => (None, None),
        };
        if let (Some(thread), Some(total)) = (&run.thread_id, run.usage_total) {
            if self.baselines.len() >= MAX_BASELINES && !self.baselines.contains_key(thread) {
                self.baselines.clear();
            }
            self.baselines.insert(thread.clone(), total);
        }
        actions.push(Action::Emit(ProviderEvent::Usage {
            run_id: run_id.clone(),
            at_ms: now,
            input,
            output,
            source: if input.is_some() && output.is_some() {
                UsageSource::Provider
            } else {
                UsageSource::Unknown
            },
        }));
        actions.push(Action::Emit(if status == Some("interrupted") {
            ProviderEvent::Interrupted { run_id, at_ms: now }
        } else {
            ProviderEvent::Completed { run_id, at_ms: now }
        }));
    }

    // ---- replies to our requests --------------------------------------------------------

    fn complete(
        &mut self,
        id: u64,
        outcome: Result<Value, Fail>,
        now: u64,
        actions: &mut Vec<Action>,
    ) {
        let Some(pending) = self.pending.remove(&id) else {
            self.stats.unmatched_replies += 1;
            return;
        };
        match pending.kind {
            Kind::Initialize => match outcome {
                Ok(_) => {
                    if let Ok(line) = self.out.notify("initialized") {
                        actions.push(Action::Send(line));
                    }
                    self.request(
                        actions,
                        "modelProvider/capabilities/read",
                        requests::capabilities_read(),
                        Kind::Capabilities,
                        now,
                        REQUEST_TIMEOUT_MS,
                    );
                    self.phase = Phase::Ready;
                    let queued: Vec<HostCommand> = self.queue.drain(..).collect();
                    for command in queued {
                        self.dispatch(command, now, actions);
                    }
                }
                Err(fail) => {
                    let kind = fail.forced.unwrap_or(ProviderErrorKind::Unknown);
                    self.go_dead(kind, now, actions);
                }
            },
            Kind::Capabilities => {
                self.flags = outcome.ok().and_then(|result| {
                    Some(ProviderFlags {
                        image_generation: at(&result, &["imageGeneration"])?.as_bool()?,
                        web_search: at(&result, &["webSearch"])?.as_bool()?,
                    })
                });
            }
            Kind::Account { request_id } => self.account_reply(request_id, outcome, now, actions),
            Kind::Quota => {
                self.quota = outcome.ok().map(|result| parse_quota(&result));
            }
            Kind::Models {
                request_id,
                models,
                pages,
            } => self.models_reply(request_id, models, pages, outcome, now, actions),
            Kind::ThreadStart { run_id } => {
                self.thread_reply(&run_id, false, outcome, now, actions)
            }
            Kind::ThreadResume { run_id } => {
                self.thread_reply(&run_id, true, outcome, now, actions)
            }
            Kind::TurnStart { run_id } => self.turn_start_reply(&run_id, outcome, now, actions),
            Kind::Interrupt { run_id } => {
                if outcome.is_err() {
                    self.unsupported_interrupt(&run_id, now, actions);
                }
            }
        }
    }

    fn account_reply(
        &mut self,
        request_id: String,
        outcome: Result<Value, Fail>,
        now: u64,
        actions: &mut Vec<Action>,
    ) {
        let (login, error) = match outcome {
            Ok(result) => {
                let account = result.get("account");
                let requires = result.get("requiresOpenaiAuth").and_then(Value::as_bool);
                let login = match (account, requires) {
                    (Some(a), _) if a.is_object() => LoginState::LoggedIn,
                    (Some(Value::Null), Some(true)) => LoginState::LoggedOut,
                    // No account and no sign-in required (another provider setup), or a reply
                    // this schema does not describe: not "signed in", not "signed out".
                    _ => LoginState::Unknown,
                };
                (login, None)
            }
            Err(fail) => {
                let kind = fail.kind();
                let login = if kind == ProviderErrorKind::AuthRequired {
                    LoginState::LoggedOut
                } else {
                    LoginState::Unknown
                };
                (login, Some(kind))
            }
        };
        actions.push(Action::Emit(ProviderEvent::AccountStatus {
            request_id,
            at_ms: now,
            support: Support::Supported,
            login,
            error,
        }));
        if login == LoginState::LoggedIn {
            // Group (1) of the quota reads only: the usage windows. Not the reset-credit or
            // add-credit methods (plan 4.2), which are denied by the allowlist.
            self.request(
                actions,
                "account/rateLimits/read",
                requests::rate_limits_read(),
                Kind::Quota,
                now,
                REQUEST_TIMEOUT_MS,
            );
        }
    }

    fn models_reply(
        &mut self,
        request_id: String,
        mut models: Vec<ModelInfo>,
        pages: u8,
        outcome: Result<Value, Fail>,
        now: u64,
        actions: &mut Vec<Action>,
    ) {
        let result = match outcome {
            Ok(result) => result,
            Err(fail) => {
                actions.push(Action::Emit(ProviderEvent::ModelList {
                    request_id,
                    at_ms: now,
                    support: Support::Supported,
                    source: None,
                    fetched_at_ms: None,
                    models: Vec::new(),
                    error: Some(fail.kind()),
                }));
                return;
            }
        };
        if let Some(data) = result.get("data").and_then(Value::as_array) {
            for entry in data {
                if models.len() >= MAX_MODELS {
                    break;
                }
                if entry.get("hidden").and_then(Value::as_bool) == Some(true) {
                    continue;
                }
                let Some(id) = str_at(entry, &["model"]).or_else(|| str_at(entry, &["id"])) else {
                    continue;
                };
                models.push(ModelInfo {
                    id: id.to_owned(),
                    label: str_at(entry, &["displayName"]).map(str::to_owned),
                    // The catalog does not say what this account may use (P03: 9 entries while
                    // logged out). Said out loud, not left blank.
                    entitlement: Some("unknown".to_owned()),
                    cost_note: None,
                });
            }
        }
        let cursor = str_at(&result, &["nextCursor"]).filter(|c| !c.is_empty());
        if let Some(cursor) = cursor
            && pages < MAX_MODEL_PAGES
            && models.len() < MAX_MODELS
        {
            let sent = self.request(
                actions,
                "model/list",
                requests::model_list(Some(cursor)),
                Kind::Models {
                    request_id: request_id.clone(),
                    models: std::mem::take(&mut models),
                    pages: pages + 1,
                },
                now,
                REQUEST_TIMEOUT_MS,
            );
            if sent {
                return;
            }
        }
        actions.push(Action::Emit(ProviderEvent::ModelList {
            request_id,
            at_ms: now,
            support: Support::Supported,
            source: Some("codex app-server model/list".to_owned()),
            fetched_at_ms: Some(now),
            models,
            error: None,
        }));
    }

    fn thread_reply(
        &mut self,
        run_id: &str,
        resuming: bool,
        outcome: Result<Value, Fail>,
        now: u64,
        actions: &mut Vec<Action>,
    ) {
        if self.run.as_ref().is_none_or(|r| r.run_id != run_id) {
            return;
        }
        let thread_id = match &outcome {
            Ok(result) => str_at(result, &["thread", "id"]).map(str::to_owned),
            Err(_) => None,
        };
        let Some(thread_id) = thread_id else {
            let kind = match outcome {
                Err(fail) if resuming => fail.resume_kind(),
                Err(fail) => fail.kind(),
                // A reply without a thread id: the shape is not the schema's.
                Ok(_) => ProviderErrorKind::Unknown,
            };
            self.run = None;
            actions.push(Action::Emit(failed(run_id, now, kind)));
            return;
        };
        if !resuming {
            // A thread this process just created has used nothing yet (assumption, Unknown).
            if self.baselines.len() >= MAX_BASELINES {
                self.baselines.clear();
            }
            self.baselines.insert(thread_id.clone(), (0, 0));
        }
        let (text, model) = match self.run.as_mut() {
            Some(run) => {
                run.thread_id = Some(thread_id.clone());
                (run.text.clone(), run.model.clone())
            }
            None => return,
        };
        actions.push(Action::Emit(ProviderEvent::SessionBound {
            run_id: run_id.to_owned(),
            at_ms: now,
            native_session: thread_id.clone(),
        }));
        let sent = self.request(
            actions,
            "turn/start",
            requests::turn_start(&thread_id, &text, model.as_deref()),
            Kind::TurnStart {
                run_id: run_id.to_owned(),
            },
            now,
            THREAD_TIMEOUT_MS,
        );
        if !sent {
            self.run = None;
            actions.push(Action::Emit(failed(
                run_id,
                now,
                ProviderErrorKind::Unknown,
            )));
        }
    }

    fn turn_start_reply(
        &mut self,
        run_id: &str,
        outcome: Result<Value, Fail>,
        now: u64,
        actions: &mut Vec<Action>,
    ) {
        if self.run.as_ref().is_none_or(|r| r.run_id != run_id) {
            return;
        }
        match outcome {
            Err(fail) => {
                self.run = None;
                actions.push(Action::Emit(failed(run_id, now, fail.kind())));
            }
            Ok(result) => {
                let Some(turn_id) = str_at(&result, &["turn", "id"]).map(str::to_owned) else {
                    self.run = None;
                    actions.push(Action::Emit(failed(
                        run_id,
                        now,
                        ProviderErrorKind::Unknown,
                    )));
                    return;
                };
                if let Some(run) = self.run.as_mut() {
                    if run.turn_id.is_none() {
                        run.turn_id = Some(turn_id);
                    }
                    if !run.started {
                        run.started = true;
                        actions.push(Action::Emit(ProviderEvent::Started {
                            run_id: run.run_id.clone(),
                            at_ms: now,
                        }));
                    }
                }
                self.send_interrupt_if_ready(now, actions);
            }
        }
    }

    // ---- time, end of input -------------------------------------------------------------

    /// Fails the requests whose deadline has passed.
    pub fn poll(&mut self, now: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        let due: Vec<u64> = self
            .pending
            .iter()
            .filter(|(_, p)| p.deadline <= now)
            .map(|(id, _)| *id)
            .collect();
        for id in due {
            self.complete(
                id,
                Err(Fail::forced(ProviderErrorKind::Unknown)),
                now,
                &mut actions,
            );
        }
        actions
    }

    /// The CLI's stdout ended: it is gone.
    pub fn on_eof(&mut self, now: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        if self.closing {
            return actions;
        }
        self.go_dead(ProviderErrorKind::CliExited, now, &mut actions);
        actions
    }

    fn go_dead(&mut self, kind: ProviderErrorKind, now: u64, actions: &mut Vec<Action>) {
        self.phase = Phase::Dead(kind);
        let ids: Vec<u64> = self.pending.keys().copied().collect();
        for id in ids {
            self.complete(id, Err(Fail::forced(kind)), now, actions);
        }
        if let Some(run) = self.run.take() {
            actions.push(Action::Emit(failed(&run.run_id, now, kind)));
        }
        let queued: Vec<HostCommand> = self.queue.drain(..).collect();
        for command in queued {
            self.refuse(command, now, kind, actions);
        }
    }
}

fn parse_quota(result: &Value) -> Quota {
    let window = |w: Option<&Value>| {
        let w = w?.as_object()?;
        Some(QuotaWindow {
            used_percent: w.get("usedPercent").and_then(Value::as_i64),
            window_mins: w.get("windowDurationMins").and_then(Value::as_i64),
            resets_at: w.get("resetsAt").and_then(Value::as_i64),
        })
    };
    let snapshot = result.get("rateLimits");
    Quota {
        primary: window(snapshot.and_then(|s| s.get("primary"))),
        secondary: window(snapshot.and_then(|s| s.get("secondary"))),
    }
}

/// Splits `text` into pieces of at most `max` bytes, on character boundaries.
fn chunks(text: &str, max: usize) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let mut end = rest.len().min(max);
        while !rest.is_char_boundary(end) {
            end -= 1;
        }
        if end == 0 {
            // `max` smaller than one character: take the character whole.
            end = rest.chars().next().map_or(rest.len(), char::len_utf8);
        }
        let (head, tail) = rest.split_at(end);
        out.push(head);
        rest = tail;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_split_on_character_boundaries() {
        assert_eq!(chunks("", 4), Vec::<&str>::new());
        assert_eq!(chunks("abcdef", 4), vec!["abcd", "ef"]);
        // 'é' is two bytes: a cut at 3 would split the second one.
        assert_eq!(chunks("aéé", 3), vec!["aé", "é"]);
        assert_eq!(chunks("é", 1), vec!["é"]);
    }

    #[test]
    fn the_hello_claims_only_what_holds() {
        let h = hello();
        assert_eq!(h.provider, PROVIDER_NAME);
        assert_eq!(h.capabilities.steer, Support::Unsupported);
        assert_eq!(h.capabilities.queue, Support::Unsupported);
        assert_eq!(h.capabilities.attachments, Support::Unsupported);
        // Named in the schema, never seen working: unknown, not supported.
        assert_eq!(h.capabilities.interrupt, Support::Unknown);
        assert_eq!(h.capabilities.resume, Support::Unknown);
        assert_eq!(h.capabilities.usage, Support::Unknown);
    }
}
