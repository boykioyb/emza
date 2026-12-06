use std::fmt;
use std::sync::{
    Arc, Mutex, MutexGuard,
    mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError},
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use emza_application::ports::{GroupSummary, ProjectSummary, ThreadCard, ThreadScope};
use emza_domain::ids::ProjectId;
use emza_protocol::{
    AttachmentLimits, AttachmentSummary, INVALID_CURSOR, INVALID_GROUP_TITLE, INVALID_LIST_REQUEST,
    INVALID_PROJECT, INVALID_PROJECT_TITLE, RunSnapshotSummary, RunStatus, RunSummary,
    ThreadHistory, UploadTicket,
};
use emza_storage::DbLock;
use emza_transport::{
    Backend, GroupCreated, GroupDto, GroupListEntry, GroupListPage, ProjectDto, ProjectListEntry,
    ProjectListPage, RunEnd, RunEvents, RunStarted, ThreadDto, ThreadFeedScope, ThreadListEntry,
    ThreadListPage,
};
use unicode_normalization::UnicodeNormalization;

use super::*;
use super::{feed_cursor, thread_cursor};

const INBOX_SIZE: usize = 64;
const IDLE_POLL: Duration = Duration::from_millis(10);
const START_POLL: Duration = Duration::from_millis(5);
const CALL_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_PAGE: usize = 256;
const MAX_ADVANCE_ERRORS: usize = 3;

type Request = Box<dyn FnOnce(&mut Wiring) + Send>;

/// What the worker thread tells its owner. Production wires these to the process exit code and
/// the transport's stop handle; the tests wire them to a channel.
struct Hooks {
    /// The store is open and the provider started.
    ready: Box<dyn FnOnce() + Send>,
    /// Opening failed: nothing was served.
    failed: Box<dyn FnOnce(ErrorBody) + Send>,
    /// The worker must stop the accept loop (a failure it will exit on).
    stop: Box<dyn Fn() + Send>,
}

/// Everything the worker thread needs, kept until [`Worker::start`] (the daemon binds its socket
/// first, then starts the thread, so that `system.health` answers `starting` during a migration).
struct Launch {
    commands: Receiver<Request>,
    db: PathBuf,
    lock: DbLock,
    config: ProviderConfig,
    attachments: AttachmentConfig,
}

struct Worker {
    state: Arc<DaemonState>,
    inbox: Option<SyncSender<Request>>,
    launch: Mutex<Option<Launch>>,
    handle: Mutex<Option<JoinHandle<()>>>,
}

