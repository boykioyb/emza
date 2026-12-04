//! Where the CLI is, what it is started with, and what it may see. Nothing is guessed:
//! the binary comes from `--codex-bin` or `EMZA_CODEX_BIN` and must be an absolute path (no
//! `PATH` lookup), the profile comes from `CODEX_HOME` and must be set (without it the CLI would
//! use the owner's own `~/.codex`, which is a real account: ADR-0031 decision 3), and the child's
//! environment is built from a list, never inherited.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};

/// What follows the binary. `--strict-config` makes the CLI refuse unknown keys in `config.toml`
/// (it does **not** switch analytics off; per `codex app-server --help`, analytics are off unless
/// `--analytics-default-enabled` is given, and this list never has it). `--listen stdio://` is the
/// transport. Never here: `--startup-sign-out`, `--analytics-default-enabled`, any `-c`.
pub const CODEX_ARGS: [&str; 4] = ["app-server", "--strict-config", "--listen", "stdio://"];

/// Flag that names the binary (the host can pass it in `SpawnSpec::args`).
pub const BIN_ARG: &str = "--codex-bin";
/// Environment variable that names the binary when no flag is given. It is not on the host's
/// `ALLOWED_ENV` or `INJECTABLE_ENV`, so under the daemon only the flag reaches this process.
pub const BIN_ENV: &str = "EMZA_CODEX_BIN";
/// The profile directory the host injects per account (`INJECTABLE_ENV`).
pub const HOME_ENV: &str = "CODEX_HOME";

/// The only variables the CLI is given besides `CODEX_HOME`. No `HOME`: the logged-out read RPCs
/// run without it on 0.173.0 (docs/delivery/runs/M3/evidence/codex-pin-0.173.0); whether a real
/// turn needs it is Unknown (ADR-0031 decision 3; settle at M3-T49). Nothing that ends in `_KEY`,
/// `_TOKEN`, `_PROXY` and so on can be in it.
pub const CHILD_ENV: [&str; 6] = ["PATH", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "TMPDIR"];

/// The key P03 wrote (and the CLI accepted under `--strict-config`) to keep the auth store a file.
pub const AUTH_STORE_LINE: &str = "cli_auth_credentials_store = \"file\"";
/// Feature flags of 0.173.0 (`codex features list`) that make app-server sync plugins: with them
/// on, every start clones a plugin repository from GitHub into the profile (`github.com`, then
/// `api.github.com` and `chatgpt.com` when GitHub is refused). With all four off, no connection was
/// seen while the read RPCs ran (docs/delivery/runs/M3/evidence/codex-pin-0.173.0). Turned off as a
/// set; which flag opens which connection is not known.
pub const PLUGIN_FLAGS_OFF: [&str; 4] = [
    "plugins",
    "remote_plugin",
    "plugin_sharing",
    "skill_mcp_dependency_install",
];
/// What is written into a new profile's `config.toml`: the file auth store (a file under the
/// 0700 profile, not the Keychain), analytics off explicitly, and [`PLUGIN_FLAGS_OFF`] off.
/// `--strict-config` accepts every key here on 0.173.0.
pub const PROFILE_CONFIG: &str = "cli_auth_credentials_store = \"file\"\n\n[analytics]\nenabled = false\n\n[features]\nplugins = false\nremote_plugin = false\nplugin_sharing = false\nskill_mcp_dependency_install = false\n";

/// Why the adapter refuses to start. Fixed words; `code()` is what goes on stderr.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    UnknownArgument,
    NoCodexBin,
    CodexBinNotAbsolute,
    NoCodexHome,
    CodexHomeNotAbsolute,
    /// `CODEX_HOME` has a `..` or names the CLI's default profile directory (`.codex`).
    CodexHomeSuspicious,
    ProfileUnusable,
    /// `config.toml` exists and does not keep the auth store a file.
    ProfileConfigConflict,
}

impl ConfigError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnknownArgument => "unknown_argument",
            Self::NoCodexBin => "no_codex_bin",
            Self::CodexBinNotAbsolute => "codex_bin_not_absolute",
            Self::NoCodexHome => "no_codex_home",
            Self::CodexHomeNotAbsolute => "codex_home_not_absolute",
            Self::CodexHomeSuspicious => "codex_home_suspicious",
            Self::ProfileUnusable => "profile_unusable",
            Self::ProfileConfigConflict => "profile_config_conflict",
        }
    }
}

/// Everything needed to start the CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub bin: PathBuf,
    pub home: PathBuf,
    /// The child's whole environment.
    pub env: Vec<(OsString, OsString)>,
}

