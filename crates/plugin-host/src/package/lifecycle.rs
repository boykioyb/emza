//! Package lifecycle on top of the registry port (M2-R2-43, ADR-0021 sections 3 and 4).
//!
//! [`PackageService`] never decides a state. Every change is a [`PackageCommand`] sent through
//! [`PackageRegistry::apply`], which runs the transition table of `emza-application` and writes
//! the audit row; this module prepares the files (staging, hashing, the rename) and reports what
//! the registry answered. Order matters and is the same everywhere:
//!
//! - **install / update:** files first (`packages/<digest>`), registry second. A crash in between
//!   leaves an unreferenced directory, never a registry row without files.
//! - **uninstall / reject:** registry first, files second. A crash in between leaves an
//!   unreferenced directory, never a row that points at nothing.
//!
//! Settings are not touched here (`plugin-host` cannot see them): uninstall removes the package
//! directory and its registry rows only, and the composition root keeps the namespace's settings
//! (R2-44).

use super::{
    install::{InstallError, InstallPolicy, Installed, PackageStore, install_dir},
    manifest::{Channel, Manifest},
};
use emza_application::{
    package::{
        FailureOutcome, PackageAction, PackageAudit, PackageCommand, PackagePage, PackageRecord,
        PackageRegistry, PackageState,
    },
    ports::PortError,
};
use std::{fmt, path::PathBuf};

/// Consecutive provider failures that quarantine an enabled package. PROVISIONAL: no
/// measurement behind the number.
pub const DEFAULT_FAILURE_THRESHOLD: u32 = 3;

/// Who is installing: the user, or the host seeding a built-in package.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// A path the user chose. Publisher `emza` is refused.
    User,
    /// A package from the directory that ships with the binary. May use publisher `emza`.
    BuiltIn,
}

/// Why a lifecycle call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageError {
    /// Staging, hashing or reading the package directory failed.
    Install(InstallError),
    /// The registry refused (see the codes of [`PackageRegistry`]), or failed.
    Registry(PortError),
    /// No package with this id.
    NotFound,
    /// The package at the update source has another id than the package being updated.
    IdMismatch,
    /// The package may not run: it is not `Enabled`.
    NotRunnable { state: PackageState },
    /// The registry did not return a record where it must.
    Unexpected,
}

impl PackageError {
    /// Stable machine-readable code: the registry's or the install error's, or one of ours.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Install(error) => error.code(),
            Self::Registry(error) => error.code,
            Self::NotFound => "E_NOT_FOUND",
            Self::IdMismatch => "package_id_mismatch",
            Self::NotRunnable { .. } => "package_not_runnable",
            Self::Unexpected => "E_INTERNAL",
        }
    }
}

impl fmt::Display for PackageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Install(error) => error.fmt(f),
            Self::Registry(error) => error.fmt(f),
            Self::NotFound => f.write_str("package not found"),
            Self::IdMismatch => f.write_str("package id differs from the installed package"),
            Self::NotRunnable { state } => write!(f, "package is {state}, not enabled"),
            Self::Unexpected => f.write_str("registry returned an unexpected answer"),
        }
    }
}

impl std::error::Error for PackageError {}

impl From<InstallError> for PackageError {
    fn from(error: InstallError) -> Self {
        Self::Install(error)
    }
}

impl From<PortError> for PackageError {
    fn from(error: PortError) -> Self {
        Self::Registry(error)
    }
}

/// What the runtime needs to start an enabled package. Everything is read from the hashed
/// directory, never from the source the package was installed from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchSpec {
    pub package_id: String,
    pub digest: String,
    pub version: String,
    /// `packages/<digest>`, canonical.
    pub dir: PathBuf,
    /// The entrypoint, canonical and inside [`dir`](Self::dir). Start it with `dir` as the
    /// working directory.
    pub entrypoint: PathBuf,
    /// The name the process must announce in `hello.provider` (ADR-0021).
    pub provider_name: String,
    /// Whether a Leader using this provider must name an account before it may run (ADR-0032).
    pub needs_account: bool,
}

/// Lifecycle of packages: files in a [`PackageStore`], state in a [`PackageRegistry`].
#[derive(Debug)]
pub struct PackageService<R> {
    registry: R,
    store: PackageStore,
    channel: Channel,
    host_sdk: u32,
    failure_threshold: u32,
}