/// A poisoned lock only means a thread panicked while holding it; what it guards is a plain
/// `Option` that is still valid.
fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Worker {
    /// The worker, not started: it holds the database lock and the means to start.
    fn new(
        state: Arc<DaemonState>,
        db: PathBuf,
        lock: DbLock,
        config: ProviderConfig,
        attachments: AttachmentConfig,
    ) -> Self {
        let (inbox, commands) = mpsc::sync_channel::<Request>(INBOX_SIZE);
        Self {
            state,
            inbox: Some(inbox),
            launch: Mutex::new(Some(Launch {
                commands,
                db,
                lock,
                config,
                attachments,
            })),
            handle: Mutex::new(None),
        }
    }

    /// Starts the thread (once). It opens the store, migrates, scans for `lost` runs, starts the
    /// provider, and only then sets the phase to `ready`.
    fn start(&self, hooks: Hooks) -> Result<(), ErrorBody> {
        let Some(launch) = locked(&self.launch).take() else {
            return Err(unavailable());
        };
        let state = Arc::clone(&self.state);
        let handle = thread::Builder::new()
            .name("emza-daemon".to_owned())
            .spawn(move || run(launch, state, hooks))
            .map_err(|_| unavailable())?;
        *locked(&self.handle) = Some(handle);
        Ok(())
    }

    #[cfg(test)]
    /// [`Worker::start`] and wait until the store is open (tests, embedding): the error of opening
    /// is returned as a value.
    fn launch(
        db: PathBuf,
        lock: DbLock,
        config: ProviderConfig,
        attachments: AttachmentConfig,
    ) -> Result<Self, ErrorBody> {
        let worker = Self::new(Arc::new(DaemonState::new()), db, lock, config, attachments);
        let (told, outcome) = mpsc::channel();
        let failed = told.clone();
        worker.start(Hooks {
            ready: Box::new(move || {
                let _ = told.send(Ok(()));
            }),
            failed: Box::new(move |error| {
                let _ = failed.send(Err(error));
            }),
            stop: Box::new(|| {}),
        })?;
        outcome.recv().map_err(|_| unavailable())??;
        Ok(worker)
    }

    /// Asks the thread to leave its loop and waits for it: the store is closed, the provider
    /// reaped and the database lock released when this returns.
    fn shutdown_and_join(&self) {
        self.state.begin_draining();
        if let Some(handle) = locked(&self.handle).take() {
            let _ = handle.join();
        }
    }

    fn call<T: Send + 'static>(
        &self,
        execute: impl FnOnce(&mut Wiring) -> Result<T, ErrorBody> + Send + 'static,
    ) -> Result<T, ErrorBody> {
        let deadline = Instant::now() + CALL_TIMEOUT;
        // The socket is bound before the store is open (ADR-0019), but whoever waits for the
        // socket to appear (the scripts, a desktop that has just connected) must not see a refusal
        // for the few milliseconds of a normal start: a command waits for `ready`, up to the same
        // deadline a command in the inbox has. A start that outlasts it (a long migration) is
        // refused as retryable, and `system.health` was never waiting (it does not come here).
        while self.state.is_starting() {
            if Instant::now() >= deadline {
                return Err(failure("internal", "daemon is starting", true));
            }
            thread::sleep(START_POLL);
        }
        if !self.state.is_ready() {
            // Stopping: the worker is leaving its loop.
            return Err(failure("internal", "daemon is stopping", true));
        }
        let (send, response) = mpsc::sync_channel(1);
        self.inbox
            .as_ref()
            .ok_or_else(unavailable)?
            .try_send(Box::new(move |wiring| {
                if Instant::now() < deadline {
                    let _ = send.send(execute(wiring));
                }
            }))
            .map_err(|error| match error {
                TrySendError::Full(_) => {
                    failure("queue_full", "daemon command queue is full", true)
                }
                TrySendError::Disconnected(_) => unavailable(),
            })?;
        match response.recv_timeout(CALL_TIMEOUT) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => Err(failure(
                "timeout",
                "daemon response deadline exceeded; outcome may be unknown",
                false,
            )),
            Err(RecvTimeoutError::Disconnected) => Err(unavailable()),
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        drop(self.inbox.take());
        self.shutdown_and_join();
    }
}