/// Reads the arguments (after the program name) and the environment through `get_env`.
pub fn resolve(
    args: impl IntoIterator<Item = OsString>,
    get_env: impl Fn(&str) -> Option<OsString>,
) -> Result<Launch, ConfigError> {
    let mut bin_arg: Option<OsString> = None;
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        if arg == BIN_ARG {
            bin_arg = Some(it.next().ok_or(ConfigError::UnknownArgument)?);
        } else {
            return Err(ConfigError::UnknownArgument);
        }
    }
    let bin = PathBuf::from(
        bin_arg
            .or_else(|| get_env(BIN_ENV))
            .filter(|v| !v.is_empty())
            .ok_or(ConfigError::NoCodexBin)?,
    );
    if !bin.is_absolute() {
        return Err(ConfigError::CodexBinNotAbsolute);
    }
    let home = PathBuf::from(
        get_env(HOME_ENV)
            .filter(|v| !v.is_empty())
            .ok_or(ConfigError::NoCodexHome)?,
    );
    if !home.is_absolute() {
        return Err(ConfigError::CodexHomeNotAbsolute);
    }
    if home.components().any(|c| c == Component::ParentDir)
        || home.file_name().is_some_and(|n| n == ".codex")
    {
        return Err(ConfigError::CodexHomeSuspicious);
    }
    let mut env: Vec<(OsString, OsString)> = CHILD_ENV
        .iter()
        .filter_map(|name| get_env(name).map(|v| (OsString::from(name), v)))
        .collect();
    env.push((OsString::from(HOME_ENV), home.clone().into_os_string()));
    Ok(Launch { bin, home, env })
}

