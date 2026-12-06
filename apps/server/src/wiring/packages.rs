//! Packages in the daemon (R2-44, ADR-0021): the registry port over the store the daemon already holds, the seed of
//! the packages that ship with it, the choice of the provider on `dev` and `test`, the `package.*` commands of the
//! wire, and the settings a package declares.
//!
//! `emza-plugin-host` knows files and lifecycle, `emza-application` the registry port, `emza-storage` the rows,
//! `emza-settings` declarations and `emza-protocol` the wire; this is the one place that holds all of them.
//!
//! Start-up failures are one fixed sentence each (no path, no code name, no text of a manifest) under the code
//! [`PROVIDER_PACKAGE`], which `worker` turns into exit 78: a restart cannot fix them.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use emza_application::package::{
    FailureOutcome, PackageAudit, PackageCommand as RegistryCommand, PackagePage as RegistryPage,
    PackagePin, PackageRecord, PackageRegistry, PackageState as RegistryState, check_package_id,
};
use emza_application::ports::PortError;
use emza_plugin_host::SDK_PROTOCOL_VERSION;
use emza_plugin_host::package::{
    ApplyMode as ManifestApply, Channel, InstallError, MAX_FILE_BYTES, Manifest, Origin,
    PackageError, PackageService, PackageStore, SettingKind,
};
use emza_protocol::{
    ErrorBody, PACKAGE_GRANT_MAX, PACKAGE_LIST_DEFAULT_LIMIT, PACKAGE_LIST_MAX_LIMIT,
    PACKAGE_PATH_MAX_BYTES, PackageCommand, PackageResult, PackageState, PackageSummary,
    package_error, sha256_hex,
};
use emza_settings::{
    ApplyMode, Merge, PackageId, Registry, Scope, Sensitivity, SettingDecl, SettingKey,
    SettingType, SettingValue, Sync as SyncMode,
};
use emza_storage::SqliteStore;

use super::builtin::{BuiltIn, PLACEHOLDER_SHA256};
use super::{Wiring, failure};

/// `ErrorBody::code` of a provider package that cannot be started; `worker` turns it into exit 78.
pub const PROVIDER_PACKAGE: &str = "provider_package_unusable";

/// Who the registry's audit names for what the daemon does to its own packages, and the correlation id that says
/// why: a built-in package is trusted because it is part of this build, on the channels that run it (dev, test).
const BUILT_IN_ACTOR: &str = "builtin:daemon";
const BUILT_IN_CORRELATION: &str = "builtin-dev-test";

fn unusable(message: &str) -> ErrorBody {
    failure(PROVIDER_PACKAGE, message, false)
}

/// The channel a name stands for: anything but `dev` and `test` is `stable` (the strictest).
pub(super) fn channel_of(name: &str) -> Channel {
    match name {
        "dev" => Channel::Dev,
        "test" => Channel::Test,
        _ => Channel::Stable,
    }
}

/// Where the packages of the database at `db` live: beside it, like its attachments.
pub(super) fn root_of(db: &Path) -> PathBuf {
    let mut root = db.as_os_str().to_owned();
    root.push(".packages");
    PathBuf::from(root)
}

/// The registry port over the store the daemon holds: `RunService` owns it, so a `PackageService` is built per call
/// over a mutable borrow (the same pattern as `SettingsService`).
pub(super) struct RegistryRef<'a>(pub(super) &'a mut SqliteStore);

