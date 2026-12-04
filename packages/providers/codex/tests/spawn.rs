//! The real binary with a shell script standing in for `codex`. The script records its arguments
//! and its whole environment, so the test can say exactly what the CLI would have received. No
//! real `codex` is ever started here.
// Test-only helpers below are not `#[test]` fns, so clippy.toml's allow-in-tests does not cover them.
#![allow(clippy::expect_used, clippy::panic)]

use emza_sdk::{Hello, LoginState, ProviderErrorKind, ProviderEvent, Support};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_emza-providers-codex");

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("emza-codex-spawn-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("script");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    path
}

struct Session {
    child: Child,
    lines: mpsc::Receiver<String>,
}

impl Session {
    fn start(codex_bin: &Path, home: Option<&Path>, extra_env: &[(&str, &str)]) -> Self {
        let mut command = Command::new(BIN);
        command
            .arg("--codex-bin")
            .arg(codex_bin)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if let Some(home) = home {
            command.env("CODEX_HOME", home);
        }
        for (k, v) in extra_env {
            command.env(k, v);
        }
        let mut child = command.spawn().expect("spawn adapter");
        let stdout = child.stdout.take().expect("stdout");
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    return;
                }
            }
        });
        Session { child, lines }
    }

    fn line(&self) -> String {
        self.lines
            .recv_timeout(Duration::from_secs(20))
            .expect("a line from the adapter within 20 s")
    }

    fn send(&mut self, text: &str) {
        let stdin = self.child.stdin.as_mut().expect("stdin");
        writeln!(stdin, "{text}").expect("write");
        stdin.flush().expect("flush");
    }

    fn finish(mut self) -> std::process::ExitStatus {
        self.send(r#"{"type":"shutdown"}"#);
        for _ in 0..400 {
            if let Some(status) = self.child.try_wait().expect("wait") {
                return status;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        let _ = self.child.kill();
        panic!("the adapter did not exit after shutdown");
    }
}

const FAKE_CODEX: &str = r#"echo "$@" > OUT/argv
env | sort > OUT/env
while IFS= read -r line; do
  case "$line" in
    *'"method":"initialize"'*) printf '%s\n' '{"id":1,"result":{"codexHome":"x","platformFamily":"unix","platformOs":"macos","userAgent":"u"}}';;
    *'"method":"modelProvider/capabilities/read"'*) printf '%s\n' '{"id":2,"result":{"imageGeneration":true,"webSearch":false}}';;
    *'"method":"account/read"'*) printf '%s\n' '{"id":3,"result":{"account":null,"requiresOpenaiAuth":true}}';;
  esac
done"#;

#[test]
fn the_cli_gets_the_fixed_arguments_and_a_listed_environment_and_the_account_is_read() {
    let dir = temp_dir("env");
    let out = dir.join("out");
    std::fs::create_dir_all(&out).expect("out dir");
    let home = dir.join("profile");
    std::fs::create_dir_all(&home).expect("profile");
    let codex = script(
        &dir,
        "fake-codex",
        &FAKE_CODEX.replace("OUT", out.to_str().expect("utf8")),
    );

    let mut session = Session::start(
        &codex,
        Some(&home),
        &[
            // Decoys: none of these may reach the CLI.
            ("OPENAI_API_KEY", "sk-FAKE-not-real"),
            ("CODEX_ACCESS_TOKEN", "FAKE-token"),
            ("HTTPS_PROXY", "http://proxy.invalid:1"),
            ("HOME", "/nonexistent-home"),
            ("EMZA_CHANNEL", "dev"),
        ],
    );
    let hello: Hello = serde_json::from_str(&session.line()).expect("hello");
    assert_eq!(hello.provider, "codex");
    assert_eq!(hello.capabilities.steer, Support::Unsupported);

    session.send(r#"{"type":"read_account","request_id":"q1"}"#);
    let event: ProviderEvent = serde_json::from_str(&session.line()).expect("event");
    assert!(
        matches!(
            event,
            ProviderEvent::AccountStatus {
                login: LoginState::LoggedOut,
                support: Support::Supported,
                error: None,
                ..
            }
        ),
        "{event:?}"
    );
    assert!(session.finish().success());

    let argv = std::fs::read_to_string(out.join("argv")).expect("argv");
    assert_eq!(argv.trim(), "app-server --strict-config --listen stdio://");
    let env = std::fs::read_to_string(out.join("env")).expect("env");
    let names: Vec<&str> = env
        .lines()
        .filter_map(|l| l.split_once('=').map(|(k, _)| k))
        .collect();
    for forbidden in [
        "OPENAI_API_KEY",
        "CODEX_ACCESS_TOKEN",
        "HTTPS_PROXY",
        "HOME",
        "EMZA_CHANNEL",
    ] {
        assert!(
            !names.contains(&forbidden),
            "{forbidden} reached the CLI: {names:?}"
        );
    }
    assert!(!env.contains("FAKE"), "{env}");
    assert!(
        env.lines()
            .any(|l| l == format!("CODEX_HOME={}", home.display())),
        "{env}"
    );
    // The profile was given the file auth store and plugin sync off.
    let config = std::fs::read_to_string(home.join("config.toml")).expect("config.toml");
    assert!(config.contains("cli_auth_credentials_store = \"file\""));
    assert!(config.contains("[features]\nplugins = false\n"), "{config}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn without_a_profile_the_adapter_refuses_to_start_and_runs_nothing() {
    let dir = temp_dir("noprofile");
    let marker = dir.join("ran");
    let codex = script(&dir, "fake-codex", &format!("touch {}", marker.display()));
    let status = Command::new(BIN)
        .arg("--codex-bin")
        .arg(&codex)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("run");
    assert_eq!(status.code(), Some(78));
    assert!(!marker.exists(), "the CLI must not run without a profile");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_binary_that_cannot_start_gives_typed_cli_exited_answers() {
    let dir = temp_dir("missing");
    let home = dir.join("profile");
    std::fs::create_dir_all(&home).expect("profile");
    let mut session = Session::start(&dir.join("no-such-codex"), Some(&home), &[]);
    let _hello: Hello = serde_json::from_str(&session.line()).expect("hello");
    session.send(r#"{"type":"read_account","request_id":"q1"}"#);
    let event: ProviderEvent = serde_json::from_str(&session.line()).expect("event");
    assert!(
        matches!(
            event,
            ProviderEvent::AccountStatus {
                login: LoginState::Unknown,
                error: Some(ProviderErrorKind::CliExited),
                ..
            }
        ),
        "{event:?}"
    );
    assert!(session.finish().success());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_cli_that_exits_at_once_is_reported_as_cli_exited() {
    let dir = temp_dir("exits");
    let home = dir.join("profile");
    std::fs::create_dir_all(&home).expect("profile");
    let codex = script(&dir, "fake-codex", "exit 0");
    let mut session = Session::start(&codex, Some(&home), &[]);
    let _hello: Hello = serde_json::from_str(&session.line()).expect("hello");
    session.send(r#"{"type":"read_account","request_id":"q1"}"#);
    let event: ProviderEvent = serde_json::from_str(&session.line()).expect("event");
    assert!(
        matches!(
            event,
            ProviderEvent::AccountStatus {
                error: Some(ProviderErrorKind::CliExited),
                ..
            }
        ),
        "{event:?}"
    );
    assert!(session.finish().success());
    let _ = std::fs::remove_dir_all(&dir);
}
