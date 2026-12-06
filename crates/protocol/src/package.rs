//! `package.*` (contract 15, ADR-0021): list, install, enable, disable and uninstall a package of the registry.
//!
//! A command family of its own, like `settings.*`: the UI's exhaustive matches on [`crate::ThreadCommand`] and
//! [`crate::Command`] do not change. Replies travel in new optional fields of the ack (`package`, `packages`,
//! `package_removed`).
//!
//! Rules:
//! - **The actor is never on the wire.** The daemon takes it from the connection (the peer uid); a field named
//!   `actor` in a request is ignored like any other field this build does not know.
//! - **Install takes a local directory and nothing else** (`path`, absolute). It is accepted only on the `dev` and
//!   `test` channels (Q6), and never for publisher `emza` (reserved for the packages that ship with the daemon).
//!   A path on the client's machine means something to the daemon only while both are one user on one machine:
//!   the remote model (M5) must revisit it.
//! - **No path travels back.** A [`PackageSummary`] names a package, never a directory; an error is one fixed
//!   sentence per code, never the text of a manifest or of the operating system.
//! - **Bounded.** A page holds at most [`PACKAGE_LIST_MAX_LIMIT`] packages and is cut to fit one frame (a
//!   package may name 64 capabilities); a path at most [`PACKAGE_PATH_MAX_BYTES`]; a grant at most
//!   [`PACKAGE_GRANT_MAX`] capabilities.
//! - **Additive.** `state` is an open set: a state this build does not know decodes to `Unknown`.

use serde::{Deserialize, Serialize};

/// Packages in a page when the request names no `limit`.
pub const PACKAGE_LIST_DEFAULT_LIMIT: u32 = 20;
/// Most packages a page may hold, whatever the request asks for (PROVISIONAL: no measurement behind the number).
pub const PACKAGE_LIST_MAX_LIMIT: u32 = 50;
/// Longest `path` of `package.install`, in bytes.
pub const PACKAGE_PATH_MAX_BYTES: usize = 1024;
/// Most capabilities one `package.enable` grant may name (as many as a manifest may declare).
pub const PACKAGE_GRANT_MAX: usize = 64;

/// Stable codes of `error.code` for the package commands. The set is open (clients tolerate codes they do not
/// know and fall back to `message` and `retryable`).
pub mod package_error {
    /// No package has this id.
    pub const UNKNOWN: &str = "package_unknown";
    /// The id is not `<publisher>/<name>`.
    pub const INVALID_ID: &str = "package_invalid_id";
    /// `package.install` on a channel that does not install packages (`stable`, Q6).
    pub const INSTALL_DISABLED: &str = "package_install_disabled";
    /// The channel of the daemon is not one the package may run on (or is `stable`).
    pub const CHANNEL_NOT_ALLOWED: &str = "package_channel_not_allowed";
    /// Publisher `emza` is reserved for the packages that ship with the daemon.
    pub const RESERVED_PUBLISHER: &str = "package_reserved_publisher";
    /// A package with this id is installed already.
    pub const ALREADY_INSTALLED: &str = "package_already_installed";
    /// The directory is not a package this host accepts: not a directory, a link, a file the manifest does not
    /// list, a listed file that is missing, a layout that overlaps.
    pub const SOURCE_INVALID: &str = "package_source_invalid";
    /// `emza.toml` is not a valid v1 manifest this host reads (syntax, field, version, type, SDK range).
    pub const MANIFEST_INVALID: &str = "package_manifest_invalid";
    /// A file does not match the SHA-256 the manifest declares, or the directory changed while it was copied.
    pub const HASH_MISMATCH: &str = "package_hash_mismatch";
    /// A file, the package or the number of entries is over its limit.
    pub const TOO_LARGE: &str = "package_too_large";
    /// The package is not in a state that allows this command.
    pub const INVALID_TRANSITION: &str = "package_invalid_transition";
    /// The grant does not cover the capabilities of the package.
    pub const GRANT_REQUIRED: &str = "package_grant_required";
    /// Someone changed the package in between (`retryable = true`): read it again.
    pub const CONFLICT: &str = "package_conflict";
    /// The package area or the registry cannot be used right now.
    pub const UNAVAILABLE: &str = "package_unavailable";
}

