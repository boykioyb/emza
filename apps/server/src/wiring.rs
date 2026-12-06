//! Single-user daemon wiring for the SQLite run journal and configured provider.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use emza_application::ports::{PortError, StoredEvent, Support, ThreadRepository};
use emza_application::provider::UsageSource as ProviderUsageSource;
use emza_domain::ids::{GroupId, IdError, RunId, ThreadId};
use emza_domain::run::RunState;
use emza_plugin_host::{PluginHost, SpawnSpec};
use emza_protocol::{
    Capabilities, ErrorBody, Event, EventEnvelope, MAX_FRAME_BYTES, RunSnapshotSummary, UsageSource,
};
use emza_runtime::{RunClock, RunEnvelope, RunEventEncoder, RunOutput, RunService, Timestamp};
use emza_storage::{DbLock, SqliteStore};
use pool::{ProviderPool, SessionKey};
use shared_store::SharedStore;

mod accounts;
mod attachments;
mod builtin;
mod feed_cursor;
mod lifecycle;
mod packages;
mod pool;
mod settings;
mod shared_store;
mod thread_cursor;
mod worker;
pub use attachments::AttachmentConfig;
pub use lifecycle::DaemonState;
pub use packages::PROVIDER_PACKAGE;
pub use worker::backend;

/// How the daemon finds its provider (ADR-0021, R2-44).
#[derive(Debug, Clone)]
enum Selection {
    /// The program and arguments are given (`stable`: `EMZA_PROVIDER` is the name the process announces in its
    /// `hello`, `EMZA_PROVIDER_PROGRAM` its executable). Nothing is read from the registry.
    Direct { spec: SpawnSpec, provider: String },
    /// A package of the registry (`dev` and `test`: `EMZA_PROVIDER` is the package id). The registry gives the
    /// executable in its hashed directory and the name the process must announce (`provider_name` of the manifest).
    Package(packages::Selection),
}

#[derive(Debug, Clone)]
pub struct ProviderConfig {
    channel: String,
    /// What a provider process may inherit: the allowlist of its channel (T05-F02).
    env: Vec<(OsString, OsString)>,
    selection: Selection,
}

/// The environment a provider gets: the allowlist of the channel, with the channel taken from the daemon's
/// configuration, not from whatever the parent exported.
fn provider_env(channel: &str) -> Vec<(OsString, OsString)> {
    let inherited = std::env::vars_os().filter(|(name, _)| name != "EMZA_CHANNEL");
    emza_plugin_host::env::allowlisted_for(
        matches!(channel, "dev" | "test"),
        inherited.chain([(OsString::from("EMZA_CHANNEL"), OsString::from(channel))]),
    )
}

impl ProviderConfig {
    /// Build a config from trusted daemon settings, the way `stable` does: the executable and arguments are
    /// explicit and `provider` is the name the process announces. A name that belongs to a dev/test package is
    /// refused on any other channel (the gate is the channel; ADR-0015 #7).
    pub fn new(
        channel: &str,
        provider: &str,
        program: PathBuf,
        args: Vec<OsString>,
    ) -> Result<Self, ErrorBody> {
        if provider.trim().is_empty() || !program.is_absolute() {
            return Err(failure(
                "invalid_request",
                "invalid provider selection",
                false,
            ));
        }
        if builtin::is_dev_test_only(provider) && !matches!(channel, "dev" | "test") {
            return Err(provider_disabled());
        }
        let mut spec = SpawnSpec::new(program);
        spec.args = args;
        // Never forward the whole parent environment (T05-F02): only the fixed allowlist, with the channel taken
        // from this config, not from whatever the parent exported (`provider_env`).
        let env = provider_env(channel);
        spec.env = env.clone();
        // A provider's stderr is read only through the shared redactor (M3-T09), never raw.
        spec.stderr_redactor = Some(emza_telemetry::redact_text);
        Ok(Self {
            channel: channel.to_owned(),
            env,
            selection: Selection::Direct {
                spec,
                provider: provider.to_owned(),
            },
        })
    }