impl PackageRegistry for RegistryRef<'_> {
    fn get(&self, id: &str) -> Result<Option<PackageRecord>, PortError> {
        PackageRegistry::get(&*self.0, id)
    }

    fn list_page(&self, after_id: Option<&str>, limit: u32) -> Result<RegistryPage, PortError> {
        PackageRegistry::list_page(&*self.0, after_id, limit)
    }

    fn apply(&mut self, command: &RegistryCommand) -> Result<Option<PackageRecord>, PortError> {
        PackageRegistry::apply(&mut *self.0, command)
    }

    fn record_provider_failure(
        &mut self,
        id: &str,
        threshold: u32,
        audit: &PackageAudit,
    ) -> Result<FailureOutcome, PortError> {
        PackageRegistry::record_provider_failure(&mut *self.0, id, threshold, audit)
    }

    fn record_provider_success(&mut self, id: &str) -> Result<(), PortError> {
        PackageRegistry::record_provider_success(&mut *self.0, id)
    }

    fn put_pin(
        &mut self,
        id: &str,
        user_id: &str,
        digest: &str,
        audit: &PackageAudit,
    ) -> Result<PackagePin, PortError> {
        PackageRegistry::put_pin(&mut *self.0, id, user_id, digest, audit)
    }

    fn clear_pin(
        &mut self,
        id: &str,
        user_id: &str,
        audit: &PackageAudit,
    ) -> Result<bool, PortError> {
        PackageRegistry::clear_pin(&mut *self.0, id, user_id, audit)
    }

    fn pins(&self, id: &str) -> Result<Vec<PackagePin>, PortError> {
        PackageRegistry::pins(&*self.0, id)
    }
}

/// The package area of this daemon and the channel it runs on.
#[derive(Debug)]
pub(super) struct Packages {
    channel: Channel,
    root: PathBuf,
    store: Option<PackageStore>,
}

impl Packages {
    /// Opens (creates, 0700) the area under `root`. On `stable` a failure is not fatal (no package runs there; the
    /// commands answer `package_unavailable`); on `dev` and `test` the caller needs the area and says so.
    pub(super) fn open(channel: Channel, root: &Path) -> Self {
        let store = PackageStore::open(root).ok();
        if store.is_some() {
            sweep_seeds(root);
        }
        Self {
            channel,
            root: root.to_owned(),
            store,
        }
    }

    /// Tests: run the same daemon as if it were on another channel.
    #[cfg(test)]
    pub(super) fn force_channel(&mut self, channel: Channel) {
        self.channel = channel;
    }

    fn store(&self) -> Result<&PackageStore, ErrorBody> {
        self.store.as_ref().ok_or_else(|| {
            failure(
                package_error::UNAVAILABLE,
                "package area is not available",
                false,
            )
        })
    }

    fn service<'a>(
        &self,
        registry: &'a mut SqliteStore,
    ) -> Result<PackageService<RegistryRef<'a>>, ErrorBody> {
        Ok(PackageService::new(
            RegistryRef(registry),
            self.store()?.clone(),
            self.channel,
            SDK_PROTOCOL_VERSION,
        ))
    }
}

/// A built-in package and where its binary is (read from the environment once, when the daemon is configured).
#[derive(Debug, Clone)]
pub(super) struct Source {
    pub(super) built_in: &'static BuiltIn,
    pub(super) binary: PathBuf,
}

/// What `dev` and `test` start: the id of the package, and the built-in packages to seed first.
#[derive(Debug, Clone)]
pub(super) struct Selection {
    pub(super) id: String,
    pub(super) sources: Vec<Source>,
}

/// A directory `seed-*` under the package area that a crash left behind.
fn sweep_seeds(root: &Path) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with("seed-") {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// The source directory of a built-in install: a manifest with the real hash beside a copy of the binary, private
/// to this user, removed when it goes out of scope (the install copies it again into the hashed directory).
struct SeedDir(PathBuf);

impl SeedDir {
    fn create(root: &Path, file: &str, manifest: &[u8], binary: &[u8]) -> Result<Self, ErrorBody> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let path = root.join(format!("seed-{}-{nanos}", std::process::id()));
        let io = |_| unusable("built-in provider package cannot be prepared");
        DirBuilder::new().mode(0o700).create(&path).map_err(io)?;
        let dir = Self(path);
        let write = |name: &str, bytes: &[u8], mode: u32| -> Result<(), ErrorBody> {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(mode)
                .open(dir.0.join(name))
                .map_err(io)?;
            file.write_all(bytes).map_err(io)
        };
        write(emza_plugin_host::package::MANIFEST_FILE, manifest, 0o600)?;
        if let Some(parent) = Path::new(file).parent()
            && parent != Path::new("")
        {
            DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir.0.join(parent))
                .map_err(io)?;
        }
        write(file, binary, 0o700)?;
        Ok(dir)
    }
}

