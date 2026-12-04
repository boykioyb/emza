//! The adapter against replayed fixtures (PROVISIONAL-mock: schema-valid, never from a real run
//! of `thread/*` or `turn/*`) and against hand-fed lines for the orderings a script cannot show.
// Test-only helpers below are not `#[test]` fns, so clippy.toml's allow-in-tests does not cover them.
#![allow(clippy::expect_used, clippy::panic)]

mod common;

use common::Fake;
use emza_providers_codex::adapter::{Action, Adapter, REQUEST_TIMEOUT_MS};
use emza_sdk::{
    HostCommand, LoginState, ModelInfo, ProviderErrorKind, ProviderEvent, Support, UsageSource,
};
use serde_json::{Value, json};

fn start(run_id: &str) -> HostCommand {
    HostCommand::Start {
        run_id: run_id.to_owned(),
        text: "hi".to_owned(),
        attachments: Vec::new(),
        model: None,
        resume: None,
    }
}

fn failed_kind(event: &ProviderEvent) -> Option<ProviderErrorKind> {
    match event {
        ProviderEvent::Failed { kind, .. } => *kind,
        _ => None,
    }
}

// ---- account, models, capabilities -------------------------------------------------------

#[test]
fn logged_out_account_is_read_from_the_p03_reply() {
    let mut fake = Fake::new("account-logged-out");
    let flags = fake
        .adapter
        .provider_flags()
        .expect("capabilities were read");
    assert!(flags.image_generation && flags.web_search);
    fake.command(HostCommand::ReadAccount {
        request_id: "q1".into(),
    });
    let events = fake.take_events();
    assert_eq!(events.len(), 1);
    match &events[0] {
        ProviderEvent::AccountStatus {
            request_id,
            support,
            login,
            error,
            ..
        } => {
            assert_eq!(request_id, "q1");
            assert_eq!(*support, Support::Supported);
            assert_eq!(*login, LoginState::LoggedOut);
            assert_eq!(*error, None);
        }
        other => panic!("{other:?}"),
    }
    assert!(fake.finished());
}

#[test]
fn logged_in_account_also_reads_the_first_quota_group_and_nothing_else() {
    let mut fake = Fake::new("account-logged-in");
    fake.command(HostCommand::ReadAccount {
        request_id: "q1".into(),
    });
    assert!(matches!(
        fake.take_events()[0],
        ProviderEvent::AccountStatus {
            login: LoginState::LoggedIn,
            ..
        }
    ));
    let quota = fake.adapter.quota().expect("quota read");
    let primary = quota.primary.expect("primary window");
    assert_eq!(primary.used_percent, Some(12));
    assert_eq!(primary.window_mins, Some(300));
    assert_eq!(quota.secondary, None);
    let methods: Vec<&str> = fake
        .sent
        .iter()
        .filter_map(|m| m["method"].as_str())
        .collect();
    assert_eq!(
        methods,
        [
            "initialize",
            "initialized",
            "modelProvider/capabilities/read",
            "account/read",
            "account/rateLimits/read"
        ]
    );
    assert!(fake.finished());
}

#[test]
fn models_are_paged_filtered_and_labelled_entitlement_unknown() {
    let mut fake = Fake::new("models");
    fake.command(HostCommand::ListModels {
        request_id: "q2".into(),
    });
    let events = fake.take_events();
    assert_eq!(events.len(), 1);
    let ProviderEvent::ModelList {
        support,
        source,
        fetched_at_ms,
        models,
        error,
        ..
    } = &events[0]
    else {
        panic!("{:?}", events[0]);
    };
    assert_eq!(*support, Support::Supported);
    assert!(source.is_some());
    assert!(fetched_at_ms.is_some());
    assert_eq!(*error, None);
    let ids: Vec<&str> = models.iter().map(|m| m.id.as_str()).collect();
    // `fixture-model-2` is hidden and left out.
    assert_eq!(ids, ["fixture-model-1", "fixture-model-3"]);
    for ModelInfo {
        entitlement,
        cost_note,
        label,
        ..
    } in models
    {
        assert_eq!(entitlement.as_deref(), Some("unknown"));
        assert_eq!(*cost_note, None);
        assert!(label.is_some());
    }
    // The second page was asked for with the cursor of the first.
    let second = fake
        .sent
        .iter()
        .filter(|m| m["method"] == "model/list")
        .nth(1)
        .expect("second page request");
    assert_eq!(second["params"]["cursor"], "page-2");
    assert!(fake.finished());
}

