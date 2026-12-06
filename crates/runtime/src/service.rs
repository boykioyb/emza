use std::collections::VecDeque;
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::Duration;

use emza_application::attachments::{AttachmentRef, AttachmentSource};
use emza_application::ports::{
    PortError, SessionCapabilities, StoredAttachment, StoredEvent, Support, ThreadRepository,
};
use emza_application::provider::{ProviderSession, SessionEvent, StartOptions, UsageSource};
use emza_application::session::NewRunSnapshot;
use emza_domain::ids::{AttachmentId, RunId, ThreadId};
use emza_domain::run::{RunEvent, RunState};

/// Largest accepted message measured *after JSON string escaping* (what the provider host
/// actually frames). The host rejects a whole command line of 64 KiB, so 16 KiB stay free for the
/// command envelope and run id. Measuring raw bytes admitted texts the host then refused (T07-F01).
pub const MAX_TEXT_JSON_BYTES: usize = 48 * 1024;

/// Byte length `text` has inside a JSON string literal (without quotes), matching serde_json:
/// `"` `\\` and control characters are escaped, everything else is raw UTF-8.
pub fn json_escaped_len(text: &str) -> usize {
    text.chars()
        .map(|c| match c {
            '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
            c if (c as u32) < 0x20 => 6,
            c => c.len_utf8(),
        })
        .sum()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timestamp {
    pub at_ms: i64,
    pub occurred_at: String,
}

pub trait RunClock {
    /// Return the same UTC instant as epoch milliseconds and RFC 3339 with a Z suffix.
    fn now(&self) -> Timestamp;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOutput {
    Capabilities(SessionCapabilities),
    Started {
        thread: ThreadId,
    },
    Delta(String),
    ToolStarted {
        id: String,
        name: String,
    },
    ToolFinished {
        id: String,
        name: String,
        ok: bool,
        duration_ms: Option<u64>,
    },
    Usage {
        input: Option<u64>,
        output: Option<u64>,
        source: UsageSource,
    },
    Completed,
    Interrupted,
    Failed(PortError),
}

impl RunOutput {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Capabilities(_) => "provider.capabilities",
            Self::Started { .. } => "run.started",
            Self::Delta(_) => "message.delta",
            Self::ToolStarted { .. } => "tool.started",
            Self::ToolFinished { .. } => "tool.finished",
            Self::Usage { .. } => "usage",
            Self::Completed => "run.completed",
            Self::Interrupted => "run.interrupted",
            Self::Failed(_) => "run.failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunEnvelope {
    pub event_id: String,
    pub run: RunId,
    pub thread: ThreadId,
    pub seq: u64,
    pub timestamp: Timestamp,
    pub event: RunOutput,
}

/// The composition root injects the emza.v1 encoder. It must enforce the wire frame size
/// and map `Failed` to the protocol ErrorBody. Storage keeps the encoded envelope for replay.
pub trait RunEventEncoder {
    fn encode(&self, envelope: &RunEnvelope) -> Result<String, PortError>;
}

struct Queued {
    thread: ThreadId,
    run: RunId,
    text: String,
    /// The files of the message (contract 12): the provider is told about them at the start.
    attachments: Vec<AttachmentRef>,
    options: StartOptions,
    membership_id: Option<String>,
}

struct Active {
    thread: ThreadId,
    run: RunId,
    text: Option<String>,
    attachments: Vec<AttachmentRef>,
    options: StartOptions,
    membership_id: Option<String>,
    seq: u64,
    state: RunState,
    started: bool,
    interrupt: InterruptIntent,
    tool: Option<(String, String)>,
    capabilities: SessionCapabilities,
}

#[derive(PartialEq, Eq)]
enum InterruptIntent {
    Idle,
    Requested,
    Rejected,
}

struct EmptyAttachmentSource;

impl AttachmentSource for EmptyAttachmentSource {
    fn read(
        &self,
        _attachment: &AttachmentRef,
        _offset: u64,
        _max: usize,
    ) -> Result<Vec<u8>, PortError> {
        Err(error("E_NOT_FOUND", "attachment not found", false))
    }
}

struct Pending {
    envelope: RunEnvelope,
    state: RunState,
    appended: bool,
}

/// One provider session with one active run and a bounded FIFO. The daemon owns
/// this value independently of any subscriber. Drive it with `advance`.
pub struct RunService<R, P, C, E> {
    repository: R,
    provider: P,
    clock: C,
    encoder: E,
    capacity: NonZeroUsize,
    queued: VecDeque<Queued>,
    active: Option<Active>,
    pending: Option<Pending>,
    /// Where a provider reads the bytes of a message's files from (contract 12).
    attachment_source: Option<Arc<dyn AttachmentSource>>,
    /// A provider session binding not yet written by the composition root.
    session_binding: Option<(ThreadId, String, String)>,
    /// A binding the provider explicitly said no longer exists; the composition root deletes it.
    session_invalidation: Option<(ThreadId, String)>,
}

impl<R, P, C, E> std::fmt::Debug for RunService<R, P, C, E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RunService")
            .field("capacity", &self.capacity)
            .field("queued", &self.queued.len())
            .field("active", &self.active.as_ref().map(|active| &active.run))
            .finish_non_exhaustive()
    }
}

