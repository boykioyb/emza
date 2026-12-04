//! Contract 10, client side: the group and feed calls, and what a daemon older than them looks
//! like. Nothing is invented: an old daemon's answer becomes `unsupported`, a refusal of content
//! stays what it is.
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns
use emza_client::*;
use emza_protocol::{
    AckResult, ErrorBody, Reply, ThreadCommand, ThreadListKind, ThreadSummary, error_code,
};
use std::collections::VecDeque;

#[derive(Debug, Default)]
struct Mock {
    sent: Vec<ThreadCommand>,
    replies: VecDeque<Reply>,
    drop_link: bool,
}

impl Transport for Mock {
    fn send(&mut self, _: emza_protocol::Command) -> Result<(), TransportError> {
        Ok(())
    }
    fn try_recv(&mut self) -> Result<Option<emza_protocol::EventEnvelope>, TransportError> {
        if std::mem::take(&mut self.drop_link) {
            return Err(TransportError);
        }
        Ok(None)
    }
    fn reconnect(&mut self) -> Result<(), TransportError> {
        Ok(())
    }
    fn send_thread(&mut self, cmd: ThreadCommand) -> Result<(), TransportError> {
        self.sent.push(cmd);
        Ok(())
    }
    fn take_replies(&mut self) -> Vec<Reply> {
        self.replies.drain(..).collect()
    }
}

fn error_reply(rid: &str, code: &str, message: &str) -> Reply {
    Reply::Error {
        request_id: Some(rid.to_owned()),
        error: ErrorBody {
            code: code.to_owned(),
            message: message.to_owned(),
            retryable: false,
        },
    }
}

fn ack(rid: &str, result: AckResult) -> Reply {
    Reply::Ack {
        request_id: rid.to_owned(),
        result,
    }
}

/// Delivers `reply` and returns what the UI would take.
fn deliver(c: &mut Client<Mock>, reply: Reply) -> Reply {
    c.transport_mut().replies.push_back(reply);
    c.poll(0);
    let mut taken = c.take_replies();
    assert_eq!(taken.len(), 1, "{taken:?}");
    taken.remove(0)
}

fn error_of(reply: &Reply) -> (&str, &str) {
    match reply {
        Reply::Error { error, .. } => (error.code.as_str(), error.message.as_str()),
        other => panic!("error expected, got {other:?}"),
    }
}

#[test]
fn the_calls_send_the_agreed_frames() {
    let mut c = Client::new(Mock::default());
    c.list_groups(None, None).expect("groups");
    c.list_groups(Some("1:g-a"), Some(20)).expect("groups page");
    c.create_group("Dự án Emza").expect("create");
    c.list_root_threads("g-1", None, Some(50)).expect("roots");
    c.list_child_threads("t-day", Some("g-1"), Some("2:t-a"), None)
        .expect("children");
    let sent = std::mem::take(&mut c.transport_mut().sent);
    assert_eq!(
        sent,
        vec![
            ThreadCommand::GroupList {
                request_id: "req-1".into(),
                before: None,
                limit: None,
                project_id: None
            },
            ThreadCommand::GroupList {
                request_id: "req-2".into(),
                before: Some("1:g-a".into()),
                limit: Some(20),
                project_id: None
            },
            ThreadCommand::GroupCreate {
                request_id: "req-3".into(),
                title: "Dự án Emza".into(),
                project_id: None
            },
            ThreadCommand::List {
                request_id: "req-4".into(),
                group_id: Some("g-1".into()),
                before: None,
                limit: Some(50),
                kind: Some(ThreadListKind::Roots),
                parent_id: None
            },
            ThreadCommand::List {
                request_id: "req-5".into(),
                group_id: Some("g-1".into()),
                before: Some("2:t-a".into()),
                limit: None,
                kind: Some(ThreadListKind::Children),
                parent_id: Some("t-day".into())
            },
        ]
    );
}

#[test]
fn the_plain_list_still_sends_no_kind() {
    let mut c = Client::new(Mock::default());
    c.list_threads(None).expect("list");
    let ThreadCommand::List {
        kind, parent_id, ..
    } = c.transport_mut().sent.remove(0)
    else {
        panic!("list expected");
    };
    assert_eq!((kind, parent_id), (None, None));
}

#[test]
fn an_old_daemon_that_does_not_know_group_list_is_reported_unsupported() {
    let mut c = Client::new(Mock::default());
    let rid = c.list_groups(None, None).expect("groups");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "unknown command type"),
    );
    assert_eq!(
        error_of(&got),
        (
            error_code::UNSUPPORTED,
            "the daemon does not support groups"
        )
    );
}

#[test]
fn an_old_daemon_that_does_not_know_group_create_is_reported_unsupported() {
    let mut c = Client::new(Mock::default());
    let rid = c.create_group("x").expect("create");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "unknown command type"),
    );
    assert_eq!(error_of(&got).0, error_code::UNSUPPORTED);
}

