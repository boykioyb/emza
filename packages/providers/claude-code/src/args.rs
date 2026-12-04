//! The command line of one turn, and the environment of the child.
//!
//! Every flag here exists in `fixtures/help/help.txt` (`claude --help`, CLI 2.1.322); a test reads
//! that file and checks it. `--bare` is never used: it drops OAuth and keychain and only takes an
//! API key, which is against the subscription-only policy (ADR-0002, risk 1).

use std::path::PathBuf;

/// Flags this adapter may put on the command line. Checked against `help.txt` in tests.
pub const FLAGS_USED: &[&str] = &[
    "-p",
    "--output-format",
    "--verbose",
    "--include-partial-messages",
    "--setting-sources",
    "--settings",
    "--strict-mcp-config",
    "--model",
    "--resume",
];

/// Flags that must never appear (a test checks `build_args` never emits them).
pub const FLAGS_FORBIDDEN: &[&str] = &["--bare", "--dangerously-skip-permissions", "--mcp-config"];

/// Only the account profile's own settings are read. `project` and `local` would load the hooks and
/// MCP servers of the repository Emza works in (ADR-0002, risk 3).
pub const SETTING_SOURCES: &str = "user";

/// Settings given on the command line. `disableAllHooks` is a key of Claude Code settings that is
/// known from its documentation only (D): the effect has not been measured (R5, M3-T49).
pub const SETTINGS_JSON: &str = r#"{"disableAllHooks":true}"#;

/// What a turn needs.
#[derive(Debug, Clone, Copy)]
pub struct TurnSpec<'a> {
    pub prompt: &'a str,
    pub model: Option<&'a str>,
    pub resume: Option<&'a str>,
}

/// The arguments after the program name. The prompt comes last after `--` so that a prompt that
/// starts with `-` is not read as an option (commander's usual end-of-options marker; D, not in
/// `--help`, confirmed only by the real run of M3-T49).
pub fn build_args(spec: &TurnSpec<'_>) -> Vec<String> {
    let mut args: Vec<String> = [
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--include-partial-messages",
        "--setting-sources",
        SETTING_SOURCES,
        "--settings",
        SETTINGS_JSON,
        "--strict-mcp-config",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    if let Some(model) = spec.model {
        args.push("--model".into());
        args.push(model.to_owned());
    }
    if let Some(resume) = spec.resume {
        args.push("--resume".into());
        args.push(resume.to_owned());
    }
    args.push("--".into());
    args.push(spec.prompt.to_owned());
    args
}

/// A model id is opaque, but it goes on a command line: plain characters, no leading `-`.
pub fn valid_model_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && !id.starts_with('-')
        && id.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b':' | b'/' | b'[' | b']')
        })
}

/// Names of the environment the child may inherit from this process. Nothing else is passed.
pub const PASS_ENV: &[&str] = &[
    "PATH",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "TZ",
    "TMPDIR",
    "CLAUDE_CONFIG_DIR",
];

/// Why the environment of this process is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvError {
    /// A credential-like name is present (`ANTHROPIC_API_KEY`, a token, a secret, a proxy).
    Forbidden(String),
    /// `CLAUDE_CONFIG_DIR` is missing or not an absolute path. Without it the CLI would fall back
    /// to the default profile, which is the person's own login, not the Emza account.
    NoProfile,
}

/// Whether `name` looks like a credential or proxy variable.
pub fn forbidden_env_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    upper.starts_with("ANTHROPIC_")
        || upper.starts_with("CLAUDE_CODE_OAUTH")
        || ["_KEY", "_TOKEN", "_SECRET", "_PASSWORD", "_PROXY"]
            .iter()
            .any(|suffix| upper.ends_with(suffix))
}

