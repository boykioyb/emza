//! The packages that ship with the daemon (ADR-0021 section 4, R2-44).
//!
//! Publisher `emza` is reserved: a package of it is read only from here, never installed through the wire. The
//! hash of a binary changes with every build, so a built-in is a **template** (compiled in, with a placeholder
//! where the SHA-256 goes) and a binary the daemon finds beside itself; [`super::packages`] writes the real
//! manifest and installs it when the daemon starts on a channel that runs such packages.
//!
//! M3 adds a package (`emza/claude-code`, `emza/codex`) by adding one line to [`BUILT_INS`], not by touching the
//! code that seeds or selects. Nothing here names a provider: the names are in the templates.

use std::ffi::OsString;
use std::path::PathBuf;

use emza_plugin_host::SDK_PROTOCOL_VERSION;
use emza_plugin_host::package::{Manifest, ManifestError, parse_manifest};

/// The text of the manifest where the SHA-256 of the binary goes: 64 zeros, a value the parser accepts.
pub(super) const PLACEHOLDER_SHA256: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";

/// One package that ships with the daemon.
#[derive(Debug)]
pub(super) struct BuiltIn {
    /// The `emza.toml` of the package with [`PLACEHOLDER_SHA256`] for the hash of its one file.
    pub(super) manifest: &'static str,
    /// The file name of the binary, as a sibling of the daemon's own executable.
    pub(super) binary: &'static str,
    /// The environment variable that points to the binary instead (an absolute path).
    pub(super) binary_env: &'static str,
    /// The package the daemon starts on `dev` and `test` when `EMZA_PROVIDER` names none. At most one.
    pub(super) dev_default: bool,
    /// The package may never run on `stable` through the environment path: it is a dev/test double, not a
    /// provider (ADR-0015 #7). The gate is the channel of the daemon; the manifest's `channels` is a second
    /// condition.
    pub(super) dev_test_only: bool,
}

/// Every built-in package, in the order they are seeded.
pub(super) const BUILT_INS: &[BuiltIn] = &[
    BuiltIn {
        manifest: include_str!("../../../../packages/providers/mock/emza.toml"),
        binary: "emza-providers-mock",
        binary_env: "EMZA_MOCK_BIN",
        dev_default: true,
        dev_test_only: true,
    },
    BuiltIn {
        manifest: include_str!("../../../../packages/providers/claude-code/emza.toml"),
        binary: "emza-providers-claude-code",
        binary_env: "EMZA_CLAUDE_CODE_PROVIDER_BIN",
        dev_default: false,
        dev_test_only: false,
    },
    BuiltIn {
        manifest: include_str!("../../../../packages/providers/codex/emza.toml"),
        binary: "emza-providers-codex",
        binary_env: "EMZA_CODEX_PROVIDER_BIN",
        dev_default: false,
        dev_test_only: false,
    },
];

impl BuiltIn {
    /// The manifest of the template, parsed (it is valid with the placeholder hash).
    pub(super) fn template(&self) -> Result<Manifest, ManifestError> {
        parse_manifest(self.manifest.as_bytes(), SDK_PROTOCOL_VERSION).map(|parsed| parsed.manifest)
    }

    /// Where the binary is: the variable `binary_env` when set, else beside the daemon's executable.
    pub(super) fn binary_path(&self, get: &impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
        match get(self.binary_env) {
            Some(path) => Some(PathBuf::from(path)),
            None => std::env::current_exe()
                .ok()
                .map(|exe| exe.with_file_name(self.binary)),
        }
    }

    /// True when `name` is the package id or the provider name of this built-in.
    fn is_named(&self, name: &str) -> bool {
        self.template()
            .is_ok_and(|m| m.id.to_string() == name || m.provider_name.as_deref() == Some(name))
    }
}

/// True when `name` (an id, or a name a provider announces) belongs to a package that must not run on `stable`.
pub(super) fn is_dev_test_only(name: &str) -> bool {
    BUILT_INS
        .iter()
        .any(|built_in| built_in.dev_test_only && built_in.is_named(name))
}

/// The id of the package started on `dev` and `test` when nothing is chosen.
pub(super) fn default_dev_id() -> Option<String> {
    BUILT_INS
        .iter()
        .find(|built_in| built_in.dev_default)
        .and_then(|built_in| built_in.template().ok())
        .map(|manifest| manifest.id.to_string())
}