/// The worker thread. Order matters and is the daemon's start-up order (ADR-0019): the database
/// lock and the socket exist already; open, migrate, mark lost runs, start the provider, `ready`.
fn run(launch: Launch, state: Arc<DaemonState>, hooks: Hooks) {
    let Hooks {
        ready,
        failed,
        stop,
    } = hooks;
    let Launch {
        commands,
        db,
        lock,
        config,
        attachments,
    } = launch;
    let capacity = NonZeroUsize::new(32).unwrap_or(NonZeroUsize::MIN);
    let mut wiring = match Wiring::open_locked(lock, &db, config, attachments, capacity) {
        Ok(wiring) => wiring,
        Err(error) => {
            failed(error);
            return;
        }
    };
    let schema = wiring.repository().schema_version().unwrap_or(0);
    state.set_ready(
        schema,
        u32::try_from(wiring.pool.queue_capacity()).unwrap_or(u32::MAX),
    );
    ready();
    let mut retry_at = Instant::now();
    let mut consecutive_errors = 0;
    while !state.shutdown_requested() {
        state.tick();
        match commands.recv_timeout(IDLE_POLL) {
            Ok(command) => command(&mut wiring),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        state.tick();
        state.publish(
            wiring.pool.queue_depth(),
            wiring.pool.provider_alive(),
            &wiring.pool.health_rows(),
        );
        if wiring.admission_error.is_some() || Instant::now() < retry_at {
            continue;
        }
        match wiring.advance() {
            Ok(event) => {
                consecutive_errors = 0;
                note_run_outcome(&state, event.as_ref().map(|e| &e.event));
            }
            Err(error) if error.code == "interrupt_unsupported" => {
                consecutive_errors = 0;
                log_advance_error(&error);
            }
            Err(error) if provider_fault(&error.code) => {
                // The provider did something one run cannot recover from. The run fails, the
                // daemon stays up, and the provider is reported down until a restart.
                state.taint_provider();
                match wiring.fail_active_run() {
                    Ok(event) => {
                        consecutive_errors = 0;
                        note_run_outcome(&state, event.as_ref().map(|e| &e.event));
                    }
                    Err(_) => {
                        retire(&mut wiring, &state, &*stop, &error);
                        break;
                    }
                }
            }
            Err(error) => {
                log_advance_error(&error);
                consecutive_errors += 1;
                if !error.retryable || consecutive_errors >= MAX_ADVANCE_ERRORS {
                    // Storage or an invariant: nothing a retry or the provider can fix. Stop
                    // admitting, say so, exit 70 (the supervisor restarts with backoff).
                    retire(&mut wiring, &state, &*stop, &error);
                    break;
                }
                retry_at = Instant::now() + Duration::from_secs(1);
            }
        }
    }
}

/// Error codes of `advance` that the provider caused: an event the run's state does not allow,
/// and an event too large to record (the encoder refuses a frame over the limit).
fn provider_fault(code: &str) -> bool {
    matches!(code, "invalid_provider_event" | "invalid_request")
}

/// Counts what a finished run says about the provider (log only; health reads the process).
fn note_run_outcome(state: &DaemonState, event: Option<&emza_protocol::Event>) {
    match event {
        Some(emza_protocol::Event::RunFailed { error }) => {
            let in_a_row = state.provider_failed_a_run();
            emza_telemetry::emit(
                "WARN",
                "run failed",
                &[
                    ("code", error.code.clone()),
                    ("in_a_row", in_a_row.to_string()),
                ],
            );
        }
        Some(emza_protocol::Event::RunCompleted) => state.provider_completed_a_run(),
        _ => {}
    }
}

/// The failure the daemon will exit on: refuse new runs, `draining`, record exit code 70, and
/// stop the accept loop. Logs the code only.
fn retire(wiring: &mut Wiring, state: &DaemonState, stop: &dyn Fn(), error: &ErrorBody) {
    wiring.admission_error = Some(error.clone());
    emza_telemetry::emit(
        "ERROR",
        "daemon cannot continue",
        &[("code", error.code.clone()), ("exit", "70".to_owned())],
    );
    state.fail(70);
    stop();
}

/// The exit code of a failure to open (`Wiring::open_locked`): see ADR-0019, section 2.
pub(super) fn startup_exit_code(error: &ErrorBody) -> u8 {
    match error.code.as_str() {
        // A provider that cannot be configured, a database that a restart cannot fix.
        "provider_failed" | super::PROVIDER_PACKAGE | super::SCHEMA_NEWER | super::DB_UNUSABLE => {
            78
        }
        super::DB_ACCESS => 73,
        _ => 70,
    }
}

/// The daemon as `main` drives it: the backend the transport serves, started after the socket is
/// bound, and the exit code once it is over.
#[derive(Clone)]
pub struct Daemon {
    backend: Arc<LocalBackend>,
}

impl fmt::Debug for Daemon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Daemon").finish_non_exhaustive()
    }
}

impl Daemon {
    /// What the transport serves. Until [`Daemon::start`] has finished it answers `system.health`
    /// with `starting` and refuses every other command (retryable).
    pub fn backend(&self) -> Arc<dyn Backend> {
        Arc::clone(&self.backend) as Arc<dyn Backend>
    }

    /// Starts the worker (store, migration, provider). `stop` ends the transport's accept loop; it
    /// is called when the worker fails, after the exit code is recorded. A failure to start is not
    /// returned: it is in [`Daemon::finish`].
    pub fn start(&self, stop: impl Fn() + Send + Sync + 'static) {
        let stop = Arc::new(stop);
        let on_failure = Arc::clone(&stop);
        let on_fatal = Arc::clone(&stop);
        let state = Arc::clone(&self.backend.0.state);
        let started = self.backend.0.start(Hooks {
            ready: Box::new(|| emza_telemetry::emit("INFO", "ready", &[])),
            failed: Box::new(move |error| {
                let code = startup_exit_code(&error);
                // What the person at the terminal reads: one fixed sentence, as before the socket
                // was bound first. It carries no path, no code name, no SQL.
                eprintln!("{}", error.message);
                state.fail(code);
                on_failure();
            }),
            stop: Box::new(move || on_fatal()),
        });
        if started.is_err() {
            self.backend.0.state.fail(70);
            stop();
        }
    }

    /// Stops admitting runs (a shutdown request). The accept loop is the caller's to stop.
    pub fn begin_draining(&self) {
        self.backend.0.state.begin_draining();
    }

    /// Waits for the worker to close the store and reap the provider, then returns the exit code
    /// the process must end with (0 when it was asked to stop).
    pub fn finish(&self) -> u8 {
        self.backend.0.shutdown_and_join();
        self.backend.0.state.exit_code()
    }
}

struct LocalBackend(Worker);

impl Backend for LocalBackend {
    fn health(&self) -> emza_protocol::Health {
        self.0.state.snapshot()
    }

