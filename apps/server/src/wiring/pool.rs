//! Provider sessions pooled by `(package, account)` (M3-T07, ADR-0029). Each session is the
//! existing single-run `RunService`; the pool only chooses/spawns the process and keeps the
//! services. Account ids stay inside the worker: they are never logged or exposed in health.

use std::collections::{HashMap, VecDeque};
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::{Duration, Instant};

use emza_application::account::Account;
use emza_application::attachments::{AttachmentRef, AttachmentSource};
use emza_application::ports::{PortError, StoredAttachment, StoredEvent, ThreadRepository};
use emza_application::provider::{ProviderSession, StartOptions};
use emza_application::session::{NewRunSnapshot, SessionRepository};
use emza_domain::ids::{AttachmentId, RunId, ThreadId};
use emza_domain::run::RunState;
use emza_protocol::ErrorBody;
use emza_runtime::{
    MAX_TEXT_JSON_BYTES, RunClock, RunEnvelope, RunEventEncoder, RunOutput, json_escaped_len,
};

use super::shared_store::SharedStore;
use super::{Service, UtcClock, WireEncoder, failure, spawn_provider, wire_error};
use emza_plugin_host::PluginHost;

/// PROVISIONAL cap from ADR-0029/Q11. It is not a measured safe concurrency number.
pub(super) const MAX_SESSIONS: usize = 4;
const MAX_RESPAWN_ATTEMPTS: u32 = 3;
/// PROVISIONAL local idle close. ADR-0029 leaves the measured value open; this is not a user
/// policy or a cost claim, only a local resource bound.
const IDLE_CLOSE_AFTER: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct SessionKey {
    pub(super) package_id: String,
    pub(super) account_id: Option<String>,
}

struct WaitingRun {
    key: SessionKey,
    account: Option<Account>,
    thread: ThreadId,
    run: RunId,
    text: String,
    attachments: Vec<AttachmentRef>,
    options: StartOptions,
    membership_id: Option<String>,
}

pub(super) struct Session {
    key: SessionKey,
    account: Option<Account>,
    service: Service,
    respawn_attempts: u32,
    next_respawn_at: Option<Instant>,
    empty_since: Option<Instant>,
}

impl std::fmt::Debug for ProviderPool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProviderPool")
            .field("sessions", &self.sessions.len())
            .field("queued", &self.queue_depth())
            .finish_non_exhaustive()
    }
}

/// The pool. A bounded FIFO is inside every per-session [`RunService`]; there is deliberately no
/// routing of a run to another account when one session is busy.
pub(super) struct ProviderPool {
    store: SharedStore,
    spec: emza_plugin_host::SpawnSpec,
    data_root: std::path::PathBuf,
    provider_name: String,
    capacity: NonZeroUsize,
    attachment_source: Arc<dyn AttachmentSource>,
    sessions: Vec<Session>,
    runs: HashMap<String, SessionKey>,
    fault: Option<SessionKey>,
    idle_close_after: Duration,
    waiting: VecDeque<WaitingRun>,
}

impl ProviderPool {
    pub(super) fn new(
        store: SharedStore,
        spec: emza_plugin_host::SpawnSpec,
        data_root: std::path::PathBuf,
        provider_name: String,
        capacity: NonZeroUsize,
        attachment_source: Arc<dyn AttachmentSource>,
    ) -> Self {
        Self {
            store,
            spec,
            data_root,
            provider_name,
            capacity,
            attachment_source,
            sessions: Vec::new(),
            runs: HashMap::new(),
            fault: None,
            idle_close_after: IDLE_CLOSE_AFTER,
            waiting: VecDeque::new(),
        }
    }

    fn spawn_for(&self, account: Option<&Account>) -> Result<PluginHost, ErrorBody> {
        let mut spec = self.spec.clone();
        if let Some(account) = account {
            if account.provider != self.provider_name {
                return Err(failure(
                    "provider_failed",
                    "provider identity differs from configuration",
                    false,
                ));
            }
            spec.data_root = Some(self.data_root.clone());
            let config = self.data_root.join(&account.profile_ref).join("config");
            spec.account_env = vec![
                ("CLAUDE_CONFIG_DIR".to_owned(), config.clone()),
                ("CODEX_HOME".to_owned(), config),
            ];
        }
        spawn_provider(&spec, &self.provider_name)
    }

    fn make_service(&self, account: Option<&Account>) -> Result<Service, ErrorBody> {
        let provider = self.spawn_for(account)?;
        let mut service = Service::new(
            self.store.clone(),
            provider,
            UtcClock,
            WireEncoder,
            self.capacity,
        );
        service.set_attachment_source(Arc::clone(&self.attachment_source));
        Ok(service)
    }

