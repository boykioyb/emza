//! Package registry building blocks hosted next to the plugin host (ADR-0021).
//!
//! - [`manifest`]: parse and validate `emza.toml` (pure, no file system).
//! - [`install`]: stage, hash and commit a package directory to `packages/<digest>` (R2-43).
//! - [`lifecycle`]: enable, update, approve, uninstall, quarantine and the launch path, every
//!   state change going through the `PackageRegistry` port (R2-43).

pub mod install;
pub mod lifecycle;
pub mod manifest;

pub use install::{
    CleanupReport, InstallError, InstallPolicy, Installed, MAX_FILE_BYTES, MAX_FILES,
    MAX_TOTAL_BYTES, MAX_TREE_DEPTH, MAX_TREE_ENTRIES, PackageStore, install_dir,
};
pub use lifecycle::{DEFAULT_FAILURE_THRESHOLD, LaunchSpec, Origin, PackageError, PackageService};
pub use manifest::{
    ApplyMode, Channel, FileEntry, MANIFEST_FILE, MAX_MANIFEST_BYTES, Manifest, ManifestError,
    ManifestWarning, PackageId, PackageType, ParsedManifest, SettingDecl, SettingKind, Signature,
    added_capabilities, parse_manifest,
};