impl<R: PackageRegistry> PackageService<R> {
    /// `channel` is the channel of this build/profile; on `Stable` installs, enables and
    /// launches are refused (Q6).
    pub fn new(registry: R, store: PackageStore, channel: Channel, host_sdk: u32) -> Self {
        Self {
            registry,
            store,
            channel,
            host_sdk,
            failure_threshold: DEFAULT_FAILURE_THRESHOLD,
        }
    }

    /// Sets the consecutive-failure threshold (at least 1).
    #[must_use]
    pub fn with_failure_threshold(mut self, threshold: u32) -> Self {
        self.failure_threshold = threshold.max(1);
        self
    }

    /// Removes what an interrupted install left in `staging/`. Call once at start-up.
    ///
    /// # Errors
    /// [`PackageError::Install`] when `staging/` cannot be listed.
    pub fn cleanup_staging(&self) -> Result<super::install::CleanupReport, PackageError> {
        Ok(self.store.cleanup_staging()?)
    }

    /// One package.
    ///
    /// # Errors
    /// [`PackageError::Registry`].
    pub fn get(&self, id: &str) -> Result<Option<PackageRecord>, PackageError> {
        Ok(self.registry.get(id)?)
    }

    /// A page of packages ordered by id.
    ///
    /// # Errors
    /// [`PackageError::Registry`].
    pub fn list_page(
        &self,
        after_id: Option<&str>,
        limit: u32,
    ) -> Result<PackagePage, PackageError> {
        Ok(self.registry.list_page(after_id, limit)?)
    }

    /// Installs the package in directory `source`: stage, verify, rename, then
    /// `PackageAction::Install`. The package ends `Installed` (not authorized to run).
    ///
    /// # Errors
    /// [`PackageError::Install`] before anything is visible; [`PackageError::Registry`] (the new
    /// directory is removed again when this call created it).
    pub fn install(
        &mut self,
        source: &std::path::Path,
        origin: Origin,
        audit: PackageAudit,
    ) -> Result<PackageRecord, PackageError> {
        let installed = install_dir(&self.store, source, self.policy(origin))?;
        let command = PackageCommand {
            package_id: installed.manifest.id.to_string(),
            expected_version: 0,
            action: PackageAction::Install(installed.version_info()),
            audit,
        };
        self.apply_new_files(&command, &installed)
    }

    /// Stages a new version from `source`. If it adds capabilities beyond the grants, the
    /// package goes to `pending_approval` and does not run; otherwise the new version replaces
    /// the current one.
    ///
    /// # Errors
    /// [`PackageError::NotFound`], [`PackageError::IdMismatch`] (source is another package),
    /// [`PackageError::Install`], [`PackageError::Registry`].
    pub fn update(
        &mut self,
        id: &str,
        source: &std::path::Path,
        origin: Origin,
        audit: PackageAudit,
    ) -> Result<PackageRecord, PackageError> {
        let record = self.registry.get(id)?.ok_or(PackageError::NotFound)?;
        let installed = install_dir(&self.store, source, self.policy(origin))?;
        if installed.manifest.id.to_string() != id {
            self.discard(&installed);
            return Err(PackageError::IdMismatch);
        }
        let command = PackageCommand {
            package_id: id.to_owned(),
            expected_version: record.version,
            action: PackageAction::Update(installed.version_info()),
            audit,
        };
        self.apply_new_files(&command, &installed)
    }

    /// Enables the package. `grant` is the capability set the user approved; empty keeps the
    /// existing grants. The registry refuses (`E_GRANT_REQUIRED`) when the grants do not cover
    /// the capabilities of the current version. A package whose manifest does not allow this
    /// host's channel is refused before the registry is asked.
    ///
    /// # Errors
    /// [`PackageError::NotFound`], [`PackageError::Install`], [`PackageError::Registry`].
    pub fn enable(
        &mut self,
        id: &str,
        grant: Vec<String>,
        audit: PackageAudit,
    ) -> Result<PackageRecord, PackageError> {
        let record = self.registry.get(id)?.ok_or(PackageError::NotFound)?;
        self.check_channel(&record.current.info.digest)?;
        self.apply(&record, PackageAction::Enable { grant }, audit)
    }