    /// Read provider selection at process startup. Missing channel defaults to stable.
    pub fn from_env() -> Result<Self, ErrorBody> {
        Self::from_lookup(|name| std::env::var_os(name))
    }

    /// `from_env` over any variable source, so selection rules are testable without touching the
    /// real process environment.
    ///
    /// - `dev` and `test`: `EMZA_PROVIDER` is a package id (the built-in default when unset); the registry
    ///   gives the process. `EMZA_PROVIDER_PROGRAM` and `EMZA_PROVIDER_ARGS` are refused there: two ways to say
    ///   what to run is one too many.
    /// - anything else (`stable`): `EMZA_PROVIDER` and `EMZA_PROVIDER_PROGRAM` are required, as before; a package
    ///   of the registry is not started (no package is signed until M10-01).
    fn from_lookup(get: impl Fn(&str) -> Option<OsString>) -> Result<Self, ErrorBody> {
        let text = |name: &str, invalid: fn() -> ErrorBody| match get(name) {
            None => Ok(None),
            Some(v) => v.into_string().map(Some).map_err(|_| invalid()),
        };
        let channel = text("EMZA_CHANNEL", invalid_channel)?.unwrap_or_else(|| "stable".to_owned());
        let provider = text("EMZA_PROVIDER", invalid_provider_name)?;
        if matches!(channel.as_str(), "dev" | "test") {
            if get("EMZA_PROVIDER_PROGRAM").is_some() || get("EMZA_PROVIDER_ARGS").is_some() {
                return Err(failure(
                    "invalid_request",
                    "EMZA_PROVIDER_PROGRAM and EMZA_PROVIDER_ARGS apply to the stable channel only; dev and test start a package: set EMZA_PROVIDER to its id",
                    false,
                ));
            }
            let id = match provider.or_else(builtin::default_dev_id) {
                Some(id) if packages::valid_package_id(&id) => id,
                Some(_) => return Err(invalid_package_id()),
                None => return Err(missing_provider(&channel)),
            };
            let sources = builtin::BUILT_INS
                .iter()
                .map(|built_in| {
                    built_in
                        .binary_path(&get)
                        .map(|binary| packages::Source { built_in, binary })
                        .ok_or_else(missing_program)
                })
                .collect::<Result<Vec<_>, _>>()?;
            return Ok(Self {
                env: provider_env(&channel),
                channel,
                selection: Selection::Package(packages::Selection { id, sources }),
            });
        }
        let Some(provider) = provider else {
            return Err(missing_provider(&channel));
        };
        if builtin::is_dev_test_only(&provider) {
            return Err(provider_disabled());
        }
        let Some(program) = get("EMZA_PROVIDER_PROGRAM") else {
            return Err(missing_program());
        };
        let args = match get("EMZA_PROVIDER_ARGS") {
            Some(value) => serde_json::from_str::<Vec<String>>(
                &value.into_string().map_err(|_| invalid_provider_args())?,
            )
            .map_err(|_| invalid_provider_args())?
            .into_iter()
            .map(OsString::from)
            .collect(),
            None => Vec::new(),
        };
        Self::new(&channel, &provider, PathBuf::from(program), args)
    }

    /// The channel of the daemon, as the package lifecycle knows it.
    fn channel_kind(&self) -> emza_plugin_host::package::Channel {
        packages::channel_of(&self.channel)
    }

    /// The process to start and the name it must announce. For a package this reads the registry (and seeds the
    /// built-in packages), once, here: the launch spec hashes the whole package again.
    fn resolve(
        &self,
        db: &mut SqliteStore,
        packages: &packages::Packages,
    ) -> Result<(SpawnSpec, String, bool, String, Option<String>), ErrorBody> {
        match &self.selection {
            Selection::Direct { spec, provider } => Ok((
                spec.clone(),
                provider.clone(),
                // `from_lookup` never creates a direct selection on dev/test; only tests do. Treat
                // that test shape like the no-account fixture package it starts.
                !matches!(self.channel.as_str(), "dev" | "test"),
                provider.clone(),
                None,
            )),
            Selection::Package(selection) => {
                let (program, provider, needs_account, package_id, package_version) =
                    packages::resolve_provider(db, packages, selection)?;
                let mut spec = SpawnSpec::new(program);
                spec.env = self.env.clone();
                // Same rule as a direct provider (M3-T09): stderr only through the shared redactor.
                spec.stderr_redactor = Some(emza_telemetry::redact_text);
                Ok((spec, provider, needs_account, package_id, package_version))
            }
        }
    }
}