    fn thread_list(
        &self,
        group_id: Option<&str>,
        before: Option<&str>,
        limit: usize,
    ) -> Result<ThreadListPage, ErrorBody> {
        let group = group_id
            .map(GroupId::parse)
            .transpose()
            .map_err(invalid_id)?;
        // A cursor that cannot be read is refused here; one that names no thread (of the group)
        // is refused by storage. Both are the same `invalid_request`, byte for byte.
        let before = before
            .map(|raw| thread_cursor::decode(raw).ok_or_else(thread_cursor::invalid))
            .transpose()?;
        let limit = u32::try_from(limit.clamp(1, MAX_PAGE)).unwrap_or(1);
        self.0.call(move |wiring| {
            let page = wiring
                .repository()
                .list_local_thread_page(group.as_ref(), before.as_ref(), limit)
                .map_err(|error| match error.code {
                    "E_INVALID_CURSOR" => thread_cursor::invalid(),
                    _ => wire_error(error),
                })?;
            let entries = page
                .threads
                .into_iter()
                .map(|thread| ThreadListEntry {
                    next_before: thread_cursor::encode(&thread.cursor()),
                    thread: ThreadDto {
                        thread_id: thread.id.to_string(),
                        group_id: thread.group.to_string(),
                        title: thread.title,
                        parent_id: thread.parent.map(|parent| parent.to_string()),
                        ..ThreadDto::default()
                    },
                })
                .collect();
            Ok(ThreadListPage {
                entries,
                more: page.more,
            })
        })
    }

    fn thread_feed(
        &self,
        scope: ThreadFeedScope<'_>,
        before: Option<&str>,
        limit: usize,
    ) -> Result<ThreadListPage, ErrorBody> {
        // An id that cannot be an id names nothing: a wrong scope, like one that names nothing.
        let wrong = |_| invalid_list_request();
        let scope = match scope {
            ThreadFeedScope::Roots { group_id } => {
                ThreadScope::Roots(GroupId::parse(group_id).map_err(wrong)?)
            }
            ThreadFeedScope::Children {
                parent_id,
                group_id,
            } => ThreadScope::Children {
                parent: ThreadId::parse(parent_id).map_err(wrong)?,
                group: group_id.map(GroupId::parse).transpose().map_err(wrong)?,
            },
        };
        let before = before
            .map(|raw| feed_cursor::decode_created(raw).ok_or_else(thread_cursor::invalid))
            .transpose()?;
        let limit = u32::try_from(limit.clamp(1, MAX_PAGE)).unwrap_or(1);
        self.0.call(move |wiring| {
            let page = wiring
                .repository()
                .list_thread_card_page(&scope, before.as_ref(), limit)
                .map_err(list_error)?;
            let entries = page
                .cards
                .into_iter()
                .map(|card| ThreadListEntry {
                    next_before: feed_cursor::encode_created(&card.cursor()),
                    thread: card_dto(card),
                })
                .collect();
            Ok(ThreadListPage {
                entries,
                more: page.more,
            })
        })
    }

    fn group_list(
        &self,
        project_id: Option<&str>,
        before: Option<&str>,
        limit: usize,
    ) -> Result<GroupListPage, ErrorBody> {
        // A project that is not an id names nothing: the same sentence as one that does not exist.
        let project = project_or_default(project_id).map_err(|_| invalid_list_request())?;
        let before = before
            .map(|raw| feed_cursor::decode_group(raw).ok_or_else(thread_cursor::invalid))
            .transpose()?;
        let limit = u32::try_from(limit.clamp(1, MAX_PAGE)).unwrap_or(1);
        self.0.call(move |wiring| {
            let page = wiring
                .repository()
                .list_group_page(&project, before.as_ref(), limit)
                .map_err(list_error)?;
            let entries = page
                .groups
                .into_iter()
                .map(|group| GroupListEntry {
                    next_before: feed_cursor::encode_group(&group.cursor()),
                    group: group_dto(group),
                })
                .collect();
            Ok(GroupListPage {
                entries,
                more: page.more,
                project_id: Some(project.to_string()),
            })
        })
    }

    fn group_create(
        &self,
        project_id: Option<&str>,
        title: &str,
    ) -> Result<GroupCreated, ErrorBody> {
        // A project that is not an id, or does not exist, is one sentence that is not the title's.
        let project = project_or_default(project_id).map_err(|_| invalid_project())?;
        // NFC first: what is stored, measured and echoed is the normalized form. One sentence for
        // an empty title and for one over the thread-title limit alike.
        let title = clean_title(title)
            .ok_or_else(|| failure("invalid_request", INVALID_GROUP_TITLE, false))?;
        self.0.call(move |wiring| {
            let group = GroupId::parse(&format!("g-{}", random_id().map_err(|_| unavailable())?))
                .map_err(invalid_id)?;
            wiring
                .repository_mut()
                .create_group_in(&project, &group, &title)
                .map_err(|error| match error.code {
                    "E_INVALID_PROJECT" => invalid_project(),
                    _ => wire_error(error),
                })?;
            wiring
                .repository()
                .group_summary(&group)
                .map(|group| GroupCreated {
                    group: group_dto(group),
                    project_id: Some(project.to_string()),
                })
                .map_err(wire_error)
        })
    }

