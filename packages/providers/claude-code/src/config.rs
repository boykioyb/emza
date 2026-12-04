//! Provider configuration: the `claude` binary and the model list the person chose.
//!
//! The host passes a provider only the names in its env allowlist, so the binary and the models
//! come from the command line (`--claude-bin`, `--models`) first and from `EMZA_CLAUDE_BIN` and
//! `EMZA_CLAUDE_MODELS` second (for a person running the provider by hand). Nothing is guessed:
//! no `PATH` search, no default path, no built-in model.

use crate::args::valid_model_id;
use std::path::{Path, PathBuf};

pub const BIN_ENV: &str = "EMZA_CLAUDE_BIN";
pub const MODELS_ENV: &str = "EMZA_CLAUDE_MODELS";
/// More models than this in the configuration are ignored (a list for a picker, not a catalog).
pub const MAX_MODELS: usize = 64;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    /// Absolute path of the `claude` binary; `None` when not configured or not absolute.
    pub bin: Option<PathBuf>,
    /// Model ids the person listed, in order, deduplicated.
    pub models: Vec<String>,
}

impl Config {
    /// Build from the process arguments (after the program name) and an environment lookup.
    ///
    /// # Errors
    /// A fixed sentence for an unknown or incomplete argument.
    pub fn parse<A, E>(args: A, env: E) -> Result<Self, &'static str>
    where
        A: IntoIterator<Item = String>,
        E: Fn(&str) -> Option<String>,
    {
        let mut bin: Option<String> = None;
        let mut models: Option<String> = None;
        let mut it = args.into_iter();
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "--claude-bin" => bin = Some(it.next().ok_or("--claude-bin needs a value")?),
                "--models" => models = Some(it.next().ok_or("--models needs a value")?),
                _ => return Err("unknown argument"),
            }
        }
        let bin = bin.or_else(|| env(BIN_ENV)).filter(|b| !b.is_empty());
        let models = models.or_else(|| env(MODELS_ENV)).unwrap_or_default();
        Ok(Self {
            bin: bin.map(PathBuf::from).filter(|p| p.is_absolute()),
            models: parse_models(&models),
        })
    }

    /// The binary, if configured and a regular file.
    pub fn usable_bin(&self) -> Option<&Path> {
        self.bin.as_deref().filter(|p| p.is_file())
    }
}

fn parse_models(list: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if valid_model_id(id) && !out.iter().any(|m| m == id) && out.len() < MAX_MODELS {
            out.push(id.to_owned());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str], env: &[(&str, &str)]) -> Result<Config, &'static str> {
        let env: Vec<(String, String)> = env
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect();
        Config::parse(args.iter().map(|s| (*s).to_owned()), |k| {
            env.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone())
        })
    }

    #[test]
    fn nothing_configured_means_no_binary_and_no_models() {
        let c = parse(&[], &[]).unwrap();
        assert_eq!(c, Config::default());
        assert!(c.usable_bin().is_none());
    }

    #[test]
    fn arguments_win_over_environment() {
        let c = parse(&["--claude-bin", "/opt/a"], &[(BIN_ENV, "/opt/b")]).unwrap();
        assert_eq!(c.bin.as_deref(), Some(Path::new("/opt/a")));
        let c = parse(&[], &[(BIN_ENV, "/opt/b")]).unwrap();
        assert_eq!(c.bin.as_deref(), Some(Path::new("/opt/b")));
    }

    #[test]
    fn a_relative_binary_is_not_guessed_from_the_path() {
        assert_eq!(parse(&["--claude-bin", "claude"], &[]).unwrap().bin, None);
    }

    #[test]
    fn a_missing_file_is_not_usable() {
        let c = parse(&["--claude-bin", "/nonexistent/claude"], &[]).unwrap();
        assert!(c.bin.is_some());
        assert!(c.usable_bin().is_none());
    }

    #[test]
    fn models_are_the_persons_list_cleaned() {
        let c = parse(&["--models", "opus, sonnet,opus,--bad,,x y"], &[]).unwrap();
        assert_eq!(c.models, ["opus", "sonnet"]);
    }

    #[test]
    fn bad_arguments_are_refused() {
        assert!(parse(&["--nope"], &[]).is_err());
        assert!(parse(&["--claude-bin"], &[]).is_err());
    }
}