/// Makes sure the profile keeps the auth store a file. A new profile gets [`PROFILE_CONFIG`]
/// (created, never overwritten, mode 0600). An existing `config.toml` is left alone, except that
/// one without [`AUTH_STORE_LINE`] is refused: the CLI could then use the Keychain, and nothing
/// here knows how that behaves per profile (R4). An existing profile whose `config.toml` keeps
/// plugin sync on is **not** refused: whether to enforce [`PLUGIN_FLAGS_OFF`] there is M3-T14's
/// decision (security review), so only new profiles get them off.
pub fn ensure_profile_config(home: &Path) -> Result<(), ConfigError> {
    if !std::fs::metadata(home).is_ok_and(|m| m.is_dir()) {
        return Err(ConfigError::ProfileUnusable);
    }
    let path = home.join("config.toml");
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
    {
        Ok(mut file) => file
            .write_all(PROFILE_CONFIG.as_bytes())
            .and_then(|()| file.flush())
            .map_err(|_| ConfigError::ProfileUnusable),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let mut text = String::new();
            std::fs::File::open(&path)
                .and_then(|f| f.take(64 * 1024).read_to_string(&mut text))
                .map_err(|_| ConfigError::ProfileUnusable)?;
            if text.lines().any(|l| l.trim() == AUTH_STORE_LINE) {
                Ok(())
            } else {
                Err(ConfigError::ProfileConfigConflict)
            }
        }
        Err(_) => Err(ConfigError::ProfileUnusable),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn env_of(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> + use<> {
        let map: BTreeMap<String, OsString> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), OsString::from(v)))
            .collect();
        move |name| map.get(name).cloned()
    }

    fn os(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("emza-codex-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn the_cli_arguments_are_exactly_these() {
        assert_eq!(
            CODEX_ARGS,
            ["app-server", "--strict-config", "--listen", "stdio://"]
        );
        for forbidden in [
            "--startup-sign-out",
            "--analytics-default-enabled",
            "-c",
            "--config",
        ] {
            assert!(!CODEX_ARGS.contains(&forbidden), "{forbidden}");
        }
    }

    #[test]
    fn the_binary_comes_from_the_flag_first_then_the_variable_never_from_path() {
        let env = env_of(&[
            ("PATH", "/usr/bin"),
            ("CODEX_HOME", "/data/accounts/a/config"),
            ("EMZA_CODEX_BIN", "/opt/env/codex"),
        ]);
        let launch = resolve(os(&["--codex-bin", "/opt/flag/codex"]), &env).expect("flag");
        assert_eq!(launch.bin, PathBuf::from("/opt/flag/codex"));
        let launch = resolve(os(&[]), &env).expect("env");
        assert_eq!(launch.bin, PathBuf::from("/opt/env/codex"));

        let no_bin = env_of(&[("PATH", "/usr/bin"), ("CODEX_HOME", "/data/a")]);
        assert_eq!(resolve(os(&[]), &no_bin), Err(ConfigError::NoCodexBin));
        assert_eq!(
            resolve(os(&["--codex-bin", "codex"]), &no_bin),
            Err(ConfigError::CodexBinNotAbsolute)
        );
        assert_eq!(
            resolve(os(&["--codex-bin"]), &no_bin),
            Err(ConfigError::UnknownArgument)
        );
        assert_eq!(
            resolve(os(&["--other"]), &no_bin),
            Err(ConfigError::UnknownArgument)
        );
    }

    #[test]
    fn without_a_profile_nothing_starts() {
        let none = env_of(&[("EMZA_CODEX_BIN", "/opt/codex")]);
        assert_eq!(resolve(os(&[]), &none), Err(ConfigError::NoCodexHome));
        let empty = env_of(&[("EMZA_CODEX_BIN", "/opt/codex"), ("CODEX_HOME", "")]);
        assert_eq!(resolve(os(&[]), &empty), Err(ConfigError::NoCodexHome));
        for (home, error) in [
            ("relative/dir", ConfigError::CodexHomeNotAbsolute),
            ("/Users/someone/.codex", ConfigError::CodexHomeSuspicious),
            ("/data/a/../..", ConfigError::CodexHomeSuspicious),
        ] {
            let env = env_of(&[("EMZA_CODEX_BIN", "/opt/codex"), ("CODEX_HOME", home)]);
            assert_eq!(resolve(os(&[]), &env), Err(error), "{home}");
        }
    }

    #[test]
    fn the_child_environment_is_the_list_plus_the_profile_and_nothing_else() {
        let env = env_of(&[
            ("EMZA_CODEX_BIN", "/opt/codex"),
            ("CODEX_HOME", "/data/accounts/a/config"),
            ("PATH", "/usr/bin"),
            ("LANG", "en_US.UTF-8"),
            ("HOME", "/Users/someone"),
            ("OPENAI_API_KEY", "sk-FAKE-not-real"),
            ("HTTPS_PROXY", "http://proxy.invalid"),
            ("CODEX_ACCESS_TOKEN", "FAKE-token"),
            ("EMZA_CHANNEL", "dev"),
        ]);
        let launch = resolve(os(&[]), &env).expect("resolve");
        let names: Vec<String> = launch
            .env
            .iter()
            .map(|(k, _)| k.to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["PATH", "LANG", "CODEX_HOME"]);
    }

    /// The `key = value` lines of one `[table]` of a flat TOML text (no nested tables here).
    fn table_lines<'a>(text: &'a str, table: &str) -> Vec<&'a str> {
        let header = format!("[{table}]");
        text.lines()
            .skip_while(|l| l.trim() != header)
            .skip(1)
            .take_while(|l| !l.trim_start().starts_with('['))
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect()
    }

    #[test]
    fn a_new_profile_turns_plugin_sync_off_and_analytics_off() {
        let features = table_lines(PROFILE_CONFIG, "features");
        let expected: Vec<String> = PLUGIN_FLAGS_OFF
            .iter()
            .map(|f| format!("{f} = false"))
            .collect();
        assert_eq!(features, expected);
        assert_eq!(
            table_lines(PROFILE_CONFIG, "analytics"),
            ["enabled = false"]
        );
        // The auth store line stays a top-level key, before any table.
        assert_eq!(PROFILE_CONFIG.lines().next(), Some(AUTH_STORE_LINE));
        assert_eq!(PROFILE_CONFIG.matches("[features]").count(), 1);
    }

    #[test]
    fn an_existing_profile_with_plugin_sync_on_is_kept_not_refused() {
        let home = temp_dir("plugins-on");
        std::fs::write(
            home.join("config.toml"),
            format!("{AUTH_STORE_LINE}\n\n[features]\nplugins = true\n"),
        )
        .expect("write");
        ensure_profile_config(&home).expect("kept");
        assert!(
            std::fs::read_to_string(home.join("config.toml"))
                .expect("read")
                .contains("plugins = true")
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_new_profile_gets_the_file_auth_store_and_an_existing_one_is_not_overwritten() {
        let home = temp_dir("profile");
        ensure_profile_config(&home).expect("create");
        let text = std::fs::read_to_string(home.join("config.toml")).expect("read");
        assert_eq!(text, PROFILE_CONFIG);
        // The CLI may add its own keys later; that is fine as long as the store stays a file.
        std::fs::write(
            home.join("config.toml"),
            format!("{PROFILE_CONFIG}\n[projects.\"/x\"]\ntrust_level = \"trusted\"\n"),
        )
        .expect("write");
        ensure_profile_config(&home).expect("kept");
        assert!(
            std::fs::read_to_string(home.join("config.toml"))
                .expect("read")
                .contains("trust_level")
        );
        std::fs::write(
            home.join("config.toml"),
            "cli_auth_credentials_store = \"keyring\"\n",
        )
        .expect("write");
        assert_eq!(
            ensure_profile_config(&home),
            Err(ConfigError::ProfileConfigConflict)
        );
        assert_eq!(
            ensure_profile_config(&home.join("missing")),
            Err(ConfigError::ProfileUnusable)
        );
        let _ = std::fs::remove_dir_all(&home);
    }
}