impl Drop for SeedDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn built_in_audit() -> PackageAudit {
    PackageAudit {
        actor: BUILT_IN_ACTOR.to_owned(),
        correlation_id: Some(BUILT_IN_CORRELATION.to_owned()),
    }
}

/// Puts one built-in package in the registry, at the version of the binary found now.
///
/// - not there: install, then enable with the capabilities of the manifest as the grant (built-in, dev/test);
/// - there as `installed` (a crash between the two): removed and done again;
/// - there as `enabled` or `disabled`: updated to the new binary (the same digest is already seeded and is
///   left alone), and **enabled again when it was disabled**: a built-in of a dev/test daemon is auto-enabled, so
///   a `package.disable` of it lasts until the next start (a daemon that exits 78 cannot be told to enable it);
/// - `quarantined` or waiting for approval: not touched; the caller reports why the package cannot run.
fn seed_one(
    db: &mut SqliteStore,
    packages: &Packages,
    source: &Source,
) -> Result<String, ErrorBody> {
    let template = source
        .built_in
        .template()
        .map_err(|_| unusable("built-in provider package manifest is invalid"))?;
    let id = template.id.to_string();
    let file = template.entrypoint.clone();
    if source.built_in.manifest.matches(PLACEHOLDER_SHA256).count() != 1 {
        return Err(unusable("built-in provider package manifest is invalid"));
    }
    let missing = || unusable("built-in provider package binary is missing");
    let meta = fs::metadata(&source.binary).map_err(|_| missing())?;
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return Err(missing());
    }
    let binary = fs::read(&source.binary).map_err(|_| missing())?;
    // The hash is taken from the bytes that are written to the seed directory, not from the file again.
    let manifest = source
        .built_in
        .manifest
        .replacen(PLACEHOLDER_SHA256, &sha256_hex(&binary), 1);
    let seed = SeedDir::create(&packages.root, &file, manifest.as_bytes(), &binary)?;
    let store = packages.store().map_err(|_| unusable(AREA))?.clone();
    let audit = built_in_audit();
    let grant: Vec<String> = template.capabilities.iter().cloned().collect();
    let channel = packages.channel;

    let mut service = PackageService::new(
        RegistryRef(&mut *db),
        store.clone(),
        channel,
        SDK_PROTOCOL_VERSION,
    );
    let failed = |_: PackageError| unusable("built-in provider package cannot be installed");
    let mut current = service.get(&id).map_err(failed)?;
    if let Some(record) = &current {
        match record.state {
            RegistryState::Quarantined | RegistryState::PendingApproval(_) => return Ok(id),
            RegistryState::Installed => {
                service.uninstall(&id, audit.clone()).map_err(failed)?;
                current = None;
            }
            RegistryState::Enabled | RegistryState::Disabled => {}
        }
    }
    match current {
        None => {
            service
                .install(&seed.0, Origin::BuiltIn, audit.clone())
                .map_err(failed)?;
            service.enable(&id, grant, audit).map_err(failed)?;
        }
        Some(record) => {
            let mut replaced = None;
            match service.update(&id, &seed.0, Origin::BuiltIn, audit.clone()) {
                Ok(updated) if updated.current.info.digest != record.current.info.digest => {
                    replaced = Some(record.current.info.digest.clone());
                }
                Ok(_) => {}
                // The same digest: this binary is seeded already.
                Err(PackageError::Registry(error)) if error.code == "E_ALREADY_EXISTS" => {}
                Err(error) => return Err(failed(error)),
            }
            // A built-in of a dev/test daemon is enabled by the build that carries it: a `package.disable` of it
            // lasts until the next start, so that a database never needs deleting to get its provider back.
            let disabled = service
                .get(&id)
                .map_err(failed)?
                .is_some_and(|now| now.state == RegistryState::Disabled);
            if disabled {
                service.enable(&id, grant, audit).map_err(failed)?;
            }
            drop(service);
            // The binary of the version that was replaced is of no use to anyone unless it is pinned.
            if let Some(old) = replaced
                && RegistryRef(db).pins(&id).is_ok_and(|pins| pins.is_empty())
            {
                let _ = store.remove_package_dir(&old);
            }
        }
    }
    Ok(id)
}