    fn project_list(
        &self,
        before: Option<&str>,
        limit: usize,
    ) -> Result<ProjectListPage, ErrorBody> {
        let before = before
            .map(|raw| feed_cursor::decode_project(raw).ok_or_else(thread_cursor::invalid))
            .transpose()?;
        let limit = u32::try_from(limit.clamp(1, MAX_PAGE)).unwrap_or(1);
        self.0.call(move |wiring| {
            let page = wiring
                .repository()
                .list_project_page(before.as_ref(), limit)
                .map_err(list_error)?;
            let entries = page
                .projects
                .into_iter()
                .map(|project| ProjectListEntry {
                    next_before: feed_cursor::encode_project(&project.cursor()),
                    project: project_dto(project),
                })
                .collect();
            Ok(ProjectListPage {
                entries,
                more: page.more,
            })
        })
    }

    fn project_create(&self, title: &str) -> Result<ProjectDto, ErrorBody> {
        // The same rule as a group title: NFC, then not empty and within the byte limit.
        let title = clean_title(title)
            .ok_or_else(|| failure("invalid_request", INVALID_PROJECT_TITLE, false))?;
        self.0.call(move |wiring| {
            let project =
                ProjectId::parse(&format!("p-{}", random_id().map_err(|_| unavailable())?))
                    .map_err(invalid_id)?;
            wiring
                .repository_mut()
                .create_project(&project, &title)
                .map_err(wire_error)?;
            wiring
                .repository()
                .project_summary(&project)
                .map(project_dto)
                .map_err(wire_error)
        })
    }

    fn project_rename(&self, project_id: &str, title: &str) -> Result<ProjectDto, ErrorBody> {
        // The project first: an id that is not an id, or not a project, is "invalid project"
        // whatever the title is; only then the title (one sentence for every way it can be wrong).
        let project = ProjectId::parse(project_id).map_err(|_| invalid_project())?;
        let title = title.to_owned();
        self.0.call(move |wiring| {
            wiring
                .repository()
                .project_summary(&project)
                .map_err(|error| match error.code {
                    "E_NOT_FOUND" => invalid_project(),
                    _ => wire_error(error),
                })?;
            let title = clean_title(&title)
                .ok_or_else(|| failure("invalid_request", INVALID_PROJECT_TITLE, false))?;
            wiring
                .repository_mut()
                .rename_project(&project, &title)
                .map_err(|error| match error.code {
                    "E_INVALID_PROJECT" => invalid_project(),
                    _ => wire_error(error),
                })?;
            wiring
                .repository()
                .project_summary(&project)
                .map(project_dto)
                .map_err(wire_error)
        })
    }

    fn thread_create(
        &self,
        group_id: &str,
        parent_id: Option<&str>,
        title: &str,
    ) -> Result<ThreadDto, ErrorBody> {
        let group = GroupId::parse(group_id).map_err(invalid_id)?;
        // One sentence for every way a parent can be wrong, this one included (ADR-0022).
        let parent = parent_id
            .map(|id| {
                ThreadId::parse(id)
                    .map_err(|_| failure("invalid_request", "invalid parent thread", false))
            })
            .transpose()?;
        // The same rule as for a group title: stored, measured and echoed in NFC.
        let title = clean_title(title)
            .ok_or_else(|| failure("invalid_request", "invalid thread title", false))?;
        self.0.call(move |wiring| {
            let thread_id = format!("t-{}", random_id().map_err(|_| unavailable())?);
            // Thread creation is the only wire mutation for the sidebar in this slice.
            let mut repo = wiring.repository_mut();
            let thread = ThreadId::parse(&thread_id).map_err(invalid_id)?;
            match &parent {
                // A child's group must already exist (its parent lives there), so it is never
                // created on the way: a missing group is just a wrong parent.
                Some(parent) => repo
                    .create_child_thread(&group, parent, &thread, &title)
                    .map_err(wire_error)?,
                None => {
                    match repo.create_group(&group, group.as_str()) {
                        Ok(()) => {}
                        Err(error) if error.code == "E_ALREADY_EXISTS" => {}
                        Err(error) => return Err(wire_error(error)),
                    }
                    repo.create_thread(&group, &thread, &title)
                        .map_err(wire_error)?;
                }
            }
            drop(repo);
            // The ack is the card the feed shows for it: no run, no child, created just now.
            wiring
                .repository()
                .thread_card(&thread)
                .map(card_dto)
                .map_err(wire_error)
        })
    }