fn spawn_provider(spec: &SpawnSpec, expected: &str) -> Result<PluginHost, ErrorBody> {
    let host = PluginHost::spawn(spec)
        .map_err(|_| failure("provider_failed", "cannot start configured provider", false))?;
    if host.hello().provider != expected {
        return Err(failure(
            "provider_failed",
            "provider identity differs from configuration",
            false,
        ));
    }
    Ok(host)
}

fn missing_provider(channel: &str) -> ErrorBody {
    failure(
        "invalid_request",
        &format!(
            "EMZA_PROVIDER is not set: channel `{channel}` has no default provider (the mock \
             provider is only the default on dev/test); set EMZA_PROVIDER and EMZA_PROVIDER_PROGRAM"
        ),
        false,
    )
}

fn invalid_channel() -> ErrorBody {
    failure(
        "invalid_request",
        "EMZA_CHANNEL is not valid unicode",
        false,
    )
}

fn invalid_provider_name() -> ErrorBody {
    failure(
        "invalid_request",
        "EMZA_PROVIDER is not valid unicode",
        false,
    )
}

fn missing_program() -> ErrorBody {
    failure(
        "invalid_request",
        "EMZA_PROVIDER_PROGRAM is not set (an absolute path to the provider executable)",
        false,
    )
}

fn provider_disabled() -> ErrorBody {
    failure(
        "provider_disabled",
        "this provider requires dev or test channel",
        false,
    )
}

fn invalid_package_id() -> ErrorBody {
    failure(
        "invalid_request",
        "EMZA_PROVIDER is not a package id (<publisher>/<name>): dev and test start a package",
        false,
    )
}

fn invalid_provider_args() -> ErrorBody {
    failure("invalid_request", "invalid provider argument list", false)
}

type Service = RunService<SharedStore, PluginHost, UtcClock, WireEncoder>;

#[derive(Debug)]
pub struct Wiring {
    store: SharedStore,
    pool: ProviderPool,
    /// Open uploads, stored files and their limits (contract 12).
    attachments: attachments::Attachments,
    /// What `settings.*` may name: the core declarations (R2-22), the declarations of packages later (R2-44).
    settings: emza_settings::Registry,
    /// The package area and the channel: the `package.*` commands and the choice of the provider (R2-44).
    packages: packages::Packages,
    /// Data directory account profile directories live under (`<data>/accounts/<id>`).
    data_root: PathBuf,
    /// Launch shape of the configured provider, cloned for bounded account probes.
    provider_spec: SpawnSpec,
    /// Provider name of the configured provider package/process.
    provider_name: String,
    /// Whether the configured provider may run only with an account profile.
    provider_needs_account: bool,
    /// Package identity snapshot values of the configured provider.
    provider_package_id: String,
    provider_package_version: Option<String>,
    /// Whether this daemon runs on a dev/test channel, where a no-account provider gets a seed Leader.
    dev_test_channel: bool,
    admission_error: Option<ErrorBody>,
    /// Last field: dropped after the store has closed, so the database is never free while open.
    _lock: DbLock,
}

impl Wiring {
    #[cfg(test)]
    /// Takes the database lock itself (tests and embedding). The daemon binary takes it earlier,
    /// in `worker::backend`, so it can exit with its own code.
    pub fn open(
        db_path: &Path,
        config: ProviderConfig,
        capacity: NonZeroUsize,
    ) -> Result<Self, ErrorBody> {
        Self::open_with(db_path, config, AttachmentConfig::default(), capacity)
    }

