//! Fixed allowlist of environment variables a provider process may inherit (T05-F02), and the
//! only exception to it: a short list of names the host injects per account (ADR-0031).
//! Secrets travel through the Vault/secret channel (SEC-01), never through the environment.

use std::ffi::OsString;
use std::fmt;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};

/// Names a provider may receive. Everything else is dropped, including `*_KEY`/`*_TOKEN`/`AWS_*`.
pub const ALLOWED_ENV: &[&str] = &[
    "PATH",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "TZ",
    "TMPDIR",
    "EMZA_CHANNEL",
];

/// Names the host may inject for one account (ADR-0031, section 3); the value is a profile
/// directory. `HOME` and `TMPDIR` are deliberately not here: whether a CLI needs them is Unknown
/// until M3-T12/T13 measure it, and `TMPDIR` is already in [`ALLOWED_ENV`] with the daemon's own
/// value. Adding a name is a change to this list and to `plugin-conventions.md`, never a runtime
/// choice.
pub const INJECTABLE_ENV: &[&str] = &["CLAUDE_CONFIG_DIR", "CODEX_HOME"];

/// Names a provider receives **only** on the `dev` and `test` channels: knobs of the dev/test providers that
/// must never reach a production process (G10, R2-44). A production provider is started by `allowlisted`, which
/// never lets these through.
pub const DEV_TEST_ENV: &[&str] = &["EMZA_MOCK_SCENARIO"];

/// Keeps only allowlisted variables, in input order: the production list, whatever the channel.
pub fn allowlisted(
    vars: impl IntoIterator<Item = (OsString, OsString)>,
) -> Vec<(OsString, OsString)> {
    allowlisted_for(false, vars)
}

/// [`allowlisted`], plus [`DEV_TEST_ENV`] when `dev_or_test` is true (the daemon's channel is `dev` or `test`).
pub fn allowlisted_for(
    dev_or_test: bool,
    vars: impl IntoIterator<Item = (OsString, OsString)>,
) -> Vec<(OsString, OsString)> {
    vars.into_iter()
        .filter(|(name, _)| {
            name.to_str().is_some_and(|n| {
                ALLOWED_ENV.contains(&n) || (dev_or_test && DEV_TEST_ENV.contains(&n))
            })
        })
        .collect()
}

/// `true` for a name that must never reach a provider whatever asks for it: any `*_KEY`,
/// `*_TOKEN`, `*_SECRET`, `*_PASSWORD` or `*_PROXY` (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`,
/// `HTTP_PROXY`, `HTTPS_PROXY` among them), compared without regard to case.
pub fn is_forbidden(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    ["_KEY", "_TOKEN", "_SECRET", "_PASSWORD", "_PROXY"]
        .iter()
        .any(|suffix| upper.ends_with(suffix))
        || ["KEY", "TOKEN", "SECRET", "PASSWORD", "PROXY"].contains(&upper.as_str())
}

/// Why an environment for a provider was refused. Fixed words only: no name, value or path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvError {
    /// A name that is neither inherited nor on [`INJECTABLE_ENV`].
    NameNotAllowed,
    /// A name that is never allowed ([`is_forbidden`]).
    ForbiddenName,
    /// The same name twice (injected twice, or injected and also inherited).
    DuplicateName,
    /// An injection without a configured data directory.
    NoDataRoot,
    /// The path is not strictly below the data directory (or spells `..`).
    PathOutsideRoot,
    /// A component of the path is a symlink.
    PathSymlink,
    /// The path or a component is missing or not a directory.
    PathNotDirectory,
    /// The profile directory is not mode 0700.
    WrongMode,
    /// The profile directory is not owned by the owner of the data directory.
    WrongOwner,
}

impl EnvError {
    /// Stable code for a log or a test.
    pub const fn code(self) -> &'static str {
        match self {
            Self::NameNotAllowed => "env_name_not_allowed",
            Self::ForbiddenName => "env_name_forbidden",
            Self::DuplicateName => "env_name_duplicate",
            Self::NoDataRoot => "env_no_data_root",
            Self::PathOutsideRoot => "env_path_outside_root",
            Self::PathSymlink => "env_path_symlink",
            Self::PathNotDirectory => "env_path_not_directory",
            Self::WrongMode => "env_path_wrong_mode",
            Self::WrongOwner => "env_path_wrong_owner",
        }
    }
}

impl fmt::Display for EnvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for EnvError {}

