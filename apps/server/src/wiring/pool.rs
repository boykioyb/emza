//! Provider sessions pooled by `(package, account)` (M3-T07, ADR-0029). Each session is the
//! existing single-run `RunService`; the pool only chooses/spawns the process and keeps the
//! services. Account ids stay inside the worker: they are never logged or exposed in health.

use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::{Duration, Instant};

use emza_application::account::Account;
use emza_application::attachments::AttachmentSource;
use emza_application::ports::{PortError, StoredAttachment};
use emza_application::provider::{ProviderSession, StartOptions};
use emza_application::session::{NewRunSnapshot, SessionRepository};
use emza_domain::ids::{AttachmentId, RunId, ThreadId};
use emza_protocol::ErrorBody;
use emza_runtime::RunEnvelope;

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

    /// Admit a run to the session selected by the Leader. A new process is spawned only after the
    /// Leader/account checks have passed; if admission fails the unused service is dropped with it.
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

    /// Advances each live session in turn and returns at most one event. Terminal events release
    /// the run->session routing entry; the rows themselves stay in SQLite forever.
    pub(super) fn advance(
        &mut self,
    ) -> Result<Option<RunEnvelope>, emza_application::ports::PortError> {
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
        let now = Instant::now();
        let close_after = self.idle_close_after;
        let mut index = 0;
        while index < self.sessions.len() {
            let key = self.sessions[index].key.clone();
            let idle = self.sessions[index].service.queue_depth() == 0
                && self.sessions[index]
                    .empty_since
                    .is_some_and(|since| now.duration_since(since) >= close_after)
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
            .sum()
    }

    pub(super) fn queue_capacity(&self) -> usize {
        self.capacity.get() * MAX_SESSIONS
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