    /// Disables an enabled package; grants are kept.
    ///
    /// # Errors
    /// As [`enable`](Self::enable).
    pub fn disable(
        &mut self,
        id: &str,
        audit: PackageAudit,
    ) -> Result<PackageRecord, PackageError> {
        let record = self.registry.get(id)?.ok_or(PackageError::NotFound)?;
        self.apply(&record, PackageAction::Disable, audit)
    }

    /// Approves a pending update; `grant` is the set the user saw and must cover it.
    ///
    /// # Errors
    /// As [`enable`](Self::enable).
    pub fn approve(
        &mut self,
        id: &str,
        grant: Vec<String>,
        audit: PackageAudit,
    ) -> Result<PackageRecord, PackageError> {
        let record = self.registry.get(id)?.ok_or(PackageError::NotFound)?;
        if let Some(pending) = &record.pending {
            self.check_channel(&pending.info.digest)?;
        }
        self.apply(&record, PackageAction::Approve { grant }, audit)
    }

    /// Rejects a pending update: the old version stays and the pending directory is removed.
    ///
    /// # Errors
    /// As [`enable`](Self::enable).
    pub fn reject(&mut self, id: &str, audit: PackageAudit) -> Result<PackageRecord, PackageError> {
        let record = self.registry.get(id)?.ok_or(PackageError::NotFound)?;
        let rejected = record.pending.as_ref().map(|v| v.info.digest.clone());
        let updated = self.apply(&record, PackageAction::Reject, audit)?;
        if let Some(digest) = rejected {
            // Best effort: an unreferenced directory is harmless.
            let _ = self.store.remove_package_dir(&digest);
        }
        Ok(updated)
    }

    /// Releases a quarantined package to `Disabled` (the user then enables it explicitly).
    ///
    /// # Errors
    /// As [`enable`](Self::enable).
    pub fn release(
        &mut self,
        id: &str,
        audit: PackageAudit,
    ) -> Result<PackageRecord, PackageError> {
        let record = self.registry.get(id)?.ok_or(PackageError::NotFound)?;
        self.apply(&record, PackageAction::Release, audit)
    }

    /// Removes the package: its registry rows, then the directories of its current and pending
    /// versions. Settings are not touched. Directories of versions that were retired earlier are
    /// not known to the registry port and stay (see the report of R2-43).
    ///
    /// # Errors
    /// [`PackageError::NotFound`], [`PackageError::Registry`]. A directory that cannot be removed
    /// after the registry row is gone is not an error (it is unreferenced).
    pub fn uninstall(&mut self, id: &str, audit: PackageAudit) -> Result<(), PackageError> {
        let record = self.registry.get(id)?.ok_or(PackageError::NotFound)?;
        // Pins may point at retired versions; they are the only retired digests the port lists.
        let pinned = self.registry.pins(id)?;
        let command = PackageCommand {
            package_id: id.to_owned(),
            expected_version: record.version,
            action: PackageAction::Uninstall,
            audit,
        };
        self.registry.apply(&command)?;
        for pin in &pinned {
            let _ = self.store.remove_package_dir(&pin.digest);
        }
        let _ = self.store.remove_package_dir(&record.current.info.digest);
        if let Some(pending) = &record.pending {
            let _ = self.store.remove_package_dir(&pending.info.digest);
        }
        Ok(())
    }

    /// The runtime reports that a provider run failed. After the threshold of failures in a row
    /// an `Enabled` package is quarantined (audited as `audit.actor`) and never turns itself
    /// back on: only [`release`](Self::release) leaves `Quarantined`.
    ///
    /// # Errors
    /// [`PackageError::Registry`].
    pub fn report_provider_failure(
        &mut self,
        id: &str,
        audit: &PackageAudit,
    ) -> Result<FailureOutcome, PackageError> {
        Ok(self
            .registry
            .record_provider_failure(id, self.failure_threshold, audit)?)
    }

    /// The runtime reports a provider run that worked: the failures in a row go back to 0.
    ///
    /// # Errors
    /// [`PackageError::Registry`].
    pub fn report_provider_success(&mut self, id: &str) -> Result<(), PackageError> {
        Ok(self.registry.record_provider_success(id)?)
    }