/// The profile directory `path` names, if it is one the host may hand to a provider: strictly
/// below `root`, every component a real directory (no symlink, no `..`), the last one mode 0700
/// and owned by whoever owns `root`. Returns the path rebuilt from the canonical `root`, which is
/// the value to inject. Checked at spawn; a swap between the check and the exec is the same-uid
/// limit ADR-0031 section 10 says out loud (the plugin runs as the daemon's user).
pub fn checked_profile_dir(root: &Path, path: &Path) -> Result<PathBuf, EnvError> {
    let canonical_root = root
        .canonicalize()
        .map_err(|_| EnvError::PathNotDirectory)?;
    let relative = path
        .strip_prefix(root)
        .or_else(|_| path.strip_prefix(&canonical_root))
        .map_err(|_| EnvError::PathOutsideRoot)?;
    if relative.as_os_str().is_empty() {
        return Err(EnvError::PathOutsideRoot);
    }
    let root_owner = std::fs::metadata(&canonical_root)
        .map_err(|_| EnvError::PathNotDirectory)?
        .uid();
    let mut current = canonical_root;
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err(EnvError::PathOutsideRoot);
        };
        current.push(name);
        let meta = std::fs::symlink_metadata(&current).map_err(|_| EnvError::PathNotDirectory)?;
        if meta.file_type().is_symlink() {
            return Err(EnvError::PathSymlink);
        }
        if !meta.is_dir() {
            return Err(EnvError::PathNotDirectory);
        }
    }
    let meta = std::fs::symlink_metadata(&current).map_err(|_| EnvError::PathNotDirectory)?;
    if meta.permissions().mode() & 0o777 != 0o700 {
        return Err(EnvError::WrongMode);
    }
    if meta.uid() != root_owner {
        return Err(EnvError::WrongOwner);
    }
    Ok(current)
}