const AREA: &str = "package area cannot be used by this user";

/// Chooses the provider package on `dev` and `test`: seeds the built-in packages, then asks the registry for the
/// launch spec of the one selected, **once** (it hashes the whole package again). Returns the program and the name
/// the process must announce in its `hello` (the `provider_name` of its manifest; ADR-0021 "id ↔ hello").
///
/// # Errors
/// [`PROVIDER_PACKAGE`] with one fixed sentence: not installed, not enabled, quarantined, waiting for approval,
/// not allowed on this channel, or the files do not match their recorded hash.
pub(super) fn resolve_provider(
    db: &mut SqliteStore,
    packages: &Packages,
    selection: &Selection,
) -> Result<(PathBuf, String, bool, String, Option<String>), ErrorBody> {
    let store = packages.store().map_err(|_| unusable(AREA))?;
    if let Ok(report) = store.cleanup_staging()
        && report.removed > 0
    {
        emza_telemetry::emit(
            "INFO",
            "package staging leftovers removed",
            &[("entries", report.removed.to_string())],
        );
    }
    for source in &selection.sources {
        let wanted = source
            .built_in
            .template()
            .is_ok_and(|m| m.id.to_string() == selection.id);
        match seed_one(db, packages, source) {
            Ok(_) => {}
            // What is selected must be seeded; another built-in whose binary is not there (not built) must not
            // stop a daemon that does not use it.
            Err(error) if wanted => return Err(error),
            Err(_) => emza_telemetry::emit("WARN", "built-in package not seeded", &[]),
        }
    }
    let service = packages.service(db).map_err(|_| unusable(AREA))?;
    let launch = service
        .launch_spec(&selection.id)
        .map_err(|error| launch_failure(&error))?;
    Ok((
        launch.entrypoint,
        launch.provider_name,
        launch.needs_account,
        launch.package_id,
        Some(launch.version),
    ))
}

/// The sentence a failed launch exits with.
fn launch_failure(error: &PackageError) -> ErrorBody {
    match error {
        PackageError::NotFound => unusable("provider package is not installed"),
        PackageError::NotRunnable { state } => unusable(match state {
            RegistryState::Quarantined => {
                "provider package is quarantined and does not turn itself back on"
            }
            RegistryState::PendingApproval(_) => {
                "provider package has an update waiting for approval"
            }
            _ => "provider package is not enabled",
        }),
        PackageError::Install(InstallError::ChannelNotAllowed { .. }) => {
            unusable("provider package is not allowed on this channel")
        }
        PackageError::Install(_) => {
            unusable("provider package does not match its recorded hash or layout")
        }
        PackageError::Registry(_) | PackageError::IdMismatch | PackageError::Unexpected => {
            unusable("provider package registry cannot be read")
        }
    }
}

/// The checks `EMZA_PROVIDER` must pass on `dev` and `test`: it names a package.
pub(super) fn valid_package_id(id: &str) -> bool {
    check_package_id(id).is_ok()
}

// --- settings a package declares (ADR-0021, plugin-conventions) ---

