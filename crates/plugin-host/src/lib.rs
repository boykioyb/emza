//! Spawn one provider process and adapt its SDK stdio stream to the application session port.

use emza_application::{
    attachments::{AttachmentRef, AttachmentSource},
    ports::{PortError, SessionCapabilities, Support},
    provider::{
        AccountReport, Login, ModelEntry, ModelReport, ProviderSession, SessionEvent, StartOptions,
        UsageSource,
    },
};
use emza_sdk::{
    ATTACHMENT_READ_MAX_BYTES, AttachmentInfo, Hello, HostCommand, ProviderEvent, encode_bytes,
};
use nix::{
    sys::signal::{Signal, killpg},
    unistd::Pid,
};
use std::{
    collections::VecDeque,
    ffi::OsString,
    fmt, io,
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender},
    },
    time::{Duration, Instant},
};

pub mod env;
pub mod package;
mod stdio;
use stdio::{Frame, WriteRequest};

pub use emza_sdk::SDK_PROTOCOL_VERSION;

const MAX_LINE_BYTES: usize = 64 * 1024;
const QUEUE_LINES: usize = 64;
/// Most bytes of a provider's stderr kept (the last ones); older bytes are dropped as new ones
/// arrive, so a provider that writes without end costs no memory.
pub const STDERR_CAP_BYTES: usize = 4096;
/// Longest native session handle the host keeps; a longer one is not a session id.
const NATIVE_SESSION_MAX_BYTES: usize = 1024;
/// A provider that has just asked for bytes of a file asks for the next chunk a moment later. The
/// daemon polls the provider with a zero wait every 10 ms, so serving one read per poll would move
/// 32 KiB every 10 ms (a 20 MiB file in 6.4 s, ten of them in a minute). After a read the host
/// therefore keeps listening for this long, and a streak of reads is served in one call to `next`,
/// at most for [`READ_BATCH_MAX`] before the daemon gets its turn back.
const READ_FOLLOW_UP: Duration = Duration::from_millis(20);
const READ_BATCH_MAX: Duration = Duration::from_millis(250);

/// Reads exactly up to the requested end when the source gives a short answer. `AttachmentSource`
/// is allowed to return fewer bytes than `max`; callers that pipeline fixed-offset chunk requests
/// still need contiguous full chunks (except at the file's declared end).
fn read_attachment_bytes(
    source: &Arc<dyn AttachmentSource>,
    file: &AttachmentRef,
    offset: u64,
    max: usize,
) -> Option<Vec<u8>> {
    let end = file.size.min(offset.saturating_add(max as u64));
    if offset >= file.size || end <= offset {
        return Some(Vec::new());
    }
    let wanted = (end - offset) as usize;
    let mut bytes = Vec::with_capacity(wanted);
    while bytes.len() < wanted {
        let at = offset.saturating_add(bytes.len() as u64);
        let chunk = source.read(file, at, wanted - bytes.len()).ok()?;
        if chunk.is_empty() {
            break;
        }
        if chunk.len() > wanted - bytes.len() {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    Some(bytes)
}

fn application_support(support: emza_sdk::Support) -> Support {
    match support {
        emza_sdk::Support::Supported => Support::Supported,
        emza_sdk::Support::Unsupported => Support::Unsupported,
        emza_sdk::Support::Unknown => Support::Unknown,
    }
}

/// Start an explicitly selected provider. The caller supplies only non-secret allowlisted env.
#[derive(Clone)]
pub struct SpawnSpec {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
    /// The data directory profile directories must live under. Required when `account_env` is
    /// not empty.
    pub data_root: Option<PathBuf>,
    /// Per-account injection (ADR-0031): `(name, profile directory)`. Names must be on
    /// [`env::INJECTABLE_ENV`]; each directory must pass [`env::checked_profile_dir`] under
    /// `data_root`. The only way a name outside [`env::ALLOWED_ENV`] reaches a provider.
    pub account_env: Vec<(String, PathBuf)>,
    /// Takes the provider's stderr (at most [`STDERR_CAP_BYTES`], the last ones) and is the only
    /// way to read it: [`PluginHost::stderr_tail`] returns what this function made of it. Pass
    /// the shared redactor (`emza_telemetry::redact_text`). `None` throws stderr away, as before.
    pub stderr_redactor: Option<fn(&str) -> String>,
    pub hello_timeout: Duration,
    /// Maximum wait for a command write or between valid updates of an active run.
    pub idle_timeout: Duration,
}

impl fmt::Debug for SpawnSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SpawnSpec")
            .field(
                "account_env_names",
                &self.account_env.iter().map(|(n, _)| n).collect::<Vec<_>>(),
            )
            .field("hello_timeout", &self.hello_timeout)
            .field("idle_timeout", &self.idle_timeout)
            .finish_non_exhaustive()
    }
}

