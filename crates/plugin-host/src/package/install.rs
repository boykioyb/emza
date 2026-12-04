//! Stage, verify and commit a package directory (M2-R2-43, ADR-0021 section 2).
//!
//! The flow for [`install_dir`]:
//!
//! 1. refuse the `stable` channel (Q6) before reading anything;
//! 2. read and parse `emza.toml` from the source (a bounded, non-following read);
//! 3. scan the source tree: only `emza.toml` and the files the manifest lists may exist; a
//!    symlink, FIFO, socket, device, unlisted file or unlisted directory refuses the install;
//! 4. copy every file into a private staging directory (mode 0700) under `staging/`;
//! 5. read the **copies** back and compare their SHA-256 with the manifest, then compute the
//!    package digest from what was hashed;
//! 6. rename the staging directory to `packages/<digest>` in one atomic step.
//!
//! Only after step 6 may the caller write to the registry, so a process killed at any earlier
//! point leaves nothing that the registry knows about: at worst a half-written directory under
//! `staging/`, which [`PackageStore::cleanup_staging`] removes at the next start.
//!
//! A source tree that changes while it is copied cannot smuggle content in: the digest is taken
//! from the copies and every copy must match the hash the manifest declared. Races on the source
//! can therefore only make an install fail, never change what is installed.
//!
//! Package files are untrusted bytes; this module never executes them.

use super::manifest::{
    Channel, FileEntry, MANIFEST_FILE, MAX_MANIFEST_BYTES, Manifest, ManifestError,
    ManifestWarning, parse_manifest,
};
use emza_application::package::VersionInfo;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fmt,
    fs::{self, DirBuilder, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

/// Largest single file of a package, in bytes. PROVISIONAL: no measurement behind the number.
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// Largest sum of file sizes of a package (manifest included), in bytes. PROVISIONAL.
pub const MAX_TOTAL_BYTES: u64 = 256 * 1024 * 1024;
/// Most files of a package: the manifest allows 256 listed files, plus `emza.toml`. PROVISIONAL.
pub const MAX_FILES: usize = 257;
/// Most entries (files and directories) the source scan will look at. PROVISIONAL.
pub const MAX_TREE_ENTRIES: usize = 1024;
/// Deepest directory nesting the scan follows. PROVISIONAL.
pub const MAX_TREE_DEPTH: usize = 32;

const PACKAGES_DIR: &str = "packages";
const STAGING_DIR: &str = "staging";
const DIGEST_HEADER: &str = "emza-package-v1";
const MANIFEST_CAP: u64 = MAX_MANIFEST_BYTES as u64;

/// Why an install or a verification was refused. Messages never include absolute paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallError {
    /// The manifest is not a valid v1 manifest this host accepts.
    Manifest(ManifestError),
    /// The host channel is `stable` (Q6: no install until M10-01) or the package does not list
    /// the host channel.
    ChannelNotAllowed { channel: Channel },
    /// Publisher `emza` is reserved for the built-in seed (ADR-0021 section 4).
    ReservedPublisher,
    /// The source is not a directory.
    SourceNotDirectory,
    /// A symlink was found (relative path from the package root).
    Symlink { path: String },
    /// A FIFO, socket, device or other file that is not a regular file or directory.
    SpecialFile { path: String },
    /// A file or directory that the manifest does not list.
    Unlisted { path: String },
    /// A listed file is missing.
    MissingFile { path: String },
    /// The manifest lists a path both as a file and as the parent of another file.
    InvalidLayout,
    /// A file is larger than [`MAX_FILE_BYTES`].
    FileTooLarge { path: String },
    /// The sum of sizes is larger than [`MAX_TOTAL_BYTES`].
    PackageTooLarge,
    /// More than [`MAX_FILES`] files or [`MAX_TREE_ENTRIES`] entries, or nesting deeper than
    /// [`MAX_TREE_DEPTH`].
    TooManyEntries,
    /// The SHA-256 of a copied file differs from the manifest.
    HashMismatch { path: String },
    /// The manifest read for the scan and the manifest copied are not the same bytes.
    ChangedDuringInstall,
    /// `packages/<digest>` already exists and does not verify; it is not overwritten.
    DestinationCorrupt,
    /// A digest that is not 64 lowercase hex characters.
    InvalidDigest,
    /// A file system call failed (`op` names the step; the OS text is dropped).
    Io { op: &'static str },
}

impl InstallError {
    /// Stable machine-readable code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Manifest(error) => error.code(),
            Self::ChannelNotAllowed { .. } => "package_channel_not_allowed",
            Self::ReservedPublisher => "package_reserved_publisher",
            Self::SourceNotDirectory => "package_source_not_directory",
            Self::Symlink { .. } => "package_symlink",
            Self::SpecialFile { .. } => "package_special_file",
            Self::Unlisted { .. } => "package_unlisted_entry",
            Self::MissingFile { .. } => "package_missing_file",
            Self::InvalidLayout => "package_invalid_layout",
            Self::FileTooLarge { .. } => "package_file_too_large",
            Self::PackageTooLarge => "package_too_large",
            Self::TooManyEntries => "package_too_many_entries",
            Self::HashMismatch { .. } => "package_hash_mismatch",
            Self::ChangedDuringInstall => "package_changed_during_install",
            Self::DestinationCorrupt => "package_destination_corrupt",
            Self::InvalidDigest => "package_invalid_digest",
            Self::Io { .. } => "package_io",
        }
    }
}