/// Commands of the `package.*` family.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", tag = "type")]
pub enum PackageCommand {
    /// One page of packages ordered by id. The `ack` carries `packages`.
    #[serde(rename = "package.list")]
    List {
        request_id: String,
        /// The `next_after` of the previous page.
        #[serde(default)]
        after: Option<String>,
        /// At most [`PACKAGE_LIST_MAX_LIMIT`]; [`PACKAGE_LIST_DEFAULT_LIMIT`] when absent.
        #[serde(default)]
        limit: Option<u32>,
    },
    /// Installs the package in the local directory `path` (absolute). The package ends `installed`: it does not
    /// run until it is enabled. The `ack` carries `package`.
    #[serde(rename = "package.install")]
    Install { request_id: String, path: String },
    /// Enables the package. `grant` is the set of capabilities the user approved (the ones the list showed);
    /// empty keeps the grants it has. The `ack` carries `package`.
    #[serde(rename = "package.enable")]
    Enable {
        request_id: String,
        package_id: String,
        #[serde(default)]
        grant: Vec<String>,
    },
    /// Disables an enabled package; its grants are kept. The `ack` carries `package`.
    #[serde(rename = "package.disable")]
    Disable {
        request_id: String,
        package_id: String,
    },
    /// Removes the package and its files. Its settings are kept as orphans. The `ack` carries
    /// `package_removed`.
    #[serde(rename = "package.uninstall")]
    Uninstall {
        request_id: String,
        package_id: String,
    },
}

strict_tag!(PackageCommand);

impl PackageCommand {
    /// The `request_id` of the command.
    pub fn request_id(&self) -> &str {
        match self {
            Self::List { request_id, .. }
            | Self::Install { request_id, .. }
            | Self::Enable { request_id, .. }
            | Self::Disable { request_id, .. }
            | Self::Uninstall { request_id, .. } => request_id,
        }
    }

    /// The wire name of the command, for logs (never the payload).
    pub fn kind(&self) -> &'static str {
        match self {
            Self::List { .. } => "package.list",
            Self::Install { .. } => "package.install",
            Self::Enable { .. } => "package.enable",
            Self::Disable { .. } => "package.disable",
            Self::Uninstall { .. } => "package.uninstall",
        }
    }
}

/// Where a package is in its life (ADR-0021 section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackageState {
    /// Copied and hashed; not authorized to run.
    Installed,
    Enabled,
    Disabled,
    /// An update wants more capabilities than were approved; the old version does not run until the user decides.
    PendingApproval,
    /// Too many provider failures in a row; never turns itself back on.
    Quarantined,
    /// A state this build does not know.
    #[serde(other)]
    Unknown,
}

/// One package, as the registry knows it. No path, no manifest text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageSummary {
    /// `<publisher>/<name>`.
    pub id: String,
    pub state: PackageState,
    /// SemVer text of the version that runs (or would run).
    pub version: String,
    /// The package digest of that version (64 lowercase hex characters, ADR-0021 section 2).
    pub digest: String,
    /// Capabilities the version needs.
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// Capabilities the user granted.
    #[serde(default)]
    pub granted: Vec<String>,
    /// The version of an update waiting for approval, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_version: Option<String>,
    /// Provider failures in a row.
    #[serde(default)]
    pub failure_count: u32,
    /// Manifest type (`provider` for every v1 package so far). Absent when the daemon cannot read the manifest;
    /// clients must treat that as unknown rather than guessing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_type: Option<String>,
    /// For a provider package, the exact `provider_name` the process announces. Absent means unknown or not a provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_name: Option<String>,
    /// Whether the provider requires an account reference before running. Absent means unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_account: Option<bool>,
    /// Profile environment variable used in the provider's manual sign-in command. Display metadata only;
    /// absent means the package does not say and the client must not invent one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_env: Option<String>,
    /// Manual sign-in command as simple argv words, without the profile environment assignment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_command: Option<String>,
}

/// A page of [`PackageSummary`] (`AckResult::packages`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackagePage {
    pub items: Vec<PackageSummary>,
    /// Pass as `after` for the next page; absent on the last one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_after: Option<String>,
}

/// What a `package.*` command answers; transport turns it into the ack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageResult {
    /// `package.list`: the packages the backend read (at most the limit), and whether any follow them.
    Page {
        items: Vec<PackageSummary>,
        more: bool,
    },
    /// `package.install`, `package.enable`, `package.disable`.
    One(Box<PackageSummary>),
    /// `package.uninstall`: the id that is gone.
    Removed(String),
}
