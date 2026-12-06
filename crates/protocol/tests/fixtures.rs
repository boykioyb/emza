//! Fixture contract tests for `emza.v1` (M2-T02). Fixtures are shared with T04/T10a.
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns

use emza_protocol::{Event, EventEnvelope, UsageSource, is_rfc3339_utc};
use std::collections::HashSet;
use std::path::PathBuf;

fn load(name: &str) -> Vec<EventEnvelope> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    let text = std::fs::read_to_string(&path).expect("read fixture");
    serde_json::from_str(&text).expect("decode fixture")
}

fn dedupe(events: Vec<EventEnvelope>) -> Vec<EventEnvelope> {
    let mut seen = HashSet::new();
    events
        .into_iter()
        .filter(|e| seen.insert((e.run_id.clone(), e.seq)))
        .collect()
}

const ALL: &[&str] = &[
    "normal-run.json",
    "missing-usage.json",
    "failed-run.json",
    "interrupted-run.json",
    "no-interrupt-support.json",
    "duplicate-events.json",
    "unknown-event.json",
];

#[test]
fn every_fixture_decodes_and_re_encodes_losslessly() {
    for name in ALL {
        for ev in load(name) {
            assert!(
                is_rfc3339_utc(&ev.occurred_at),
                "{name}: {}",
                ev.occurred_at
            );
            if ev.event == Event::Unknown {
                continue; // Unknown is decode-only; its payload is intentionally dropped.
            }
            let json = serde_json::to_string(&ev).expect("encode");
            let back: EventEnvelope = serde_json::from_str(&json).expect("decode again");
            assert_eq!(back, ev, "{name}");
        }
    }
}

#[test]
fn non_duplicate_fixtures_have_gapless_seq_from_one() {
    for name in ALL.iter().filter(|n| **n != "duplicate-events.json") {
        let seqs: Vec<u64> = load(name).iter().map(|e| e.seq).collect();
        let want: Vec<u64> = (1..=seqs.len() as u64).collect();
        assert_eq!(seqs, want, "{name}");
    }
}

#[test]
fn event_ids_are_unique_unless_the_event_is_a_redelivery() {
    for name in ALL {
        let events = dedupe(load(name));
        let ids: HashSet<_> = events.iter().map(|e| e.event_id.clone()).collect();
        assert_eq!(ids.len(), events.len(), "{name}");
    }
}

#[test]
fn duplicates_collapse_to_seq_1_to_5() {
    let raw = load("duplicate-events.json");
    assert_eq!(raw.len(), 7);
    let seqs: Vec<u64> = dedupe(raw).iter().map(|e| e.seq).collect();
    assert_eq!(seqs, vec![1, 2, 3, 4, 5]);
}

#[test]
fn unknown_event_is_kept_with_its_seq_and_stream_continues() {
    let events = load("unknown-event.json");
    assert_eq!(events[2].event, Event::Unknown);
    assert_eq!(events[2].seq, 3);
    assert!(matches!(events[3].event, Event::MessageDelta { .. }));
    assert!(matches!(events[4].event, Event::RunCompleted));
}

#[test]
fn missing_usage_is_none_and_provider_usage_is_numbers() {
    let usage = |name: &str| {
        load(name)
            .into_iter()
            .find_map(|e| match e.event {
                Event::Usage {
                    input,
                    output,
                    source,
                } => Some((input, output, source)),
                _ => None,
            })
            .expect("usage event")
    };
    assert_eq!(
        usage("missing-usage.json"),
        (None, None, UsageSource::Unknown)
    );
    assert_eq!(
        usage("normal-run.json"),
        (Some(120), Some(45), UsageSource::Provider)
    );
}

#[test]
fn failed_run_carries_error_body_and_unmeasured_tool_duration() {
    let events = load("failed-run.json");
    let finished = events
        .iter()
        .find_map(|e| match &e.event {
            Event::ToolFinished {
                ok, duration_ms, ..
            } => Some((*ok, *duration_ms)),
            _ => None,
        })
        .expect("tool.finished");
    assert_eq!(finished, (false, None));
    match &events.last().expect("last").event {
        Event::RunFailed { error } => {
            assert_eq!(error.code, "provider_failed");
            assert!(error.retryable);
        }
        other => panic!("expected run.failed, got {other:?}"),
    }
}

#[test]
fn capabilities_decide_whether_stop_is_shown() {
    let interrupt = |name: &str| match load(name)[0].event {
        Event::ProviderCapabilities { capabilities } => capabilities.interrupt,
        _ => panic!("first event must be provider.capabilities"),
    };
    assert!(interrupt("normal-run.json"));
    assert!(!interrupt("no-interrupt-support.json"));
}

#[test]
fn each_run_ends_with_exactly_one_terminal_event() {
    for name in ALL {
        let events = dedupe(load(name));
        let terminals = events
            .iter()
            .filter(|e| {
                matches!(
                    e.event,
                    Event::RunCompleted | Event::RunFailed { .. } | Event::RunInterrupted
                )
            })
            .count();
        assert_eq!(terminals, 1, "{name}");
        assert!(
            matches!(
                events.last().expect("last").event,
                Event::RunCompleted | Event::RunFailed { .. } | Event::RunInterrupted
            ),
            "{name}: terminal must be last"
        );
    }
}