impl fmt::Display for InstallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manifest(error) => error.fmt(f),
            Self::ChannelNotAllowed { channel } => write!(
                f,
                "packages cannot be installed or run on the `{}` channel",
                channel.as_str()
            ),
            Self::ReservedPublisher => f.write_str("publisher `emza` is reserved"),
            Self::SourceNotDirectory => f.write_str("package source is not a directory"),
            Self::Symlink { path } => write!(f, "`{path}` is a symlink"),
            Self::SpecialFile { path } => write!(f, "`{path}` is not a regular file"),
            Self::Unlisted { path } => write!(f, "`{path}` is not listed in the manifest"),
            Self::MissingFile { path } => write!(f, "listed file `{path}` is missing"),
            Self::InvalidLayout => f.write_str("manifest paths overlap as file and directory"),
            Self::FileTooLarge { path } => {
                write!(f, "`{path}` is larger than {MAX_FILE_BYTES} bytes")
            }
            Self::PackageTooLarge => write!(f, "package is larger than {MAX_TOTAL_BYTES} bytes"),
            Self::TooManyEntries => f.write_str("package has too many files or is nested too deep"),
            Self::HashMismatch { path } => write!(f, "`{path}` does not match its SHA-256"),
            Self::ChangedDuringInstall => f.write_str("package changed while it was copied"),
            Self::DestinationCorrupt => f.write_str("installed copy of this digest is corrupt"),
            Self::InvalidDigest => f.write_str("digest is not 64 lowercase hex characters"),
            Self::Io { op } => write!(f, "file system failure during {op}"),
        }
    }
}

impl std::error::Error for InstallError {}

impl From<ManifestError> for InstallError {
    fn from(error: ManifestError) -> Self {
        Self::Manifest(error)
    }
}

fn io_err(op: &'static str) -> impl Fn(io::Error) -> InstallError {
    move |_| InstallError::Io { op }
}

/// What the host allows an install to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallPolicy {
    /// Channel of this host build/profile. `Stable` refuses every install (Q6).
    pub channel: Channel,
    /// SDK protocol version of this host, for the manifest range check.
    pub host_sdk: u32,
    /// True only for the built-in seed: allows publisher `emza`.
    pub allow_reserved_publisher: bool,
}

/// A package that is on disk under `packages/<digest>`, not yet (necessarily) in the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub manifest: Manifest,
    pub warnings: Vec<ManifestWarning>,
    /// Package digest (ADR-0021 section 2).
    pub digest: String,
    /// `packages/<digest>`.
    pub dir: PathBuf,
    /// True when this call created the directory; false when an identical, verified one was
    /// already there. A caller that rolls back must remove the directory only when this is true.
    pub created: bool,
}

impl Installed {
    /// The registry view of this version.
    #[must_use]
    pub fn version_info(&self) -> VersionInfo {
        VersionInfo {
            digest: self.digest.clone(),
            version: self.manifest.version.to_string(),
            sdk_range: self.manifest.sdk.to_string(),
            capabilities: self.manifest.capabilities.iter().cloned().collect(),
        }
    }
}

/// What [`PackageStore::cleanup_staging`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CleanupReport {
    /// Leftover staging entries removed.
    pub removed: usize,
    /// Entries that could not be removed (they stay invisible: staging is never read as a package).
    pub failed: usize,
}