    /// What the runtime needs to start an `Enabled` package: the entrypoint inside the hashed
    /// directory.
    ///
    /// The whole directory is verified again first (exactly the listed files, every SHA-256
    /// equal to the manifest, digest equal to the registry's), then the entrypoint is resolved
    /// and must be a regular file whose canonical path is inside the canonical package
    /// directory. A change between this check and the `exec` by a process with the same uid is
    /// not prevented (no sandbox: ADR-0008, P08 Unknown); this narrows the window and refuses a
    /// package that was altered at rest. Cost is bounded by `MAX_TOTAL_BYTES`.
    ///
    /// # Errors
    /// [`PackageError::NotFound`], [`PackageError::NotRunnable`] (any state but `Enabled`),
    /// [`PackageError::Install`] (channel, hash, layout, entrypoint outside the directory).
    pub fn launch_spec(&self, id: &str) -> Result<LaunchSpec, PackageError> {
        let record = self.registry.get(id)?.ok_or(PackageError::NotFound)?;
        if record.state != PackageState::Enabled {
            return Err(PackageError::NotRunnable {
                state: record.state,
            });
        }
        let digest = record.current.info.digest.clone();
        let manifest = self.store.verify(&digest, self.host_sdk)?;
        self.check_manifest_channel(&manifest)?;
        let (dir, entrypoint) = self.resolve_entrypoint(&digest, &manifest)?;
        Ok(LaunchSpec {
            package_id: record.id,
            digest,
            version: record.current.info.version,
            dir,
            entrypoint,
            provider_name: manifest.provider_name.unwrap_or_default(),
            needs_account: manifest.needs_account,
        })
    }

    fn resolve_entrypoint(
        &self,
        digest: &str,
        manifest: &Manifest,
    ) -> Result<(PathBuf, PathBuf), InstallError> {
        let io = |op| move |_| InstallError::Io { op };
        let dir = std::fs::canonicalize(self.store.package_dir(digest)?).map_err(io("resolve"))?;
        let candidate = dir.join(&manifest.entrypoint);
        let meta = std::fs::symlink_metadata(&candidate).map_err(io("stat entrypoint"))?;
        if meta.file_type().is_symlink() {
            return Err(InstallError::Symlink {
                path: manifest.entrypoint.clone(),
            });
        }
        if !meta.file_type().is_file() {
            return Err(InstallError::SpecialFile {
                path: manifest.entrypoint.clone(),
            });
        }
        let entrypoint = std::fs::canonicalize(&candidate).map_err(io("resolve entrypoint"))?;
        let root = std::fs::canonicalize(self.store.packages_dir()).map_err(io("resolve"))?;
        if !dir.starts_with(&root) || !entrypoint.starts_with(&dir) {
            return Err(InstallError::Unlisted {
                path: manifest.entrypoint.clone(),
            });
        }
        Ok((dir, entrypoint))
    }

    fn policy(&self, origin: Origin) -> InstallPolicy {
        InstallPolicy {
            channel: self.channel,
            host_sdk: self.host_sdk,
            allow_reserved_publisher: origin == Origin::BuiltIn,
        }
    }

    fn check_channel(&self, digest: &str) -> Result<(), PackageError> {
        let manifest = self.store.read_manifest(digest, self.host_sdk)?;
        self.check_manifest_channel(&manifest)
    }

    fn check_manifest_channel(&self, manifest: &Manifest) -> Result<(), PackageError> {
        if self.channel == Channel::Stable || !manifest.allows_channel(self.channel) {
            return Err(InstallError::ChannelNotAllowed {
                channel: self.channel,
            }
            .into());
        }
        Ok(())
    }

    fn apply(
        &mut self,
        record: &PackageRecord,
        action: PackageAction,
        audit: PackageAudit,
    ) -> Result<PackageRecord, PackageError> {
        let command = PackageCommand {
            package_id: record.id.clone(),
            expected_version: record.version,
            action,
            audit,
        };
        self.registry
            .apply(&command)?
            .ok_or(PackageError::Unexpected)
    }

    /// Sends a command whose files are already on disk; removes them again if this call created
    /// them and the registry said no.
    fn apply_new_files(
        &mut self,
        command: &PackageCommand,
        installed: &Installed,
    ) -> Result<PackageRecord, PackageError> {
        match self.registry.apply(command) {
            Ok(Some(record)) => Ok(record),
            Ok(None) => {
                self.discard(installed);
                Err(PackageError::Unexpected)
            }
            Err(error) => {
                self.discard(installed);
                Err(error.into())
            }
        }
    }

    fn discard(&self, installed: &Installed) {
        if installed.created {
            let _ = self.store.remove_package_dir(&installed.digest);
        }
    }
}
