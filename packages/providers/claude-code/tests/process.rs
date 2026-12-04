//! Drives the real provider binary over stdio against a fake `claude` (a shell script the test
//! writes). No real CLI, no account, no network. The fake reads fixtures; it records its own
//! arguments and environment so the tests can see what the provider gave it.
#![allow(clippy::expect_used, clippy::panic)]

use emza_sdk::{
    Hello, HostCommand, LoginState, ProviderErrorKind, ProviderEvent, Support, UsageSource,
};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_emza-providers-claude-code");
const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/stream");

struct Fake {
    dir: PathBuf,
    claude: PathBuf,
    profile: PathBuf,
}

impl Fake {
    fn new(name: &str, fixture: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("claude-code-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        let profile = dir.join("profile");
        std::fs::create_dir_all(&profile).expect("profile dir");
        let claude = dir.join("claude");
        let script = format!(
            r#"#!/bin/sh
dir="{dir}"
echo ran > "$dir/ran"
printf '%s\n' "$@" > "$dir/args"
env > "$dir/env"
for a; do last=$a; done
case "$last" in
  slow) head -n 1 "{fixture}"; trap 'kill $p 2>/dev/null; exit 130' INT; sleep 5 & p=$!; wait $p ;;
  stubborn) head -n 1 "{fixture}"; trap '' INT; exec sleep 30 ;;
  big) head -c 4300000 /dev/zero | tr '\0' 'a'; echo ;;
  garbage) echo 'warning: not json'; cat "{fixture}" ;;
  *) cat "{fixture}" ;;
esac
"#,
            dir = dir.display(),
            fixture = Path::new(FIXTURES).join(fixture).display(),
        );
        std::fs::write(&claude, script).expect("script");
        std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o755)).expect("chmod");
        Self {
            dir,
            claude,
            profile,
        }
    }

    fn ran(&self) -> bool {
        self.dir.join("ran").exists()
    }

    fn args(&self) -> Vec<String> {
        std::fs::read_to_string(self.dir.join("args"))
            .expect("args file")
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn env(&self) -> String {
        std::fs::read_to_string(self.dir.join("env")).expect("env file")
    }
}

struct Provider {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl Provider {
    fn spawn(extra_args: &[&str], envs: &[(&str, &Path)], extra_env: &[(&str, &str)]) -> Self {
        let mut cmd = Command::new(BIN);
        cmd.args(extra_args)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        for (k, v) in envs {
            cmd.env(k, v);
        }
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn().expect("spawn provider");
        let stdin = child.stdin.take().expect("stdin");
        let stdout = child.stdout.take().expect("stdout");
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            stdin,
            lines,
        }
    }

    fn with_fake(fake: &Fake) -> Self {
        Self::spawn(
            &["--claude-bin", fake.claude.to_str().expect("utf8")],
            &[("CLAUDE_CONFIG_DIR", &fake.profile)],
            &[],
        )
    }

    fn line(&self) -> String {
        self.lines
            .recv_timeout(Duration::from_secs(20))
            .expect("a line within 20 s")
    }

    fn hello(&self) -> Hello {
        serde_json::from_str(&self.line()).expect("hello")
    }

    fn event(&self) -> ProviderEvent {
        serde_json::from_str(&self.line()).expect("event")
    }

    fn send(&mut self, command: &HostCommand) {
        let line = serde_json::to_string(command).expect("encode");
        writeln!(self.stdin, "{line}").expect("write");
        self.stdin.flush().expect("flush");
    }

    fn start(&mut self, text: &str, resume: Option<&str>) {
        self.send(&HostCommand::Start {
            run_id: "r1".into(),
            text: text.into(),
            attachments: Vec::new(),
            model: None,
            resume: resume.map(str::to_owned),
        });
    }

    /// Events up to and including the first terminal one.
    fn until_terminal(&self) -> Vec<ProviderEvent> {
        let mut out = Vec::new();
        loop {
            let e = self.event();
            let done = matches!(
                e,
                ProviderEvent::Completed { .. }
                    | ProviderEvent::Failed { .. }
                    | ProviderEvent::Interrupted { .. }
            );
            out.push(e);
            if done {
                return out;
            }
        }
    }
}