impl SpawnSpec {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            env: Vec::new(),
            data_root: None,
            account_env: Vec::new(),
            stderr_redactor: None,
            hello_timeout: Duration::from_secs(5),
            idle_timeout: Duration::from_secs(30),
        }
    }
}

#[derive(Debug)]
pub enum HostError {
    Spawn(io::Error),
    /// The environment asked for was refused before anything was started ([`env::EnvError`]).
    Env(env::EnvError),
    Handshake(&'static str),
    VersionMismatch {
        host: u32,
        provider: u32,
    },
}

impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spawn(e) => write!(f, "cannot spawn provider: {e}"),
            Self::Env(e) => write!(f, "provider environment refused: {e}"),
            Self::Handshake(reason) => write!(f, "provider handshake failed: {reason}"),
            Self::VersionMismatch { host, provider } => {
                write!(f, "sdk version mismatch: host {host}, provider {provider}")
            }
        }
    }
}

impl std::error::Error for HostError {}

struct ActiveRun {
    id: String,
    last_activity: Instant,
    /// The files of the message and where their bytes come from (contract 12): the only files
    /// the provider may ask for.
    attachments: Vec<AttachmentRef>,
    source: Option<Arc<dyn AttachmentSource>>,
}

struct Process {
    child: Child,
    frames: Receiver<Frame>,
    commands: SyncSender<WriteRequest>,
}

impl Drop for Process {
    fn drop(&mut self) {
        // The provider leads its own process group (`process_group(0)` at spawn), so SIGKILL on the
        // group also reaches descendants that inherited it (T05-F01). Done before `wait`: while the
        // leader is unreaped its pgid cannot be reused. A descendant that calls `setsid`/`setpgid`
        // leaves the group and is out of reach without an OS sandbox (P08), which is not claimed.
        if let Ok(pgid) = i32::try_from(self.child.id()) {
            let _ = killpg(Pid::from_raw(pgid), Signal::SIGKILL);
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        // The channels then close and release workers waiting on channel I/O. Joining a worker
        // here could block if a descendant still holds the provider's pipe.
    }
}

/// The last bytes of a provider's stderr, and what may be done with them.
struct StderrTail {
    bytes: Arc<Mutex<VecDeque<u8>>>,
    redact: fn(&str) -> String,
}

pub struct PluginHost {
    process: Option<Process>,
    stderr: Option<StderrTail>,
    hello: Hello,
    idle_timeout: Duration,
    run: Option<ActiveRun>,
    /// Counter for the ids of account and model requests.
    requests: u64,
}

impl fmt::Debug for PluginHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PluginHost")
            .field("active", &self.run.is_some())
            .finish_non_exhaustive()
    }
}