#[test]
fn a_new_daemon_refusing_a_title_or_a_cursor_stays_an_invalid_request() {
    let mut c = Client::new(Mock::default());
    let rid = c.create_group("").expect("create");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "invalid group title"),
    );
    assert_eq!(
        error_of(&got),
        (error_code::INVALID_REQUEST, "invalid group title")
    );
    let rid = c.list_groups(Some("garbage"), None).expect("groups");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "invalid cursor"),
    );
    assert_eq!(error_of(&got).1, "invalid cursor");
}

#[test]
fn a_group_ack_passes_through_untouched() {
    let mut c = Client::new(Mock::default());
    let rid = c.list_groups(None, None).expect("groups");
    let result = AckResult {
        groups: Some(Vec::new()),
        ..AckResult::default()
    };
    let got = deliver(&mut c, ack(&rid, result.clone()));
    assert_eq!(got, ack(&rid, result));
}

#[test]
fn a_roots_ack_with_the_echo_passes_through() {
    let mut c = Client::new(Mock::default());
    let rid = c.list_root_threads("g-1", None, None).expect("roots");
    let result = AckResult {
        threads: Some(vec![ThreadSummary::default()]),
        list_kind: Some(ThreadListKind::Roots),
        ..AckResult::default()
    };
    assert_eq!(
        deliver(&mut c, ack(&rid, result.clone())),
        ack(&rid, result)
    );
}

#[test]
fn an_old_daemons_flat_list_is_not_taken_for_roots_or_children() {
    // The old daemon ignored `kind` and answered the flat list: no `list_kind`. An empty one too.
    let mut c = Client::new(Mock::default());
    for (n, empty) in [false, true].into_iter().enumerate() {
        let rid = if n == 0 {
            c.list_root_threads("g-1", None, None).expect("roots")
        } else {
            c.list_child_threads("t-day", None, None, None)
                .expect("children")
        };
        let result = AckResult {
            threads: Some(if empty {
                Vec::new()
            } else {
                vec![ThreadSummary::default()]
            }),
            ..AckResult::default()
        };
        let got = deliver(&mut c, ack(&rid, result));
        assert_eq!(
            error_of(&got),
            (
                error_code::UNSUPPORTED,
                "the daemon cannot list threads by group or parent"
            )
        );
    }
}

#[test]
fn an_answer_of_another_kind_is_not_the_kind_asked_for() {
    let mut c = Client::new(Mock::default());
    let rid = c
        .list_child_threads("t-day", None, None, None)
        .expect("children");
    let result = AckResult {
        threads: Some(Vec::new()),
        list_kind: Some(ThreadListKind::Roots),
        ..AckResult::default()
    };
    assert_eq!(
        error_of(&deliver(&mut c, ack(&rid, result))).0,
        error_code::UNSUPPORTED
    );
}

#[test]
fn a_refusal_of_a_feed_request_passes_through_and_is_forgotten() {
    let mut c = Client::new(Mock::default());
    let rid = c.list_root_threads("g-1", None, None).expect("roots");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "invalid list request"),
    );
    assert_eq!(error_of(&got).1, "invalid list request");
    // A later ack with the same id (it cannot happen, but) is not vetted any more.
    let result = AckResult::default();
    assert_eq!(
        deliver(&mut c, ack(&rid, result.clone())),
        ack(&rid, result)
    );
}

#[test]
fn what_was_in_flight_when_the_link_dropped_is_not_vetted_afterwards() {
    let mut c = Client::new(Mock::default());
    let rid = c.list_groups(None, None).expect("groups");
    c.transport_mut().drop_link = true;
    c.poll(0);
    c.poll(1_000_000);
    assert_eq!(c.state(), ConnectionState::Connected);
    // The answer to a request of the dead connection never comes; if the same id turned up it is
    // an ordinary reply, not something to reinterpret.
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "unknown command type"),
    );
    assert_eq!(error_of(&got).0, error_code::INVALID_REQUEST);
}

#[test]
fn the_requests_kept_for_vetting_are_bounded() {
    let mut c = Client::new(Mock::default());
    let first = c.list_groups(None, None).expect("groups");
    for _ in 0..MAX_PENDING_REQUESTS + 10 {
        c.list_groups(None, None).expect("groups");
    }
    let got = deliver(
        &mut c,
        error_reply(&first, error_code::INVALID_REQUEST, "unknown command type"),
    );
    assert_eq!(
        error_of(&got).0,
        error_code::INVALID_REQUEST,
        "the oldest request was forgotten, so its answer is not reinterpreted"
    );
    let recent = format!("req-{}", MAX_PENDING_REQUESTS + 11);
    let got = deliver(
        &mut c,
        error_reply(&recent, error_code::INVALID_REQUEST, "unknown command type"),
    );
    assert_eq!(error_of(&got).0, error_code::UNSUPPORTED);
}