/// The package area on disk: `<root>/packages/<digest>` and `<root>/staging/<unique>`, both
/// private to the user (mode 0700).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageStore {
    packages: PathBuf,
    staging: PathBuf,
}

impl PackageStore {
    /// Opens the area under `root`, creating `root`, `packages` and `staging` with mode 0700. An
    /// existing directory is tightened to 0700; a symlink or a file in the way is refused.
    ///
    /// # Errors
    /// [`InstallError::Io`] when a directory cannot be created or is not a real directory.
    pub fn open(root: &Path) -> Result<Self, InstallError> {
        let packages = root.join(PACKAGES_DIR);
        let staging = root.join(STAGING_DIR);
        ensure_private_dir(root)?;
        ensure_private_dir(&packages)?;
        ensure_private_dir(&staging)?;
        Ok(Self { packages, staging })
    }

    /// The `packages/` directory (not canonicalized).
    #[must_use]
    pub fn packages_dir(&self) -> &Path {
        &self.packages
    }

    /// `packages/<digest>`.
    ///
    /// # Errors
    /// [`InstallError::InvalidDigest`] unless `digest` is 64 lowercase hex characters (so a
    /// digest from a stored row cannot name a path outside `packages/`).
    pub fn package_dir(&self, digest: &str) -> Result<PathBuf, InstallError> {
        if !is_digest(digest) {
            return Err(InstallError::InvalidDigest);
        }
        Ok(self.packages.join(digest))
    }

    /// Removes everything under `staging/`. Call once at start-up, before any install runs: a
    /// directory there is by construction an install that was interrupted (or is running in
    /// another process, which the single daemon rules out).
    ///
    /// # Errors
    /// [`InstallError::Io`] when `staging/` cannot be listed. A failure on one entry is counted
    /// in [`CleanupReport::failed`] and does not stop the sweep.
    pub fn cleanup_staging(&self) -> Result<CleanupReport, InstallError> {
        let mut report = CleanupReport::default();
        for entry in fs::read_dir(&self.staging).map_err(io_err("list staging"))? {
            let Ok(entry) = entry else {
                report.failed += 1;
                continue;
            };
            let path = entry.path();
            // `remove_dir_all` and `remove_file` never follow a symlink.
            let removed = match fs::symlink_metadata(&path) {
                Ok(meta) if meta.file_type().is_dir() => fs::remove_dir_all(&path),
                Ok(_) => fs::remove_file(&path),
                Err(error) => Err(error),
            };
            if removed.is_ok() {
                report.removed += 1;
            } else {
                report.failed += 1;
            }
        }
        Ok(report)
    }

    /// Removes `packages/<digest>`. Missing is fine.
    ///
    /// # Errors
    /// [`InstallError::InvalidDigest`] or [`InstallError::Io`].
    pub fn remove_package_dir(&self, digest: &str) -> Result<(), InstallError> {
        let dir = self.package_dir(digest)?;
        match fs::remove_dir_all(&dir) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(InstallError::Io {
                op: "remove package",
            }),
        }
    }

    /// Hashes the installed copy again and returns its manifest. The directory must contain
    /// exactly `emza.toml` and the listed files, and every file must still match.
    ///
    /// Cost is bounded by [`MAX_TOTAL_BYTES`].
    ///
    /// # Errors
    /// Any [`InstallError`]: a missing, changed, extra or non-regular entry, or a manifest that
    /// no longer parses.
    pub fn verify(&self, digest: &str, host_sdk: u32) -> Result<Manifest, InstallError> {
        let dir = self.package_dir(digest)?;
        // `packages/<digest>` itself must be a real directory: `O_NOFOLLOW` below only covers the
        // last component of each file path.
        let meta = fs::symlink_metadata(&dir).map_err(io_err("stat package"))?;
        if !meta.file_type().is_dir() {
            return Err(InstallError::SpecialFile {
                path: ".".to_owned(),
            });
        }
        let manifest_bytes = read_file_limited(&dir.join(MANIFEST_FILE), MANIFEST_CAP)?;
        let parsed = parse_manifest(&manifest_bytes, host_sdk)?;
        scan_tree(&dir, &parsed.manifest.files)?;
        let actual = verify_files(&dir, &parsed.manifest.files, &manifest_bytes)?;
        if actual != digest {
            return Err(InstallError::HashMismatch {
                path: MANIFEST_FILE.to_owned(),
            });
        }
        Ok(parsed.manifest)
    }

    /// Reads and parses `emza.toml` of an installed package without hashing the other files.
    ///
    /// # Errors
    /// [`InstallError::Io`], [`InstallError::Manifest`] or [`InstallError::InvalidDigest`].
    pub fn read_manifest(&self, digest: &str, host_sdk: u32) -> Result<Manifest, InstallError> {
        let dir = self.package_dir(digest)?;
        let bytes = read_file_limited(&dir.join(MANIFEST_FILE), MANIFEST_CAP)?;
        Ok(parse_manifest(&bytes, host_sdk)?.manifest)
    }
}