    #[cfg(test)]
    /// [`Wiring::open`] with attachment limits of its own.
    pub fn open_with(
        db_path: &Path,
        config: ProviderConfig,
        attachments: AttachmentConfig,
        capacity: NonZeroUsize,
    ) -> Result<Self, ErrorBody> {
        let lock = DbLock::acquire(db_path).map_err(|error| match error.code {
            "E_LOCKED" => failure("db_locked", "another daemon holds this database", false),
            _ => wire_error(error),
        })?;
        Self::open_locked(lock, db_path, config, attachments, capacity)
    }

    /// Order matters: (1) the lock is already held, (2) open the store, (3) mark what a previous
    /// daemon left unfinished as lost (no events written), (4) only then start the provider.
    pub fn open_locked(
        lock: DbLock,
        db_path: &Path,
        config: ProviderConfig,
        attachments: AttachmentConfig,
        capacity: NonZeroUsize,
    ) -> Result<Self, ErrorBody> {
        let mut store = SqliteStore::open(db_path).map_err(|error| match error.code {
            // Start-up only, so no wire code: what the person at the terminal reads, and the exit
            // code (78, `backend()`) is how a supervisor knows that restarting cannot help.
            "E_SCHEMA_NEWER" => failure(SCHEMA_NEWER, SCHEMA_NEWER_MESSAGE, false),
            // ADR-0019, section 2: storage tells these apart since R2-32 (`23a74f9`). A file that
            // is not a database, or a step that fails, exits 78; a path this user cannot use, 73.
            // `E_SCHEMA_MISMATCH` (ADR-0018): the `schema_step` ledger names other steps than this
            // build's, so every restart would fail the same way. What is left as `E_STORAGE`
            // (`SQLITE_FULL` among it) exits 70 and the supervisor's breaker bounds the restarts.
            "E_DB_CORRUPT" | "E_MIGRATION" | "E_SCHEMA_MISMATCH" => {
                failure(DB_UNUSABLE, DB_UNUSABLE_MESSAGE, false)
            }
            "E_DB_ACCESS" => failure(DB_ACCESS, DB_ACCESS_MESSAGE, false),
            _ => wire_error(error),
        })?;
        let changed = store.mark_unfinished_runs_lost().map_err(wire_error)?;
        if changed > 0 {
            emza_telemetry::emit(
                "INFO",
                "unfinished runs of a previous daemon closed",
                &[("runs", changed.to_string())],
            );
        }
        // The files of attachments, beside the database. Opening the store removes the uploads a
        // previous daemon left open: their clients are gone.
        let attachments =
            attachments::Attachments::open(&attachments::root_of(db_path), attachments)?;
        let abandoned = attachments.blobs.swept_on_open();
        // R2-44: on dev and test the provider is a package of the registry; the launch spec is asked once, here.
        let packages = packages::Packages::open(config.channel_kind(), &packages::root_of(db_path));
        let (spec, expected, provider_needs_account, provider_package_id, provider_package_version) =
            config.resolve(&mut store, &packages)?;
        let store = SharedStore::new(store);
        let data_root = db_path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        let pool = ProviderPool::new(
            store.clone(),
            spec.clone(),
            data_root.clone(),
            expected.clone(),
            capacity,
            Arc::new(attachments.blobs.reader()),
        );
        let mut wiring = Self {
            store,
            pool,
            attachments,
            settings: settings::core_registry(),
            packages,
            data_root,
            provider_spec: spec,
            provider_name: expected,
            provider_needs_account,
            provider_package_id,
            provider_package_version,
            dev_test_channel: matches!(config.channel.as_str(), "dev" | "test"),
            admission_error: None,
            _lock: lock,
        };
        wiring.sweep_at_start(abandoned);
        // The declarations of the packages that are enabled join the core ones (ADR-0021).
        {
            let store = wiring.store.borrow();
            packages::register_enabled(&mut wiring.settings, &store, &wiring.packages);
        }
        wiring.seed_dev_leader()?;
        Ok(wiring)
    }

