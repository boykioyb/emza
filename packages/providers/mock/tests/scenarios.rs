//! M2-T04 acceptance: each scenario is deterministic, offline, and gated to dev/test.
//! Engine tests run without processes; process tests drive the real binary over stdio.
// Test-only helpers below are not `#[test]` fns, so clippy.toml's allow-in-tests does not cover them.
#![allow(clippy::expect_used, clippy::panic)]

use emza_providers_mock::fixture::{self, Item};
use emza_providers_mock::{Engine, Scenario, channel_allows_mock};
use emza_sdk::{
    AttachmentInfo, Hello, HostCommand, ProviderEvent, Support, UsageSource, encode_bytes,
};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

fn start(run: &str) -> HostCommand {
    HostCommand::Start {
        run_id: run.to_owned(),
        text: "hi".to_owned(),
        attachments: Vec::new(),
        model: None,
        resume: None,
    }
}

/// Runs a scenario to quiescence on a fake clock, 10 ms ticks. Returns events and exit code.
fn run_fake(s: Scenario, interrupt_at: Option<u64>) -> (Vec<ProviderEvent>, Option<u8>) {
    let mut e = Engine::new(s);
    let mut events = Vec::new();
    let mut now = 0;
    let o = e.on_command(start("r1"), now);
    events.extend(o.events);
    while e.next_due().is_some() && now < 60_000 {
        now += 10;
        let mut o = e.poll(now);
        if interrupt_at == Some(now) {
            events.extend(o.events);
            o = e.on_command(
                HostCommand::Interrupt {
                    run_id: "r1".into(),
                },
                now,
            );
        }
        events.extend(o.events);
        if o.exit.is_some() {
            return (events, o.exit);
        }
    }
    (events, None)
}

fn terminal(events: &[ProviderEvent]) -> Vec<&ProviderEvent> {
    events
        .iter()
        .filter(|e| {
            matches!(
                e,
                ProviderEvent::Completed { .. }
                    | ProviderEvent::Failed { .. }
                    | ProviderEvent::Interrupted { .. }
            )
        })
        .collect()
}