/// Stages, verifies and commits the package in `source` to `packages/<digest>`.
///
/// Does not touch the registry. See the module documentation for the order of steps.
///
/// # Errors
/// An [`InstallError`] naming the first problem; on any error nothing is left under `packages/`
/// and the staging directory is removed.
pub fn install_dir(
    store: &PackageStore,
    source: &Path,
    policy: InstallPolicy,
) -> Result<Installed, InstallError> {
    if policy.channel == Channel::Stable {
        return Err(InstallError::ChannelNotAllowed {
            channel: policy.channel,
        });
    }
    let meta = fs::symlink_metadata(source).map_err(io_err("stat source"))?;
    if meta.file_type().is_symlink() {
        return Err(InstallError::Symlink {
            path: ".".to_owned(),
        });
    }
    if !meta.file_type().is_dir() {
        return Err(InstallError::SourceNotDirectory);
    }

    let manifest_bytes = read_file_limited(&source.join(MANIFEST_FILE), MANIFEST_CAP)?;
    let parsed = parse_manifest(&manifest_bytes, policy.host_sdk)?;
    let manifest = parsed.manifest;
    if !manifest.allows_channel(policy.channel) {
        return Err(InstallError::ChannelNotAllowed {
            channel: policy.channel,
        });
    }
    if manifest.id.publisher() == "emza" && !policy.allow_reserved_publisher {
        return Err(InstallError::ReservedPublisher);
    }
    scan_tree(source, &manifest.files)?;

    let guard = StagingGuard::create(&store.staging)?;
    copy_into(source, guard.path(), &manifest.files, &manifest_bytes)?;
    // The copy is the authority from here on: read it back, never the source again.
    let staged_manifest = read_file_limited(&guard.path().join(MANIFEST_FILE), MANIFEST_CAP)?;
    if staged_manifest != manifest_bytes {
        return Err(InstallError::ChangedDuringInstall);
    }
    let digest = verify_files(guard.path(), &manifest.files, &staged_manifest)?;
    sync_dir(guard.path())?;

    let dir = store.package_dir(&digest)?;
    let created = match fs::rename(guard.path(), &dir) {
        Ok(()) => {
            guard.disarm();
            sync_dir(&store.packages)?;
            true
        }
        Err(_) if dir.exists() => {
            // The same content was installed before (same digest, so same package id). Trust it
            // only if it still verifies; never overwrite it.
            store
                .verify(&digest, policy.host_sdk)
                .map_err(|_| InstallError::DestinationCorrupt)?;
            false
        }
        Err(_) => {
            return Err(InstallError::Io {
                op: "commit package",
            });
        }
    };
    Ok(Installed {
        manifest,
        warnings: parsed.warnings,
        digest,
        dir,
        created,
    })
}

/// Package digest of ADR-0021 section 2 from the manifest hash and the file hashes.
fn package_digest(manifest_sha256: &str, files: &[(&str, String)]) -> String {
    let mut sorted: Vec<&(&str, String)> = files.iter().collect();
    sorted.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut text = format!("{DIGEST_HEADER}\nmanifest {manifest_sha256}\n");
    for (path, sha256) in sorted {
        text.push_str(path);
        text.push(' ');
        text.push_str(sha256);
        text.push('\n');
    }
    hex(&Sha256::digest(text.as_bytes()))
}

/// Hashes every listed file under `root`, compares with the manifest, returns the digest.
fn verify_files(
    root: &Path,
    files: &[FileEntry],
    manifest_bytes: &[u8],
) -> Result<String, InstallError> {
    let manifest_sha256 = hex(&Sha256::digest(manifest_bytes));
    let mut hashes = Vec::with_capacity(files.len());
    let mut total = manifest_bytes.len() as u64;
    for file in files {
        let (sha256, len) = hash_file(&root.join(&file.path), &file.path)?;
        total = total.saturating_add(len);
        if total > MAX_TOTAL_BYTES {
            return Err(InstallError::PackageTooLarge);
        }
        if sha256 != file.sha256 {
            return Err(InstallError::HashMismatch {
                path: file.path.clone(),
            });
        }
        hashes.push((file.path.as_str(), sha256));
    }
    Ok(package_digest(&manifest_sha256, &hashes))
}