    fn run_start(&self, thread_id: &str, text: &str) -> Result<String, ErrorBody> {
        let thread = thread_id.to_owned();
        let text = text.to_owned();
        self.0.call(move |wiring| wiring.start(&thread, &text))
    }

    fn run_start_attached(
        &self,
        thread_id: &str,
        text: &str,
        attachment_ids: &[String],
    ) -> Result<RunStarted, ErrorBody> {
        let thread = thread_id.to_owned();
        let text = text.to_owned();
        let ids = attachment_ids.to_vec();
        self.0
            .call(move |wiring| wiring.start_attached(&thread, &text, &ids))
    }

    fn attachment_limits(&self) -> Result<AttachmentLimits, ErrorBody> {
        self.0.call(|wiring| Ok(wiring.attachment_limits()))
    }

    fn attachment_begin(
        &self,
        name: &str,
        size: u64,
        media_type: Option<&str>,
    ) -> Result<UploadTicket, ErrorBody> {
        let name = name.to_owned();
        let media_type = media_type.map(str::to_owned);
        self.0
            .call(move |wiring| wiring.attachment_begin(&name, size, media_type.as_deref()))
    }

    fn attachment_chunk(
        &self,
        upload_id: &str,
        offset: u64,
        data: &[u8],
    ) -> Result<u64, ErrorBody> {
        let upload = upload_id.to_owned();
        let data = data.to_vec();
        self.0
            .call(move |wiring| wiring.attachment_chunk(&upload, offset, &data))
    }

    fn attachment_finish(
        &self,
        upload_id: &str,
        sha256: &str,
    ) -> Result<AttachmentSummary, ErrorBody> {
        let upload = upload_id.to_owned();
        let sha256 = sha256.to_owned();
        self.0
            .call(move |wiring| wiring.attachment_finish(&upload, &sha256))
    }

    fn attachment_cancel(&self, upload_id: &str) -> Result<(), ErrorBody> {
        let upload = upload_id.to_owned();
        self.0.call(move |wiring| wiring.attachment_cancel(&upload))
    }

    fn settings(
        &self,
        actor: &str,
        command: &emza_protocol::SettingsCommand,
    ) -> Result<emza_protocol::SettingResult, ErrorBody> {
        let actor = actor.to_owned();
        let command = command.clone();
        self.0.call(move |wiring| wiring.settings(&actor, &command))
    }

    fn package(
        &self,
        actor: &str,
        command: &emza_protocol::PackageCommand,
    ) -> Result<emza_protocol::PackageResult, ErrorBody> {
        let actor = actor.to_owned();
        let command = command.clone();
        self.0.call(move |wiring| wiring.package(&actor, &command))
    }

    fn account(
        &self,
        actor: &str,
        command: &emza_protocol::AccountCommand,
    ) -> Result<emza_protocol::AccountResult, ErrorBody> {
        let actor = actor.to_owned();
        let command = command.clone();
        self.0.call(move |wiring| wiring.account(&actor, &command))
    }

    fn leader(
        &self,
        actor: &str,
        command: &emza_protocol::LeaderCommand,
    ) -> Result<emza_protocol::LeaderResult, ErrorBody> {
        let actor = actor.to_owned();
        let command = command.clone();
        self.0.call(move |wiring| wiring.leader(&actor, &command))
    }

    fn run_interrupt(&self, run_id: &str) -> Result<(), ErrorBody> {
        let run = run_id.to_owned();
        self.0.call(move |wiring| wiring.interrupt(&run))
    }

    fn run_last_seq(&self, run_id: &str) -> Result<u64, ErrorBody> {
        let (thread, run) = parse_run_handle(run_id)?;
        self.0.call(move |wiring| {
            wiring
                .repository()
                .run_last_seq(&thread, &run)
                .map_err(wire_error)
        })
    }

