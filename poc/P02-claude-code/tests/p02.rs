use p02_claude_code::*;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
fn rec(n: &str) -> String {
    std::fs::read_to_string(root().join("recorded").join(n)).unwrap()
}
fn mock() -> PathBuf {
    root().join("mock-claude.sh")
}
fn real() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/claude/versions/2.1.322")
}

fn summarize(fixture: &str) -> Summary {
    let mut s = Summary::default();
    for l in rec(fixture).lines() {
        s.feed(l);
    }
    s
}
fn run_mock(fixture: &str, delay: &str) -> (Run, Isolation) {
    let iso = Isolation::new("mock");
    let r = Run::spawn(
        &mock(),
        &[
            root()
                .join("recorded")
                .join(fixture)
                .to_string_lossy()
                .into(),
            delay.into(),
        ],
        &iso,
    )
    .unwrap();
    (r, iso)
}

// ---------- REAL recorded output of CLI 2.1.322, logged out ----------
#[test]
fn real_recorded_unauth_stream_is_auth_required() {
    let s = summarize("real-unauth-stream.raw.jsonl");
    assert_eq!(s.version.as_deref(), Some("2.1.322"));
    assert_eq!(s.api_key_source.as_deref(), Some("none"));
    assert_eq!(s.bad_lines, 0);
    assert!(s.session_id.is_some());
    // assistant message is a synthetic one carrying the login error
    assert!(s.assistant_text.iter().any(|t| t.contains("Not logged in")));
    let Some(Event::Result {
        is_error,
        terminal_reason,
        ..
    }) = &s.result
    else {
        panic!()
    };
    assert!(*is_error);
    assert_eq!(terminal_reason.as_deref(), Some("api_error"));
    assert!(matches!(
        s.outcome(Some(1), "", false),
        Outcome::AuthRequired { .. }
    ));
}

#[test]
fn real_recorded_resume_notfound_and_compact_noop() {
    let s = Summary::default();
    assert_eq!(
        s.outcome(Some(1), &rec("real-resume-notfound.stderr.txt"), false),
        Outcome::SessionNotFound
    );
    let mut st = Summary::default();
    for l in rec("real-resume-notfound-stream.jsonl").lines() {
        st.feed(l);
    }
    assert_eq!(st.events, 1);
    assert_eq!(
        st.outcome(Some(1), &rec("real-resume-notfound.stderr.txt"), false),
        Outcome::SessionNotFound
    );
    // `-p /compact` with no conversation: exit 0, local_command=compact, empty result, num_turns 0 (observed)
    let mut s = Summary::default();
    s.feed(rec("real-compact-no-conversation.json").trim());
    let Some(Event::Result {
        local_command,
        is_error,
        ..
    }) = &s.result
    else {
        panic!()
    };
    assert_eq!(local_command.as_deref(), Some("compact"));
    assert!(!is_error);
    // json (non-stream) auth failure parses with the same classifier
    let mut j = Summary::default();
    j.feed(rec("real-unauth-json.json").trim());
    assert!(matches!(
        j.outcome(Some(1), "", false),
        Outcome::AuthRequired { .. }
    ));
}

// ---------- adapter behaviour on MOCK fixtures (PROVISIONAL: schema of these events not observed from real runs) ----------
#[test]
fn mock_stream_partials_unknown_and_result() {
    let (mut r, _i) = run_mock("mock-stream.jsonl", "0");
    r.pump(None, &mut |_| {});
    let (exit, err, s, intr) = r.finish();
    assert_eq!(s.partial_text, "Hello");
    assert_eq!(
        s.unknown_events, 1,
        "unknown event kept, counted, not fatal"
    );
    assert_eq!(s.bad_lines, 0);
    assert_eq!(
        s.outcome(exit, &err, intr),
        Outcome::Ok {
            text: "Hello".into()
        }
    );
}

#[test]
fn mock_resume_same_session_and_fork_differs() {
    let sid = "11111111-1111-4111-8111-111111111111";
    let spec = Spec {
        prompt: "x".into(),
        resume: Some(sid.into()),
        fork_session: false,
        session_id: None,
        partial: false,
        no_persistence: false,
    };
    assert!(spec.args().windows(2).any(|w| w == ["--resume", sid]));
    let s = summarize("mock-resume.jsonl");
    assert_eq!(s.session_id.as_deref(), Some(sid), "resume keeps id");
    assert!(
        s.assistant_text[0].contains("hello"),
        "prior context visible"
    );
    let f = summarize("mock-resume-fork.jsonl");
    assert_ne!(
        f.session_id.as_deref(),
        Some(sid),
        "--fork-session yields a new id"
    );
}

#[test]
fn mock_compact_boundary_detected() {
    let s = summarize("mock-compact.jsonl");
    assert!(s.compact_boundary);
    let Some(Event::Result { local_command, .. }) = &s.result else {
        panic!()
    };
    assert_eq!(local_command.as_deref(), Some("compact"));
}