/// Opens a regular file without following a final symlink and without blocking on a FIFO.
fn open_regular(path: &Path, rel: &str) -> Result<(File, u64), InstallError> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
        .open(path)
        .map_err(|error| match error.raw_os_error() {
            Some(code) if code == nix::libc::ELOOP => InstallError::Symlink {
                path: rel.to_owned(),
            },
            Some(code) if code == nix::libc::ENOENT => InstallError::MissingFile {
                path: rel.to_owned(),
            },
            _ => InstallError::Io { op: "open file" },
        })?;
    let meta = file.metadata().map_err(io_err("stat file"))?;
    if !meta.file_type().is_file() {
        return Err(InstallError::SpecialFile {
            path: rel.to_owned(),
        });
    }
    Ok((file, meta.len()))
}

fn read_file_limited(path: &Path, cap: u64) -> Result<Vec<u8>, InstallError> {
    let rel = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("?");
    let too_large = || {
        InstallError::Manifest(ManifestError::TooLarge {
            limit: MAX_MANIFEST_BYTES,
        })
    };
    let (file, len) = open_regular(path, rel)?;
    if len > cap {
        return Err(too_large());
    }
    let mut bytes = Vec::new();
    file.take(cap + 1)
        .read_to_end(&mut bytes)
        .map_err(io_err("read file"))?;
    if bytes.len() as u64 > cap {
        return Err(too_large());
    }
    Ok(bytes)
}

fn hash_file(path: &Path, rel: &str) -> Result<(String, u64), InstallError> {
    let (mut file, len) = open_regular(path, rel)?;
    if len > MAX_FILE_BYTES {
        return Err(InstallError::FileTooLarge {
            path: rel.to_owned(),
        });
    }
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    let mut seen = 0u64;
    loop {
        let read = match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(InstallError::Io { op: "hash file" }),
        };
        seen += read as u64;
        if seen > MAX_FILE_BYTES {
            return Err(InstallError::FileTooLarge {
                path: rel.to_owned(),
            });
        }
        hasher.update(&buffer[..read]);
    }
    Ok((hex(&hasher.finalize()), seen))
}

/// Walks `root` and refuses everything the manifest does not list (and every symlink and
/// special file). A listed file that is missing is refused too.
fn scan_tree(root: &Path, files: &[FileEntry]) -> Result<(), InstallError> {
    if files.len() + 1 > MAX_FILES {
        return Err(InstallError::TooManyEntries);
    }
    let mut allowed_files: BTreeSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
    allowed_files.insert(MANIFEST_FILE);
    let mut allowed_dirs: BTreeSet<String> = BTreeSet::new();
    for path in &allowed_files {
        for (index, _) in path.match_indices('/') {
            allowed_dirs.insert(path[..index].to_owned());
        }
    }
    if allowed_dirs
        .iter()
        .any(|dir| allowed_files.contains(dir.as_str()))
    {
        return Err(InstallError::InvalidLayout);
    }
    let mut walk = Walk {
        files: &allowed_files,
        dirs: &allowed_dirs,
        seen: BTreeSet::new(),
        entries: 0,
    };
    walk.visit(root, "", 0)?;
    for path in &allowed_files {
        if !walk.seen.contains(*path) {
            return Err(InstallError::MissingFile {
                path: (*path).to_owned(),
            });
        }
    }
    Ok(())
}

struct Walk<'a> {
    files: &'a BTreeSet<&'a str>,
    dirs: &'a BTreeSet<String>,
    seen: BTreeSet<String>,
    entries: usize,
}