fn text(events: &[ProviderEvent]) -> String {
    events
        .iter()
        .filter_map(|e| match e {
            ProviderEvent::Delta { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn every_scenario_is_deterministic() {
    for s in Scenario::ALL {
        assert_eq!(run_fake(s, None), run_fake(s, None), "{}", s.name());
    }
}

#[test]
fn usage_scenario_reports_provider_usage_and_completes() {
    let (ev, exit) = run_fake(Scenario::Usage, None);
    assert_eq!(exit, None);
    assert_eq!(text(&ev), "Hello");
    assert!(ev.iter().any(|e| matches!(e, ProviderEvent::ToolFinished { tool, duration_ms: Some(40), ok: true, .. } if tool == "Read")));
    assert!(ev.iter().any(|e| matches!(
        e,
        ProviderEvent::Usage {
            input: Some(12),
            output: Some(2),
            source: UsageSource::Provider,
            ..
        }
    )));
    assert!(matches!(
        terminal(&ev).as_slice(),
        [ProviderEvent::Completed { .. }]
    ));
}

#[test]
fn no_usage_scenario_has_no_usage_event_and_declares_unknown() {
    let (ev, _) = run_fake(Scenario::NoUsage, None);
    assert!(
        !ev.iter().any(|e| matches!(e, ProviderEvent::Usage { .. })),
        "must not invent usage"
    );
    assert!(matches!(
        terminal(&ev).as_slice(),
        [ProviderEvent::Completed { .. }]
    ));
    assert_eq!(Scenario::NoUsage.capabilities().usage, Support::Unknown);
}

#[test]
fn error_scenario_keeps_partial_text_then_fails_with_code() {
    let (ev, _) = run_fake(Scenario::Error, None);
    assert_eq!(text(&ev), "Hello");
    match terminal(&ev).as_slice() {
        [
            ProviderEvent::Failed {
                code,
                retryable: false,
                ..
            },
        ] => assert_eq!(code, "provider_quota"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn slow_scenario_first_delta_is_late_and_interrupt_stops_it() {
    let (ev, _) = run_fake(Scenario::Slow, Some(2_000));
    let first = ev.iter().find_map(|e| match e {
        ProviderEvent::Delta { at_ms, .. } => Some(*at_ms),
        _ => None,
    });
    assert_eq!(first, Some(1500));
    assert!(matches!(
        terminal(&ev).as_slice(),
        [ProviderEvent::Interrupted { at_ms: 2000, .. }]
    ));
    let n = text(&ev).len();
    assert!(n > 0 && n < 300, "partial text kept, run cut short: {n}");
    // Nothing after the interrupt ack.
    assert!(matches!(ev.last(), Some(ProviderEvent::Interrupted { .. })));
}

#[test]
fn disconnect_scenario_exits_without_terminal_event() {
    let (ev, exit) = run_fake(Scenario::Disconnect, None);
    assert_eq!(exit, Some(3));
    assert_eq!(text(&ev), "Hello");
    assert!(
        terminal(&ev).is_empty(),
        "a crash must not look like completion"
    );
}

#[test]
fn no_interrupt_scenario_declares_unsupported_and_keeps_running() {
    assert_eq!(
        Scenario::NoInterrupt.capabilities().interrupt,
        Support::Unsupported
    );
    let (ev, _) = run_fake(Scenario::NoInterrupt, Some(150));
    assert!(
        ev.iter()
            .any(|e| matches!(e, ProviderEvent::InterruptUnsupported { .. }))
    );
    assert!(
        !ev.iter()
            .any(|e| matches!(e, ProviderEvent::Interrupted { .. })),
        "must not fake an ack"
    );
    assert_eq!(text(&ev), "Xin chào");
    assert!(matches!(
        terminal(&ev).as_slice(),
        [ProviderEvent::Completed { .. }]
    ));
}

#[test]
fn interrupt_for_unknown_run_and_second_start_are_rejected() {
    let mut e = Engine::new(Scenario::Usage);
    e.on_command(start("r1"), 0);
    let o = e.on_command(start("r2"), 0);
    assert!(
        matches!(o.events.as_slice(), [ProviderEvent::Failed { code, .. }] if code == "E_BUSY")
    );
    let o = e.on_command(
        HostCommand::Interrupt {
            run_id: "nope".into(),
        },
        5,
    );
    assert!(
        matches!(o.events.as_slice(), [ProviderEvent::Failed { code, .. }] if code == "E_UNKNOWN_RUN")
    );
}

#[test]
fn fixtures_map_and_unknown_lines_are_skipped() {
    let p02 = fixture::from_claude_stream(fixture::P02_STREAM);
    assert_eq!(
        p02.items,
        vec![
            Item::Delta("Hel".into()),
            Item::Delta("lo".into()),
            Item::End { interrupted: false }
        ]
    );
    assert!(
        p02.skipped >= 3,
        "init, assistant and the unknown kind are skipped: {}",
        p02.skipped
    );
    assert_eq!(p02.invalid, 0);
    let long = fixture::from_claude_stream(fixture::P02_LONG);
    assert_eq!(
        long.items
            .iter()
            .filter(|i| matches!(i, Item::Delta(_)))
            .count(),
        300
    );
    let p03 = fixture::from_codex_jsonl(fixture::P03_STREAM_INTERRUPT);
    assert_eq!(p03.items.last(), Some(&Item::End { interrupted: true }));
    assert_eq!(
        fixture::from_claude_stream("not json\n{\"type\":\"zzz\"}").invalid,
        1
    );
}

#[test]
fn only_dev_and_test_channels_allow_the_mock() {
    assert!(channel_allows_mock(Some("dev")) && channel_allows_mock(Some("test")));
    for bad in [None, Some(""), Some("stable"), Some("release"), Some("DEV")] {
        assert!(!channel_allows_mock(bad), "{bad:?}");
    }
}

// ---- process level: real binary over stdio ----

const BIN: &str = env!("CARGO_BIN_EXE_emza-providers-mock");

fn spawn(args: &[&str], channel: Option<&str>) -> std::process::Child {
    let mut c = Command::new(BIN);
    c.args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_remove("EMZA_CHANNEL");
    if let Some(ch) = channel {
        c.env("EMZA_CHANNEL", ch);
    }
    c.spawn().expect("spawn mock")
}

fn lines_of(child: &mut std::process::Child) -> BufReader<std::process::ChildStdout> {
    BufReader::new(child.stdout.take().expect("stdout"))
}

fn send(child: &mut std::process::Child, cmd: &HostCommand) {
    let stdin = child.stdin.as_mut().expect("stdin");
    writeln!(stdin, "{}", serde_json::to_string(cmd).expect("encode")).expect("write");
    stdin.flush().expect("flush");
}

#[test]
fn binary_refuses_outside_dev_test_channel_with_78() {
    for ch in [None, Some("stable")] {
        let mut c = spawn(&[], ch);
        let st = c.wait().expect("wait");
        assert_eq!(st.code(), Some(78), "channel {ch:?}");
    }
}

#[test]
fn binary_rejects_bad_arguments_with_64() {
    for args in [
        &["--scenario", "nope"][..],
        &["--bogus"],
        &["--clock", "sundial"],
        &["--scenario"],
    ] {
        let mut c = spawn(args, Some("test"));
        assert_eq!(c.wait().expect("wait").code(), Some(64), "{args:?}");
    }
}

#[test]
fn binary_fake_clock_streams_usage_scenario_over_stdio() {
    let mut c = spawn(&["--scenario", "usage", "--clock", "fake"], Some("test"));
    let mut out = lines_of(&mut c);
    let mut first = String::new();
    out.read_line(&mut first).expect("hello line");
    let hello: Hello = serde_json::from_str(&first).expect("hello");
    assert_eq!(hello.provider, "mock");
    assert_eq!(hello.capabilities.resume, Support::Unknown);

    send(&mut c, &start("r1"));
    send(&mut c, &HostCommand::Tick { ms: 1_000 });
    send(&mut c, &HostCommand::Shutdown);
    let events: Vec<ProviderEvent> = out
        .lines()
        .map(|l| serde_json::from_str(&l.expect("line")).expect("event"))
        .collect();
    assert_eq!(c.wait().expect("wait").code(), Some(0));
    assert_eq!(text(&events), "Hello");
    assert!(matches!(
        events.first(),
        Some(ProviderEvent::Started { at_ms: 0, .. })
    ));
    assert!(matches!(
        events.last(),
        Some(ProviderEvent::Completed { .. })
    ));
}

#[test]
fn binary_disconnect_scenario_dies_with_exit_3_and_no_terminal_line() {
    let mut c = spawn(
        &["--scenario", "disconnect", "--clock", "fake"],
        Some("test"),
    );
    let out = lines_of(&mut c);
    send(&mut c, &start("r1"));
    send(&mut c, &HostCommand::Tick { ms: 1_000 });
    let events: Vec<ProviderEvent> = out
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str(&l.expect("line")).expect("event"))
        .collect();
    assert_eq!(c.wait().expect("wait").code(), Some(3));
    assert!(terminal(&events).is_empty());
    assert_eq!(text(&events), "Hello");
}

#[test]
fn binary_real_clock_interrupt_is_acked_quickly_and_text_stops() {
    let mut c = spawn(&["--scenario", "slow"], Some("dev"));
    let mut out = lines_of(&mut c);
    let mut l = String::new();
    out.read_line(&mut l).expect("hello");
    send(&mut c, &start("r1"));
    let mut started = String::new();
    out.read_line(&mut started).expect("started");
    assert!(started.contains(r#""type":"started""#), "{started}");
    send(
        &mut c,
        &HostCommand::Interrupt {
            run_id: "r1".into(),
        },
    );
    let t = std::time::Instant::now();
    let rest: Vec<ProviderEvent> = {
        let mut v = Vec::new();
        for line in (&mut out).lines() {
            let e: ProviderEvent = serde_json::from_str(&line.expect("line")).expect("event");
            let done = matches!(e, ProviderEvent::Interrupted { .. });
            v.push(e);
            if done {
                break;
            }
        }
        v
    };
    assert!(
        t.elapsed() < std::time::Duration::from_millis(1_000),
        "ack took {:?}",
        t.elapsed()
    );
    assert!(matches!(
        rest.last(),
        Some(ProviderEvent::Interrupted { .. })
    ));
    send(&mut c, &HostCommand::Shutdown);
    assert_eq!(c.wait().expect("wait").code(), Some(0));
}

// ---- demo (Lô 17.2) ----

/// Runs `turns` runs one after another on one engine (one provider process), fake clock.
fn run_turns(s: Scenario, turns: usize) -> Vec<Vec<ProviderEvent>> {
    let mut e = Engine::new(s);
    let mut now = 0;
    let mut all = Vec::new();
    for turn in 0..turns {
        let mut events = e.on_command(start(&format!("r{turn}")), now).events;
        while e.next_due().is_some() && now < 600_000 {
            now += 10;
            events.extend(e.poll(now).events);
        }
        all.push(events);
    }
    all
}

fn tools_of(events: &[ProviderEvent]) -> Vec<&str> {
    events
        .iter()
        .filter_map(|e| match e {
            ProviderEvent::ToolStarted { tool, .. } => Some(tool.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn demo_plays_three_different_turns_then_starts_over() {
    let turns = run_turns(Scenario::Demo, 4);
    let texts: Vec<String> = turns.iter().map(|t| text(t)).collect();
    assert_ne!(texts[0], texts[1]);
    assert_ne!(texts[1], texts[2]);
    assert_ne!(texts[0], texts[2]);
    assert_eq!(texts[3], texts[0], "the fourth turn is the first again");
    for (turn, events) in turns.iter().enumerate() {
        assert!(
            matches!(
                terminal(events).as_slice(),
                [ProviderEvent::Completed { .. }]
            ),
            "turn {turn} completes once"
        );
        assert!(
            events.iter().any(|e| matches!(
                e,
                ProviderEvent::Usage {
                    source: UsageSource::Provider,
                    ..
                }
            )),
            "turn {turn} reports usage"
        );
        assert!(!tools_of(events).is_empty(), "turn {turn} uses a tool");
    }
    // What the owner is meant to look at is in the stream itself, not only in the script.
    let all = texts.concat();
    for must in ["## ", "- ", "**", "`", "```rust", "1. "] {
        assert!(all.contains(must), "{must:?}");
    }
}

#[test]
fn demo_is_like_usage_for_capabilities_and_interrupts() {
    // The same but for attachments, which `demo` alone declares.
    let mut like_usage = Scenario::Demo.capabilities();
    like_usage.attachments = Scenario::Usage.capabilities().attachments;
    assert_eq!(like_usage, Scenario::Usage.capabilities());
    let (ev, _) = run_fake(Scenario::Demo, Some(300));
    assert!(matches!(
        terminal(&ev).as_slice(),
        [ProviderEvent::Interrupted { at_ms: 300, .. }]
    ));
    assert!(!text(&ev).is_empty(), "partial text kept");
}

/// What a run says, without when or under which run id: the part a scenario must repeat.
fn shape(events: &[ProviderEvent]) -> Vec<String> {
    events
        .iter()
        .map(|e| match e {
            ProviderEvent::Delta { text, .. } => format!("delta {text:?}"),
            ProviderEvent::ToolStarted { tool, .. } => format!("tool+ {tool}"),
            ProviderEvent::ToolFinished { tool, ok, .. } => format!("tool- {tool} {ok}"),
            ProviderEvent::Usage { input, output, .. } => format!("usage {input:?} {output:?}"),
            ProviderEvent::Failed { code, .. } => format!("failed {code}"),
            ProviderEvent::Started { .. } => "started".to_owned(),
            ProviderEvent::Completed { .. } => "completed".to_owned(),
            other => format!("{other:?}")
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_owned(),
        })
        .collect()
}

#[test]
fn the_other_scenarios_play_the_same_script_every_time() {
    // `demo` varies by turn and `resume` intentionally requires the handle of the prior turn;
    // nothing else may vary: the turn counter must not leak into it.
    for s in Scenario::ALL {
        if matches!(s, Scenario::Demo | Scenario::Disconnect | Scenario::Resume) {
            continue; // `disconnect` exits the process after its first run
        }
        let turns = run_turns(s, 3);
        let first = shape(&turns[0]);
        assert!(first.len() >= 3, "{} plays something", s.name());
        assert_eq!(first, shape(&turns[1]), "{} turn 2", s.name());
        assert_eq!(first, shape(&turns[2]), "{} turn 3", s.name());
    }
}

#[test]
fn binary_demo_streams_over_stdio_and_the_name_is_listed() {
    let mut c = spawn(&["--scenario", "demo", "--clock", "fake"], Some("test"));
    let mut out = lines_of(&mut c);
    let mut first = String::new();
    out.read_line(&mut first).expect("hello line");
    let hello: Hello = serde_json::from_str(&first).expect("hello");
    assert_eq!(hello.capabilities.usage, Support::Supported);
    send(&mut c, &start("r1"));
    send(&mut c, &HostCommand::Tick { ms: 10_000 });
    send(&mut c, &HostCommand::Shutdown);
    let events: Vec<ProviderEvent> = out
        .lines()
        .map(|l| serde_json::from_str(&l.expect("line")).expect("event"))
        .collect();
    assert_eq!(c.wait().expect("wait").code(), Some(0));
    assert!(text(&events).contains("## "), "{}", text(&events));
    assert!(matches!(
        events.last(),
        Some(ProviderEvent::Completed { .. })
    ));
    // A wrong name lists `demo` among the valid ones.
    let mut bad = spawn(&["--scenario", "nope"], Some("test"));
    let mut stderr = String::new();
    std::io::Read::read_to_string(&mut bad.stderr.take().expect("stderr"), &mut stderr)
        .expect("read");
    assert_eq!(bad.wait().expect("wait").code(), Some(64));
    assert!(stderr.contains("demo"), "{stderr}");
}

// ---- attachments (contract 12): the mock reads the bytes it is offered ----

fn info(id: &str, name: &str, bytes: &[u8]) -> AttachmentInfo {
    AttachmentInfo {
        attachment_id: id.to_owned(),
        name: name.to_owned(),
        size: bytes.len() as u64,
        media_type: None,
        sha256: emza_protocol::sha256_hex(bytes),
    }
}

/// Plays a run with attachments the way the host does: every `read_attachment` of the provider is
/// answered from `files` (what the host would read from the blob store), until the run ends.
fn run_with_files(
    s: Scenario,
    files: &[(AttachmentInfo, Vec<u8>)],
    interrupt_after_reads: Option<usize>,
) -> Vec<ProviderEvent> {
    let mut e = Engine::new(s);
    let mut events = Vec::new();
    let mut now = 0;
    let mut queue: Vec<ProviderEvent> = e
        .on_command(
            HostCommand::Start {
                run_id: "r1".into(),
                text: "xem".into(),
                attachments: files.iter().map(|(info, _)| info.clone()).collect(),
                model: None,
                resume: None,
            },
            now,
        )
        .events;
    let mut reads = 0;
    let mut guard = 0;
    loop {
        guard += 1;
        assert!(guard < 10_000, "the run never ended");
        let mut next = Vec::new();
        for event in queue.drain(..) {
            if let ProviderEvent::ReadAttachment {
                attachment_id,
                offset,
                len,
                ..
            } = &event
            {
                reads += 1;
                // A file with no bytes but a declared size is one the host cannot read.
                let answer = match files.iter().find(|(i, b)| {
                    &i.attachment_id == attachment_id && !(b.is_empty() && i.size > 0)
                }) {
                    Some((_, bytes)) => {
                        let from = (*offset as usize).min(bytes.len());
                        let to = (from + *len as usize).min(bytes.len());
                        HostCommand::AttachmentData {
                            run_id: "r1".into(),
                            attachment_id: attachment_id.clone(),
                            offset: *offset,
                            data: encode_bytes(&bytes[from..to]),
                        }
                    }
                    None => HostCommand::AttachmentUnavailable {
                        run_id: "r1".into(),
                        attachment_id: attachment_id.clone(),
                    },
                };
                if interrupt_after_reads == Some(reads) {
                    next.extend(
                        e.on_command(
                            HostCommand::Interrupt {
                                run_id: "r1".into(),
                            },
                            now,
                        )
                        .events,
                    );
                } else {
                    next.extend(e.on_command(answer, now).events);
                }
            }
            events.push(event);
        }
        queue = next;
        if queue.is_empty() {
            if e.next_due().is_none() {
                return events;
            }
            now += 10;
            queue = e.poll(now).events;
        }
    }
}

#[test]
fn a_run_with_files_reads_them_in_chunks_then_says_what_it_read_and_plays_the_scenario() {
    let small = b"hello".to_vec();
    let big: Vec<u8> = (0..70_000u32).map(|n| (n % 253) as u8).collect();
    let files = vec![
        (info("a-1", "báo cáo.txt", &small), small.clone()),
        (info("a-2", "ảnh.bin", &big), big.clone()),
    ];
    let events = run_with_files(Scenario::Usage, &files, None);
    // One Started, first of all; no second one when the scenario plays afterwards.
    let started = events
        .iter()
        .filter(|e| matches!(e, ProviderEvent::Started { .. }))
        .count();
    assert_eq!(started, 1);
    assert!(matches!(
        events.first(),
        Some(ProviderEvent::Started { .. })
    ));
    // The big file is read in 32 KiB chunks: 3 chunks, and one empty read for the end.
    let reads: Vec<(String, u64)> = events
        .iter()
        .filter_map(|e| match e {
            ProviderEvent::ReadAttachment {
                attachment_id,
                offset,
                len,
                ..
            } => {
                assert_eq!(*len, 32_768);
                Some((attachment_id.clone(), *offset))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        reads,
        vec![
            ("a-1".to_owned(), 0),
            ("a-1".to_owned(), 5),
            ("a-2".to_owned(), 0),
            ("a-2".to_owned(), 32_768),
            ("a-2".to_owned(), 65_536),
            ("a-2".to_owned(), 70_000),
        ]
    );
    let said = text(&events);
    let sha8 = |bytes: &[u8]| emza_protocol::sha256_hex(bytes)[..8].to_owned();
    assert!(said.starts_with("Đã nhận 2 tệp:\n"), "{said}");
    assert!(
        said.contains(&format!("- báo cáo.txt: 5 byte, sha256 {}", sha8(&small))),
        "{said}"
    );
    assert!(
        said.contains(&format!("- ảnh.bin: 70000 byte, sha256 {}", sha8(&big))),
        "{said}"
    );
    assert!(!said.contains("KHÔNG"), "{said}");
    // The scenario still plays after it: its text, its tool, its usage, one completion.
    assert!(said.ends_with("Hello"), "{said}");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, ProviderEvent::ToolStarted { .. }))
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, ProviderEvent::Usage { .. }))
    );
    assert!(matches!(
        terminal(&events).as_slice(),
        [ProviderEvent::Completed { .. }]
    ));
}

#[test]
fn a_file_that_is_not_what_the_message_said_is_reported_as_such_and_an_unreadable_one_too() {
    let real = b"hello".to_vec();
    let lie = AttachmentInfo {
        sha256: emza_protocol::sha256_hex(b"something else"),
        ..info("a-1", "sai.txt", &real)
    };
    let files = vec![
        (lie, real),
        // In the message, but nothing the host can read.
        (info("a-2", "mất.txt", b"x"), Vec::new()),
    ];
    let events = run_with_files(Scenario::Usage, &files, None);
    let said = text(&events);
    assert!(said.contains("- sai.txt: 5 byte"), "{said}");
    assert!(said.contains("(KHÔNG khớp với khai báo)"), "{said}");
    assert!(said.contains("- mất.txt: không đọc được"), "{said}");
    assert!(matches!(
        terminal(&events).as_slice(),
        [ProviderEvent::Completed { .. }]
    ));
}

#[test]
fn a_run_without_files_is_exactly_what_it_was_and_demo_alone_says_it_reads_them() {
    let plain = run_fake(Scenario::Usage, None).0;
    assert!(
        !plain
            .iter()
            .any(|e| matches!(e, ProviderEvent::ReadAttachment { .. }))
    );
    assert_eq!(
        text(&plain),
        "Hello",
        "no introduction when there are no files"
    );
    assert_eq!(
        Scenario::Demo.capabilities().attachments,
        Support::Supported
    );
    for s in Scenario::ALL {
        if s != Scenario::Demo {
            assert_eq!(
                s.capabilities().attachments,
                Support::Unknown,
                "{}",
                s.name()
            );
        }
    }
}

#[test]
fn an_interrupt_while_the_files_are_being_read_ends_the_run_as_interrupted() {
    let big: Vec<u8> = vec![7u8; 100_000];
    let files = vec![(info("a-1", "lớn.bin", &big), big)];
    let events = run_with_files(Scenario::Usage, &files, Some(2));
    assert!(matches!(
        terminal(&events).as_slice(),
        [ProviderEvent::Interrupted { .. }]
    ));
    assert!(!text(&events).contains("Đã nhận"), "nothing was claimed");
}

#[test]
fn an_answer_to_nothing_asked_for_is_ignored() {
    let mut e = Engine::new(Scenario::Usage);
    let bytes = b"hello".to_vec();
    let started = e.on_command(
        HostCommand::Start {
            run_id: "r1".into(),
            text: "x".into(),
            attachments: vec![info("a-1", "f", &bytes)],
            model: None,
            resume: None,
        },
        0,
    );
    assert!(
        started
            .events
            .iter()
            .any(|ev| matches!(ev, ProviderEvent::ReadAttachment { .. }))
    );
    for wrong in [
        HostCommand::AttachmentData {
            run_id: "r1".into(),
            attachment_id: "a-other".into(),
            offset: 0,
            data: encode_bytes(&bytes),
        },
        HostCommand::AttachmentData {
            run_id: "r1".into(),
            attachment_id: "a-1".into(),
            offset: 99,
            data: encode_bytes(&bytes),
        },
        HostCommand::AttachmentData {
            run_id: "other".into(),
            attachment_id: "a-1".into(),
            offset: 0,
            data: encode_bytes(&bytes),
        },
        HostCommand::AttachmentUnavailable {
            run_id: "r1".into(),
            attachment_id: "a-other".into(),
        },
    ] {
        assert_eq!(e.on_command(wrong, 1), Default::default(), "ignored");
    }
}

#[test]
fn binary_reads_the_files_of_a_message_over_stdio() {
    let mut c = spawn(&["--scenario", "usage", "--clock", "fake"], Some("test"));
    let mut out = lines_of(&mut c);
    let mut first = String::new();
    out.read_line(&mut first).expect("hello line");
    let bytes = b"hello".to_vec();
    send(
        &mut c,
        &HostCommand::Start {
            run_id: "r1".into(),
            text: "xem".into(),
            attachments: vec![info("a-1", "báo cáo.txt", &bytes)],
            model: None,
            resume: None,
        },
    );
    // The provider asks; the test answers like the host would; then time moves.
    let mut line = String::new();
    out.read_line(&mut line).expect("started");
    assert!(line.contains(r#""type":"started""#), "{line}");
    for expect_offset in [0u64, 5] {
        line.clear();
        out.read_line(&mut line).expect("read request");
        let event: ProviderEvent = serde_json::from_str(&line).expect("event");
        let ProviderEvent::ReadAttachment {
            offset,
            attachment_id,
            ..
        } = event
        else {
            panic!("a read request expected, got {line}");
        };
        assert_eq!(offset, expect_offset);
        let data = if offset == 0 {
            encode_bytes(&bytes)
        } else {
            String::new()
        };
        send(
            &mut c,
            &HostCommand::AttachmentData {
                run_id: "r1".into(),
                attachment_id,
                offset,
                data,
            },
        );
    }
    send(&mut c, &HostCommand::Tick { ms: 1_000 });
    send(&mut c, &HostCommand::Shutdown);
    let events: Vec<ProviderEvent> = out
        .lines()
        .map(|l| serde_json::from_str(&l.expect("line")).expect("event"))
        .collect();
    assert_eq!(c.wait().expect("wait").code(), Some(0));
    assert!(
        text(&events).starts_with("Đã nhận 1 tệp:\n- báo cáo.txt: 5 byte, sha256 2cf24dba"),
        "{}",
        text(&events)
    );
    assert!(matches!(
        events.last(),
        Some(ProviderEvent::Completed { .. })
    ));
}

#[test]
fn the_mock_says_unsupported_for_account_and_models_and_refuses_model_and_resume() {
    let mut e = Engine::new(Scenario::Usage);
    let account = e.on_command(
        HostCommand::ReadAccount {
            request_id: "q-1".into(),
        },
        0,
    );
    assert!(matches!(
        account.events.as_slice(),
        [ProviderEvent::AccountStatus {
            support: Support::Unsupported,
            login: emza_sdk::LoginState::Unknown,
            error: None,
            ..
        }]
    ));
    let models = e.on_command(
        HostCommand::ListModels {
            request_id: "q-2".into(),
        },
        0,
    );
    assert!(matches!(
        models.events.as_slice(),
        [ProviderEvent::ModelList { support: Support::Unsupported, models, .. }] if models.is_empty()
    ));
    for (model, resume) in [(Some("m"), None), (None, Some("s")), (Some("m"), Some("s"))] {
        let refused = e.on_command(
            HostCommand::Start {
                run_id: "r".into(),
                text: "hi".into(),
                attachments: Vec::new(),
                model: model.map(Into::into),
                resume: resume.map(Into::into),
            },
            0,
        );
        assert!(
            matches!(refused.events.as_slice(), [ProviderEvent::Failed { code, .. }] if code == "E_OPTIONS_UNSUPPORTED"),
            "{:?}",
            refused.events
        );
        assert_eq!(e.next_due(), None, "a refused start must not begin a run");
    }
}