impl PluginHost {
    /// Spawn and check the first frame against the SDK version. Failure reaps the child.
    pub fn spawn(spec: &SpawnSpec) -> Result<Self, HostError> {
        if !spec.program.is_absolute() {
            return Err(HostError::Handshake(
                "provider executable must be an absolute path",
            ));
        }
        // Nothing that looks like a secret or a proxy is passed on, whoever put it in `env`; the
        // per-account names are checked (list, uniqueness, directory) before anything starts.
        if spec
            .env
            .iter()
            .any(|(name, _)| name.to_str().is_none_or(env::is_forbidden))
        {
            return Err(HostError::Env(env::EnvError::ForbiddenName));
        }
        let injected = env::account_env(spec.data_root.as_deref(), &spec.account_env)
            .map_err(HostError::Env)?;
        if injected
            .iter()
            .any(|(name, _)| spec.env.iter().any(|(own, _)| own == name))
        {
            return Err(HostError::Env(env::EnvError::DuplicateName));
        }
        let mut child = Command::new(&spec.program)
            .args(&spec.args)
            .env_clear()
            .envs(spec.env.iter().map(|(name, value)| (name, value)))
            .envs(injected.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(if spec.stderr_redactor.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .process_group(0)
            .spawn()
            .map_err(HostError::Spawn)?;
        let stderr = match (spec.stderr_redactor, child.stderr.take()) {
            (Some(redact), Some(pipe)) => {
                let bytes = Arc::new(Mutex::new(VecDeque::new()));
                stdio::spawn_stderr(pipe, Arc::clone(&bytes)).map_err(HostError::Spawn)?;
                Some(StderrTail { bytes, redact })
            }
            _ => None,
        };
        let (frame_tx, frames) = mpsc::sync_channel(QUEUE_LINES);
        let (commands, command_rx) = mpsc::sync_channel(1);
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let process = Process {
            child,
            frames,
            commands,
        };
        let (Some(stdin), Some(stdout)) = (stdin, stdout) else {
            return Err(HostError::Handshake("missing stdio pipes"));
        };
        stdio::spawn_reader(stdout, frame_tx).map_err(HostError::Spawn)?;
        stdio::spawn_writer(stdin, command_rx).map_err(HostError::Spawn)?;

        let first = process.frames.recv_timeout(spec.hello_timeout);
        let Ok(Frame::Text(text)) = first else {
            return Err(HostError::Handshake("missing hello or invalid frame"));
        };
        let hello: Hello =
            serde_json::from_str(&text).map_err(|_| HostError::Handshake("invalid hello"))?;
        if hello.sdk != SDK_PROTOCOL_VERSION {
            return Err(HostError::VersionMismatch {
                host: SDK_PROTOCOL_VERSION,
                provider: hello.sdk,
            });
        }
        Ok(Self {
            process: Some(process),
            stderr,
            hello,
            idle_timeout: spec.idle_timeout,
            run: None,
            requests: 0,
        })
    }

    /// Decoded SDK handshake for diagnostics. Treat all provider strings as untrusted.
    pub fn hello(&self) -> &Hello {
        &self.hello
    }

    /// The last [`STDERR_CAP_BYTES`] of the provider's stderr, after the redactor the spawn was
    /// given. `None` when the spawn gave none (stderr was thrown away). Raw stderr is never
    /// returned and never written to a log by this crate. Still treat the text as untrusted.
    pub fn stderr_tail(&self) -> Option<String> {
        let tail = self.stderr.as_ref()?;
        let bytes: Vec<u8> = tail.bytes.lock().ok()?.iter().copied().collect();
        Some((tail.redact)(&String::from_utf8_lossy(&bytes)))
    }

    /// PID of the tracked provider child. Its liveness is observed when reading updates.
    pub fn child_id(&self) -> Option<u32> {
        self.process.as_ref().map(|process| process.child.id())
    }

    /// Advance the mock clock. The caller selects the provider and clock mode.
    pub fn tick(&mut self, ms: u64) -> Result<(), PortError> {
        self.send(&HostCommand::Tick { ms })
    }

    fn send(&mut self, command: &HostCommand) -> Result<(), PortError> {
        let process = self.process.as_ref().ok_or_else(exited)?;
        let mut frame = serde_json::to_vec(command)
            .map_err(|_| error("invalid_input", "cannot encode provider command", false))?;
        if frame.len() >= MAX_LINE_BYTES {
            return Err(error(
                "invalid_input",
                "provider command is too large",
                false,
            ));
        }
        frame.push(b'\n');

        let (ack, response) = mpsc::sync_channel(1);
        let result = if process
            .commands
            .try_send(WriteRequest { frame, ack })
            .is_err()
        {
            Err(exited())
        } else {
            match response.recv_timeout(self.idle_timeout) {
                Ok(Ok(())) => Ok(()),
                Ok(Err(())) | Err(RecvTimeoutError::Disconnected) => Err(exited()),
                Err(RecvTimeoutError::Timeout) => Err(timed_out()),
            }
        };
        if result.is_err() {
            self.process = None;
        }
        result
    }

    /// Answers one `read_attachment`: bytes of a file of this run's message (at most
    /// [`ATTACHMENT_READ_MAX_BYTES`]), or "unavailable" for anything else. A provider cannot read
    /// a file the message does not have, however it spells the id, and learns nothing about why
    /// a read failed.
    fn serve_read(&mut self, run_id: &str, request: ReadRequest) -> Result<(), PortError> {
        let answer = self
            .run
            .as_ref()
            .and_then(|run| {
                let file = run
                    .attachments
                    .iter()
                    .find(|a| a.id == request.attachment_id)?;
                let source = run.source.as_ref()?;
                let max = (request.len as usize).min(ATTACHMENT_READ_MAX_BYTES);
                read_attachment_bytes(source, file, request.offset, max)
            })
            .map_or_else(
                || HostCommand::AttachmentUnavailable {
                    run_id: run_id.to_owned(),
                    attachment_id: request.attachment_id.clone(),
                },
                |bytes| HostCommand::AttachmentData {
                    run_id: run_id.to_owned(),
                    attachment_id: request.attachment_id.clone(),
                    offset: request.offset,
                    data: encode_bytes(&bytes),
                },
            );
        self.send(&answer)
    }

    /// The one place a run is started: sends `start` and, only once it was written, records the
    /// run. `attachments` non-empty means the provider is told about them and may read them.
    fn begin(
        &mut self,
        run_id: &str,
        text: &str,
        attachments: &[AttachmentRef],
        source: Option<Arc<dyn AttachmentSource>>,
        options: &StartOptions,
    ) -> Result<(), PortError> {
        if self.run.is_some() {
            return Err(error(
                "invalid_state",
                "a provider run is already active",
                false,
            ));
        }
        if !attachments.is_empty()
            && self.hello.capabilities.attachments == emza_sdk::Support::Unsupported
        {
            return Err(error(
                "attachments_unsupported",
                "the provider cannot take attachments",
                false,
            ));
        }
        if run_id.is_empty() {
            return Err(error("invalid_input", "invalid provider run id", false));
        }
        self.send(&HostCommand::Start {
            run_id: run_id.to_owned(),
            text: text.to_owned(),
            attachments: attachments
                .iter()
                .map(|a| AttachmentInfo {
                    attachment_id: a.id.clone(),
                    name: a.name.clone(),
                    size: a.size,
                    media_type: a.media_type.clone(),
                    sha256: a.sha256.clone(),
                })
                .collect(),
            model: options.model.clone(),
            resume: options.resume.clone(),
        })?;
        self.run = Some(ActiveRun {
            id: run_id.to_owned(),
            last_activity: Instant::now(),
            attachments: attachments.to_vec(),
            source,
        });
        Ok(())
    }

    /// Sends one request line and waits at most `wait` for the answer `pick` recognises by its
    /// request id. Only between runs. Other lines are dropped while waiting: between runs a
    /// provider has nothing else to say. A late answer is dropped the same way by the next call.
    fn request<T>(
        &mut self,
        wait: Duration,
        make: impl FnOnce(String) -> HostCommand,
        pick: impl Fn(ProviderEvent, &str) -> Option<T>,
    ) -> Result<T, PortError> {
        if self.run.is_some() {
            return Err(error(
                "invalid_state",
                "a provider run is already active",
                false,
            ));
        }
        self.requests += 1;
        let id = format!("q-{}", self.requests);
        self.send(&make(id.clone()))?;
        let deadline = Instant::now() + wait;
        loop {
            let Some(process) = self.process.as_ref() else {
                return Err(exited());
            };
            match process
                .frames
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            {
                Ok(Frame::Text(text)) => {
                    if let Some(answer) = serde_json::from_str::<ProviderEvent>(&text)
                        .ok()
                        .and_then(|event| pick(event, &id))
                    {
                        return Ok(answer);
                    }
                    if Instant::now() >= deadline {
                        return Err(timed_out());
                    }
                }
                Ok(Frame::Invalid) => {
                    self.process = None;
                    return Err(error(
                        "provider_failed",
                        "provider sent an invalid frame",
                        false,
                    ));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.process = None;
                    return Err(exited());
                }
                Err(RecvTimeoutError::Timeout) => return Err(timed_out()),
            }
        }
    }

    fn fail(&mut self, err: PortError) -> SessionEvent {
        self.process = None;
        self.run = None;
        SessionEvent::Failed(err)
    }
}

impl ProviderSession for PluginHost {
    fn capabilities(&self) -> SessionCapabilities {
        let c = &self.hello.capabilities;
        SessionCapabilities {
            interrupt: application_support(c.interrupt),
            steer: application_support(c.steer),
            queue: application_support(c.queue),
            resume: application_support(c.resume),
            attachments: application_support(c.attachments),
        }
    }

    fn start(&mut self, run_id: &str, text: &str) -> Result<(), PortError> {
        if self.run.is_some() {
            return Err(error(
                "invalid_state",
                "a provider run is already active",
                false,
            ));
        }
        if run_id.is_empty() || run_id.len().saturating_add(text.len()) >= MAX_LINE_BYTES {
            return Err(error(
                "invalid_input",
                "invalid provider run id or input size",
                false,
            ));
        }
        self.begin(run_id, text, &[], None, &StartOptions::default())
    }

    fn start_with_attachments(
        &mut self,
        run_id: &str,
        text: &str,
        attachments: &[AttachmentRef],
        source: Arc<dyn AttachmentSource>,
    ) -> Result<(), PortError> {
        if attachments.is_empty() {
            return self.start(run_id, text);
        }
        self.begin(
            run_id,
            text,
            attachments,
            Some(source),
            &StartOptions::default(),
        )
    }

    fn start_with_options(
        &mut self,
        run_id: &str,
        text: &str,
        options: &StartOptions,
        attachments: &[AttachmentRef],
        source: Arc<dyn AttachmentSource>,
    ) -> Result<(), PortError> {
        if options.is_empty() {
            return self.start_with_attachments(run_id, text, attachments, source);
        }
        // A provider that says it cannot resume is not sent a handle to resume: the answer would
        // be a run that silently starts a new session.
        if options.resume.is_some()
            && self.hello.capabilities.resume == emza_sdk::Support::Unsupported
        {
            return Err(error(
                "resume_unsupported",
                "the provider cannot resume a session",
                false,
            ));
        }
        let source = (!attachments.is_empty()).then_some(source);
        self.begin(run_id, text, attachments, source, options)
    }

    fn read_account(&mut self, wait: Duration) -> Result<AccountReport, PortError> {
        self.request(
            wait,
            |request_id| HostCommand::ReadAccount { request_id },
            |event, id| match event {
                ProviderEvent::AccountStatus {
                    request_id,
                    support,
                    login,
                    error,
                    ..
                } if request_id == id => Some(AccountReport {
                    support: application_support(support),
                    login: match login {
                        emza_sdk::LoginState::LoggedIn => Login::LoggedIn,
                        emza_sdk::LoginState::LoggedOut => Login::LoggedOut,
                        emza_sdk::LoginState::Unknown => Login::Unknown,
                    },
                    error: error.map(emza_sdk::ProviderErrorKind::code),
                }),
                _ => None,
            },
        )
    }

    fn list_models(&mut self, wait: Duration) -> Result<ModelReport, PortError> {
        self.request(
            wait,
            |request_id| HostCommand::ListModels { request_id },
            |event, id| match event {
                ProviderEvent::ModelList {
                    request_id,
                    support,
                    source,
                    fetched_at_ms,
                    models,
                    error,
                    ..
                } if request_id == id => Some(ModelReport {
                    support: application_support(support),
                    source,
                    fetched_at_ms,
                    models: models
                        .into_iter()
                        .map(|m| ModelEntry {
                            id: m.id,
                            label: m.label,
                            entitlement: m.entitlement,
                            cost_note: m.cost_note,
                        })
                        .collect(),
                    error: error.map(emza_sdk::ProviderErrorKind::code),
                }),
                _ => None,
            },
        )
    }

    /// Seen from the last read or write, not polled: a provider that died while idle is noticed by
    /// the next run it fails (`send` or `next` drops the process), so `provider=down` can lag by
    /// one run. Polling the child here would reap it, and the process-group kill in `Drop` relies
    /// on the leader staying unreaped (T05-F01).
    fn is_alive(&self) -> Option<bool> {
        Some(self.process.is_some())
    }

    fn interrupt(&mut self) -> Result<(), PortError> {
        let run_id = self
            .run
            .as_ref()
            .ok_or_else(|| error("invalid_state", "no active provider run", false))?
            .id
            .clone();
        self.send(&HostCommand::Interrupt { run_id })
    }

    fn next(&mut self, wait: Duration) -> Option<SessionEvent> {
        let started = Instant::now();
        // The moment `next` gives up when nothing arrives; serving reads moves it (see above).
        let mut deadline = started + wait;
        loop {
            let run = self.run.as_ref()?;
            let Some(process) = self.process.as_ref() else {
                return Some(self.fail(exited()));
            };
            let idle_left = self
                .idle_timeout
                .saturating_sub(run.last_activity.elapsed());
            match process.frames.recv_timeout(
                deadline
                    .saturating_duration_since(Instant::now())
                    .min(idle_left),
            ) {
                Ok(Frame::Text(text)) => {
                    if let Some(request) = read_request(&text, &run.id) {
                        // The provider wants bytes of one of the message's files: serve them and
                        // go on waiting for an event. A provider that is reading is working, so
                        // this counts as activity.
                        let run_id = run.id.clone();
                        if let Some(run) = &mut self.run {
                            run.last_activity = Instant::now();
                        }
                        if let Err(failure) = self.serve_read(&run_id, request) {
                            return Some(self.fail(failure));
                        }
                        deadline = deadline
                            .max(Instant::now() + READ_FOLLOW_UP)
                            .min(started + wait.max(READ_BATCH_MAX));
                        continue;
                    }
                    if let Some(event) = decode_event(&text, &run.id) {
                        if matches!(
                            event,
                            SessionEvent::Completed
                                | SessionEvent::Failed(_)
                                | SessionEvent::Interrupted
                        ) {
                            self.run = None;
                        } else if let Some(run) = &mut self.run {
                            run.last_activity = Instant::now();
                        }
                        return Some(event);
                    }
                    // Invalid or out-of-run output cannot extend the idle deadline.
                    if run.last_activity.elapsed() >= self.idle_timeout {
                        return Some(self.fail(timed_out()));
                    }
                    if Instant::now() >= deadline {
                        return None;
                    }
                }
                Ok(Frame::Invalid) => {
                    return Some(self.fail(error(
                        "provider_failed",
                        "provider sent an invalid frame",
                        false,
                    )));
                }
                Err(RecvTimeoutError::Disconnected) => return Some(self.fail(exited())),
                Err(RecvTimeoutError::Timeout) => {
                    return (run.last_activity.elapsed() >= self.idle_timeout)
                        .then(|| self.fail(timed_out()));
                }
            }
        }
    }
}

fn error(code: &'static str, message: &str, retryable: bool) -> PortError {
    PortError {
        code,
        message: message.to_owned(),
        retryable,
    }
}

fn timed_out() -> PortError {
    error("timeout", "provider did not respond in time", true)
}

fn exited() -> PortError {
    error("provider_failed", "provider exited unexpectedly", true)
}

/// A provider's request for bytes of one attachment.
struct ReadRequest {
    attachment_id: String,
    offset: u64,
    len: u32,
}

/// `Some` for a `read_attachment` line of the active run; anything else (other runs, other types,
/// garbage) is left to [`decode_event`].
fn read_request(text: &str, active: &str) -> Option<ReadRequest> {
    match serde_json::from_str::<ProviderEvent>(text).ok()? {
        ProviderEvent::ReadAttachment {
            run_id,
            attachment_id,
            offset,
            len,
            ..
        } if run_id == active => Some(ReadRequest {
            attachment_id,
            offset,
            len,
        }),
        _ => None,
    }
}

fn decode_event(text: &str, active: &str) -> Option<SessionEvent> {
    let event = match serde_json::from_str::<ProviderEvent>(text).ok()? {
        ProviderEvent::Started { run_id, .. } if run_id == active => SessionEvent::Started,
        ProviderEvent::Delta { run_id, text, .. } if run_id == active => SessionEvent::Delta(text),
        ProviderEvent::ToolStarted { run_id, tool, .. } if run_id == active => {
            SessionEvent::ToolStarted { name: tool }
        }
        ProviderEvent::ToolFinished {
            run_id,
            tool,
            duration_ms,
            ok,
            ..
        } if run_id == active => SessionEvent::ToolFinished {
            name: tool,
            duration_ms,
            ok,
        },
        ProviderEvent::Usage {
            run_id,
            input,
            output,
            source,
            ..
        } if run_id == active => SessionEvent::Usage {
            input,
            output,
            source: match source {
                emza_sdk::UsageSource::Provider => UsageSource::Provider,
                emza_sdk::UsageSource::Estimate => UsageSource::Estimate,
                emza_sdk::UsageSource::Unknown => UsageSource::Unknown,
            },
        },
        ProviderEvent::Completed { run_id, .. } if run_id == active => SessionEvent::Completed,
        ProviderEvent::Failed {
            run_id,
            code,
            retryable,
            kind,
            ..
        } if run_id == active => {
            // Provider-supplied error strings can contain private paths or tokens: only the
            // typed kind (a fixed code and sentence) or one of two known codes get through.
            let err = match (kind, code.as_str()) {
                (Some(kind), _) => error(kind.code(), kind.message(), retryable),
                (None, "provider_quota") => {
                    error("provider_quota", "provider quota reached", retryable)
                }
                (None, _) => error("provider_failed", "provider reported a failure", retryable),
            };
            SessionEvent::Failed(err)
        }
        ProviderEvent::SessionBound {
            run_id,
            native_session,
            ..
        } if run_id == active && native_session.len() <= NATIVE_SESSION_MAX_BYTES => {
            SessionEvent::SessionBound { native_session }
        }
        ProviderEvent::Interrupted { run_id, .. } if run_id == active => SessionEvent::Interrupted,
        ProviderEvent::InterruptUnsupported { run_id, .. } if run_id == active => {
            SessionEvent::InterruptUnsupported
        }
        _ => return None,
    };
    Some(event)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_malformed_unknown_and_other_run_events() {
        for frame in [
            "{",
            r#"{"type":"future"}"#,
            r#"{"type":"completed","at_ms":1,"run_id":"other"}"#,
        ] {
            assert_eq!(decode_event(frame, "active"), None);
        }
    }

    #[test]
    fn provider_supplied_failure_text_is_not_forwarded() {
        let frame = r#"{"type":"failed","at_ms":1,"run_id":"active","code":"fixture-private-code","message":"fixture-private-message","retryable":true}"#;
        assert_eq!(
            decode_event(frame, "active"),
            Some(SessionEvent::Failed(error(
                "provider_failed",
                "provider reported a failure",
                true,
            ))),
        );
    }

    #[test]
    fn a_typed_failure_forwards_the_fixed_code_and_sentence_and_never_the_provider_text() {
        let frame = r#"{"type":"failed","at_ms":1,"run_id":"active","code":"x","message":"/Users/fixture/secret-path ANTHROPIC_API_KEY=sk-FAKE","retryable":false,"kind":"auth_required"}"#;
        assert_eq!(
            decode_event(frame, "active"),
            Some(SessionEvent::Failed(error(
                "auth_required",
                "the provider account needs to sign in",
                false,
            ))),
        );
    }

    #[test]
    fn a_session_binding_of_the_active_run_is_kept_and_an_oversized_one_is_not() {
        let line = |run: &str, id: &str| {
            format!(
                r#"{{"type":"session_bound","at_ms":1,"run_id":"{run}","native_session":"{id}"}}"#
            )
        };
        assert_eq!(
            decode_event(&line("active", "s-1"), "active"),
            Some(SessionEvent::SessionBound {
                native_session: "s-1".to_owned()
            })
        );
        assert_eq!(decode_event(&line("other", "s-1"), "active"), None);
        let long = "x".repeat(NATIVE_SESSION_MAX_BYTES + 1);
        assert_eq!(decode_event(&line("active", &long), "active"), None);
    }
}