impl Walk<'_> {
    fn visit(&mut self, dir: &Path, rel: &str, depth: usize) -> Result<(), InstallError> {
        if depth > MAX_TREE_DEPTH {
            return Err(InstallError::TooManyEntries);
        }
        for entry in fs::read_dir(dir).map_err(io_err("list directory"))? {
            let entry = entry.map_err(io_err("list directory"))?;
            self.entries += 1;
            if self.entries > MAX_TREE_ENTRIES {
                return Err(InstallError::TooManyEntries);
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| InstallError::Unlisted {
                    path: "<name that is not UTF-8>".to_owned(),
                })?;
            let child = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            let file_type = fs::symlink_metadata(entry.path())
                .map_err(io_err("stat entry"))?
                .file_type();
            if file_type.is_symlink() {
                return Err(InstallError::Symlink { path: child });
            } else if file_type.is_dir() {
                if !self.dirs.contains(&child) {
                    return Err(InstallError::Unlisted { path: child });
                }
                self.visit(&entry.path(), &child, depth + 1)?;
            } else if file_type.is_file() {
                if !self.files.contains(child.as_str()) {
                    return Err(InstallError::Unlisted { path: child });
                }
                self.seen.insert(child);
            } else {
                return Err(InstallError::SpecialFile { path: child });
            }
        }
        Ok(())
    }
}

/// Copies the manifest bytes and every listed file into `staging`, within the size caps.
fn copy_into(
    source: &Path,
    staging: &Path,
    files: &[FileEntry],
    manifest_bytes: &[u8],
) -> Result<(), InstallError> {
    write_new(&staging.join(MANIFEST_FILE), manifest_bytes, 0o600)?;
    let mut total = manifest_bytes.len() as u64;
    for file in files {
        let target = staging.join(&file.path);
        if let Some(parent) = target.parent() {
            DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(parent)
                .map_err(io_err("create directory"))?;
        }
        let (mut input, len) = open_regular(&source.join(&file.path), &file.path)?;
        if len > MAX_FILE_BYTES {
            return Err(InstallError::FileTooLarge {
                path: file.path.clone(),
            });
        }
        let executable = input
            .metadata()
            .map_err(io_err("stat file"))?
            .permissions()
            .mode()
            & 0o111
            != 0;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(if executable { 0o700 } else { 0o600 })
            .custom_flags(nix::libc::O_NOFOLLOW)
            .open(&target)
            .map_err(io_err("create file"))?;
        let mut buffer = vec![0u8; 64 * 1024];
        let mut copied = 0u64;
        loop {
            let read = match input.read(&mut buffer) {
                Ok(0) => break,
                Ok(read) => read,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => return Err(InstallError::Io { op: "copy file" }),
            };
            copied += read as u64;
            // A file that grows while it is read still cannot exceed the caps.
            if copied > MAX_FILE_BYTES {
                return Err(InstallError::FileTooLarge {
                    path: file.path.clone(),
                });
            }
            if total + copied > MAX_TOTAL_BYTES {
                return Err(InstallError::PackageTooLarge);
            }
            output
                .write_all(&buffer[..read])
                .map_err(io_err("copy file"))?;
        }
        total += copied;
        output.sync_all().map_err(io_err("sync file"))?;
    }
    Ok(())
}

fn write_new(path: &Path, bytes: &[u8], mode: u32) -> Result<(), InstallError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(path)
        .map_err(io_err("create file"))?;
    file.write_all(bytes).map_err(io_err("write file"))?;
    file.sync_all().map_err(io_err("sync file"))
}

fn sync_dir(path: &Path) -> Result<(), InstallError> {
    File::open(path)
        .and_then(|dir| dir.sync_all())
        .map_err(io_err("sync directory"))
}

fn ensure_private_dir(path: &Path) -> Result<(), InstallError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_dir() => {
            if meta.mode() & 0o777 != 0o700 {
                fs::set_permissions(path, fs::Permissions::from_mode(0o700))
                    .map_err(io_err("restrict directory"))?;
            }
            Ok(())
        }
        Ok(_) => Err(InstallError::Io {
            op: "package area is not a directory",
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)
            .map_err(io_err("create directory")),
        Err(_) => Err(InstallError::Io {
            op: "stat package area",
        }),
    }
}

fn is_digest(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    out
}

/// A staging directory that is removed on drop unless [`disarm`](Self::disarm)ed (after the
/// rename). A kill skips `Drop`; [`PackageStore::cleanup_staging`] covers that.
#[derive(Debug)]
struct StagingGuard {
    path: PathBuf,
    armed: bool,
}

impl StagingGuard {
    fn create(staging: &Path) -> Result<Self, InstallError> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let name = format!(
            "install-{}-{nanos}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let path = staging.join(name);
        // `create` (not `recursive`) fails if the name exists.
        DirBuilder::new()
            .mode(0o700)
            .create(&path)
            .map_err(io_err("create staging"))?;
        Ok(Self { path, armed: true })
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn disarm(mut self) {
        self.armed = false;
    }
}

impl Drop for StagingGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