/// The declarations of the manifest as settings of the package's namespace. The key is always
/// `<publisher>.<name>.<key>`: the host builds it, so a package cannot declare a key of another namespace.
///
/// Mapping: `integer` to an integer in `min..=max`, `boolean` to a boolean, `text` to text of up to `max_len`
/// characters (`max_len` counts bytes in the manifest, so a longer-in-bytes default is refused there first);
/// scope `user`, kept on this device, an ordinary preference that nothing locks. `restart` is `session_restart`
/// (stored, reported `not_applied`).
fn declarations(manifest: &Manifest) -> Option<Vec<SettingDecl>> {
    let owner = PackageId::parse(&manifest.id.to_string()).ok()?;
    let prefix = owner.key_prefix();
    manifest
        .settings
        .iter()
        .map(|decl| {
            let (ty, default) = match &decl.kind {
                SettingKind::Integer { min, max, default } => (
                    SettingType::Int {
                        min: *min,
                        max: *max,
                    },
                    SettingValue::Int(*default),
                ),
                SettingKind::Boolean { default } => {
                    (SettingType::Bool, SettingValue::Bool(*default))
                }
                SettingKind::Text { max_len, default } => (
                    SettingType::Text {
                        min_chars: 0,
                        max_chars: usize::try_from(*max_len).ok()?,
                    },
                    SettingValue::Text(default.clone()),
                ),
            };
            Some(SettingDecl {
                key: SettingKey::parse(&format!("{prefix}{}", decl.key)).ok()?,
                ty,
                default: Some(default),
                scopes: vec![Scope::User],
                owner: owner.clone(),
                apply_mode: match decl.apply_mode {
                    ManifestApply::Instant => ApplyMode::Instant,
                    ManifestApply::NextRequest => ApplyMode::NextRequest,
                    ManifestApply::NextRun => ApplyMode::NextRun,
                    ManifestApply::Restart => ApplyMode::SessionRestart,
                },
                sync: SyncMode::DeviceOnly,
                sensitivity: Sensitivity::Normal,
                merge: Merge::Override,
                lockable: false,
            })
        })
        .collect()
}

/// Registers what the package declares, all or nothing. A package whose declarations do not validate (the host
/// did not accept them, or one collides) declares nothing: it is logged, and the package itself is not refused.
pub(super) fn register_settings(registry: &mut Registry, manifest: &Manifest) {
    let owner = manifest.id.to_string();
    registry.unregister_namespace(&owner);
    let registered = declarations(manifest).is_some_and(|decls| {
        decls
            .into_iter()
            .try_for_each(|decl| registry.register(decl))
            .is_ok()
    });
    if !registered {
        registry.unregister_namespace(&owner);
        emza_telemetry::emit(
            "WARN",
            "package settings not registered",
            &[("package", owner)],
        );
    }
}

/// Registers the declarations of every enabled package, when the daemon starts. A manifest that cannot be read now
/// (the directory is gone or was altered) declares nothing; the provider launch is what verifies a package.
pub(super) fn register_enabled(registry: &mut Registry, db: &SqliteStore, packages: &Packages) {
    let Ok(store) = packages.store() else {
        return;
    };
    let mut after: Option<String> = None;
    // Bounded: a page is at most 100 and the registry cannot hold more packages than a user installs by hand.
    for _ in 0..1000 {
        let Ok(page) = PackageRegistry::list_page(db, after.as_deref(), 100) else {
            return;
        };
        for record in &page.items {
            if record.state == RegistryState::Enabled
                && let Ok(manifest) =
                    store.read_manifest(&record.current.info.digest, SDK_PROTOCOL_VERSION)
            {
                register_settings(registry, &manifest);
            }
        }
        match page.next_after_id {
            Some(next) => after = Some(next),
            None => return,
        }
    }
}

// --- the wire ---

fn wire(code: &str, message: &str, retryable: bool) -> ErrorBody {
    failure(code, message, retryable)
}