    /// What a start-up finds to clean in the attachments: the uploads a dead daemon left open
    /// (already removed), the unattached files that expired while it was down, and the blobs no
    /// row points at (a crash between the rename and the row, or a schema rolled back).
    fn sweep_at_start(&mut self, abandoned_uploads: usize) {
        self.sweep_expired();
        let orphans = {
            let repository = self.repository();
            self.attachments
                .blobs
                .sweep_unreferenced(|sha256| repository.blob_in_use(sha256).unwrap_or(true))
        };
        if abandoned_uploads > 0 || orphans > 0 {
            emza_telemetry::emit(
                "INFO",
                "attachment leftovers removed",
                &[
                    ("uploads", abandoned_uploads.to_string()),
                    ("blobs", orphans.to_string()),
                ],
            );
        }
    }

    #[cfg(test)]
    fn create_group(&mut self, group_id: &str, title: &str) -> Result<(), ErrorBody> {
        let group = GroupId::parse(group_id).map_err(invalid_id)?;
        self.repository_mut()
            .create_group(&group, title)
            .map_err(wire_error)
    }

    #[cfg(test)]
    fn create_thread(
        &mut self,
        group_id: &str,
        thread_id: &str,
        title: &str,
    ) -> Result<(), ErrorBody> {
        let group = GroupId::parse(group_id).map_err(invalid_id)?;
        let thread = ThreadId::parse(thread_id).map_err(invalid_id)?;
        self.repository_mut()
            .create_thread(&group, &thread, title)
            .map_err(wire_error)
    }

    /// The one store, for daemon-owned reads. Providers never see this handle.
    pub(super) fn repository(&self) -> std::cell::Ref<'_, SqliteStore> {
        self.store.borrow()
    }

    /// The one store, for daemon-owned writes. Providers never see this handle.
    pub(super) fn repository_mut(&self) -> std::cell::RefMut<'_, SqliteStore> {
        self.store.borrow_mut()
    }

    /// After a failure the daemon exits on, no run is admitted: a run stored as `Queued` that nothing
    /// will ever advance is worse than a refusal (R2-11).
    fn admitting(&self) -> Result<(), ErrorBody> {
        match &self.admission_error {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }

    pub fn start(&mut self, thread_id: &str, text: &str) -> Result<String, ErrorBody> {
        self.admitting()?;
        let thread = ThreadId::parse(thread_id).map_err(invalid_id)?;
        let run =
            new_run_id().map_err(|_| failure("internal", "could not allocate run id", true))?;
        let handle = run_handle(&thread, &run);
        let placement = self.run_placement(&thread)?;
        self.pool
            .start(
                &placement.key,
                placement.account.as_ref(),
                thread,
                run,
                text.to_owned(),
                &[],
                0,
                placement.snapshot.as_ref(),
                placement.options,
            )
            .map_err(wire_error)?;
        Ok(handle)
    }

    pub fn interrupt(&mut self, run_id: &str) -> Result<(), ErrorBody> {
        self.admitting()?;
        let (thread, run) = parse_run_handle(run_id)?;
        self.pool.interrupt(&thread, &run)
    }

    /// Ends the active run as failed because of what the provider did (see
    /// [`RunService::fail_active`]); the daemon stays up.
    pub fn fail_active_run(&mut self) -> Result<Option<EventEnvelope>, ErrorBody> {
        self.pool
            .fail_active(PortError {
                code: "invalid_provider_event",
                message: "provider event could not be recorded".to_owned(),
                retryable: false,
            })
            .map(|result| result.map(to_wire))
            .map_err(wire_error)
    }

    pub fn advance(&mut self) -> Result<Option<EventEnvelope>, ErrorBody> {
        self.pool
            .advance()
            .map(|result| result.map(to_wire))
            .map_err(wire_error)
    }

    #[cfg(test)]
    fn replay(
        &self,
        run_id: &str,
        since_seq: Option<u64>,
    ) -> Result<Vec<EventEnvelope>, ErrorBody> {
        let (thread, run) = parse_run_handle(run_id)?;
        let repo = self.repository();
        repo.run_state(&thread, &run).map_err(wire_error)?;
        let rows = repo
            .replay_run_events(&thread, &run, since_seq, 256)
            .map_err(wire_error)?;
        decode_rows(run_id, rows)
    }
}