// ---- runs ---------------------------------------------------------------------------------

#[test]
fn an_auth_error_on_start_is_a_typed_auth_required_with_a_fixed_sentence() {
    let mut fake = Fake::new("start-auth-error");
    fake.command(start("r1"));
    let events = fake.take_events();
    assert_eq!(events.len(), 1);
    let ProviderEvent::Failed {
        code,
        message,
        retryable,
        kind,
        ..
    } = &events[0]
    else {
        panic!("{:?}", events[0]);
    };
    assert_eq!(code, "auth_required");
    assert_eq!(message, ProviderErrorKind::AuthRequired.message());
    assert!(!retryable);
    assert_eq!(*kind, Some(ProviderErrorKind::AuthRequired));
    assert!(fake.finished());
}

#[test]
fn a_streamed_turn_maps_to_sdk_events_and_unknown_things_are_counted_not_fatal() {
    let mut fake = Fake::new("stream-complete");
    fake.command(start("r1"));
    let events = fake.take_events();
    let shape: Vec<String> = events
        .iter()
        .map(|e| match e {
            ProviderEvent::SessionBound { native_session, .. } => format!("bound:{native_session}"),
            ProviderEvent::Started { .. } => "started".into(),
            ProviderEvent::Delta { text, .. } => format!("delta:{text}"),
            ProviderEvent::Usage {
                input,
                output,
                source,
                ..
            } => format!("usage:{input:?}:{output:?}:{source:?}"),
            ProviderEvent::Completed { .. } => "completed".into(),
            other => format!("other:{other:?}"),
        })
        .collect();
    assert_eq!(
        shape,
        [
            "bound:thread-fixture",
            "started",
            "delta:Xin ",
            "delta:chào",
            "usage:Some(120):Some(45):Provider",
            "completed"
        ]
    );
    let stats = fake.adapter.stats();
    assert_eq!(stats.bad_lines, 1);
    assert_eq!(stats.unhandled.len(), 2);
    assert_eq!(stats.unhandled["future/not-in-schema"], 1);
    assert_eq!(fake.diags.len(), 1);
    let turn_start = fake
        .sent
        .iter()
        .find(|m| m["method"] == "turn/start")
        .expect("turn/start");
    assert_eq!(turn_start["params"]["input"][0]["text"], "hi");
    assert_eq!(turn_start["params"]["threadId"], "thread-fixture");
    assert!(fake.finished());
}

#[test]
fn an_interrupt_names_the_thread_and_the_turn_and_ends_in_interrupted() {
    let mut fake = Fake::new("stream-interrupt");
    fake.command(start("r1"));
    fake.take_events();
    fake.command(HostCommand::Interrupt {
        run_id: "r1".into(),
    });
    let sent = fake
        .sent
        .iter()
        .find(|m| m["method"] == "turn/interrupt")
        .expect("interrupt sent");
    assert_eq!(
        sent["params"],
        json!({"threadId": "thread-fixture", "turnId": "turn-fixture"})
    );
    let events = fake.take_events();
    assert!(matches!(
        events.last(),
        Some(ProviderEvent::Interrupted { .. })
    ));
    assert!(fake.finished());
}

#[test]
fn resume_uses_the_given_thread_and_reports_it_back_and_usage_without_a_baseline_is_none() {
    let mut fake = Fake::new("resume");
    fake.command(HostCommand::Start {
        run_id: "r1".into(),
        text: "hi".into(),
        attachments: Vec::new(),
        model: Some("fixture-model".into()),
        resume: Some("thread-old".into()),
    });
    let events = fake.take_events();
    assert!(matches!(
        &events[0],
        ProviderEvent::SessionBound { native_session, .. } if native_session == "thread-old"
    ));
    let resume = fake
        .sent
        .iter()
        .find(|m| m["method"] == "thread/resume")
        .expect("resume");
    assert_eq!(resume["params"]["threadId"], "thread-old");
    assert_eq!(resume["params"]["model"], "fixture-model");
    // A thread this process never saw: nothing to subtract, so the numbers are absent, not 0.
    assert!(events.iter().any(|e| matches!(
        e,
        ProviderEvent::Usage {
            input: None,
            output: None,
            source: UsageSource::Unknown,
            ..
        }
    )));
    assert!(matches!(
        events.last(),
        Some(ProviderEvent::Completed { .. })
    ));
    assert!(fake.finished());
}