/// The wire error of a failure: one fixed sentence per code, never the text of the failure (it may hold the
/// relative path of a file the package listed, or the text of the operating system).
fn package_wire_error(error: &PackageError) -> ErrorBody {
    match error {
        PackageError::NotFound => wire(package_error::UNKNOWN, "unknown package", false),
        PackageError::Install(install) => match install {
            InstallError::ChannelNotAllowed { .. } => wire(
                package_error::CHANNEL_NOT_ALLOWED,
                "package cannot run on this channel",
                false,
            ),
            InstallError::ReservedPublisher => wire(
                package_error::RESERVED_PUBLISHER,
                "publisher is reserved",
                false,
            ),
            InstallError::Manifest(_) => wire(
                package_error::MANIFEST_INVALID,
                "package manifest is not valid",
                false,
            ),
            InstallError::HashMismatch { .. } | InstallError::ChangedDuringInstall => wire(
                package_error::HASH_MISMATCH,
                "package does not match its hash",
                false,
            ),
            InstallError::FileTooLarge { .. }
            | InstallError::PackageTooLarge
            | InstallError::TooManyEntries => {
                wire(package_error::TOO_LARGE, "package is over a limit", false)
            }
            InstallError::Io { .. }
            | InstallError::DestinationCorrupt
            | InstallError::InvalidDigest => wire(
                package_error::UNAVAILABLE,
                "package area is not available",
                false,
            ),
            InstallError::SourceNotDirectory
            | InstallError::Symlink { .. }
            | InstallError::SpecialFile { .. }
            | InstallError::Unlisted { .. }
            | InstallError::MissingFile { .. }
            | InstallError::InvalidLayout => wire(
                package_error::SOURCE_INVALID,
                "package directory is not valid",
                false,
            ),
        },
        PackageError::Registry(port) => match port.code {
            "E_NOT_FOUND" => wire(package_error::UNKNOWN, "unknown package", false),
            "E_ALREADY_EXISTS" => wire(
                package_error::ALREADY_INSTALLED,
                "package is installed already",
                false,
            ),
            "E_STALE_VERSION" => wire(
                package_error::CONFLICT,
                "package changed meanwhile, read it again",
                true,
            ),
            "E_INVALID_TRANSITION" => wire(
                package_error::INVALID_TRANSITION,
                "package is not in a state that allows this",
                false,
            ),
            "E_GRANT_REQUIRED" => wire(
                package_error::GRANT_REQUIRED,
                "grant does not cover the capabilities of the package",
                false,
            ),
            "E_INVALID_INPUT" => wire("invalid_request", "invalid package request", false),
            _ => wire(
                package_error::UNAVAILABLE,
                "package registry is not available",
                false,
            ),
        },
        PackageError::IdMismatch | PackageError::NotRunnable { .. } | PackageError::Unexpected => {
            wire(
                package_error::UNAVAILABLE,
                "package registry is not available",
                false,
            )
        }
    }
}

fn summary(record: &PackageRecord, store: Option<&PackageStore>) -> PackageSummary {
    let manifest = store.and_then(|store| {
        store
            .read_manifest(&record.current.info.digest, SDK_PROTOCOL_VERSION)
            .ok()
    });
    PackageSummary {
        id: record.id.clone(),
        state: match record.state {
            RegistryState::Installed => PackageState::Installed,
            RegistryState::Enabled => PackageState::Enabled,
            RegistryState::Disabled => PackageState::Disabled,
            RegistryState::PendingApproval(_) => PackageState::PendingApproval,
            RegistryState::Quarantined => PackageState::Quarantined,
        },
        version: record.current.info.version.clone(),
        digest: record.current.info.digest.clone(),
        capabilities: record.current.info.capabilities.clone(),
        granted: record.granted.clone(),
        pending_version: record.pending.as_ref().map(|p| p.info.version.clone()),
        failure_count: record.failure_count,
        package_type: manifest
            .as_ref()
            .map(|manifest| match manifest.package_type {
                emza_plugin_host::package::PackageType::Provider => "provider".to_owned(),
            }),
        provider_name: manifest
            .as_ref()
            .and_then(|manifest| manifest.provider_name.clone()),
        needs_account: manifest.as_ref().map(|manifest| manifest.needs_account),
        login_env: manifest
            .as_ref()
            .and_then(|manifest| manifest.login_env.clone()),
        login_command: manifest
            .as_ref()
            .and_then(|manifest| manifest.login_command.clone()),
    }
}

fn valid_id(id: &str) -> Result<(), ErrorBody> {
    check_package_id(id).map_err(|_| wire(package_error::INVALID_ID, "invalid package id", false))
}