/// Turns a list of `(name, profile directory)` into the pairs to put in a provider's environment.
/// Every name must be on [`INJECTABLE_ENV`] and appear once; every path must pass
/// [`checked_profile_dir`] under `root`. Nothing is returned for an empty list, whatever `root`.
pub fn account_env(
    root: Option<&Path>,
    injections: &[(String, PathBuf)],
) -> Result<Vec<(OsString, OsString)>, EnvError> {
    let mut out: Vec<(OsString, OsString)> = Vec::new();
    for (name, path) in injections {
        if is_forbidden(name) {
            return Err(EnvError::ForbiddenName);
        }
        if !INJECTABLE_ENV.contains(&name.as_str()) {
            return Err(EnvError::NameNotAllowed);
        }
        if out.iter().any(|(n, _)| n.to_str() == Some(name.as_str())) {
            return Err(EnvError::DuplicateName);
        }
        let root = root.ok_or(EnvError::NoDataRoot)?;
        let dir = checked_profile_dir(root, path)?;
        out.push((OsString::from(name), dir.into_os_string()));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    fn temp(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("emza-env-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create root");
        dir
    }

    fn profile(root: &Path, rel: &str, mode: u32) -> PathBuf {
        let dir = root.join(rel);
        std::fs::create_dir_all(&dir).expect("create profile");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(mode)).expect("chmod");
        dir
    }

    fn one(name: &str, path: &Path) -> Vec<(String, PathBuf)> {
        vec![(name.to_owned(), path.to_path_buf())]
    }

    #[test]
    fn forbidden_names_are_recognised_in_any_case() {
        for name in [
            "ANTHROPIC_API_KEY",
            "OPENAI_API_KEY",
            "GITHUB_TOKEN",
            "http_proxy",
            "HTTPS_PROXY",
            "DB_PASSWORD",
            "TOKEN",
        ] {
            assert!(is_forbidden(name), "{name}");
        }
        for name in [
            "PATH",
            "CLAUDE_CONFIG_DIR",
            "CODEX_HOME",
            "TMPDIR",
            "MONKEY_ISLAND",
        ] {
            assert!(!is_forbidden(name), "{name}");
        }
        assert!(
            ALLOWED_ENV.iter().all(|n| !is_forbidden(n)),
            "the static allowlist stays free of forbidden names"
        );
    }

    #[test]
    fn a_real_0700_directory_below_the_root_is_injected_under_a_fixed_name() {
        let root = temp("ok");
        let dir = profile(&root, "accounts/a1/config", 0o700);
        let env = account_env(Some(&root), &one("CLAUDE_CONFIG_DIR", &dir)).expect("allowed");
        assert_eq!(env.len(), 1);
        assert_eq!(env[0].0, OsString::from("CLAUDE_CONFIG_DIR"));
        assert_eq!(
            PathBuf::from(&env[0].1),
            root.canonicalize()
                .expect("canonical")
                .join("accounts/a1/config")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn names_outside_the_list_are_refused_and_so_is_anything_secret_looking() {
        let root = temp("names");
        let dir = profile(&root, "p", 0o700);
        for (name, why) in [
            ("HOME", EnvError::NameNotAllowed),
            ("TMPDIR", EnvError::NameNotAllowed),
            ("PATH", EnvError::NameNotAllowed),
            ("ANTHROPIC_API_KEY", EnvError::ForbiddenName),
            ("OPENAI_API_KEY", EnvError::ForbiddenName),
            ("HTTPS_PROXY", EnvError::ForbiddenName),
        ] {
            assert_eq!(
                account_env(Some(&root), &one(name, &dir)),
                Err(why),
                "{name}"
            );
        }
        let twice = vec![
            ("CODEX_HOME".to_owned(), dir.clone()),
            ("CODEX_HOME".to_owned(), dir.clone()),
        ];
        assert_eq!(
            account_env(Some(&root), &twice),
            Err(EnvError::DuplicateName)
        );
        assert_eq!(
            account_env(None, &one("CODEX_HOME", &dir)),
            Err(EnvError::NoDataRoot)
        );
        assert_eq!(account_env(None, &[]), Ok(Vec::new()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_path_that_escapes_the_root_is_refused() {
        let root = temp("escape");
        let outside = temp("escape-outside");
        let inside = profile(&root, "p", 0o700);
        let elsewhere = profile(&outside, "p", 0o700);
        // Not below the root at all.
        assert_eq!(
            account_env(Some(&root), &one("CODEX_HOME", &elsewhere)),
            Err(EnvError::PathOutsideRoot)
        );
        // The root itself is not a profile.
        assert_eq!(
            account_env(Some(&root), &one("CODEX_HOME", &root)),
            Err(EnvError::PathOutsideRoot)
        );
        // `..` back out of the root.
        let dotted = root.join("p/../../");
        assert_eq!(
            account_env(Some(&root), &one("CODEX_HOME", &dotted)),
            Err(EnvError::PathOutsideRoot)
        );
        // A symlink inside the root that points out of it.
        let link = root.join("link");
        symlink(&elsewhere, &link).expect("symlink");
        assert_eq!(
            account_env(Some(&root), &one("CODEX_HOME", &link)),
            Err(EnvError::PathSymlink)
        );
        // A symlink as a middle component.
        let nested = root.join("link/inner");
        assert_eq!(
            account_env(Some(&root), &one("CODEX_HOME", &nested)),
            Err(EnvError::PathSymlink)
        );
        assert!(account_env(Some(&root), &one("CODEX_HOME", &inside)).is_ok());
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&outside);
    }

    #[test]
    fn a_directory_that_is_not_0700_or_not_a_directory_is_refused() {
        let root = temp("mode");
        for mode in [0o755, 0o750, 0o770, 0o777, 0o500] {
            let dir = profile(&root, &format!("m{mode:o}"), mode);
            assert_eq!(
                account_env(Some(&root), &one("CODEX_HOME", &dir)),
                Err(EnvError::WrongMode),
                "{mode:o}"
            );
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
                .expect("restore");
        }
        let file = root.join("f");
        std::fs::write(&file, b"x").expect("file");
        assert_eq!(
            account_env(Some(&root), &one("CODEX_HOME", &file)),
            Err(EnvError::PathNotDirectory)
        );
        assert_eq!(
            account_env(Some(&root), &one("CODEX_HOME", &root.join("missing"))),
            Err(EnvError::PathNotDirectory)
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_refusal_names_neither_the_variable_nor_the_path() {
        for kind in [
            EnvError::NameNotAllowed,
            EnvError::PathOutsideRoot,
            EnvError::WrongMode,
        ] {
            let text = kind.to_string();
            assert!(text.starts_with("env_") && !text.contains('/'), "{text}");
        }
    }

    fn vars() -> Vec<(OsString, OsString)> {
        [
            "PATH",
            "EMZA_MOCK_SCENARIO",
            "AWS_SECRET_ACCESS_KEY",
            "EMZA_CHANNEL",
        ]
        .map(|name| (OsString::from(name), OsString::from("x")))
        .to_vec()
    }

    fn names(kept: Vec<(OsString, OsString)>) -> Vec<String> {
        kept.into_iter()
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn the_scenario_knob_reaches_a_provider_on_dev_and_test_only() {
        assert_eq!(
            names(allowlisted_for(true, vars())),
            ["PATH", "EMZA_MOCK_SCENARIO", "EMZA_CHANNEL"]
        );
        assert_eq!(
            names(allowlisted_for(false, vars())),
            ["PATH", "EMZA_CHANNEL"]
        );
        assert_eq!(names(allowlisted(vars())), ["PATH", "EMZA_CHANNEL"]);
    }
}