/// The environment of the child, taken from `own` (this process's environment).
///
/// # Errors
/// [`EnvError::Forbidden`] when `own` holds a credential-like name (checked before anything else, so
/// a refused environment never starts a process), [`EnvError::NoProfile`] without an absolute
/// `CLAUDE_CONFIG_DIR`.
pub fn child_env<I>(own: I) -> Result<Vec<(String, String)>, EnvError>
where
    I: IntoIterator<Item = (String, String)>,
{
    let own: Vec<(String, String)> = own.into_iter().collect();
    if let Some((name, _)) = own.iter().find(|(name, _)| forbidden_env_name(name)) {
        return Err(EnvError::Forbidden(name.clone()));
    }
    let passed: Vec<(String, String)> = own
        .into_iter()
        .filter(|(name, _)| PASS_ENV.contains(&name.as_str()))
        .collect();
    let profile_ok = passed
        .iter()
        .any(|(name, value)| name == "CLAUDE_CONFIG_DIR" && PathBuf::from(value).is_absolute());
    if profile_ok {
        Ok(passed)
    } else {
        Err(EnvError::NoProfile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn the_prompt_is_last_after_the_end_of_options_marker() {
        let args = build_args(&TurnSpec {
            prompt: "-rm -rf",
            model: Some("m1"),
            resume: Some("s1"),
        });
        assert_eq!(&args[args.len() - 2..], ["--", "-rm -rf"]);
        assert_eq!(args[0], "-p");
        assert!(args.windows(2).any(|w| w == ["--resume", "s1"]));
        assert!(args.windows(2).any(|w| w == ["--model", "m1"]));
        assert!(args.windows(2).any(|w| w == ["--setting-sources", "user"]));
        assert!(args.contains(&"--strict-mcp-config".to_owned()));
    }

    #[test]
    fn a_first_turn_has_neither_resume_nor_model() {
        let args = build_args(&TurnSpec {
            prompt: "hi",
            model: None,
            resume: None,
        });
        assert!(!args.contains(&"--resume".to_owned()));
        assert!(!args.contains(&"--model".to_owned()));
    }

    #[test]
    fn no_forbidden_flag_is_ever_emitted() {
        let args = build_args(&TurnSpec {
            prompt: "hi",
            model: Some("m"),
            resume: Some("s"),
        });
        for forbidden in FLAGS_FORBIDDEN {
            assert!(!args.iter().any(|a| a == forbidden), "{forbidden}");
        }
    }

    #[test]
    fn model_ids_cannot_be_read_as_options() {
        assert!(valid_model_id("claude-opus-4.5"));
        assert!(valid_model_id("sonnet"));
        assert!(!valid_model_id("--bare"));
        assert!(!valid_model_id("-p"));
        assert!(!valid_model_id(""));
        assert!(!valid_model_id("a b"));
        assert!(!valid_model_id(&"a".repeat(129)));
    }

    #[test]
    fn the_child_env_is_the_allowlist_plus_the_profile_and_nothing_else() {
        let e = child_env(env(&[
            ("PATH", "/usr/bin"),
            ("CLAUDE_CONFIG_DIR", "/data/accounts/a1"),
            ("HOME", "/Users/someone"),
            ("EMZA_CHANNEL", "stable"),
            ("LANG", "C"),
        ]))
        .unwrap();
        let names: Vec<&str> = e.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(names, ["PATH", "CLAUDE_CONFIG_DIR", "LANG"]);
    }

    #[test]
    fn credential_like_names_refuse_the_environment() {
        for name in [
            "ANTHROPIC_API_KEY",
            "CLAUDE_CODE_OAUTH_TOKEN",
            "ANTHROPIC_BASE_URL",
            "SOME_TOKEN",
            "HTTPS_PROXY",
            "db_password",
        ] {
            let result = child_env(env(&[("CLAUDE_CONFIG_DIR", "/d/a"), (name, "x")]));
            assert_eq!(result, Err(EnvError::Forbidden(name.to_owned())), "{name}");
        }
    }

    #[test]
    fn no_profile_directory_means_no_run() {
        assert_eq!(
            child_env(env(&[("PATH", "/usr/bin")])),
            Err(EnvError::NoProfile)
        );
        assert_eq!(
            child_env(env(&[("CLAUDE_CONFIG_DIR", "relative/dir")])),
            Err(EnvError::NoProfile)
        );
        assert_eq!(
            child_env(env(&[("CLAUDE_CONFIG_DIR", "")])),
            Err(EnvError::NoProfile)
        );
    }
}