fn valid_path(path: &str) -> Result<&Path, ErrorBody> {
    let path = Path::new(path);
    let ok = !path.as_os_str().is_empty()
        && path.as_os_str().len() <= PACKAGE_PATH_MAX_BYTES
        && path.is_absolute()
        && !path.to_string_lossy().contains('\0');
    if ok {
        Ok(path)
    } else {
        Err(wire(
            "invalid_request",
            "path must be absolute and at most 1024 bytes",
            false,
        ))
    }
}

fn valid_grant(grant: &[String]) -> Result<(), ErrorBody> {
    // The registry checks the names against the manifest's own rules; here only the bounds of the frame.
    if grant.len() > PACKAGE_GRANT_MAX || grant.iter().any(|name| name.len() > 64) {
        return Err(wire("invalid_request", "invalid grant", false));
    }
    Ok(())
}

impl Wiring {
    /// Serves one `package.*` command. `actor` comes from the connection (the peer uid) and is what the registry's
    /// audit names.
    pub(super) fn package(
        &mut self,
        actor: &str,
        command: &PackageCommand,
    ) -> Result<PackageResult, ErrorBody> {
        let audit = PackageAudit {
            actor: actor.to_owned(),
            correlation_id: super::settings::correlation(command.request_id()),
        };
        let fail = |error: PackageError| package_wire_error(&error);
        match command {
            PackageCommand::List { after, limit, .. } => {
                if let Some(after) = after {
                    valid_id(after)?;
                }
                let limit = limit
                    .unwrap_or(PACKAGE_LIST_DEFAULT_LIMIT)
                    .clamp(1, PACKAGE_LIST_MAX_LIMIT);
                let page = self
                    .packages
                    .service(&mut self.repository_mut())?
                    .list_page(after.as_deref(), limit)
                    .map_err(fail)?;
                Ok(PackageResult::Page {
                    items: page
                        .items
                        .iter()
                        .map(|record| summary(record, self.packages.store().ok()))
                        .collect(),
                    more: page.next_after_id.is_some(),
                })
            }
            PackageCommand::Install { path, .. } => {
                // Q6: a package is code that runs as the user until there is a sandbox and a signature; `stable`
                // installs none. Checked before the path is looked at.
                if self.packages.channel == Channel::Stable {
                    return Err(wire(
                        package_error::INSTALL_DISABLED,
                        "packages cannot be installed on this channel",
                        false,
                    ));
                }
                let path = valid_path(path)?;
                let record = self
                    .packages
                    .service(&mut self.repository_mut())?
                    .install(path, Origin::User, audit)
                    .map_err(fail)?;
                Ok(PackageResult::One(Box::new(summary(
                    &record,
                    self.packages.store().ok(),
                ))))
            }
            PackageCommand::Enable {
                package_id, grant, ..
            } => {
                valid_id(package_id)?;
                valid_grant(grant)?;
                let record = self
                    .packages
                    .service(&mut self.repository_mut())?
                    .enable(package_id, grant.clone(), audit)
                    .map_err(fail)?;
                let store = self.packages.store()?;
                if let Ok(manifest) =
                    store.read_manifest(&record.current.info.digest, SDK_PROTOCOL_VERSION)
                {
                    register_settings(&mut self.settings, &manifest);
                }
                Ok(PackageResult::One(Box::new(summary(
                    &record,
                    self.packages.store().ok(),
                ))))
            }
            PackageCommand::Disable { package_id, .. } => {
                valid_id(package_id)?;
                let record = self
                    .packages
                    .service(&mut self.repository_mut())?
                    .disable(package_id, audit)
                    .map_err(fail)?;
                // The declarations go; the values stay (orphans), and `get_effective` answers `setting_unknown`.
                self.settings.unregister_namespace(package_id);
                Ok(PackageResult::One(Box::new(summary(
                    &record,
                    self.packages.store().ok(),
                ))))
            }
            PackageCommand::Uninstall { package_id, .. } => {
                valid_id(package_id)?;
                self.packages
                    .service(&mut self.repository_mut())?
                    .uninstall(package_id, audit)
                    .map_err(fail)?;
                self.settings.unregister_namespace(package_id);
                Ok(PackageResult::Removed(package_id.clone()))
            }
        }
    }
}