impl Drop for Provider {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn failed_kind(events: &[ProviderEvent]) -> (String, Option<ProviderErrorKind>) {
    match events.last().expect("events") {
        ProviderEvent::Failed { code, kind, .. } => (code.clone(), *kind),
        other => panic!("not failed: {other:?}"),
    }
}

#[test]
fn hello_is_the_first_line_and_declares_only_what_is_known() {
    let fake = Fake::new("hello", "doc-text-turn.jsonl");
    let p = Provider::with_fake(&fake);
    let h = p.hello();
    assert_eq!(h.provider, "claude-code");
    assert_eq!(h.capabilities.resume, Support::Unknown);
    assert!(!fake.ran(), "starting the provider does not run the CLI");
}

#[test]
fn a_turn_runs_the_cli_with_the_safe_flags_and_a_clean_env() {
    let fake = Fake::new("turn", "doc-text-turn.jsonl");
    let mut p = Provider::with_fake(&fake);
    p.hello();
    p.start("hello there", None);
    let events = p.until_terminal();
    assert!(matches!(events[0], ProviderEvent::Started { .. }));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, ProviderEvent::SessionBound { native_session, .. } if native_session == "11111111-1111-4111-8111-111111111111"))
    );
    let deltas: String = events
        .iter()
        .filter_map(|e| match e {
            ProviderEvent::Delta { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(deltas, "Hello");
    assert!(events.iter().any(|e| matches!(
        e,
        ProviderEvent::Usage {
            source: UsageSource::Estimate,
            input: Some(10),
            output: Some(5),
            ..
        }
    )));
    assert!(matches!(
        events.last(),
        Some(ProviderEvent::Completed { .. })
    ));

    let args = fake.args();
    for flag in [
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--include-partial-messages",
        "--setting-sources",
        "user",
        "--strict-mcp-config",
        "--settings",
    ] {
        assert!(
            args.iter().any(|a| a == flag),
            "{flag} missing from {args:?}"
        );
    }
    assert_eq!(&args[args.len() - 2..], ["--", "hello there"]);
    assert!(!args.iter().any(|a| a == "--bare" || a == "--resume"));

    let env = fake.env();
    assert!(env.contains(&format!("CLAUDE_CONFIG_DIR={}", fake.profile.display())));
    for banned in ["ANTHROPIC", "HOME=", "TOKEN", "API_KEY", "EMZA_"] {
        assert!(
            !env.contains(banned),
            "{banned} leaked into the CLI env:\n{env}"
        );
    }
}

#[test]
fn resume_is_passed_to_the_cli_and_a_missing_session_is_a_typed_failure() {
    let fake = Fake::new("resume", "real-resume-notfound.jsonl");
    let mut p = Provider::with_fake(&fake);
    p.hello();
    p.start("again", Some("00000000-0000-4000-8000-000000000000"));
    let events = p.until_terminal();
    assert_eq!(
        failed_kind(&events),
        (
            "session_not_found".to_owned(),
            Some(ProviderErrorKind::SessionNotFound)
        )
    );
    let args = fake.args();
    assert!(
        args.windows(2)
            .any(|w| w == ["--resume", "00000000-0000-4000-8000-000000000000"])
    );
}

#[test]
fn logged_out_is_auth_required_and_not_retryable() {
    let fake = Fake::new("auth", "real-unauth.jsonl");
    let mut p = Provider::with_fake(&fake);
    p.hello();
    p.start("hi", None);
    let events = p.until_terminal();
    assert_eq!(
        failed_kind(&events),
        (
            "auth_required".to_owned(),
            Some(ProviderErrorKind::AuthRequired)
        )
    );
    match events.last() {
        Some(ProviderEvent::Failed {
            retryable, message, ..
        }) => {
            assert!(!retryable);
            assert!(!message.contains("Not logged in"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn stray_lines_and_unknown_events_do_not_stop_the_turn() {
    let fake = Fake::new("garbage", "doc-text-turn.jsonl");
    let mut p = Provider::with_fake(&fake);
    p.hello();
    p.start("garbage", None);
    let events = p.until_terminal();
    assert!(matches!(
        events.last(),
        Some(ProviderEvent::Completed { .. })
    ));
}

#[test]
fn a_line_over_4_mib_fails_the_run_with_a_typed_code() {
    let fake = Fake::new("big", "doc-text-turn.jsonl");
    let mut p = Provider::with_fake(&fake);
    p.hello();
    p.start("big", None);
    let events = p.until_terminal();
    assert_eq!(
        failed_kind(&events),
        ("line_too_long".to_owned(), Some(ProviderErrorKind::Unknown))
    );
}

#[test]
fn without_an_account_profile_the_cli_is_never_started() {
    let fake = Fake::new("noprofile", "doc-text-turn.jsonl");
    let mut p = Provider::spawn(
        &["--claude-bin", fake.claude.to_str().expect("utf8")],
        &[],
        &[],
    );
    p.hello();
    p.start("hi", None);
    let events = p.until_terminal();
    assert_eq!(failed_kind(&events).0, "E_NO_ACCOUNT_PROFILE");
    assert!(!fake.ran());
}

#[test]
fn a_credential_in_the_provider_env_refuses_the_run() {
    let fake = Fake::new("apikey", "doc-text-turn.jsonl");
    let mut p = Provider::spawn(
        &["--claude-bin", fake.claude.to_str().expect("utf8")],
        &[("CLAUDE_CONFIG_DIR", &fake.profile)],
        &[("ANTHROPIC_API_KEY", "sk-FAKE-not-a-key")],
    );
    p.hello();
    p.start("hi", None);
    let events = p.until_terminal();
    assert_eq!(failed_kind(&events).0, "E_FORBIDDEN_ENV");
    assert!(!fake.ran());
}

#[test]
fn a_missing_or_unconfigured_binary_is_cli_exited() {
    let fake = Fake::new("nobin", "doc-text-turn.jsonl");
    for args in [
        vec!["--claude-bin", "/nonexistent/claude"],
        vec![],
        vec!["--claude-bin", "claude"],
    ] {
        let mut p = Provider::spawn(&args, &[("CLAUDE_CONFIG_DIR", &fake.profile)], &[]);
        p.hello();
        p.start("hi", None);
        assert_eq!(
            failed_kind(&p.until_terminal()),
            ("cli_exited".to_owned(), Some(ProviderErrorKind::CliExited))
        );
    }
}

#[test]
fn interrupt_stops_the_turn_with_sigint() {
    let fake = Fake::new("interrupt", "doc-text-turn.jsonl");
    let mut p = Provider::with_fake(&fake);
    p.hello();
    p.start("slow", None);
    loop {
        if matches!(p.event(), ProviderEvent::SessionBound { .. }) {
            break;
        }
    }
    p.send(&HostCommand::Interrupt {
        run_id: "r1".into(),
    });
    let events = p.until_terminal();
    assert!(matches!(
        events.last(),
        Some(ProviderEvent::Interrupted { .. })
    ));
}

#[test]
fn a_cli_that_ignores_sigint_is_killed_after_the_grace_period() {
    let fake = Fake::new("stubborn", "doc-text-turn.jsonl");
    let mut p = Provider::with_fake(&fake);
    p.hello();
    p.start("stubborn", None);
    loop {
        if matches!(p.event(), ProviderEvent::SessionBound { .. }) {
            break;
        }
    }
    let t0 = std::time::Instant::now();
    p.send(&HostCommand::Interrupt {
        run_id: "r1".into(),
    });
    let events = p.until_terminal();
    assert!(matches!(
        events.last(),
        Some(ProviderEvent::Interrupted { .. })
    ));
    assert!(
        t0.elapsed() < Duration::from_secs(15),
        "SIGKILL fallback too slow"
    );
}

#[test]
fn a_second_start_while_running_is_refused_and_the_first_goes_on() {
    let fake = Fake::new("busy", "doc-text-turn.jsonl");
    let mut p = Provider::with_fake(&fake);
    p.hello();
    p.start("slow", None);
    loop {
        if matches!(p.event(), ProviderEvent::SessionBound { .. }) {
            break;
        }
    }
    p.send(&HostCommand::Start {
        run_id: "r2".into(),
        text: "x".into(),
        attachments: Vec::new(),
        model: None,
        resume: None,
    });
    match p.event() {
        ProviderEvent::Failed { run_id, code, .. } => {
            assert_eq!(run_id, "r2");
            assert_eq!(code, "E_BUSY");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn options_that_could_be_read_as_flags_are_refused_before_the_cli_runs() {
    let fake = Fake::new("badopt", "doc-text-turn.jsonl");
    let mut p = Provider::with_fake(&fake);
    p.hello();
    p.send(&HostCommand::Start {
        run_id: "r1".into(),
        text: "hi".into(),
        attachments: Vec::new(),
        model: Some("--bare".into()),
        resume: None,
    });
    assert_eq!(failed_kind(&p.until_terminal()).0, "E_BAD_OPTION");
    assert!(!fake.ran());
}

#[test]
fn account_is_unsupported_and_models_are_only_the_configured_ones() {
    let fake = Fake::new("account", "doc-text-turn.jsonl");
    let mut p = Provider::spawn(
        &[
            "--claude-bin",
            fake.claude.to_str().expect("utf8"),
            "--models",
            "opus,sonnet",
        ],
        &[("CLAUDE_CONFIG_DIR", &fake.profile)],
        &[],
    );
    p.hello();
    p.send(&HostCommand::ReadAccount {
        request_id: "a".into(),
    });
    match p.event() {
        ProviderEvent::AccountStatus { support, login, .. } => {
            assert_eq!(support, Support::Unsupported);
            assert_eq!(login, LoginState::Unknown);
        }
        other => panic!("{other:?}"),
    }
    p.send(&HostCommand::ListModels {
        request_id: "m".into(),
    });
    match p.event() {
        ProviderEvent::ModelList {
            support, models, ..
        } => {
            assert_eq!(support, Support::Supported);
            let ids: Vec<&str> = models.iter().map(|m| m.id.as_str()).collect();
            assert_eq!(ids, ["opus", "sonnet"]);
            assert!(
                models
                    .iter()
                    .all(|m| m.entitlement.as_deref() == Some("unknown"))
            );
        }
        other => panic!("{other:?}"),
    }
    assert!(!fake.ran(), "account and model queries never run the CLI");

    let mut bare = Provider::spawn(&[], &[("CLAUDE_CONFIG_DIR", &fake.profile)], &[]);
    bare.hello();
    bare.send(&HostCommand::ListModels {
        request_id: "m".into(),
    });
    match bare.event() {
        ProviderEvent::ModelList {
            support, models, ..
        } => {
            assert_eq!(support, Support::Unknown);
            assert!(models.is_empty());
        }
        other => panic!("{other:?}"),
    }
}