    fn service_for(
        &mut self,
        key: &SessionKey,
        account: Option<&Account>,
    ) -> Result<&mut Service, ErrorBody> {
        if let Some(index) = self.sessions.iter().position(|session| &session.key == key) {
            let dead = {
                let session = &self.sessions[index];
                session.service.queue_depth() == 0
                    && session.service.provider().is_alive() == Some(false)
            };
            if dead {
                let now = Instant::now();
                let (attempts, next, account) = {
                    let session = &self.sessions[index];
                    (
                        session.respawn_attempts,
                        session.next_respawn_at,
                        session.account.clone(),
                    )
                };
                if attempts >= MAX_RESPAWN_ATTEMPTS {
                    return Err(failure(
                        "provider_failed",
                        "provider session is down",
                        false,
                    ));
                }
                if next.is_some_and(|ready| now < ready) {
                    return Err(failure(
                        "provider_failed",
                        "provider session is waiting before respawn",
                        true,
                    ));
                }
                match self.make_service(account.as_ref()) {
                    Ok(service) => {
                        let session = &mut self.sessions[index];
                        session.service = service;
                        session.respawn_attempts = 0;
                        session.next_respawn_at = None;
                    }
                    Err(error) => {
                        let session = &mut self.sessions[index];
                        session.respawn_attempts += 1;
                        let shift = session.respawn_attempts.saturating_sub(1).min(8);
                        session.next_respawn_at =
                            Some(now + Duration::from_millis(50 * (1 << shift)));
                        return Err(error);
                    }
                }
            }
            return Ok(&mut self.sessions[index].service);
        }
        if self.sessions.len() >= MAX_SESSIONS {
            return Err(failure(
                "queue_full",
                "provider session queue is full",
                true,
            ));
        }
        let service = self.make_service(account)?;
        self.sessions.push(Session {
            key: key.clone(),
            account: account.cloned(),
            service,
            respawn_attempts: 0,
            next_respawn_at: None,
            empty_since: None,
        });
        let index = self.sessions.len() - 1;
        Ok(&mut self.sessions[index].service)
    }

    /// Admit a run to the session selected by the Leader. While all session slots are occupied,
    /// a distinct session key waits in a bounded daemon-wide FIFO. The waiting run is durable
    /// before this call returns; it is adopted by its session without being inserted twice.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn start(
        &mut self,
        key: &SessionKey,
        account: Option<&Account>,
        thread: ThreadId,
        run: RunId,
        text: String,
        attachments: &[AttachmentId],
        max_age_ms: i64,
        snapshot: Option<&NewRunSnapshot>,
        options: StartOptions,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        let run_key = run.as_str().to_owned();
        let session_exists = self.sessions.iter().any(|session| &session.key == key);
        let same_key_waiting = self.waiting.iter().any(|waiting| &waiting.key == key);
        let can_start_now = !same_key_waiting
            && (session_exists || (self.sessions.len() < MAX_SESSIONS && self.waiting.is_empty()));
        if can_start_now {
            let service = self.service_for(key, account).map_err(|error| PortError {
                code: if error.code == "queue_full" {
                    "queue_full"
                } else {
                    "provider_failed"
                },
                message: error.message,
                retryable: error.retryable,
            })?;
            let stored = service.start_with_snapshot_options(
                thread,
                run,
                text,
                attachments,
                max_age_ms,
                snapshot,
                options,
            )?;
            self.runs.insert(run_key, key.clone());
            return Ok(stored);
        }

        if text.trim().is_empty() {
            return Err(PortError {
                code: "invalid_request",
                message: "message is empty".to_owned(),
                retryable: false,
            });
        }
        if json_escaped_len(&text) > MAX_TEXT_JSON_BYTES {
            return Err(PortError {
                code: "invalid_request",
                message: "message is too large (limit 49152 bytes after encoding)".to_owned(),
                retryable: false,
            });
        }
        if self.waiting.len() >= self.capacity.get() {
            return Err(PortError {
                code: "queue_full",
                message: "provider session waiting queue is full".to_owned(),
                retryable: true,
            });
        }
        let stored = {
            let mut store = self.store.borrow_mut();
            match snapshot {
                Some(snapshot) => store.create_run_with_snapshot(
                    &thread,
                    &run,
                    &text,
                    attachments,
                    max_age_ms,
                    snapshot,
                )?,
                None => store.create_run_with_attachments(
                    &thread,
                    &run,
                    &text,
                    attachments,
                    max_age_ms,
                )?,
            }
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
        self.waiting.push_back(WaitingRun {
            key: key.clone(),
            account: account.cloned(),
            thread,
            run,
            text,
            attachments: refs,
            options,
            membership_id,
        });
        Ok(stored)
    }