#[test]
fn a_resume_the_cli_cannot_find_is_session_not_found() {
    let mut fake = Fake::new("resume-not-found");
    fake.command(HostCommand::Start {
        run_id: "r1".into(),
        text: "hi".into(),
        attachments: Vec::new(),
        model: None,
        resume: Some("thread-gone".into()),
    });
    let events = fake.take_events();
    assert_eq!(events.len(), 1);
    assert_eq!(
        failed_kind(&events[0]),
        Some(ProviderErrorKind::SessionNotFound)
    );
}

#[test]
fn a_failed_turn_keeps_its_kind_and_none_of_the_cli_text() {
    let mut fake = Fake::new("turn-failed");
    fake.command(start("r1"));
    let events = fake.take_events();
    let last = events.last().expect("events");
    assert_eq!(failed_kind(last), Some(ProviderErrorKind::RateLimited));
    let all = serde_json::to_string(&events).expect("encode");
    assert!(!all.contains("SECRET-FIXTURE-TEXT"), "{all}");
}

#[test]
fn every_request_of_the_cli_is_declined_and_nothing_is_approved() {
    let mut fake = Fake::new("server-requests");
    fake.command(start("r1"));
    let events = fake.take_events();
    assert!(matches!(
        events.last(),
        Some(ProviderEvent::Completed { .. })
    ));
    assert_eq!(fake.adapter.stats().declined_server_requests, 5);
    let replies: Vec<&Value> = fake
        .sent
        .iter()
        .filter(|m| m.get("method").is_none())
        .collect();
    assert_eq!(replies.len(), 5);
    let by_id = |id: Value| {
        replies
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("no reply for {id}"))
    };
    assert_eq!(
        by_id(json!("srv-1"))["result"],
        json!({"decision": "decline"})
    );
    assert_eq!(by_id(json!(7))["result"], json!({"decision": "decline"}));
    assert_eq!(
        by_id(json!("srv-5"))["result"],
        json!({"action": "decline"})
    );
    // Token refresh and tool calls get an error: no token leaves, no tool runs.
    assert_eq!(by_id(json!("srv-3"))["error"]["code"], -32601);
    assert_eq!(by_id(json!("srv-4"))["error"]["code"], -32601);
    let text = serde_json::to_string(&replies).expect("encode");
    for word in ["accept", "approved", "accessToken"] {
        assert!(!text.contains(word), "{word}");
    }
    assert!(fake.finished());
}

// ---- orderings and edges, fed by hand -----------------------------------------------------

/// An adapter past the handshake, with the ids of the next requests known: initialize 1,
/// capabilities 2, so the next request is 3.
struct Manual {
    adapter: Adapter,
    now: u64,
    events: Vec<ProviderEvent>,
    sent: Vec<Value>,
}