    fn thread_history(
        &self,
        thread_id: &str,
        before: Option<&str>,
        limit: usize,
    ) -> Result<ThreadHistory, ErrorBody> {
        let thread = ThreadId::parse(thread_id).map_err(invalid_id)?;
        let before = before
            .map(|handle| {
                let (owner, run) = parse_run_handle(handle)?;
                // A cursor from another thread is refused like any unknown run: no oracle.
                if owner == thread {
                    Ok(run)
                } else {
                    Err(failure("invalid_request", "unknown run", false))
                }
            })
            .transpose()?;
        let limit = u32::try_from(limit.min(MAX_PAGE)).unwrap_or(1);
        self.0.call(move |wiring| {
            let page = wiring
                .repository()
                .list_run_page(&thread, before.as_ref(), limit)
                .map_err(wire_error)?;
            let runs: Vec<RunSummary> = page
                .runs
                .into_iter()
                .map(|stored| RunSummary {
                    run_id: run_handle(&thread, &stored.run),
                    state: run_status(stored.state),
                    user_text: stored.user_text,
                    created_at: format_utc(stored.created_ms),
                    last_seq: stored.last_seq,
                    // Only a run that ended with an event has a duration worth showing.
                    duration_ms: (stored.ended_by_event && stored.state.is_terminal())
                        .then(|| stored.updated_ms.saturating_sub(stored.created_ms))
                        .and_then(|ms| u64::try_from(ms).ok()),
                    attachments: stored
                        .attachments
                        .into_iter()
                        .map(super::attachments::attachment_dto)
                        .collect(),
                    snapshot: stored.snapshot.map(|snapshot| RunSnapshotSummary {
                        package_id: snapshot.package_id,
                        package_version: snapshot.package_version,
                        account_id: snapshot.account_id,
                        model_id: snapshot.model_id,
                        bot_name: snapshot.bot_name,
                    }),
                })
                .collect();
            let next_before = page
                .more
                .then(|| runs.last().map(|run| run.run_id.clone()))
                .flatten();
            Ok(ThreadHistory { runs, next_before })
        })
    }

    fn run_events(
        &self,
        run_id: &str,
        since_seq: Option<u64>,
        limit: usize,
    ) -> Result<RunEvents, ErrorBody> {
        let run_id = run_id.to_owned();
        let (thread, run) = parse_run_handle(&run_id)?;
        self.0.call(move |wiring| {
            let repo = wiring.repository();
            // Read the end state first: a finished run has already logged everything, so what is
            // read after cannot be missing events. Running is always safe (the next poll retries).
            let end = match repo.run_progress(&thread, &run).map_err(wire_error)? {
                (RunState::Lost, _) => RunEnd::Lost,
                (state, _) if state.is_terminal() => RunEnd::Ended,
                _ => RunEnd::Running,
            };
            let last_seq = repo.run_last_seq(&thread, &run).map_err(wire_error)?;
            let limit = limit.min(MAX_PAGE) as u32;
            let rows = repo
                .replay_run_event_page(&thread, &run, since_seq, limit)
                .map_err(wire_error)?;
            Ok(RunEvents {
                events: decode_rows(&run_id, rows)?,
                last_seq,
                end,
            })
        })
    }
}

/// A storage refusal of a listing: a cursor that names nothing and a scope that names nothing are
/// each one fixed sentence; everything else goes through the common table.
fn list_error(error: PortError) -> ErrorBody {
    match error.code {
        "E_INVALID_CURSOR" => failure("invalid_request", INVALID_CURSOR, false),
        "E_INVALID_SCOPE" => invalid_list_request(),
        _ => wire_error(error),
    }
}

fn invalid_list_request() -> ErrorBody {
    failure("invalid_request", INVALID_LIST_REQUEST, false)
}

/// The project named, or the default one when none is: `Err` when it is not an id at all.
fn project_or_default(project_id: Option<&str>) -> Result<ProjectId, emza_domain::ids::IdError> {
    ProjectId::parse(project_id.unwrap_or(emza_storage::DEFAULT_PROJECT_ID))
}

fn invalid_project() -> ErrorBody {
    failure("invalid_request", INVALID_PROJECT, false)
}

/// A title in NFC that is not empty and within the byte limit (measured after NFC), or `None`.
fn clean_title(title: &str) -> Option<String> {
    let title: String = title.nfc().collect();
    (!title.trim().is_empty() && title.len() <= emza_storage::MAX_TITLE_BYTES).then_some(title)
}

fn card_dto(card: ThreadCard) -> ThreadDto {
    let thread = card.summary;
    ThreadDto {
        thread_id: thread.id.to_string(),
        group_id: thread.group.to_string(),
        title: thread.title,
        parent_id: thread.parent.map(|parent| parent.to_string()),
        created_at: Some(format_utc(thread.created_ms)),
        last_activity_at: Some(format_utc(thread.last_activity_ms)),
        run_count: Some(card.run_count),
        child_count: Some(card.child_count),
        last_run_state: card.last_run_state.map(run_status),
    }
}