impl<R: ThreadRepository, P: ProviderSession, C: RunClock, E: RunEventEncoder>
    RunService<R, P, C, E>
{
    pub fn new(repository: R, provider: P, clock: C, encoder: E, capacity: NonZeroUsize) -> Self {
        Self {
            repository,
            provider,
            clock,
            encoder,
            capacity,
            queued: VecDeque::new(),
            active: None,
            pending: None,
            attachment_source: None,
            session_binding: None,
            session_invalidation: None,
        }
    }

    /// Where a provider reads the bytes of a message's files from. Without one, a run with
    /// attachments is refused rather than started with files nobody can read.
    pub fn set_attachment_source(&mut self, source: Arc<dyn AttachmentSource>) {
        self.attachment_source = Some(source);
    }

    pub fn repository(&self) -> &R {
        &self.repository
    }

    /// Access the persistence port for daemon-owned thread and message commands.
    pub fn repository_mut(&mut self) -> &mut R {
        &mut self.repository
    }

    /// The provider session, read only: the daemon asks it whether it is alive for `system.health`.
    pub fn provider(&self) -> &P {
        &self.provider
    }

    /// Runs the service holds right now: the queued ones plus the active one.
    pub fn queue_depth(&self) -> usize {
        self.queued.len() + usize::from(self.active.is_some())
    }

    /// Runs waiting for this session's one active slot.
    pub fn queued_depth(&self) -> usize {
        self.queued.len()
    }

    /// Whether this session has its one active run.
    pub fn has_active_run(&self) -> bool {
        self.active.is_some()
    }

    /// Most runs the service holds at once (the capacity it was built with).
    pub fn queue_capacity(&self) -> usize {
        self.capacity.get()
    }

    /// Takes a provider-native session binding observed since the last call. The composition root
    /// persists it; the runtime does not know memberships or the storage schema beyond runs.
    pub fn take_session_binding(&mut self) -> Option<(ThreadId, String, String)> {
        self.session_binding.take()
    }

    /// A native-session binding the provider explicitly rejected; take once and delete it.
    pub fn take_session_invalidation(&mut self) -> Option<(ThreadId, String)> {
        self.session_invalidation.take()
    }

    /// Fails the active run because of something the provider did that the service cannot take
    /// back: an event the run's state does not allow (`invalid_provider_event`), or one that could
    /// not be recorded (too large for a frame). The run ends in `Failed` with the same fixed
    /// sentences as any provider failure, and the next run is not touched: a daemon that exits on
    /// a provider's misbehaviour hands every client a restart for something one run did.
    ///
    /// An event that was already appended cannot be taken back, so that case (and no active run)
    /// returns `failure` unchanged for the caller to treat as a storage failure.
    pub fn fail_active(&mut self, failure: PortError) -> Result<Option<RunEnvelope>, PortError> {
        if self.active.is_none() || self.pending.as_ref().is_some_and(|p| p.appended) {
            return Err(failure);
        }
        self.pending = None;
        self.stage_failure(failure)?;
        self.flush()
    }

    /// Admit a run after the caller resolves the thread scope and allocates a durable run ID.
    /// Capacity includes the active run. A rejected request creates no storage row.
    pub fn start(&mut self, thread: ThreadId, run: RunId, text: String) -> Result<(), PortError> {
        self.start_with_attachments(thread, run, text, &[], 0)
            .map(|_| ())
    }

    /// [`RunService::start`] for a message with attachments (contract 12), which go onto the
    /// message together with the run, or not at all (`E_INVALID_ATTACHMENT`). `max_age_ms` is how
    /// old an unattached file may be. A provider that said it cannot take attachments refuses
    /// before anything is written (`attachments_unsupported`); one that never said is given them
    /// and may ignore them. Returns the attachments as attached.
    pub fn start_with_attachments(
        &mut self,
        thread: ThreadId,
        run: RunId,
        text: String,
        attachments: &[AttachmentId],
        max_age_ms: i64,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        self.start_with_attachments_and_snapshot(thread, run, text, attachments, max_age_ms, None)
    }

    /// [`RunService::start_with_attachments`] that also writes the immutable Leader snapshot in
    /// the same storage transaction (M3-T15). The snapshot is input to persistence only; the
    /// provider session pool of M3-T07 is what will execute it per account.
    pub fn start_with_attachments_and_snapshot(
        &mut self,
        thread: ThreadId,
        run: RunId,
        text: String,
        attachments: &[AttachmentId],
        max_age_ms: i64,
        snapshot: Option<&NewRunSnapshot>,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        self.start_with_snapshot_options(
            thread,
            run,
            text,
            attachments,
            max_age_ms,
            snapshot,
            StartOptions::default(),
        )
    }

    /// [`RunService::start_with_attachments_and_snapshot`] with the model/resume options selected
    /// for this run. They are part of admission, so a provider that cannot honor them fails this
    /// run instead of silently starting the wrong session.
    #[allow(clippy::too_many_arguments)]
    pub fn start_with_snapshot_options(
        &mut self,
        thread: ThreadId,
        run: RunId,
        text: String,
        attachments: &[AttachmentId],
        max_age_ms: i64,
        snapshot: Option<&NewRunSnapshot>,
        options: StartOptions,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        if text.trim().is_empty() {
            return Err(error("invalid_request", "message is empty", false));
        }
        if json_escaped_len(&text) > MAX_TEXT_JSON_BYTES {
            return Err(error(
                "invalid_request",
                "message is too large (limit 49152 bytes after encoding)",
                false,
            ));
        }
        if self.queued.len() + usize::from(self.active.is_some()) >= self.capacity.get() {
            return Err(error("queue_full", "run queue is full", true));
        }
        if !attachments.is_empty() {
            if self.provider.capabilities().attachments == Support::Unsupported {
                return Err(error(
                    "attachments_unsupported",
                    "the provider cannot take attachments",
                    false,
                ));
            }
            if self.attachment_source.is_none() {
                return Err(error(
                    "attachments_unsupported",
                    "attachments are not available",
                    false,
                ));
            }
        }
        let stored = match snapshot {
            Some(snapshot) => self.repository.create_run_with_snapshot(
                &thread,
                &run,
                &text,
                attachments,
                max_age_ms,
                snapshot,
            )?,
            None => self.repository.create_run_with_attachments(
                &thread,
                &run,
                &text,
                attachments,
                max_age_ms,
            )?,
        };
        let refs = stored
            .iter()
            .map(|attachment| AttachmentRef {
                id: attachment.id.to_string(),
                name: attachment.name.clone(),
                size: attachment.size,
                media_type: attachment.media_type.clone(),
                sha256: attachment.sha256.clone(),
            })
            .collect();
        let membership_id = snapshot.and_then(|snapshot| snapshot.membership_id.clone());
        self.queued.push_back(Queued {
            thread,
            run,
            text,
            attachments: refs,
            options,
            membership_id,
        });
        Ok(stored)
    }

    /// Queues a run whose row/message/attachments were already persisted by the composition
    /// root. Used by the daemon-wide waiting queue: the row exists before a provider session is
    /// available, so this method must not create it again. Validation failures or provider
    /// refusal after this point become run failures through the normal event path.
    pub fn admit_stored_with_options(
        &mut self,
        thread: ThreadId,
        run: RunId,
        text: String,
        attachments: Vec<AttachmentRef>,
        options: StartOptions,
        membership_id: Option<String>,
    ) -> Result<(), PortError> {
        if text.trim().is_empty() {
            return Err(error("invalid_request", "message is empty", false));
        }
        if json_escaped_len(&text) > MAX_TEXT_JSON_BYTES {
            return Err(error(
                "invalid_request",
                "message is too large (limit 49152 bytes after encoding)",
                false,
            ));
        }
        if self.queued.len() + usize::from(self.active.is_some()) >= self.capacity.get() {
            return Err(error("queue_full", "run queue is full", true));
        }
        self.queued.push_back(Queued {
            thread,
            run,
            text,
            attachments,
            options,
            membership_id,
        });
        Ok(())
    }

    /// Request an interrupt for the active, scoped run. Only provider ACK ends it as interrupted.
    pub fn interrupt(&mut self, thread: &ThreadId, run: &RunId) -> Result<(), PortError> {
        let active = self
            .active
            .as_mut()
            .filter(|active| {
                &active.thread == thread && &active.run == run && active.text.is_none()
            })
            .ok_or_else(|| error("invalid_request", "active run not found", false))?;
        if self.pending.is_some() {
            return Err(error(
                "run_busy",
                "run has an event awaiting persistence",
                true,
            ));
        }
        if active.interrupt == InterruptIntent::Requested {
            return Ok(());
        }
        if active.interrupt == InterruptIntent::Rejected
            || active.capabilities.interrupt != Support::Supported
        {
            return Err(error(
                "interrupt_unsupported",
                "provider cannot interrupt this run",
                false,
            ));
        }
        let interrupting = transition(active.state, RunEvent::InterruptRequested)?;
        self.repository.record_run_state(run, interrupting)?;
        active.interrupt = InterruptIntent::Requested;
        if let Err(failure) = self.provider.interrupt() {
            self.stage_failure(failure)?;
        }
        Ok(())
    }

    /// Advance at most one provider event or one queued transition. Persist before returning
    /// an envelope. Call again after idle steps even when no envelope is produced.
    pub fn advance(&mut self) -> Result<Option<RunEnvelope>, PortError> {
        if self.pending.is_some() {
            return self.flush();
        }
        if self.active.is_none() {
            let Some(Queued {
                thread,
                run,
                text,
                attachments,
                options,
                membership_id,
            }) = self.queued.pop_front()
            else {
                return Ok(None);
            };
            self.active = Some(Active {
                thread,
                run,
                text: Some(text),
                attachments,
                options,
                membership_id,
                seq: 0,
                state: RunState::Queued,
                started: false,
                interrupt: InterruptIntent::Idle,
                tool: None,
                capabilities: self.provider.capabilities(),
            });
        }
        let active = self.active.as_mut().ok_or_else(internal)?;
        if active.interrupt == InterruptIntent::Rejected {
            self.repository
                .record_run_state(&active.run, active.state)?;
            active.interrupt = InterruptIntent::Idle;
            active.capabilities.interrupt = Support::Unsupported;
            return Err(error(
                "interrupt_unsupported",
                "provider rejected the interrupt",
                false,
            ));
        }
        if active.state == RunState::Queued {
            let state = transition(active.state, RunEvent::Start)?;
            let capabilities = active.capabilities;
            self.stage(state, RunOutput::Capabilities(capabilities))?;
        } else if let Some(text) = active.text.take() {
            let started = if active.options.is_empty() && active.attachments.is_empty() {
                self.provider.start(active.run.as_str(), &text)
            } else {
                let source = self
                    .attachment_source
                    .as_ref()
                    .map(Arc::clone)
                    .unwrap_or_else(|| Arc::new(EmptyAttachmentSource));
                self.provider.start_with_options(
                    active.run.as_str(),
                    &text,
                    &active.options,
                    &active.attachments,
                    source,
                )
            };
            if let Err(failure) = started {
                self.stage_failure(failure)?;
            }
        } else if let Some(event) = self.provider.next(Duration::ZERO) {
            self.handle(event)?;
        }
        self.flush()
    }

    fn handle(&mut self, event: SessionEvent) -> Result<(), PortError> {
        let active = self.active.as_mut().ok_or_else(internal)?;
        let (state, output) = match event {
            SessionEvent::Started if !active.started && active.state == RunState::Starting => (
                active.state,
                RunOutput::Started {
                    thread: active.thread.clone(),
                },
            ),
            SessionEvent::Started => return Ok(()),
            SessionEvent::Delta(text) => {
                let state = if active.state == RunState::ToolRunning {
                    active.state
                } else {
                    transition(active.state, RunEvent::FirstDelta)?
                };
                (state, RunOutput::Delta(text))
            }
            SessionEvent::ToolStarted { name } => {
                // SDK providers can start a tool before their first text delta.
                let state = if active.started && active.state == RunState::Starting {
                    transition(active.state, RunEvent::FirstDelta)?
                } else {
                    active.state
                };
                let state = transition(state, RunEvent::ToolStarted)?;
                (
                    state,
                    RunOutput::ToolStarted {
                        id: format!("tool-{}", next_seq(active)?),
                        name,
                    },
                )
            }
            SessionEvent::ToolFinished {
                name,
                ok,
                duration_ms,
            } => {
                let (id, _) = active
                    .tool
                    .as_ref()
                    .filter(|(_, open_name)| *open_name == name)
                    .ok_or_else(invalid_event)?;
                let state = transition(active.state, RunEvent::ToolFinished)?;
                (
                    state,
                    RunOutput::ToolFinished {
                        id: id.clone(),
                        name,
                        ok,
                        duration_ms,
                    },
                )
            }
            SessionEvent::Usage {
                input,
                output,
                source,
            } => (
                active.state,
                RunOutput::Usage {
                    input,
                    output,
                    source,
                },
            ),
            SessionEvent::Completed => (
                transition(active.state, RunEvent::Complete)?,
                RunOutput::Completed,
            ),
            SessionEvent::Failed(failure) => return self.stage_failure(failure),
            SessionEvent::Interrupted if active.interrupt == InterruptIntent::Requested => {
                let intent = transition(active.state, RunEvent::InterruptRequested)?;
                (
                    transition(intent, RunEvent::InterruptAcknowledged)?,
                    RunOutput::Interrupted,
                )
            }
            SessionEvent::Interrupted => return Err(invalid_event()),
            SessionEvent::InterruptUnsupported
                if active.interrupt == InterruptIntent::Requested =>
            {
                // The next advance restores the last confirmed state, retrying storage first.
                active.interrupt = InterruptIntent::Rejected;
                return Ok(());
            }
            SessionEvent::InterruptUnsupported => return Err(invalid_event()),
            SessionEvent::SessionBound { native_session } => {
                if let Some(membership) = active.membership_id.clone() {
                    self.session_binding =
                        Some((active.thread.clone(), membership, native_session));
                }
                return Ok(());
            }
        };
        self.stage(state, output)
    }

    fn stage_failure(&mut self, failure: PortError) -> Result<(), PortError> {
        let active = self.active.as_ref().ok_or_else(internal)?;
        let state = transition(active.state, RunEvent::Fail)?;
        let (code, message) = match failure.code {
            "timeout" | "E_TIMEOUT" => ("timeout", "provider did not answer in time"),
            "auth_required" | "E_AUTH_REQUIRED" => {
                ("auth_required", "provider sign-in is required")
            }
            "provider_quota" => ("provider_quota", "provider quota reached"),
            "session_not_found" => ("session_not_found", "the provider has no session to resume"),
            "rate_limited" => ("rate_limited", "the provider is rate limited"),
            "billing" => ("billing", "the provider reported a billing problem"),
            "network" => ("network", "the provider could not reach its service"),
            "cli_unsupported_version" => (
                "cli_unsupported_version",
                "the provider CLI version is not supported",
            ),
            "cli_exited" => ("cli_exited", "the provider CLI exited"),
            "invalid_input" => ("invalid_request", "provider host rejected the input"),
            _ => ("provider_failed", "provider failed while running"),
        };
        if code == "session_not_found"
            && let Some(membership) = active.membership_id.clone()
        {
            self.session_invalidation = Some((active.thread.clone(), membership));
        }
        self.stage(
            state,
            RunOutput::Failed(error(code, message, failure.retryable)),
        )
    }

    fn stage(&mut self, state: RunState, event: RunOutput) -> Result<(), PortError> {
        let active = self.active.as_ref().ok_or_else(internal)?;
        let seq = next_seq(active)?;
        self.pending = Some(Pending {
            envelope: RunEnvelope {
                event_id: format!("{}:{seq}", active.run),
                run: active.run.clone(),
                thread: active.thread.clone(),
                seq,
                timestamp: self.clock.now(),
                event,
            },
            state,
            appended: false,
        });
        Ok(())
    }

    fn flush(&mut self) -> Result<Option<RunEnvelope>, PortError> {
        let Some(pending) = self.pending.as_mut() else {
            return Ok(None);
        };
        let active = self.active.as_mut().ok_or_else(internal)?;
        if !pending.appended {
            let payload = self.encoder.encode(&pending.envelope)?;
            self.repository.append_run_event(&StoredEvent {
                run: active.run.clone(),
                seq: pending.envelope.seq,
                kind: pending.envelope.event.kind().to_owned(),
                payload,
                at_ms: pending.envelope.timestamp.at_ms,
            })?;
            pending.appended = true;
        }

        if pending.state.is_terminal()
            || (active.interrupt == InterruptIntent::Idle && pending.state != active.state)
        {
            self.repository
                .record_run_state(&active.run, pending.state)?;
        }
        let Pending {
            envelope, state, ..
        } = self.pending.take().ok_or_else(internal)?;
        active.seq = envelope.seq;
        active.state = state;
        match &envelope.event {
            RunOutput::Started { .. } => active.started = true,
            RunOutput::ToolStarted { id, name } => active.tool = Some((id.clone(), name.clone())),
            RunOutput::ToolFinished { .. } => active.tool = None,
            _ => {}
        }
        if state.is_terminal() {
            self.active = None;
        }
        Ok(Some(envelope))
    }
}

fn next_seq(active: &Active) -> Result<u64, PortError> {
    active
        .seq
        .checked_add(1)
        .filter(|seq| i64::try_from(*seq).is_ok())
        .ok_or_else(internal)
}

fn transition(state: RunState, event: RunEvent) -> Result<RunState, PortError> {
    state.transition(event).map_err(|_| invalid_event())
}

fn invalid_event() -> PortError {
    error(
        "invalid_provider_event",
        "unexpected provider event for the run state",
        false,
    )
}

fn internal() -> PortError {
    error("internal", "run service invariant failed", false)
}

fn error(code: &'static str, message: &str, retryable: bool) -> PortError {
    PortError {
        code,
        message: message.to_owned(),
        retryable,
    }
}

#[cfg(test)]
mod tests;