#[test]
fn interrupt_stops_mock_within_budget_and_is_reported() {
    // long mock: 300 events, 100ms apart (30s). Interrupt after 3 events.
    let (mut r, _i) = run_mock("mock-long.jsonl", "0.1");
    r.pump(Some(3), &mut |_| {});
    let took = r.interrupt(Duration::from_secs(5));
    let (exit, err, s, intr) = r.finish();
    println!(
        "MOCK interrupt: events_before={} took={took:?} exit={exit:?}",
        s.events
    );
    assert!(took < Duration::from_secs(5));
    assert_eq!(s.outcome(exit, &err, intr), Outcome::Interrupted);
    assert!(s.events < 300);
}

// ---------- robustness ----------
#[test]
fn parser_is_total() {
    assert_eq!(
        parse_line("not json").unwrap_err(),
        ParseError::NotJson("expected ident at line 1 column 2".into())
    );
    assert_eq!(parse_line("[1,2]").unwrap_err(), ParseError::NotObject);
    assert_eq!(
        parse_line(&"a".repeat(MAX_LINE + 1)).unwrap_err(),
        ParseError::TooLong
    );
    assert!(matches!(
        parse_line(r#"{"type":"brand_new"}"#).unwrap(),
        Event::Unknown(_)
    ));
    assert!(matches!(parse_line("{}").unwrap(), Event::Unknown(_)));
    let mut s = Summary::default();
    s.feed("garbage");
    assert_eq!(s.bad_lines, 1);
    assert_eq!(
        s.outcome(Some(2), "boom", false),
        Outcome::Failed {
            exit: Some(2),
            stderr: "boom".into()
        }
    );
    assert_eq!(s.outcome(Some(0), "", false), Outcome::Truncated);
}

#[test]
fn adapter_flags_all_exist_in_pinned_help_and_env_is_scrubbed() {
    let help = std::fs::read_to_string(root().join("logs/help.txt")).unwrap();
    let spec = Spec {
        prompt: "p".into(),
        resume: Some("id".into()),
        fork_session: true,
        session_id: Some("u".into()),
        partial: true,
        no_persistence: true,
    };
    for a in spec.args().iter().filter(|a| a.starts_with('-')) {
        assert!(help.contains(a.as_str()), "flag {a} not in pinned --help");
    }
    let iso = Isolation::new("env");
    let mut c = std::process::Command::new("/usr/bin/env");
    iso.apply(&mut c);
    unsafe {
        std::env::set_var("ANTHROPIC_API_KEY", "sk-test-not-real");
    }
    let out = String::from_utf8(c.output().unwrap().stdout).unwrap();
    assert!(!out.contains("ANTHROPIC"), "ANTHROPIC_* leaked");
    assert!(!out.contains("sk-test"));
    assert!(out.contains(&format!("HOME={}", iso.root.join("home").display())));
    assert!(out.contains("CLAUDE_CONFIG_DIR="));
}

// ---------- REAL pinned binary, logged out, isolated (no account, cost 0) ----------
fn real_available() -> bool {
    Path::new(&real()).exists()
}

#[test]
fn real_cli_unauth_cases_through_adapter() {
    if !real_available() {
        println!("SKIPPED: pinned binary missing");
        return;
    }
    let iso = Isolation::new("real");
    // (a) metadata works without login
    let v = std::process::Command::new(real())
        .arg("--version")
        .env_clear()
        .env("HOME", iso.root.join("home"))
        .env("CLAUDE_CONFIG_DIR", iso.root.join("cfg"))
        .output()
        .unwrap();
    assert_eq!(v.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&v.stdout).starts_with("2.1.322"));
    // (b) operation needing account -> clear auth error, no hang
    let spec = Spec {
        prompt: "hello".into(),
        resume: None,
        fork_session: false,
        session_id: None,
        partial: false,
        no_persistence: true,
    };
    let mut r = Run::spawn(&real(), &spec.args(), &iso).unwrap();
    let t0 = std::time::Instant::now();
    r.pump(None, &mut |_| {});
    let (exit, err, s, intr) = r.finish();
    println!(
        "REAL unauth stream: exit={exit:?} secs={:?} events={} outcome={:?}",
        t0.elapsed(),
        s.events,
        s.outcome(exit, &err, intr)
    );
    assert_eq!(exit, Some(1));
    assert!(matches!(
        s.outcome(exit, &err, intr),
        Outcome::AuthRequired { .. }
    ));
    assert!(t0.elapsed() < Duration::from_secs(30));
    // resume of unknown session
    let spec = Spec {
        prompt: "again".into(),
        resume: Some("00000000-0000-4000-8000-000000000000".into()),
        fork_session: false,
        session_id: None,
        partial: false,
        no_persistence: false,
    };
    let mut r = Run::spawn(&real(), &spec.args(), &iso).unwrap();
    r.pump(None, &mut |_| {});
    let (exit, err, s, intr) = r.finish();
    assert_eq!(s.outcome(exit, &err, intr), Outcome::SessionNotFound);
}