fn project_dto(project: ProjectSummary) -> ProjectDto {
    ProjectDto {
        project_id: project.id.to_string(),
        title: project.title,
        created_at: format_utc(project.created_ms),
        last_activity_at: format_utc(project.last_activity_ms),
        group_count: project.group_count,
    }
}

fn group_dto(group: GroupSummary) -> GroupDto {
    GroupDto {
        group_id: group.id.to_string(),
        title: group.title,
        created_at: format_utc(group.created_ms),
        last_activity_at: format_utc(group.last_activity_ms),
        thread_count: group.thread_count,
        latest_thread_title: group.latest_thread_title,
    }
}

fn run_status(state: RunState) -> RunStatus {
    match state {
        RunState::Queued => RunStatus::Queued,
        RunState::Starting => RunStatus::Starting,
        RunState::Streaming => RunStatus::Streaming,
        RunState::ToolRunning => RunStatus::ToolRunning,
        RunState::Interrupting => RunStatus::Interrupting,
        RunState::Interrupted => RunStatus::Interrupted,
        RunState::Completed => RunStatus::Completed,
        RunState::Failed => RunStatus::Failed,
        RunState::Disconnected => RunStatus::Disconnected,
        RunState::Lost => RunStatus::Lost,
    }
}

fn log_advance_error(error: &ErrorBody) {
    emza_telemetry::emit(
        "WARN",
        "run advance failed",
        &[("code", error.code.clone())],
    );
}

fn unavailable() -> ErrorBody {
    failure("internal", "daemon worker is unavailable", true)
}

fn private_db_path() -> Result<PathBuf, ErrorBody> {
    use std::fs::{self, DirBuilder, OpenOptions};
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
    fn db_error() -> ErrorBody {
        failure(
            "internal",
            "daemon database requires a private local directory and file",
            false,
        )
    }
    let path = match std::env::var_os("EMZA_DB") {
        Some(path) => PathBuf::from(path),
        None => {
            let home = std::env::var_os("HOME").ok_or_else(db_error)?;
            PathBuf::from(home).join(".emza").join("emza.sqlite")
        }
    };
    if !path.is_absolute() {
        return Err(db_error());
    }
    let parent = path.parent().ok_or_else(db_error)?;
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(parent)
        .map_err(|_| db_error())?;
    let meta = fs::symlink_metadata(parent).map_err(|_| db_error())?;
    if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 {
        return Err(db_error());
    }
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() && meta.permissions().mode() & 0o077 == 0 => {}
        Ok(_) => return Err(db_error()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)
                .map_err(|_| db_error())?;
        }
        Err(_) => return Err(db_error()),
    }
    Ok(path)
}

/// Entry point used by the transport binary. An invalid configuration fails before the socket is
/// bound; so does a database another daemon holds. What it returns is **not started**: `main` binds
/// the socket, then calls [`Daemon::start`], so that `system.health` answers `starting` while the
/// store is opened and migrated (ADR-0019).
pub fn backend() -> Result<Daemon, (u8, String)> {
    let config = ProviderConfig::from_env().map_err(|error| (78, error.message))?;
    let attachments = AttachmentConfig::from_env().map_err(|error| (78, error.message))?;
    let path = private_db_path().map_err(|error| (73, error.message))?;
    // One daemon per database: the start-up scan marks unfinished runs `lost`, which must never
    // touch the live runs of another daemon that shares this file (T16c).
    let lock = DbLock::acquire(&path).map_err(|error| match error.code {
        "E_LOCKED" => (75, error.message),
        _ => (73, error.message),
    })?;
    let worker = Worker::new(
        Arc::new(DaemonState::new()),
        path,
        lock,
        config,
        attachments,
    );
    Ok(Daemon {
        backend: Arc::new(LocalBackend(worker)),
    })
}

#[cfg(test)]
pub(super) fn test_backend(db: PathBuf, config: ProviderConfig) -> Result<impl Backend, ErrorBody> {
    test_backend_with(db, config, AttachmentConfig::default())
}

#[cfg(test)]
pub(super) fn test_backend_with(
    db: PathBuf,
    config: ProviderConfig,
    attachments: AttachmentConfig,
) -> Result<impl Backend, ErrorBody> {
    let lock = DbLock::acquire(&db).map_err(|error| match error.code {
        "E_LOCKED" => failure("db_locked", "another daemon holds this database", false),
        _ => wire_error(error),
    })?;
    Ok(LocalBackend(Worker::launch(db, lock, config, attachments)?))
}