    pub(super) fn interrupt(&mut self, thread: &ThreadId, run: &RunId) -> Result<(), ErrorBody> {
        let Some(key) = self.runs.get(run.as_str()).cloned() else {
            return Err(failure("invalid_request", "active run not found", false));
        };
        let Some(session) = self.sessions.iter_mut().find(|session| session.key == key) else {
            return Err(failure("invalid_request", "active run not found", false));
        };
        session.service.interrupt(thread, run).map_err(wire_error)
    }

    fn fail_waiting_run(&self, waiting: &WaitingRun, failure: PortError) -> Result<(), PortError> {
        let timestamp = UtcClock.now();
        let envelope = RunEnvelope {
            event_id: format!("{}:1", waiting.run),
            run: waiting.run.clone(),
            thread: waiting.thread.clone(),
            seq: 1,
            timestamp: timestamp.clone(),
            event: RunOutput::Failed(failure),
        };
        let payload = WireEncoder.encode(&envelope)?;
        let mut store = self.store.borrow_mut();
        store.append_run_event(&StoredEvent {
            run: waiting.run.clone(),
            seq: 1,
            kind: envelope.event.kind().to_owned(),
            payload,
            at_ms: timestamp.at_ms,
        })?;
        store.record_run_state(&waiting.run, RunState::Failed)
    }

    /// Moves durable waiting runs into sessions in FIFO order. A run is never routed to another
    /// account: only its own `(package, account)` key can admit it. When waiting work needs a new
    /// slot, an already-empty idle session is closed immediately rather than starving the queue
    /// for the long idle timeout.
    fn pump_waiting(&mut self) -> Result<(), PortError> {
        loop {
            let Some(front) = self.waiting.front() else {
                return Ok(());
            };
            let key_exists = self.sessions.iter().any(|session| session.key == front.key);
            if !key_exists && self.sessions.len() >= MAX_SESSIONS {
                self.close_idle_sessions_when(true);
            }
            if !key_exists && self.sessions.len() >= MAX_SESSIONS {
                return Ok(());
            }
            let Some(waiting) = self.waiting.pop_front() else {
                return Ok(());
            };
            match self.service_for(&waiting.key, waiting.account.as_ref()) {
                Ok(service) => {
                    let run_key = waiting.run.as_str().to_owned();
                    let key = waiting.key.clone();
                    let admitted = service.admit_stored_with_options(
                        waiting.thread.clone(),
                        waiting.run.clone(),
                        waiting.text.clone(),
                        waiting.attachments.clone(),
                        waiting.options.clone(),
                        waiting.membership_id.clone(),
                    );
                    match admitted {
                        Ok(()) => {
                            self.runs.insert(run_key, key);
                        }
                        Err(_) => {
                            self.fail_waiting_run(
                                &waiting,
                                PortError {
                                    code: "provider_failed",
                                    message: "provider session could not admit the run".to_owned(),
                                    retryable: true,
                                },
                            )?;
                        }
                    }
                }
                Err(error) => {
                    self.fail_waiting_run(
                        &waiting,
                        PortError {
                            code: if error.code == "queue_full" {
                                "queue_full"
                            } else {
                                "provider_failed"
                            },
                            message: error.message,
                            retryable: error.retryable,
                        },
                    )?;
                }
            }
        }
    }