fn decode_rows(run_id: &str, rows: Vec<StoredEvent>) -> Result<Vec<EventEnvelope>, ErrorBody> {
    rows.into_iter()
        .map(|row| {
            let envelope: EventEnvelope =
                serde_json::from_str(&row.payload).map_err(|_| corrupt_replay())?;
            if envelope.run_id != run_id || envelope.seq != row.seq {
                return Err(corrupt_replay());
            }
            Ok(envelope)
        })
        .collect()
}

fn corrupt_replay() -> ErrorBody {
    failure("replay_unavailable", "stored run event is invalid", false)
}

// The transport treats this handle as opaque. Encoding the thread ownership lets replay run
// after daemon restart using the existing thread-scoped lookup, without an unbounded cache.
fn run_handle(thread: &ThreadId, run: &RunId) -> String {
    format!("{thread}:{run}")
}

fn parse_run_handle(handle: &str) -> Result<(ThreadId, RunId), ErrorBody> {
    let (thread, run) = handle
        .split_once(':')
        .ok_or_else(|| failure("invalid_request", "invalid run handle", false))?;
    Ok((
        ThreadId::parse(thread).map_err(invalid_id)?,
        RunId::parse(run).map_err(invalid_id)?,
    ))
}

fn new_run_id() -> io::Result<RunId> {
    RunId::parse(&format!("r-{}", random_id()?)).map_err(io::Error::other)
}

fn random_id() -> io::Result<String> {
    // The daemon targets Unix (UDS), and needs opaque IDs valid across process restarts.
    let mut bytes = [0; 16];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

#[derive(Debug)]
struct WireEncoder;

impl RunEventEncoder for WireEncoder {
    fn encode(&self, envelope: &RunEnvelope) -> Result<String, PortError> {
        let payload = serde_json::to_string(&to_wire(envelope.clone())).map_err(|_| PortError {
            code: "internal",
            message: "could not encode event".to_owned(),
            retryable: false,
        })?;
        if payload.len() > MAX_FRAME_BYTES {
            return Err(PortError {
                code: "invalid_request",
                message: "event exceeds frame limit".to_owned(),
                retryable: false,
            });
        }
        Ok(payload)
    }
}

fn to_wire(envelope: RunEnvelope) -> EventEnvelope {
    let event = match envelope.event {
        RunOutput::Capabilities(c) => Event::ProviderCapabilities {
            capabilities: Capabilities {
                interrupt: c.interrupt == Support::Supported,
                steer: c.steer == Support::Supported,
                queue: c.queue == Support::Supported,
                resume: c.resume == Support::Supported,
                // Three states on the wire, unlike the flags above: a provider that never said
                // is unknown (absent), not "no".
                attachments: match c.attachments {
                    Support::Supported => Some(true),
                    Support::Unsupported => Some(false),
                    Support::Unknown => None,
                },
            },
        },
        RunOutput::Started { thread, snapshot } => Event::RunStarted {
            thread_id: thread.to_string(),
            snapshot: snapshot.map(|snapshot| RunSnapshotSummary {
                package_id: snapshot.package_id,
                package_version: snapshot.package_version,
                account_id: snapshot.account_id,
                model_id: snapshot.model_id,
                bot_name: snapshot.bot_name,
            }),
        },
        RunOutput::Delta(text) => Event::MessageDelta { text },
        RunOutput::ToolStarted { id, name } => Event::ToolStarted {
            tool_call_id: id,
            name,
            input_summary: None,
        },
        RunOutput::ToolFinished {
            id,
            name,
            ok,
            duration_ms,
        } => Event::ToolFinished {
            tool_call_id: id,
            name,
            ok,
            duration_ms,
            output_summary: None,
        },
        RunOutput::Usage {
            input,
            output,
            source,
        } => Event::Usage {
            input,
            output,
            source: match source {
                ProviderUsageSource::Provider => UsageSource::Provider,
                ProviderUsageSource::Estimate => UsageSource::Estimate,
                ProviderUsageSource::Unknown => UsageSource::Unknown,
            },
        },
        RunOutput::Completed => Event::RunCompleted,
        RunOutput::Interrupted => Event::RunInterrupted,
        RunOutput::Failed(error) => Event::RunFailed {
            error: wire_error(error),
        },
    };
    EventEnvelope {
        event_id: envelope.event_id,
        run_id: run_handle(&envelope.thread, &envelope.run),
        seq: envelope.seq,
        occurred_at: envelope.timestamp.occurred_at,
        event,
    }
}

/// The start-up failure for a database that a newer version of Emza wrote (its `user_version` is
/// above what this build migrates to; the file is left untouched). One fixed sentence: the cause
/// and the way out, no path, no code name, no SQL. Printed as the whole of stderr, exit 78.
pub const SCHEMA_NEWER_MESSAGE: &str = "this database was written by a newer version of Emza; run that version, or restore a copy of the database made before it. The database was left untouched.";

/// `ErrorBody::code` of that failure; `worker::backend` turns it into exit 78.
pub const SCHEMA_NEWER: &str = "schema_newer";

/// A database a restart cannot fix: corrupt, or a migration step missing or failing. Start-up only
/// (no wire code); `worker` turns it into exit 78.
pub const DB_UNUSABLE: &str = "db_unusable";
const DB_UNUSABLE_MESSAGE: &str =
    "the database cannot be opened or migrated; restore a copy made before the failure";

/// A database file or directory this process cannot use (permissions, path): exit 73.
pub const DB_ACCESS: &str = "db_access";
const DB_ACCESS_MESSAGE: &str = "the database file or its directory cannot be used by this user";

fn wire_error(error: PortError) -> ErrorBody {
    // One table for every port -> wire error (T07-F02); unknown codes never leak their message.
    // The message is redacted on its way to a client (M3-T09): no absolute path, no `NAME=value`.
    let mut body = emza_transport::error_map::port_to_wire(&error);
    body.message = emza_telemetry::redact_text(&body.message);
    body
}

fn invalid_id(_: IdError) -> ErrorBody {
    failure("invalid_request", "invalid identifier", false)
}

fn failure(code: &str, message: &str, retryable: bool) -> ErrorBody {
    ErrorBody {
        code: code.to_owned(),
        message: message.to_owned(),
        retryable,
    }
}

#[derive(Debug)]
struct UtcClock;

impl RunClock for UtcClock {
    fn now(&self) -> Timestamp {
        let millis = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(duration) => i64::try_from(duration.as_millis()).unwrap_or(MAX_UTC_MILLIS),
            Err(error) => -i64::try_from(error.duration().as_millis()).unwrap_or(-MIN_UTC_MILLIS),
        };
        let at_ms = millis.clamp(MIN_UTC_MILLIS, MAX_UTC_MILLIS);
        Timestamp {
            at_ms,
            occurred_at: format_utc(at_ms),
        }
    }
}