impl Manual {
    fn new() -> Self {
        let (adapter, first) = Adapter::start(0);
        let mut m = Manual {
            adapter,
            now: 0,
            events: Vec::new(),
            sent: Vec::new(),
        };
        m.take(first);
        m.line(r#"{"id":1,"result":{"codexHome":"x","platformFamily":"unix","platformOs":"macos","userAgent":"u"}}"#);
        m.line(r#"{"id":2,"result":{"imageGeneration":false,"webSearch":false}}"#);
        m.events.clear();
        m.sent.clear();
        m
    }

    fn take(&mut self, actions: Vec<Action>) {
        for action in actions {
            match action {
                Action::Emit(e) => self.events.push(e),
                Action::Send(l) => self
                    .sent
                    .push(serde_json::from_str(l.as_str()).expect("json")),
                Action::Diag(_) | Action::CloseCodex => {}
            }
        }
    }

    fn line(&mut self, line: &str) {
        self.now += 10;
        let actions = self.adapter.on_line(line, self.now);
        self.take(actions);
    }

    fn command(&mut self, command: HostCommand) {
        self.now += 10;
        let actions = self.adapter.on_command(command, self.now);
        self.take(actions);
    }

    fn thread_reply(&mut self, id: u64, thread: &str) {
        self.line(&json!({"id": id, "result": {"thread": {"id": thread}}}).to_string());
    }

    fn methods(&self) -> Vec<&str> {
        self.sent
            .iter()
            .filter_map(|m| m["method"].as_str())
            .collect()
    }
}

#[test]
fn the_run_stays_in_progress_after_the_interrupt_reply_until_the_terminal_notification() {
    let mut m = Manual::new();
    m.command(start("r1"));
    m.thread_reply(3, "t1");
    m.line(r#"{"id":4,"result":{"turn":{"id":"u1","items":[],"status":"inProgress"}}}"#);
    m.events.clear();
    m.command(HostCommand::Interrupt {
        run_id: "r1".into(),
    });
    assert_eq!(m.methods().last(), Some(&"turn/interrupt"));
    // The CLI acknowledges the request: that is not the end of the turn.
    m.line(r#"{"id":5,"result":{}}"#);
    assert!(m.events.is_empty(), "{:?}", m.events);
    // More output can still arrive and is still delivered.
    m.line(r#"{"method":"item/agentMessage/delta","params":{"threadId":"t1","turnId":"u1","itemId":"i","delta":"late"}}"#);
    assert!(matches!(m.events.last(), Some(ProviderEvent::Delta { .. })));
    m.line(r#"{"method":"turn/completed","params":{"threadId":"t1","turn":{"id":"u1","items":[],"status":"interrupted"}}}"#);
    assert!(matches!(
        m.events.last(),
        Some(ProviderEvent::Interrupted { .. })
    ));
}

#[test]
fn an_interrupt_asked_before_the_turn_id_is_known_goes_out_when_it_is() {
    let mut m = Manual::new();
    m.command(start("r1"));
    m.thread_reply(3, "t1");
    m.sent.clear();
    m.command(HostCommand::Interrupt {
        run_id: "r1".into(),
    });
    assert!(m.sent.is_empty(), "no turn id yet: {:?}", m.sent);
    m.line(r#"{"id":4,"result":{"turn":{"id":"u1","items":[],"status":"inProgress"}}}"#);
    assert_eq!(m.methods(), ["turn/interrupt"]);
    assert_eq!(
        m.sent[0]["params"],
        json!({"threadId": "t1", "turnId": "u1"})
    );
}

#[test]
fn a_refused_interrupt_is_interrupt_unsupported_and_the_run_goes_on() {
    let mut m = Manual::new();
    m.command(start("r1"));
    m.thread_reply(3, "t1");
    m.line(r#"{"id":4,"result":{"turn":{"id":"u1","items":[],"status":"inProgress"}}}"#);
    m.command(HostCommand::Interrupt {
        run_id: "r1".into(),
    });
    m.events.clear();
    m.line(r#"{"id":5,"error":{"code":-32603,"message":"no"}}"#);
    assert!(matches!(
        m.events.as_slice(),
        [ProviderEvent::InterruptUnsupported { .. }]
    ));
    m.line(r#"{"method":"turn/completed","params":{"threadId":"t1","turn":{"id":"u1","items":[],"status":"completed"}}}"#);
    assert!(matches!(
        m.events.last(),
        Some(ProviderEvent::Completed { .. })
    ));
}

#[test]
fn a_turn_nobody_interrupted_that_ends_interrupted_is_a_failure_not_an_interrupt() {
    let mut m = Manual::new();
    m.command(start("r1"));
    m.thread_reply(3, "t1");
    m.line(r#"{"id":4,"result":{"turn":{"id":"u1","items":[],"status":"inProgress"}}}"#);
    m.events.clear();
    m.line(r#"{"method":"turn/completed","params":{"threadId":"t1","turn":{"id":"u1","items":[],"status":"interrupted"}}}"#);
    assert_eq!(
        failed_kind(m.events.last().expect("event")),
        Some(ProviderErrorKind::Unknown)
    );
}

#[test]
fn notifications_of_another_turn_or_thread_do_not_reach_the_run() {
    let mut m = Manual::new();
    m.command(start("r1"));
    m.thread_reply(3, "t1");
    m.line(r#"{"id":4,"result":{"turn":{"id":"u1","items":[],"status":"inProgress"}}}"#);
    m.events.clear();
    m.line(r#"{"method":"item/agentMessage/delta","params":{"threadId":"t1","turnId":"other","itemId":"i","delta":"x"}}"#);
    m.line(r#"{"method":"item/agentMessage/delta","params":{"threadId":"other","turnId":"u1","itemId":"i","delta":"x"}}"#);
    m.line(r#"{"method":"turn/completed","params":{"threadId":"t1","turn":{"id":"other","items":[],"status":"completed"}}}"#);
    assert!(m.events.is_empty(), "{:?}", m.events);
    assert_eq!(m.adapter.stats().other_run, 3);
}

#[test]
fn usage_is_the_difference_to_the_thread_total_this_process_knew() {
    let mut m = Manual::new();
    m.command(start("r1"));
    m.thread_reply(3, "t1");
    m.line(r#"{"id":4,"result":{"turn":{"id":"u1","items":[],"status":"inProgress"}}}"#);
    let usage = |turn: &str, i: u64, o: u64| {
        json!({"method": "thread/tokenUsage/updated", "params": {
            "threadId": "t1", "turnId": turn,
            "tokenUsage": {"total": {"inputTokens": i, "outputTokens": o, "cachedInputTokens": 0,
                                      "reasoningOutputTokens": 0, "totalTokens": i + o},
                           "last": {"inputTokens": 1, "outputTokens": 1, "cachedInputTokens": 0,
                                    "reasoningOutputTokens": 0, "totalTokens": 2}}}})
        .to_string()
    };
    let done = |turn: &str| {
        json!({"method": "turn/completed", "params": {"threadId": "t1",
            "turn": {"id": turn, "items": [], "status": "completed"}}})
        .to_string()
    };
    m.line(&usage("u1", 100, 40));
    m.line(&done("u1"));
    assert!(m.events.iter().any(|e| matches!(
        e,
        ProviderEvent::Usage {
            input: Some(100),
            output: Some(40),
            source: UsageSource::Provider,
            ..
        }
    )));
    // A second run on the same thread: the total grows by 30 and 5.
    m.events.clear();
    m.command(HostCommand::Start {
        run_id: "r2".into(),
        text: "again".into(),
        attachments: Vec::new(),
        model: None,
        resume: Some("t1".into()),
    });
    m.thread_reply(5, "t1");
    m.line(r#"{"id":6,"result":{"turn":{"id":"u2","items":[],"status":"inProgress"}}}"#);
    m.line(&usage("u2", 130, 45));
    m.line(&done("u2"));
    assert!(m.events.iter().any(|e| matches!(
        e,
        ProviderEvent::Usage {
            input: Some(30),
            output: Some(5),
            source: UsageSource::Provider,
            ..
        }
    )));
}

#[test]
fn a_run_without_any_usage_notification_reports_no_numbers() {
    let mut m = Manual::new();
    m.command(start("r1"));
    m.thread_reply(3, "t1");
    m.line(r#"{"id":4,"result":{"turn":{"id":"u1","items":[],"status":"inProgress"}}}"#);
    m.events.clear();
    m.line(r#"{"method":"turn/completed","params":{"threadId":"t1","turn":{"id":"u1","items":[],"status":"completed"}}}"#);
    assert!(matches!(
        m.events.as_slice(),
        [
            ProviderEvent::Usage {
                input: None,
                output: None,
                source: UsageSource::Unknown,
                ..
            },
            ProviderEvent::Completed { .. }
        ]
    ));
}

#[test]
fn commands_sent_during_the_handshake_wait_for_it() {
    let (mut adapter, first) = Adapter::start(0);
    assert_eq!(first.len(), 1);
    let held = adapter.on_command(
        HostCommand::ReadAccount {
            request_id: "q".into(),
        },
        1,
    );
    assert!(held.is_empty());
    let actions = adapter.on_line(r#"{"id":1,"result":{"codexHome":"x","platformFamily":"unix","platformOs":"macos","userAgent":"u"}}"#, 2);
    let methods: Vec<String> = actions
        .iter()
        .filter_map(|a| match a {
            Action::Send(l) => serde_json::from_str::<Value>(l.as_str())
                .ok()
                .and_then(|v| v["method"].as_str().map(str::to_owned)),
            _ => None,
        })
        .collect();
    assert_eq!(
        methods,
        [
            "initialized",
            "modelProvider/capabilities/read",
            "account/read"
        ]
    );
}

#[test]
fn one_run_at_a_time_and_no_attachments() {
    let mut m = Manual::new();
    m.command(start("r1"));
    m.events.clear();
    m.command(start("r2"));
    assert!(matches!(
        m.events.as_slice(),
        [ProviderEvent::Failed { run_id, code, kind: None, .. }] if run_id == "r2" && code == "E_RUN_ACTIVE"
    ));
    let mut m = Manual::new();
    m.command(HostCommand::Start {
        run_id: "r3".into(),
        text: "x".into(),
        attachments: vec![emza_sdk::AttachmentInfo {
            attachment_id: "a".into(),
            name: "n".into(),
            size: 1,
            media_type: None,
            sha256: "0".repeat(64),
        }],
        model: None,
        resume: None,
    });
    assert!(matches!(
        m.events.as_slice(),
        [ProviderEvent::Failed { code, .. }] if code == "E_ATTACHMENTS_UNSUPPORTED"
    ));
    assert!(m.sent.is_empty());
}

#[test]
fn when_the_cli_goes_away_the_run_and_every_later_command_fail_with_cli_exited() {
    let mut m = Manual::new();
    m.command(start("r1"));
    m.thread_reply(3, "t1");
    m.events.clear();
    let actions = m.adapter.on_eof(500);
    m.take(actions);
    assert_eq!(
        failed_kind(m.events.last().expect("event")),
        Some(ProviderErrorKind::CliExited)
    );
    assert!(m.adapter.is_dead());
    m.events.clear();
    m.command(HostCommand::ReadAccount {
        request_id: "q".into(),
    });
    m.command(HostCommand::ListModels {
        request_id: "q2".into(),
    });
    m.command(start("r2"));
    assert!(matches!(
        &m.events[0],
        ProviderEvent::AccountStatus {
            support: Support::Unknown,
            login: LoginState::Unknown,
            error: Some(ProviderErrorKind::CliExited),
            ..
        }
    ));
    assert!(matches!(
        &m.events[1],
        ProviderEvent::ModelList {
            error: Some(ProviderErrorKind::CliExited),
            ..
        }
    ));
    assert_eq!(
        failed_kind(&m.events[2]),
        Some(ProviderErrorKind::CliExited)
    );
}

#[test]
fn a_cli_that_never_started_answers_with_cli_exited() {
    let mut adapter = Adapter::dead(ProviderErrorKind::CliExited);
    let actions = adapter.on_command(start("r1"), 1);
    assert!(matches!(
        actions.as_slice(),
        [Action::Emit(ProviderEvent::Failed {
            kind: Some(ProviderErrorKind::CliExited),
            ..
        })]
    ));
}

#[test]
fn a_request_that_gets_no_reply_times_out_as_unknown() {
    let mut m = Manual::new();
    m.command(HostCommand::ReadAccount {
        request_id: "q".into(),
    });
    let due = m.adapter.next_deadline().expect("a request is in flight");
    assert_eq!(due, m.now + REQUEST_TIMEOUT_MS);
    let actions = m.adapter.poll(due - 1);
    assert!(actions.is_empty());
    let actions = m.adapter.poll(due);
    m.take(actions);
    assert!(matches!(
        m.events.as_slice(),
        [ProviderEvent::AccountStatus {
            login: LoginState::Unknown,
            error: Some(ProviderErrorKind::Unknown),
            ..
        }]
    ));
    assert_eq!(m.adapter.next_deadline(), None);
}

#[test]
fn replies_that_match_nothing_and_broken_lines_are_counted() {
    let mut m = Manual::new();
    m.line(r#"{"id":99,"result":{}}"#);
    m.line("{not json");
    m.line("[1,2]");
    let stats = m.adapter.stats();
    assert_eq!(stats.unmatched_replies, 1);
    assert_eq!(stats.bad_lines, 2);
}

#[test]
fn shutdown_closes_the_cli_and_later_commands_do_nothing() {
    let mut m = Manual::new();
    let actions = m.adapter.on_command(HostCommand::Shutdown, 5);
    assert_eq!(actions, vec![Action::CloseCodex]);
    assert!(m.adapter.on_command(start("r1"), 6).is_empty());
}