    /// Advances each live session in turn and returns at most one event. Terminal events release
    /// the run->session routing entry; the rows themselves stay in SQLite forever.
    pub(super) fn advance(
        &mut self,
    ) -> Result<Option<RunEnvelope>, emza_application::ports::PortError> {
        self.pump_waiting()?;
        for index in 0..self.sessions.len() {
            let key = self.sessions[index].key.clone();
            let advanced = self.sessions[index].service.advance();
            if let Some((thread, membership, native)) =
                self.sessions[index].service.take_session_binding()
            {
                self.store
                    .borrow_mut()
                    .bind_native_session(&thread, &membership, &native)?;
            }
            if let Some((thread, membership)) =
                self.sessions[index].service.take_session_invalidation()
            {
                self.store
                    .borrow_mut()
                    .unbind_native_session(&thread, &membership)?;
            }
            let depth = self.sessions[index].service.queue_depth();
            let empty_since = &mut self.sessions[index].empty_since;
            if depth == 0 {
                if empty_since.is_none() {
                    *empty_since = Some(Instant::now());
                }
            } else {
                *empty_since = None;
            }
            match advanced {
                Ok(Some(envelope)) => {
                    if envelope.event.kind().starts_with("run.")
                        && matches!(
                            envelope.event,
                            emza_runtime::RunOutput::Completed
                                | emza_runtime::RunOutput::Interrupted
                                | emza_runtime::RunOutput::Failed(_)
                        )
                    {
                        self.runs.remove(envelope.run.as_str());
                    }
                    self.close_idle_sessions();
                    return Ok(Some(envelope));
                }
                Ok(None) => {}
                Err(error) => {
                    self.fault = Some(key);
                    return Err(error);
                }
            }
        }
        self.close_idle_sessions();
        Ok(None)
    }

    /// Fails the active run of the session whose last `advance` faulted. Other sessions are not
    /// touched (ADR-0029 item 6).
    pub(super) fn fail_active(
        &mut self,
        failure: emza_application::ports::PortError,
    ) -> Result<Option<RunEnvelope>, emza_application::ports::PortError> {
        let Some(key) = self.fault.take() else {
            return Err(failure);
        };
        let Some(session) = self.sessions.iter_mut().find(|session| session.key == key) else {
            return Err(failure);
        };
        let result = session.service.fail_active(failure);
        if let Ok(Some(envelope)) = &result {
            self.runs.remove(envelope.run.as_str());
        }
        result
    }

    /// Drops sessions whose queue has been empty for the configured idle bound. Dropping the
    /// service drops the `PluginHost`, whose process guard SIGKILLs the provider process group.
    fn close_idle_sessions(&mut self) {
        self.close_idle_sessions_when(false);
    }

    fn close_idle_sessions_when(&mut self, force: bool) {
        let now = Instant::now();
        let close_after = self.idle_close_after;
        let mut index = 0;
        while index < self.sessions.len() {
            let key = self.sessions[index].key.clone();
            let idle = self.sessions[index].service.queue_depth() == 0
                && (force
                    || self.sessions[index]
                        .empty_since
                        .is_some_and(|since| now.duration_since(since) >= close_after))
                && !self.runs.values().any(|running| running == &key);
            if idle {
                self.sessions.remove(index);
            } else {
                index += 1;
            }
        }
    }

    pub(super) fn queue_depth(&self) -> usize {
        self.sessions
            .iter()
            .map(|session| session.service.queue_depth())
            .sum::<usize>()
            + self.waiting.len()
    }

    pub(super) fn queue_capacity(&self) -> usize {
        self.capacity.get() * MAX_SESSIONS + self.capacity.get()
    }

    /// Per-session health rows. They deliberately carry no `(package, account)` key.
    pub(super) fn health_rows(&self) -> Vec<emza_protocol::ProviderSessionHealth> {
        self.sessions
            .iter()
            .enumerate()
            .map(|(index, session)| {
                let alive = session.service.provider().is_alive();
                emza_protocol::ProviderSessionHealth {
                    id: format!("s-{}", index + 1),
                    status: Some(match alive {
                        Some(true) => emza_protocol::ProviderHealth::Up,
                        Some(false) => emza_protocol::ProviderHealth::Down,
                        None => emza_protocol::ProviderHealth::Unknown,
                    }),
                    alive: alive.unwrap_or(false),
                    active_runs: u32::from(session.service.has_active_run()),
                    queued_runs: u32::try_from(session.service.queued_depth()).unwrap_or(u32::MAX),
                }
            })
            .collect()
    }

    /// Aggregate provider health: no sessions is unknown, any dead session down, otherwise up.
    pub(super) fn provider_alive(&self) -> Option<bool> {
        if self.sessions.is_empty() {
            None
        } else {
            Some(
                self.sessions
                    .iter()
                    .all(|session| session.service.provider().is_alive().unwrap_or(false)),
            )
        }
    }

    #[cfg(test)]
    pub(super) fn set_idle_close_after(&mut self, after: Duration) {
        self.idle_close_after = after;
    }

    #[cfg(test)]
    pub(super) fn child_ids(&self) -> Vec<u32> {
        self.sessions
            .iter()
            .filter_map(|session| session.service.provider().child_id())
            .collect()
    }

    #[cfg(test)]
    pub(super) fn session_count(&self) -> usize {
        self.sessions.len()
    }
}