const MIN_UTC_MILLIS: i64 = -62_167_219_200_000; // 0000-01-01T00:00:00.000Z
const MAX_UTC_MILLIS: i64 = 253_402_300_799_999; // 9999-12-31T23:59:59.999Z

fn format_utc(at_ms: i64) -> String {
    let seconds = at_ms.div_euclid(1000);
    let day_seconds = seconds.rem_euclid(86_400);
    let hour = day_seconds / 3600;
    let minute = day_seconds / 60 % 60;
    let second = day_seconds % 60;
    let millis = at_ms.rem_euclid(1000);

    // Gregorian civil date from epoch days, with March as the first month of each cycle.
    let days = seconds.div_euclid(86_400) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let march_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let month = if march_month < 10 {
        march_month + 3
    } else {
        march_month - 9
    };
    let year = era * 400 + year_of_era + i64::from(month <= 2);

    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod redaction_tests {
    use super::*;

    #[test]
    fn a_message_for_a_client_carries_no_path_or_env_value() {
        let error = PortError {
            code: "provider_quota",
            message: "failed at /Users/fixture/data/accounts/ab12cd/config with CLAUDE_CONFIG_DIR=/Users/fixture/x token=zzz".to_owned(),
            retryable: false,
        };
        let body = wire_error(error);
        for leak in ["/Users", "fixture", "ab12cd", "zzz"] {
            assert!(!body.message.contains(leak), "{leak} in {}", body.message);
        }
        assert!(body.message.contains("…/config"), "{}", body.message);
    }
}