/// T02-F01 (Major): serde's internally tagged enums read an integer `type` as a variant index,
/// so `{"type":7}` used to decode as `run.completed` and fabricate a completion. The tag of every
/// tagged wire type must be a string.
#[test]
fn a_non_string_type_tag_is_rejected_by_every_tagged_wire_type() {
    use emza_protocol::{Command, Event, Reply, ServerFrame, ThreadCommand};
    let env = |ty: &str| {
        format!(
            r#"{{"event_id":"e","run_id":"r","seq":1,"occurred_at":"2026-12-01T09:00:00Z","type":{ty}}}"#
        )
    };
    let bodies = |ty: &str| {
        [
            format!(r#"{{"type":{ty},"request_id":"q","thread_id":"t","text":"x"}}"#),
            format!(r#"{{"type":{ty},"request_id":"q","run_id":"r"}}"#),
            format!(r#"{{"type":{ty},"request_id":"q"}}"#),
            format!(r#"{{"type":{ty},"request_id":"q","thread_id":"t"}}"#),
            format!(
                r#"{{"type":{ty},"request_id":"q","error":{{"code":"c","message":"m","retryable":false}}}}"#
            ),
        ]
    };
    // Every variant index of every tagged type, and the other JSON types.
    for ty in [
        "0", "1", "2", "3", "5", "7", "8", "9", "1.5", "-1", "true", "null", "[]", "{}",
    ] {
        assert!(
            serde_json::from_str::<EventEnvelope>(&env(ty)).is_err(),
            "EventEnvelope type {ty}"
        );
        assert!(
            serde_json::from_str::<ServerFrame>(&env(ty)).is_err(),
            "ServerFrame (event) type {ty}"
        );
        assert!(
            serde_json::from_str::<Event>(&format!(r#"{{"type":{ty}}}"#)).is_err(),
            "Event type {ty}"
        );
        for body in bodies(ty) {
            assert!(
                serde_json::from_str::<Command>(&body).is_err(),
                "Command {body}"
            );
            assert!(
                serde_json::from_str::<ThreadCommand>(&body).is_err(),
                "ThreadCommand {body}"
            );
            assert!(
                serde_json::from_str::<Reply>(&body).is_err(),
                "Reply {body}"
            );
            assert!(
                serde_json::from_str::<ServerFrame>(&body).is_err(),
                "ServerFrame {body}"
            );
        }
    }
    // The same frames with a string tag still decode, so the guard is not a blanket failure.
    assert!(serde_json::from_str::<EventEnvelope>(&env(r#""run.completed""#)).is_ok());
    assert!(serde_json::from_str::<EventEnvelope>(&env(r#""run.future""#)).is_ok());
    assert!(
        serde_json::from_str::<Command>(
            r#"{"type":"run.interrupt","request_id":"q","run_id":"r"}"#
        )
        .is_ok()
    );
}

mod thread_history {
    //! Contract 7 (T16c): `thread.history` round trips, tolerates new fields/states, and a new
    //! client reading an old server's refusal sees an error reply, not an ack.
    use super::*;
    use emza_protocol::{Reply, RunStatus, ServerFrame, ThreadCommand};

    fn text(name: &str) -> String {
        std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name),
        )
        .expect("read fixture")
    }

    #[test]
    fn requests_decode_and_round_trip() {
        let cmds: Vec<ThreadCommand> =
            serde_json::from_str(&text("thread-history-request.json")).expect("decode");
        assert_eq!(
            cmds[0],
            ThreadCommand::History {
                request_id: "q-1".into(),
                thread_id: "t-1".into(),
                before: None,
                limit: None
            }
        );
        assert_eq!(
            cmds[1],
            ThreadCommand::History {
                request_id: "q-2".into(),
                thread_id: "t-1".into(),
                before: Some("t-1:r-3".into()),
                limit: Some(20)
            }
        );
        for c in cmds {
            let json = serde_json::to_string(&c).expect("encode");
            assert_eq!(
                serde_json::from_str::<ThreadCommand>(&json).expect("again"),
                c
            );
        }
    }

    #[test]
    fn the_ack_round_trips_and_keeps_run_order_and_text() {
        let frame: ServerFrame =
            serde_json::from_str(&text("thread-history-ack.json")).expect("decode");
        let ServerFrame::Reply(Reply::Ack { result, .. }) = &frame else {
            panic!("not an ack: {frame:?}");
        };
        let h = result.history.as_ref().expect("history");
        let ids: Vec<_> = h.runs.iter().map(|r| r.run_id.as_str()).collect();
        assert_eq!(ids, ["t-1:r-9", "t-1:r-7", "t-1:r-5"]);
        assert_eq!(
            h.runs[0].user_text.as_deref(),
            Some("Xin chào 日本語 \"quote\"\nline2")
        );
        assert_eq!(h.runs[1].state, RunStatus::Lost);
        assert_eq!(h.runs[1].duration_ms, None);
        assert_eq!(h.runs[2].user_text, None);
        assert_eq!(h.next_before.as_deref(), Some("t-1:r-5"));
        let json = serde_json::to_string(&frame).expect("encode");
        assert_eq!(
            serde_json::from_str::<ServerFrame>(&json).expect("again"),
            frame
        );
    }

    #[test]
    fn last_page_has_no_cursor_and_unknown_state_or_fields_do_not_break_decoding() {
        let ServerFrame::Reply(Reply::Ack { result, .. }) =
            serde_json::from_str(&text("thread-history-last-page.json")).expect("decode")
        else {
            panic!("ack expected");
        };
        let h = result.history.expect("history");
        assert!(h.runs.is_empty() && h.next_before.is_none());

        let ServerFrame::Reply(Reply::Ack { result, .. }) =
            serde_json::from_str(&text("thread-history-unknown-state.json")).expect("decode")
        else {
            panic!("ack expected");
        };
        let run = &result.history.expect("history").runs[0];
        assert_eq!(run.state, RunStatus::Unknown);
        assert!(
            !run.state.is_final(),
            "an unknown state is never read as finished"
        );
    }

    #[test]
    fn an_old_server_answers_with_an_error_reply() {
        let frame: ServerFrame =
            serde_json::from_str(&text("thread-history-old-server-error.json")).expect("decode");
        assert!(
            matches!(frame, ServerFrame::Reply(Reply::Error { .. })),
            "{frame:?}"
        );
    }

    #[test]
    fn an_old_client_reads_an_ack_with_history_as_an_ordinary_ack() {
        // The pre-T16c AckResult had no `history`; unknown fields must be ignored, never fatal.
        #[derive(serde::Deserialize)]
        struct OldAck {
            #[serde(default)]
            run_id: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct OldFrame {
            result: OldAck,
        }
        let f: OldFrame =
            serde_json::from_str(&text("thread-history-ack.json")).expect("old decode");
        assert!(f.result.run_id.is_none());
    }
}

mod two_level_threads {
    //! Contract 8 (ADR-0022): `parent_id` is optional on `thread.create` and `ThreadSummary`;
    //! nothing that existed before changes shape.
    use super::*;
    use emza_protocol::{Reply, ServerFrame, ThreadCommand, ThreadSummary};

    fn text(name: &str) -> String {
        std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name),
        )
        .expect("read fixture")
    }

    #[test]
    fn create_requests_decode_and_a_missing_parent_is_not_serialized() {
        let cmds: Vec<ThreadCommand> =
            serde_json::from_str(&text("thread-create-child.json")).expect("decode");
        let ThreadCommand::Create { parent_id, .. } = &cmds[0] else {
            panic!("create expected");
        };
        assert_eq!(parent_id, &None);
        let ThreadCommand::Create { parent_id, .. } = &cmds[1] else {
            panic!("create expected");
        };
        assert_eq!(parent_id.as_deref(), Some("t-day"));
        let root = serde_json::to_string(&cmds[0]).expect("encode");
        assert!(
            !root.contains("parent_id"),
            "an old daemon must see the old frame: {root}"
        );
        let child = serde_json::to_string(&cmds[1]).expect("encode");
        assert_eq!(
            serde_json::from_str::<ThreadCommand>(&child).expect("again"),
            cmds[1]
        );
    }

    #[test]
    fn a_flat_list_carries_the_parent_of_children_only() {
        let frame: ServerFrame =
            serde_json::from_str(&text("thread-list-with-parent.json")).expect("decode");
        let ServerFrame::Reply(Reply::Ack { result, .. }) = &frame else {
            panic!("ack expected");
        };
        let threads = result.threads.as_ref().expect("threads");
        let parents: Vec<_> = threads.iter().map(|t| t.parent_id.as_deref()).collect();
        assert_eq!(parents, [None, Some("t-day"), None]);
        let json = serde_json::to_string(&frame).expect("encode");
        assert_eq!(
            serde_json::from_str::<ServerFrame>(&json).expect("again"),
            frame
        );
        assert_eq!(
            json.matches("parent_id").count(),
            1,
            "only the child has it: {json}"
        );
    }

    #[test]
    fn frames_from_before_the_change_still_decode_and_re_encode_unchanged() {
        let old = r#"{"thread_id":"t-1","group_id":"g-1","title":"cũ"}"#;
        let s: ThreadSummary = serde_json::from_str(old).expect("old summary");
        assert_eq!(s.parent_id, None);
        assert_eq!(serde_json::to_string(&s).expect("encode"), old);
        let old_create = r#"{"type":"thread.create","request_id":"q","group_id":"g","title":"t"}"#;
        let c: ThreadCommand = serde_json::from_str(old_create).expect("old create");
        assert_eq!(serde_json::to_string(&c).expect("encode"), old_create);
    }

    #[test]
    fn an_old_daemon_ack_has_no_parent_and_an_old_client_ignores_the_new_field() {
        let ServerFrame::Reply(Reply::Ack { result, .. }) =
            serde_json::from_str(&text("thread-create-ack-old-daemon.json")).expect("decode")
        else {
            panic!("ack expected");
        };
        assert_eq!(result.thread.expect("thread").parent_id, None);
        // A client built before ADR-0022 reads the new list: unknown field, no failure.
        #[derive(serde::Deserialize)]
        struct OldThread {
            thread_id: String,
        }
        #[derive(serde::Deserialize)]
        struct OldResult {
            threads: Vec<OldThread>,
        }
        #[derive(serde::Deserialize)]
        struct OldAck {
            result: OldResult,
        }
        let ack: OldAck = serde_json::from_str(&text("thread-list-with-parent.json")).expect("old");
        assert_eq!(ack.result.threads[1].thread_id, "t-work");
    }
}

mod paged_thread_list {
    //! Contract 9: `thread.list` takes optional `before`/`limit` and answers `next_before` while
    //! more pages remain. Every new field is skipped when absent, so frames from before the change
    //! decode and re-encode unchanged in both directions.
    use super::*;
    use emza_protocol::{
        Reply, ServerFrame, THREAD_LIST_DEFAULT_LIMIT, THREAD_LIST_MAX_LIMIT, ThreadCommand,
    };

    fn text(name: &str) -> String {
        std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name),
        )
        .expect("read fixture")
    }

    fn ack(name: &str) -> emza_protocol::AckResult {
        match serde_json::from_str(&text(name)).expect("decode") {
            ServerFrame::Reply(Reply::Ack { result, .. }) => result,
            other => panic!("ack expected, got {other:?}"),
        }
    }

    #[test]
    fn requests_decode_and_absent_paging_fields_are_not_serialized() {
        let cmds: Vec<ThreadCommand> =
            serde_json::from_str(&text("thread-list-request.json")).expect("decode");
        assert_eq!(
            cmds[0],
            ThreadCommand::List {
                request_id: "q-1".into(),
                group_id: None,
                before: None,
                limit: None,
                kind: None,
                parent_id: None,
            }
        );
        assert_eq!(
            cmds[1],
            ThreadCommand::List {
                request_id: "q-2".into(),
                group_id: Some("g-1".into()),
                before: Some("1764633600000:0:t-day".into()),
                limit: Some(100),
                kind: None,
                parent_id: None,
            }
        );
        // The first page is byte-for-byte the frame a pre-paging client sends.
        let first = serde_json::to_string(&cmds[0]).expect("encode");
        assert_eq!(
            first,
            r#"{"type":"thread.list","request_id":"q-1","group_id":null}"#
        );
        assert!(
            !first.contains("before") && !first.contains("limit"),
            "{first}"
        );
        for c in cmds {
            let json = serde_json::to_string(&c).expect("encode");
            assert_eq!(
                serde_json::from_str::<ThreadCommand>(&json).expect("again"),
                c
            );
        }
    }

    #[test]
    fn a_pre_paging_request_decodes_to_the_first_page() {
        let old = r#"{"type":"thread.list","request_id":"q-9","group_id":"g-1"}"#;
        let c: ThreadCommand = serde_json::from_str(old).expect("old request");
        assert_eq!(
            c,
            ThreadCommand::List {
                request_id: "q-9".into(),
                group_id: Some("g-1".into()),
                before: None,
                limit: None,
                kind: None,
                parent_id: None,
            }
        );
    }

    #[test]
    fn a_page_carries_next_before_and_the_last_page_does_not() {
        let page = ack("thread-list-page-ack.json");
        assert_eq!(page.threads.as_ref().expect("threads").len(), 2);
        assert_eq!(page.next_before.as_deref(), Some("1764633600000:1:t-work"));
        let last = ack("thread-list-last-page-ack.json");
        assert_eq!(last.threads.as_ref().expect("threads").len(), 1);
        assert_eq!(last.next_before, None);
        let json = serde_json::to_string(&Reply::Ack {
            request_id: "q-2".into(),
            result: last,
        })
        .expect("encode");
        assert!(!json.contains("next_before"), "{json}");
    }

    #[test]
    fn a_new_client_reads_an_old_daemons_list_as_one_page() {
        // Written before paging existed: no `next_before`, so there is nothing to follow.
        let old = ack("thread-list-with-parent.json");
        assert_eq!(old.threads.expect("threads").len(), 3);
        assert_eq!(old.next_before, None);
    }

    #[test]
    fn an_old_client_reads_the_first_page_of_a_new_list_and_ignores_the_cursor() {
        #[derive(serde::Deserialize)]
        struct OldThread {
            thread_id: String,
        }
        #[derive(serde::Deserialize)]
        struct OldResult {
            threads: Vec<OldThread>,
        }
        #[derive(serde::Deserialize)]
        struct OldAck {
            result: OldResult,
        }
        let ack: OldAck = serde_json::from_str(&text("thread-list-page-ack.json")).expect("old");
        assert_eq!(ack.result.threads[0].thread_id, "t-day");
    }

    #[test]
    fn errors_are_plain_invalid_request_replies() {
        for name in [
            "thread-list-old-daemon-too-many.json",
            "thread-list-invalid-cursor.json",
        ] {
            let ServerFrame::Reply(Reply::Error { error, .. }) =
                serde_json::from_str(&text(name)).expect("decode")
            else {
                panic!("{name}: error expected");
            };
            assert_eq!(error.code, "invalid_request", "{name}");
            assert!(!error.retryable, "{name}");
        }
    }

    #[test]
    fn the_default_page_is_what_the_daemon_always_served_and_the_cap_never_below_it() {
        const { assert!(THREAD_LIST_MAX_LIMIT >= THREAD_LIST_DEFAULT_LIMIT) };
        assert_eq!(THREAD_LIST_DEFAULT_LIMIT, 256);
    }
}

mod group_feed {
    //! Contract 10: `group.list`, `group.create`, `thread.list` by `kind`, and the card fields of
    //! `ThreadSummary`. Everything new is optional or a new command: frames from before decode and
    //! re-encode unchanged.
    use super::*;
    use emza_protocol::{
        AckResult, GroupSummary, Reply, RunStatus, ServerFrame, ThreadCommand, ThreadListKind,
        ThreadSummary, UNKNOWN_COMMAND_TYPE,
    };

    fn text(name: &str) -> String {
        std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name),
        )
        .expect("read fixture")
    }

    fn ack(name: &str) -> AckResult {
        match serde_json::from_str(&text(name)).expect("decode") {
            ServerFrame::Reply(Reply::Ack { result, .. }) => result,
            other => panic!("ack expected, got {other:?}"),
        }
    }

    fn error(name: &str) -> emza_protocol::ErrorBody {
        match serde_json::from_str(&text(name)).expect("decode") {
            ServerFrame::Reply(Reply::Error { error, .. }) => error,
            other => panic!("error expected, got {other:?}"),
        }
    }

    fn round_trips(name: &str) {
        let frame: ServerFrame = serde_json::from_str(&text(name)).expect("decode");
        let json = serde_json::to_string(&frame).expect("encode");
        assert_eq!(
            serde_json::from_str::<ServerFrame>(&json).expect("again"),
            frame,
            "{name}"
        );
    }

    #[test]
    fn group_requests_decode_and_absent_fields_are_not_serialized() {
        let cmds: Vec<ThreadCommand> =
            serde_json::from_str(&text("group-list-request.json")).expect("decode");
        assert_eq!(
            cmds[0],
            ThreadCommand::GroupList {
                request_id: "q-1".into(),
                before: None,
                limit: None,
                project_id: None,
            }
        );
        assert_eq!(
            cmds[1],
            ThreadCommand::GroupList {
                request_id: "q-2".into(),
                before: Some("1764720000000:g-a".into()),
                limit: Some(20),
                project_id: None,
            }
        );
        assert_eq!(
            cmds[2],
            ThreadCommand::GroupCreate {
                request_id: "q-3".into(),
                title: "Dự án Emza".into(),
                project_id: None,
            }
        );
        assert_eq!(
            serde_json::to_string(&cmds[0]).expect("encode"),
            r#"{"type":"group.list","request_id":"q-1"}"#
        );
        for c in cmds {
            let json = serde_json::to_string(&c).expect("encode");
            assert_eq!(
                serde_json::from_str::<ThreadCommand>(&json).expect("again"),
                c
            );
        }
    }

    #[test]
    fn a_group_page_keeps_order_and_drops_the_preview_of_an_empty_group() {
        let page = ack("group-list-ack.json");
        let groups = page.groups.as_ref().expect("groups");
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].latest_thread_title.as_deref(), Some("02-12-2026"));
        assert_eq!(groups[0].thread_count, 3);
        assert_eq!(groups[1].latest_thread_title, None);
        assert_eq!(page.next_before.as_deref(), Some("1764666000000:g-empty"));
        let json = serde_json::to_string(&groups[1]).expect("encode");
        assert!(!json.contains("latest_thread_title"), "{json}");
        round_trips("group-list-ack.json");
        let created = ack("group-create-ack.json").group.expect("group");
        assert_eq!(created.thread_count, 0);
        assert_eq!(created.created_at, created.last_activity_at);
        round_trips("group-create-ack.json");
    }

    #[test]
    fn feed_requests_carry_kind_and_parent_and_the_old_frame_is_unchanged() {
        let cmds: Vec<ThreadCommand> =
            serde_json::from_str(&text("thread-list-feed-request.json")).expect("decode");
        assert_eq!(
            cmds[0],
            ThreadCommand::List {
                request_id: "q-1".into(),
                group_id: Some("g-1".into()),
                before: None,
                limit: Some(50),
                kind: Some(ThreadListKind::Roots),
                parent_id: None,
            }
        );
        assert_eq!(
            cmds[1],
            ThreadCommand::List {
                request_id: "q-2".into(),
                group_id: None,
                before: Some("1764633600000:t-a".into()),
                limit: None,
                kind: Some(ThreadListKind::Children),
                parent_id: Some("t-day".into()),
            }
        );
        // The default request is still byte for byte what contract 9 sent.
        let old = serde_json::to_string(&ThreadCommand::List {
            request_id: "q-1".into(),
            group_id: None,
            before: None,
            limit: None,
            kind: None,
            parent_id: None,
        })
        .expect("encode");
        assert_eq!(
            old,
            r#"{"type":"thread.list","request_id":"q-1","group_id":null}"#
        );
    }

    #[test]
    fn an_unknown_kind_from_a_newer_client_decodes_to_unknown() {
        let c: ThreadCommand =
            serde_json::from_str(r#"{"type":"thread.list","request_id":"q","kind":"archived"}"#)
                .expect("decode");
        let ThreadCommand::List { kind, .. } = c else {
            panic!("list expected");
        };
        assert_eq!(kind, Some(ThreadListKind::Unknown));
    }

    #[test]
    fn a_roots_page_carries_the_card_fields_and_the_echo() {
        let page = ack("thread-list-roots-ack.json");
        assert_eq!(page.list_kind, Some(ThreadListKind::Roots));
        let threads = page.threads.as_ref().expect("threads");
        assert_eq!(threads[0].run_count, Some(4));
        assert_eq!(threads[0].child_count, Some(2));
        assert_eq!(threads[0].last_run_state, Some(RunStatus::Completed));
        assert_eq!(threads[1].run_count, Some(0), "zero is told, not absent");
        assert_eq!(threads[1].last_run_state, None, "no run: no state");
        assert!(
            serde_json::to_string(&threads[1])
                .expect("encode")
                .find("last_run_state")
                .is_none()
        );
        round_trips("thread-list-roots-ack.json");
        round_trips("thread-create-ack-card.json");
    }

    #[test]
    fn a_new_client_can_tell_an_old_daemons_answer_by_the_missing_echo() {
        let old = ack("thread-list-roots-old-daemon-ack.json");
        assert_eq!(old.threads.as_ref().expect("threads").len(), 3);
        assert_eq!(old.list_kind, None);
        let echo = serde_json::to_string(&old).expect("encode");
        assert!(!echo.contains("list_kind"), "{echo}");
        // And nothing of the card fields: the old daemon does not know them.
        assert!(old.threads.expect("threads").iter().all(|t| {
            t.created_at.is_none() && t.run_count.is_none() && t.last_run_state.is_none()
        }));
    }

    #[test]
    fn frames_from_before_contract_10_decode_and_re_encode_unchanged() {
        let old = r#"{"thread_id":"t-1","group_id":"g-1","title":"cũ"}"#;
        let s: ThreadSummary = serde_json::from_str(old).expect("old summary");
        assert_eq!(
            s,
            ThreadSummary {
                thread_id: "t-1".into(),
                group_id: "g-1".into(),
                title: "cũ".into(),
                ..Default::default()
            }
        );
        assert_eq!(serde_json::to_string(&s).expect("encode"), old);
        round_trips("thread-list-with-parent.json");
        round_trips("thread-list-page-ack.json");
        let result: AckResult = serde_json::from_str(r#"{"run_id":"r-1"}"#).expect("old ack");
        assert!(result.groups.is_none() && result.group.is_none() && result.list_kind.is_none());
    }

    #[test]
    fn an_old_client_reads_new_acks_and_ignores_what_it_does_not_know() {
        #[derive(serde::Deserialize)]
        struct OldThread {
            thread_id: String,
        }
        #[derive(serde::Deserialize)]
        struct OldResult {
            threads: Vec<OldThread>,
        }
        #[derive(serde::Deserialize)]
        struct OldAck {
            result: OldResult,
        }
        let ack: OldAck = serde_json::from_str(&text("thread-list-roots-ack.json")).expect("old");
        assert_eq!(ack.result.threads[0].thread_id, "t-day");
    }

    #[test]
    fn the_two_group_refusals_differ_so_only_the_old_daemons_means_unsupported() {
        let old = error("group-old-daemon-unknown-type.json");
        assert_eq!(
            (old.code.as_str(), old.message.as_str()),
            ("invalid_request", UNKNOWN_COMMAND_TYPE)
        );
        let refused = error("group-create-invalid-title.json");
        assert_eq!(refused.code, "invalid_request");
        assert_ne!(refused.message, old.message);
    }

    #[test]
    fn group_summary_is_built_with_default() {
        let g = GroupSummary {
            group_id: "g-1".into(),
            title: "t".into(),
            ..Default::default()
        };
        assert_eq!(g.thread_count, 0);
        assert_eq!(g.latest_thread_title, None);
    }
}

mod project_wire {
    //! Contract 11: `project.list`, `project.create`, and `project_id` on `group.*`. Everything new
    //! is optional or a new command: frames from before decode and re-encode unchanged.
    use super::*;
    use emza_protocol::{
        AckResult, INVALID_PROJECT, INVALID_PROJECT_TITLE, ProjectSummary, Reply, ServerFrame,
        ThreadCommand, UNKNOWN_COMMAND_TYPE,
    };

    fn text(name: &str) -> String {
        std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name),
        )
        .expect("read fixture")
    }

    fn ack(name: &str) -> AckResult {
        match serde_json::from_str(&text(name)).expect("decode") {
            ServerFrame::Reply(Reply::Ack { result, .. }) => result,
            other => panic!("ack expected, got {other:?}"),
        }
    }

    fn error(name: &str) -> emza_protocol::ErrorBody {
        match serde_json::from_str(&text(name)).expect("decode") {
            ServerFrame::Reply(Reply::Error { error, .. }) => error,
            other => panic!("error expected, got {other:?}"),
        }
    }

    fn round_trips(name: &str) {
        let frame: ServerFrame = serde_json::from_str(&text(name)).expect("decode");
        let json = serde_json::to_string(&frame).expect("encode");
        assert_eq!(
            serde_json::from_str::<ServerFrame>(&json).expect("again"),
            frame,
            "{name}"
        );
    }

    #[test]
    fn project_requests_decode_and_absent_fields_are_not_serialized() {
        let cmds: Vec<ThreadCommand> =
            serde_json::from_str(&text("project-list-request.json")).expect("decode");
        assert_eq!(
            cmds[0],
            ThreadCommand::ProjectList {
                request_id: "q-1".into(),
                before: None,
                limit: None,
            }
        );
        assert_eq!(
            cmds[1],
            ThreadCommand::ProjectList {
                request_id: "q-2".into(),
                before: Some("1764720000000:p-b".into()),
                limit: Some(20),
            }
        );
        assert_eq!(
            cmds[2],
            ThreadCommand::ProjectCreate {
                request_id: "q-3".into(),
                title: "Dự án Emza".into(),
            }
        );
        assert_eq!(
            serde_json::to_string(&cmds[0]).expect("encode"),
            r#"{"type":"project.list","request_id":"q-1"}"#
        );
    }

    #[test]
    fn project_rename_names_the_project_and_the_ack_is_the_project_as_stored() {
        let cmds: Vec<ThreadCommand> =
            serde_json::from_str(&text("project-rename-request.json")).expect("decode");
        let rename = ThreadCommand::ProjectRename {
            request_id: "q-4".into(),
            project_id: "p-default".into(),
            title: "Emza Desktop".into(),
        };
        assert_eq!(cmds[0], rename);
        assert_eq!(
            serde_json::to_string(&rename).expect("encode"),
            r#"{"type":"project.rename","request_id":"q-4","project_id":"p-default","title":"Emza Desktop"}"#
        );
        // The title is a plain string; the id is required (a rename of "nothing" is malformed).
        assert!(
            serde_json::from_str::<ThreadCommand>(
                r#"{"type":"project.rename","request_id":"q","title":"t"}"#
            )
            .is_err()
        );
        let renamed = ack("project-rename-ack.json").project.expect("project");
        assert_eq!(renamed.project_id, "p-default");
        assert_eq!(renamed.title, "Emza Desktop");
        // A rename is not activity: the ack keeps the project's own last_activity_at.
        assert_eq!(renamed.last_activity_at, "2026-12-02T08:15:00.000Z");
        assert_eq!(renamed.group_count, 3);
        round_trips("project-rename-ack.json");
    }

    #[test]
    fn group_requests_carry_a_project_and_the_old_frames_are_unchanged() {
        let cmds: Vec<ThreadCommand> =
            serde_json::from_str(&text("group-project-request.json")).expect("decode");
        assert_eq!(
            cmds[0],
            ThreadCommand::GroupList {
                request_id: "q-1".into(),
                before: None,
                limit: None,
                project_id: Some("p-4f2a".into()),
            }
        );
        assert_eq!(
            cmds[2],
            ThreadCommand::GroupCreate {
                request_id: "q-3".into(),
                title: "Nhóm B".into(),
                project_id: Some("p-4f2a".into()),
            }
        );
        // Without a project the frame is byte for byte what contract 10 sent.
        let list = serde_json::to_string(&ThreadCommand::GroupList {
            request_id: "q-1".into(),
            before: None,
            limit: None,
            project_id: None,
        })
        .expect("encode");
        assert_eq!(list, r#"{"type":"group.list","request_id":"q-1"}"#);
        let create = serde_json::to_string(&ThreadCommand::GroupCreate {
            request_id: "q-3".into(),
            title: "Nhóm B".into(),
            project_id: None,
        })
        .expect("encode");
        assert_eq!(
            create,
            r#"{"type":"group.create","request_id":"q-3","title":"Nhóm B"}"#
        );
        // And a contract 10 request still decodes: no project means the default one.
        let old: ThreadCommand =
            serde_json::from_str(r#"{"type":"group.list","request_id":"q"}"#).expect("old");
        assert!(matches!(
            old,
            ThreadCommand::GroupList {
                project_id: None,
                ..
            }
        ));
    }

    #[test]
    fn a_project_page_keeps_order_and_the_create_ack_is_one_project() {
        let page = ack("project-list-ack.json");
        let projects = page.projects.as_ref().expect("projects");
        assert_eq!(projects.len(), 2);
        assert_eq!(projects[0].group_count, 3);
        assert_eq!(projects[1].group_count, 0);
        assert_eq!(page.next_before.as_deref(), Some("1764662400000:p-default"));
        round_trips("project-list-ack.json");
        let created = ack("project-create-ack.json").project.expect("project");
        assert_eq!(created.group_count, 0);
        assert_eq!(created.created_at, created.last_activity_at);
        round_trips("project-create-ack.json");
    }

    #[test]
    fn the_group_acks_echo_the_project_and_a_contract_10_ack_does_not() {
        assert_eq!(
            ack("group-list-project-ack.json").project_id.as_deref(),
            Some("p-4f2a")
        );
        assert_eq!(
            ack("group-create-project-ack.json").project_id.as_deref(),
            Some("p-4f2a")
        );
        // Written before projects existed: no echo, which is how a client tells an old daemon.
        let old = ack("group-list-ack.json");
        assert_eq!(old.project_id, None);
        let json = serde_json::to_string(&old).expect("encode");
        assert!(!json.contains("project_id"), "{json}");
        round_trips("group-list-project-ack.json");
        round_trips("group-create-project-ack.json");
    }

    #[test]
    fn frames_from_before_contract_11_decode_and_re_encode_unchanged() {
        round_trips("group-list-ack.json");
        round_trips("group-create-ack.json");
        let result: AckResult = serde_json::from_str(r#"{"run_id":"r-1"}"#).expect("old ack");
        assert!(
            result.projects.is_none() && result.project.is_none() && result.project_id.is_none()
        );
    }

    #[test]
    fn an_old_client_reads_the_new_group_ack_and_ignores_the_echo() {
        #[derive(serde::Deserialize)]
        struct OldGroup {
            group_id: String,
        }
        #[derive(serde::Deserialize)]
        struct OldResult {
            groups: Vec<OldGroup>,
        }
        #[derive(serde::Deserialize)]
        struct OldAck {
            result: OldResult,
        }
        let ack: OldAck = serde_json::from_str(&text("group-list-project-ack.json")).expect("old");
        assert_eq!(ack.result.groups[0].group_id, "g-emza");
    }

    #[test]
    fn the_refusals_are_three_different_sentences() {
        let old = error("project-old-daemon-unknown-type.json");
        assert_eq!(
            (old.code.as_str(), old.message.as_str()),
            ("invalid_request", UNKNOWN_COMMAND_TYPE)
        );
        let title = error("project-create-invalid-title.json");
        assert_eq!(title.message, INVALID_PROJECT_TITLE);
        let project = error("group-create-invalid-project.json");
        assert_eq!(project.message, INVALID_PROJECT);
        assert!(title.message != old.message && project.message != title.message);
        // project.rename refuses with the same two sentences, no third one.
        assert_eq!(
            error("project-rename-invalid-project.json").message,
            INVALID_PROJECT
        );
        assert_eq!(
            error("project-rename-invalid-title.json").message,
            INVALID_PROJECT_TITLE
        );
    }

    #[test]
    fn project_summary_is_built_with_default() {
        let p = ProjectSummary {
            project_id: "p-1".into(),
            title: "t".into(),
            ..Default::default()
        };
        assert_eq!(p.group_count, 0);
    }
}

mod attachments_wire {
    //! Contract 12: `attachment.*` and `attachment_ids` on `run.start`. Everything new is a new
    //! command or optional, so frames from before decode and re-encode unchanged.
    use super::*;
    use emza_protocol::{
        ATTACHMENT_CHECKSUM_MISMATCH, ATTACHMENT_CHUNK_MAX_BYTES, ATTACHMENT_EMPTY,
        ATTACHMENT_TOO_LARGE, ATTACHMENTS_UNSUPPORTED, AckResult, AttachmentLimits,
        AttachmentSummary, Command, ErrorBody, INVALID_ATTACHMENT, INVALID_ATTACHMENT_NAME,
        INVALID_UPLOAD, INVALID_UPLOAD_DATA, INVALID_UPLOAD_OFFSET, MAX_FRAME_BYTES, Reply,
        ServerFrame, TOO_MANY_ATTACHMENTS, TOO_MANY_UPLOADS, ThreadCommand, UNKNOWN_COMMAND_TYPE,
        UPLOAD_EXCEEDS_SIZE, UPLOAD_INCOMPLETE, decode_chunk, encode_chunk, sha256_hex,
    };

    fn text(name: &str) -> String {
        std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(name),
        )
        .expect("read fixture")
    }

    fn ack(name: &str) -> AckResult {
        match serde_json::from_str(&text(name)).expect("decode") {
            ServerFrame::Reply(Reply::Ack { result, .. }) => result,
            other => panic!("ack expected, got {other:?}"),
        }
    }

    fn errors(name: &str) -> Vec<ErrorBody> {
        serde_json::from_str::<Vec<ServerFrame>>(&text(name))
            .expect("decode")
            .into_iter()
            .map(|frame| match frame {
                ServerFrame::Reply(Reply::Error { error, .. }) => error,
                other => panic!("error expected, got {other:?}"),
            })
            .collect()
    }

    /// The fixture, the decoded value re-encoded, must be the same JSON (nothing added or lost).
    fn round_trips(name: &str) {
        let frame: ServerFrame = serde_json::from_str(&text(name)).expect("decode");
        let again = serde_json::to_value(&frame).expect("encode");
        let original: serde_json::Value = serde_json::from_str(&text(name)).expect("json");
        assert_eq!(again, original, "{name}");
    }

    #[test]
    fn the_six_requests_decode_and_absent_fields_are_not_serialized() {
        let cmds: Vec<ThreadCommand> =
            serde_json::from_str(&text("attachment-requests.json")).expect("decode");
        assert_eq!(cmds.len(), 6);
        assert_eq!(
            cmds[0],
            ThreadCommand::AttachmentLimits {
                request_id: "q-1".into()
            }
        );
        assert_eq!(
            cmds[1],
            ThreadCommand::AttachmentBegin {
                request_id: "q-2".into(),
                name: "báo cáo.pdf".into(),
                size: 1_048_576,
                media_type: Some("application/pdf".into()),
            }
        );
        assert_eq!(
            serde_json::to_string(&cmds[2]).expect("encode"),
            r#"{"type":"attachment.begin","request_id":"q-3","name":"ảnh dán","size":5}"#,
            "no media_type, no key"
        );
        // Every request re-encodes to the JSON it was read from.
        let originals: Vec<serde_json::Value> =
            serde_json::from_str(&text("attachment-requests.json")).expect("json");
        for (cmd, original) in cmds.iter().zip(&originals) {
            assert_eq!(&serde_json::to_value(cmd).expect("encode"), original);
        }
        // The id, the offset and the size are required: a frame without them is malformed.
        for bad in [
            r#"{"type":"attachment.begin","request_id":"q","name":"x"}"#,
            r#"{"type":"attachment.chunk","request_id":"q","upload_id":"u","data":"AA=="}"#,
            r#"{"type":"attachment.chunk","request_id":"q","upload_id":"u","offset":0}"#,
            r#"{"type":"attachment.finish","request_id":"q","upload_id":"u"}"#,
            r#"{"type":"attachment.cancel","request_id":"q"}"#,
        ] {
            assert!(serde_json::from_str::<ThreadCommand>(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_sample_upload_is_hello_and_its_hash_is_the_one_in_the_finish() {
        let cmds: Vec<ThreadCommand> =
            serde_json::from_str(&text("attachment-requests.json")).expect("decode");
        let ThreadCommand::AttachmentChunk { data, offset, .. } = &cmds[3] else {
            panic!("chunk expected");
        };
        assert_eq!(*offset, 0);
        let bytes = decode_chunk(data).expect("base64");
        assert_eq!(bytes, b"hello");
        let ThreadCommand::AttachmentFinish { sha256, .. } = &cmds[4] else {
            panic!("finish expected");
        };
        assert_eq!(sha256, &sha256_hex(&bytes));
        let stored = ack("attachment-finish-ack.json")
            .attachment
            .expect("attachment");
        assert_eq!(stored.sha256, *sha256);
        assert_eq!(stored.size, bytes.len() as u64);
        // The begin of the sample declared exactly those 5 bytes, and the chunk ack says so.
        assert!(matches!(
            &cmds[2],
            ThreadCommand::AttachmentBegin { size: 5, .. }
        ));
        assert_eq!(ack("attachment-chunk-ack.json").received, Some(5));
    }

    #[test]
    fn each_ack_carries_its_one_field() {
        let limits = ack("attachment-limits-ack.json");
        assert_eq!(limits.attachment_limits, Some(AttachmentLimits::default()));
        assert!(
            limits.upload.is_none() && limits.received.is_none() && limits.attachment.is_none()
        );
        let begin = ack("attachment-begin-ack.json").upload.expect("upload");
        assert_eq!(begin.upload_id, "u-5d2c9f0a41b84c7e9a3f6b1d0e8c7a52");
        assert_eq!(begin.chunk_bytes as usize, ATTACHMENT_CHUNK_MAX_BYTES);
        let finished = ack("attachment-finish-ack.json")
            .attachment
            .expect("attachment");
        assert_eq!(finished.name, "ảnh dán");
        assert_eq!(finished.media_type.as_deref(), Some("image/png"));
        assert_eq!(ack("attachment-cancel-ack.json"), AckResult::default());
        for name in [
            "attachment-limits-ack.json",
            "attachment-begin-ack.json",
            "attachment-chunk-ack.json",
            "attachment-finish-ack.json",
            "attachment-cancel-ack.json",
        ] {
            round_trips(name);
        }
    }

    #[test]
    fn run_start_carries_the_ids_and_the_frame_without_them_is_the_old_one() {
        let cmds: Vec<Command> =
            serde_json::from_str(&text("run-start-attachments-request.json")).expect("decode");
        let Command::RunStart { attachment_ids, .. } = &cmds[0] else {
            panic!("run.start expected");
        };
        assert_eq!(
            attachment_ids,
            &[
                "a-8f3b1c64d2e94a07b5c1e9d3f7a20b46",
                "a-0c91e7b25d4a4f38a6d2b8e1f3c5a790"
            ]
        );
        assert_eq!(
            serde_json::to_string(&cmds[1]).expect("encode"),
            r#"{"type":"run.start","request_id":"q-8","thread_id":"t-1","text":"không đính kèm gì"}"#,
            "no ids, no key: byte for byte what a daemon before attachments reads"
        );
        let old: Command = serde_json::from_str(
            r#"{"type":"run.start","request_id":"q","thread_id":"t","text":"x"}"#,
        )
        .expect("old frame");
        assert!(
            matches!(old, Command::RunStart { attachment_ids, .. } if attachment_ids.is_empty())
        );
    }

    #[test]
    fn the_echo_lists_the_attachments_in_order_and_a_plain_ack_has_none() {
        let echoed = ack("run-start-attachments-ack.json");
        assert_eq!(echoed.run_id.as_deref(), Some("t-1:r-2"));
        let names: Vec<&str> = echoed
            .attachments
            .as_deref()
            .expect("echo")
            .iter()
            .map(|a| a.name.as_str())
            .collect();
        assert_eq!(names, ["ảnh dán", "báo cáo.pdf"]);
        assert_eq!(echoed.attachments.as_ref().map(Vec::len), Some(2));
        round_trips("run-start-attachments-ack.json");
        let plain: AckResult = serde_json::from_str(r#"{"run_id":"r-1"}"#).expect("old ack");
        assert!(plain.attachments.is_none() && plain.attachment_limits.is_none());
        let json = serde_json::to_string(&plain).expect("encode");
        assert!(
            !json.contains("attachment") && !json.contains("upload"),
            "{json}"
        );
    }

    #[test]
    fn history_runs_carry_their_attachments_and_a_run_without_has_no_key() {
        let history = ack("thread-history-attachments-ack.json")
            .history
            .expect("history");
        assert_eq!(history.runs[0].attachments.len(), 1);
        assert_eq!(history.runs[0].attachments[0].name, "ảnh dán");
        assert!(history.runs[1].attachments.is_empty());
        let json = serde_json::to_string(&history.runs[1]).expect("encode");
        assert!(!json.contains("attachments"), "{json}");
        round_trips("thread-history-attachments-ack.json");
    }

    #[test]
    fn an_old_client_reads_the_new_history_page_and_ignores_the_attachments() {
        #[derive(serde::Deserialize)]
        struct OldRun {
            run_id: String,
            user_text: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct OldHistory {
            runs: Vec<OldRun>,
        }
        #[derive(serde::Deserialize)]
        struct OldResult {
            history: OldHistory,
        }
        #[derive(serde::Deserialize)]
        struct OldAck {
            result: OldResult,
        }
        let ack: OldAck =
            serde_json::from_str(&text("thread-history-attachments-ack.json")).expect("old");
        assert_eq!(ack.result.history.runs[0].run_id, "t-1:r-2");
        assert!(ack.result.history.runs[0].user_text.is_some());
    }

    #[test]
    fn a_provider_that_never_said_is_unknown_not_no() {
        let events: Vec<EventEnvelope> =
            serde_json::from_str(&text("provider-capabilities-attachments.json")).expect("decode");
        let attachments: Vec<Option<bool>> = events
            .iter()
            .map(|e| match &e.event {
                Event::ProviderCapabilities { capabilities } => capabilities.attachments,
                other => panic!("capabilities expected, got {other:?}"),
            })
            .collect();
        assert_eq!(attachments, [Some(true), Some(false), None]);
        let again = serde_json::to_string(&events[2]).expect("encode");
        assert!(!again.contains("attachments"), "{again}");
        let original: Vec<serde_json::Value> =
            serde_json::from_str(&text("provider-capabilities-attachments.json")).expect("json");
        for (event, original) in events.iter().zip(&original) {
            assert_eq!(&serde_json::to_value(event).expect("encode"), original);
        }
    }

    #[test]
    fn the_refusals_are_thirteen_different_sentences_and_none_is_the_old_daemons() {
        let sentences: Vec<String> = errors("attachment-errors.json")
            .into_iter()
            .map(|e| {
                assert_eq!(e.code, "invalid_request");
                assert!(!e.retryable);
                e.message
            })
            .collect();
        assert_eq!(
            sentences,
            [
                ATTACHMENT_TOO_LARGE,
                ATTACHMENT_EMPTY,
                INVALID_ATTACHMENT_NAME,
                TOO_MANY_UPLOADS,
                INVALID_UPLOAD,
                INVALID_UPLOAD_OFFSET,
                INVALID_UPLOAD_DATA,
                UPLOAD_EXCEEDS_SIZE,
                UPLOAD_INCOMPLETE,
                ATTACHMENT_CHECKSUM_MISMATCH,
                INVALID_ATTACHMENT,
                TOO_MANY_ATTACHMENTS,
                ATTACHMENTS_UNSUPPORTED,
            ]
        );
        let unique: HashSet<&String> = sentences.iter().collect();
        assert_eq!(unique.len(), sentences.len());
        assert!(!sentences.iter().any(|s| s == UNKNOWN_COMMAND_TYPE));
        let old = &errors_of_one("attachment-old-daemon-unknown-type.json");
        assert_eq!(
            (old.code.as_str(), old.message.as_str()),
            ("invalid_request", UNKNOWN_COMMAND_TYPE)
        );
    }

    fn errors_of_one(name: &str) -> ErrorBody {
        match serde_json::from_str(&text(name)).expect("decode") {
            ServerFrame::Reply(Reply::Error { error, .. }) => error,
            other => panic!("error expected, got {other:?}"),
        }
    }

    #[test]
    fn the_largest_chunk_frame_is_far_below_the_frame_limit() {
        let bytes: Vec<u8> = (0..ATTACHMENT_CHUNK_MAX_BYTES)
            .map(|n| (n * 7 % 256) as u8)
            .collect();
        let frame = serde_json::to_string(&ThreadCommand::AttachmentChunk {
            // Ids a client would never make: far longer than any real one.
            request_id: "q".repeat(512),
            upload_id: format!("u-{}", "f".repeat(32)),
            offset: u64::MAX,
            data: encode_chunk(&bytes),
        })
        .expect("encode");
        assert!(
            frame.len() < MAX_FRAME_BYTES - 20_000,
            "{} bytes",
            frame.len()
        );
        assert!(
            frame.len() > 43_000,
            "it really carries the base64: {}",
            frame.len()
        );
        // The next size up would not leave that room: why 32 KiB is the limit and not 48.
        let big = encode_chunk(&vec![0u8; 48 * 1024]);
        assert!(
            big.len() >= MAX_FRAME_BYTES,
            "48 KiB of base64 is the whole frame"
        );
    }

    /// The longest attachment the daemon can store: a 255-byte name of quotes (escaped, 510), a
    /// 127-byte media type, a 1 GiB size, the full id and hash.
    fn worst_attachment() -> AttachmentSummary {
        AttachmentSummary {
            attachment_id: format!("a-{}", "f".repeat(32)),
            name: "\"".repeat(255),
            size: 1_073_741_824,
            media_type: Some(format!("a/{}", "b".repeat(125))),
            sha256: "f".repeat(64),
        }
    }

    #[test]
    fn the_worst_case_frames_with_the_most_files_a_daemon_may_take_all_fit() {
        use emza_protocol::{
            ATTACHMENT_MAX_PER_MESSAGE_CEILING, RunStatus, RunSummary, ThreadHistory,
        };
        let worst = vec![worst_attachment(); ATTACHMENT_MAX_PER_MESSAGE_CEILING as usize];
        // What the 48 KiB message limit lets through after escaping: 24 576 quotes.
        let text = "\"".repeat(24_576);
        let ack = |result: AckResult| {
            serde_json::to_string(&ServerFrame::Reply(Reply::Ack {
                request_id: "q".repeat(64),
                result,
            }))
            .expect("encode")
            .len()
                + 1
        };
        // 1. The ack of run.start: the run handle and the list.
        let echo = ack(AckResult {
            run_id: Some(format!("t-{}:r-{}", "f".repeat(32), "f".repeat(32))),
            attachments: Some(worst.clone()),
            ..AckResult::default()
        });
        // 2. A history page that holds that message: one run with 48 KiB of text and the list.
        let history = ack(AckResult {
            history: Some(ThreadHistory {
                runs: vec![RunSummary {
                    run_id: format!("t-{}:r-{}", "f".repeat(32), "f".repeat(32)),
                    state: RunStatus::Completed,
                    user_text: Some(text.clone()),
                    created_at: "2026-12-03T10:00:00.000Z".into(),
                    last_seq: u64::MAX,
                    duration_ms: Some(u64::MAX),
                    attachments: worst.clone(),
                    snapshot: None,
                }],
                next_before: Some(format!("t-{}:r-{}", "f".repeat(32), "f".repeat(32))),
            }),
            ..AckResult::default()
        });
        // 3. The line a provider is started with (emza-sdk's HostCommand::Start has the same shape).
        let start = serde_json::to_string(&serde_json::json!({
            "type": "start",
            "run_id": format!("r-{}", "f".repeat(32)),
            "text": text,
            "attachments": worst.iter().map(|a| serde_json::json!({
                "attachment_id": a.attachment_id,
                "name": a.name,
                "size": a.size,
                "media_type": a.media_type,
                "sha256": a.sha256,
            })).collect::<Vec<_>>(),
        }))
        .expect("encode")
        .len()
            + 1;
        println!(
            "worst case with 16 files: echo {echo}, history {history}, start line {start} of {MAX_FRAME_BYTES}"
        );
        for (what, size) in [
            ("run.start ack", echo),
            ("history page", history),
            ("provider start line", start),
        ] {
            assert!(size < MAX_FRAME_BYTES, "{what}: {size} bytes");
        }
        // The limit is real: with 24 files the largest of them would not fit.
        let more = vec![worst_attachment(); 24];
        let start_24 = text.len() * 2 + more.len() * 812;
        assert!(
            start_24 > MAX_FRAME_BYTES - 200,
            "24 files would not fit: {start_24}"
        );
        assert_eq!(ATTACHMENT_MAX_PER_MESSAGE_CEILING, 16);
    }

    #[test]
    fn a_summary_is_built_with_default() {
        let a = AttachmentSummary {
            attachment_id: "a-1".into(),
            name: "n".into(),
            ..Default::default()
        };
        assert_eq!((a.size, a.media_type.as_deref()), (0, None));
    }
}
