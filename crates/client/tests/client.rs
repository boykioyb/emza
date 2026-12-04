//! M2-T09 acceptance, driven by the T02 fixtures through a mock transport.
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns
use emza_client::*;
use emza_protocol::{
    AckResult, Command, ErrorBody, EventEnvelope, Reply, ThreadCommand, error_code,
};
use std::collections::VecDeque;

fn fixture(name: &str) -> Vec<EventEnvelope> {
    let p = format!(
        "{}/../protocol/tests/fixtures/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(p).expect("fixture")).expect("parse")
}

#[derive(Debug, Default)]
struct Mock {
    inbox: VecDeque<Result<EventEnvelope, TransportError>>,
    sent: Vec<Command>,
    reconnect_fails: u32,
    reconnects: u32,
    down: bool,
    replies: Vec<Reply>,
    threads: Vec<ThreadCommand>,
}

impl Transport for Mock {
    fn send(&mut self, cmd: Command) -> Result<(), TransportError> {
        if self.down {
            return Err(TransportError);
        }
        self.sent.push(cmd);
        Ok(())
    }
    fn try_recv(&mut self) -> Result<Option<EventEnvelope>, TransportError> {
        match self.inbox.pop_front() {
            Some(Ok(e)) => Ok(Some(e)),
            Some(Err(e)) => {
                self.down = true;
                Err(e)
            }
            None => Ok(None),
        }
    }
    fn take_replies(&mut self) -> Vec<Reply> {
        std::mem::take(&mut self.replies)
    }
    fn send_thread(&mut self, cmd: ThreadCommand) -> Result<(), TransportError> {
        if self.down {
            return Err(TransportError);
        }
        self.threads.push(cmd);
        Ok(())
    }
    fn reconnect(&mut self) -> Result<(), TransportError> {
        self.reconnects += 1;
        if self.reconnect_fails > 0 {
            self.reconnect_fails -= 1;
            return Err(TransportError);
        }
        self.down = false;
        Ok(())
    }
}

fn applied(v: &[ClientEvent]) -> Vec<u64> {
    v.iter()
        .filter_map(|e| match e {
            ClientEvent::Applied(x) => Some(x.seq),
            _ => None,
        })
        .collect()
}

fn feed(c: &mut Client<Mock>, evs: impl IntoIterator<Item = EventEnvelope>) {
    c.transport_mut().inbox.extend(evs.into_iter().map(Ok));
}

#[test]
fn normal_run_applies_in_order() {
    let evs = fixture("normal-run");
    let n = evs.len() as u64;
    let mut c = Client::new(Mock::default());
    // T09-F01: only a subscribed (or started) run is tracked, so the test subscribes first.
    c.subscribe(&evs[0].run_id, None).expect("subscribe");
    feed(&mut c, evs);
    let out = c.poll(0);
    assert_eq!(applied(&out), (1..=n).collect::<Vec<_>>());
}

#[test]
fn duplicates_are_dropped() {
    let mut c = Client::new(Mock::default());
    let evs = fixture("duplicate-events");
    c.subscribe(&evs[0].run_id, None).expect("subscribe");
    feed(&mut c, evs);
    let seqs = applied(&c.poll(0));
    let mut sorted = seqs.clone();
    sorted.dedup();
    assert_eq!(seqs, sorted);
    assert!(seqs.windows(2).all(|w| w[1] == w[0] + 1));
}

#[test]
fn unknown_event_is_applied_and_keeps_cursor() {
    let evs = fixture("unknown-event");
    let n = evs.len() as u64;
    let run = evs[0].run_id.clone();
    let mut c = Client::new(Mock::default());
    c.subscribe(&run, None).expect("subscribe");
    feed(&mut c, evs);
    assert_eq!(applied(&c.poll(0)).len() as u64, n);
    assert_eq!(c.last_seq(&run), Some(n));
}

#[test]
fn gap_resubscribes_once_and_does_not_apply_out_of_order() {
    let evs = fixture("normal-run");
    let run = evs[0].run_id.clone();
    let mut c = Client::new(Mock::default());
    c.subscribe(&run, None).expect("subscribe");
    feed(&mut c, evs[..2].to_vec());
    feed(&mut c, evs[3..].to_vec()); // seq 3 missing
    let out = c.poll(0);
    assert_eq!(applied(&out), vec![1, 2]);
    let subs: Vec<_> = c
        .transport_mut()
        .sent
        .iter()
        .filter(|m| {
            matches!(
                m,
                Command::RunSubscribe {
                    since_seq: Some(2),
                    ..
                }
            )
        })
        .collect();
    assert_eq!(subs.len(), 1, "one resubscribe per gap episode");
    // server replays from 3
    feed(&mut c, evs[2..].to_vec());
    assert_eq!(
        applied(&c.poll(1)),
        (3..=evs.len() as u64).collect::<Vec<_>>()
    );
    assert_eq!(c.last_seq(&run), Some(evs.len() as u64));
}

#[test]
fn persistent_gap_ends_as_run_lost() {
    let evs = fixture("normal-run");
    let mut c = Client::new(Mock::default());
    c.subscribe(&evs[0].run_id, None).expect("subscribe");
    feed(&mut c, evs[..1].to_vec());
    c.poll(0);
    let mut lost = false;
    for _ in 0..200 {
        feed(&mut c, vec![evs[3].clone()]);
        lost |= c
            .poll(0)
            .iter()
            .any(|e| matches!(e, ClientEvent::RunLost { .. }));
    }
    assert!(lost, "never-resolved gap must surface Lost, not hang");
}

#[test]
fn disconnect_backoff_then_resume_with_since_seq() {
    let evs = fixture("normal-run");
    let run = evs[0].run_id.clone();
    let mut c = Client::new(Mock::default());
    c.subscribe(&run, None).expect("subscribe");
    feed(&mut c, evs[..3].to_vec());
    c.transport_mut().inbox.push_back(Err(TransportError));
    c.transport_mut().reconnect_fails = 2;
    let out = c.poll(0);
    assert_eq!(
        out.iter()
            .filter_map(|e| if let ClientEvent::State(s) = e {
                Some(*s)
            } else {
                None
            })
            .collect::<Vec<_>>(),
        vec![
            ConnectionState::Disconnected,
            ConnectionState::Reconnecting {
                attempt: 1,
                retry_in_ms: 1_000
            }
        ]
    );
    assert_eq!(
        c.start_run("t1", "hi"),
        Err(ClientError::Disconnected),
        "send locked"
    );
    assert!(c.poll(999).is_empty(), "no retry before backoff elapsed");
    assert_eq!(c.transport_mut().reconnects, 0);
    // attempt 1 fails -> attempt 2 in 2s
    let out = c.poll(1_000);
    assert_eq!(
        out,
        vec![ClientEvent::State(ConnectionState::Reconnecting {
            attempt: 2,
            retry_in_ms: 2_000
        })]
    );
    // attempt 2 fails -> attempt 3 in 4s
    let out = c.poll(3_000);
    assert_eq!(
        out,
        vec![ClientEvent::State(ConnectionState::Reconnecting {
            attempt: 3,
            retry_in_ms: 4_000
        })]
    );
    // attempt 3 succeeds
    let out = c.poll(7_000);
    assert!(out.contains(&ClientEvent::Resumed));
    assert_eq!(c.state(), ConnectionState::Connected);
    assert!(c.transport_mut().sent.iter().any(|m| matches!(m,
        Command::RunSubscribe { run_id, since_seq: Some(3), .. } if *run_id == run)));
    // replay after resume has no duplicates
    feed(&mut c, evs.clone());
    assert_eq!(
        applied(&c.poll(7_001)),
        (4..=evs.len() as u64).collect::<Vec<_>>()
    );
}

#[test]
fn backoff_caps_at_15s_and_retry_now_resets() {
    let mut c = Client::new(Mock::default());
    c.transport_mut().inbox.push_back(Err(TransportError));
    c.transport_mut().reconnect_fails = 100;
    c.poll(0);
    let mut now = 0;
    let mut delays = vec![];
    for _ in 0..7 {
        now += match c.state() {
            ConnectionState::Reconnecting { retry_in_ms, .. } => retry_in_ms,
            _ => unreachable!(),
        };
        for e in c.poll(now) {
            if let ClientEvent::State(ConnectionState::Reconnecting { retry_in_ms, .. }) = e {
                delays.push(retry_in_ms);
            }
        }
    }
    assert_eq!(
        delays,
        vec![2_000, 4_000, 8_000, 15_000, 15_000, 15_000, 15_000]
    );
    c.retry_now(now);
    let before = c.transport_mut().reconnects;
    c.poll(now);
    assert_eq!(
        c.transport_mut().reconnects,
        before + 1,
        "retry_now tries immediately"
    );
}

#[test]
fn poll_is_bounded_per_call() {
    let mut c = Client::new(Mock::default());
    let evs: Vec<_> = (1..=1000u64)
        .map(|s| {
            let mut e = fixture("normal-run").remove(0);
            e.seq = s;
            e
        })
        .collect();
    c.subscribe(&evs[0].run_id, None).expect("subscribe");
    feed(&mut c, evs);
    assert_eq!(applied(&c.poll(0)).len(), POLL_BUDGET);
    assert_eq!(applied(&c.poll(0)).len(), POLL_BUDGET);
}

fn event_of(run: &str, seq: u64) -> EventEnvelope {
    let mut e = fixture("normal-run").remove(0);
    e.run_id = run.to_owned();
    e.event_id = format!("{run}-{seq}");
    e.seq = seq;
    e
}

fn subscribes(c: &mut Client<Mock>) -> Vec<(String, String, Option<u64>)> {
    c.transport_mut()
        .sent
        .iter()
        .filter_map(|m| match m {
            Command::RunSubscribe {
                request_id,
                run_id,
                since_seq,
            } => Some((request_id.clone(), run_id.clone(), *since_seq)),
            _ => None,
        })
        .collect()
}

/// T09-F01: a run nobody subscribed to or started has no cursor and no events applied.
#[test]
fn events_of_an_unsubscribed_run_are_ignored_and_make_no_cursor() {
    let mut c = Client::new(Mock::default());
    // 2 000 distinct runs, as a server that is wrong (or hostile) could send.
    for i in 0..2_000u64 {
        feed(&mut c, [event_of(&format!("ghost-{i}"), 1)]);
    }
    let mut got = 0;
    for _ in 0..10 {
        got += applied(&c.poll(0)).len();
    }
    assert_eq!(got, 0, "nothing applied");
    assert_eq!(c.tracked_runs(), 0, "and no cursor kept per run id");
    assert_eq!(c.last_seq("ghost-0"), None);
    // Subscribing is what starts tracking it.
    c.subscribe("ghost-0", None).expect("subscribe");
    assert_eq!(c.tracked_runs(), 1);
    feed(&mut c, [event_of("ghost-0", 1)]);
    assert_eq!(applied(&c.poll(1)), vec![1]);
}

/// The server subscribes the connection to a run it starts: the `ack` of `run.start` is what makes
/// the client track it, even when the first events are read in the same poll as the ack.
#[test]
fn the_ack_of_run_start_starts_tracking_its_run() {
    let mut c = Client::new(Mock::default());
    let rid = c.start_run("t1", "hi").expect("start");
    assert_eq!(c.tracked_runs(), 0, "not before the server answers");
    c.transport_mut().replies.push(Reply::Ack {
        request_id: rid,
        result: AckResult {
            run_id: Some("r-new".into()),
            ..AckResult::default()
        },
    });
    feed(&mut c, [event_of("r-new", 1), event_of("r-new", 2)]);
    assert_eq!(applied(&c.poll(0)), vec![1, 2]);
    // An ack for a request the client never made starts nothing.
    c.transport_mut().replies.push(Reply::Ack {
        request_id: "req-unknown".into(),
        result: AckResult {
            run_id: Some("r-other".into()),
            ..AckResult::default()
        },
    });
    feed(&mut c, [event_of("r-other", 1)]);
    assert!(applied(&c.poll(1)).is_empty());
    assert_eq!(c.tracked_runs(), 1);
}

/// T09-F02: after `RunLost` the run stays lost: later events are ignored (no new cursor, no new
/// gap, no second `RunLost`, no endless resubscribes) until the UI subscribes again.
#[test]
fn a_lost_run_stays_lost_until_the_ui_subscribes_again() {
    let mut c = Client::new(Mock::default());
    c.subscribe("r1", None).expect("subscribe");
    feed(&mut c, [event_of("r1", 1)]);
    c.poll(0);
    let mut lost = 0;
    // Seq 5.. forever, never 2..4.
    for seq in 5..405u64 {
        feed(&mut c, [event_of("r1", seq)]);
        lost += c
            .poll(0)
            .iter()
            .filter(|e| matches!(e, ClientEvent::RunLost { .. }))
            .count();
    }
    assert_eq!(lost, 1, "RunLost once, not 7 times");
    assert!(c.is_lost("r1"));
    let n = subscribes(&mut c).len();
    assert!(n <= 1 + MAX_RESYNC as usize, "{n} subscribes, not 25");
    assert_eq!(c.last_seq("r1"), Some(1), "the cursor is kept");
    // Retry: subscribing again tracks it again, from the cursor.
    c.subscribe("r1", None).expect("retry");
    assert!(!c.is_lost("r1"));
    assert_eq!(subscribes(&mut c).last().map(|s| s.2), Some(Some(1)));
    feed(&mut c, (2..=4).map(|s| event_of("r1", s)));
    assert_eq!(applied(&c.poll(1)), vec![2, 3, 4]);
    // A lost run is not resubscribed after a reconnect either.
    let mut c = Client::new(Mock::default());
    c.subscribe("r1", None).expect("subscribe");
    for seq in 5..405u64 {
        feed(&mut c, [event_of("r1", seq)]);
        c.poll(0);
    }
    assert!(c.is_lost("r1"));
    let before = subscribes(&mut c).len();
    c.transport_mut().inbox.push_back(Err(TransportError));
    c.poll(0);
    c.poll(1_000);
    assert_eq!(
        subscribes(&mut c).len(),
        before,
        "no resubscribe of a lost run"
    );
}

/// T09-F03: the server says it cannot replay the run (or does not know it): `RunLost`, once.
/// Other errors leave the run alone. The connection itself is never "lost": it retries forever
/// (`slice-1-screens.md` §7), so 200 failed reconnects stay `Reconnecting`.
#[test]
fn a_subscribe_the_server_refuses_ends_the_run_as_lost() {
    for code in [error_code::REPLAY_UNAVAILABLE, error_code::INVALID_REQUEST] {
        let mut c = Client::new(Mock::default());
        c.subscribe("r1", Some(3)).expect("subscribe");
        let rid = subscribes(&mut c)[0].0.clone();
        c.transport_mut().replies.push(Reply::Error {
            request_id: Some(rid),
            error: ErrorBody {
                code: code.into(),
                message: "no".into(),
                retryable: false,
            },
        });
        let out = c.poll(0);
        assert_eq!(
            out.iter()
                .filter(|e| matches!(e, ClientEvent::RunLost { run_id } if run_id == "r1"))
                .count(),
            1,
            "{code}"
        );
        assert!(c.is_lost("r1"));
        assert_eq!(c.take_replies().len(), 1, "the UI still gets the reply");
    }
    // Another error code, or an error for another command, does not end the run.
    let mut c = Client::new(Mock::default());
    c.subscribe("r1", None).expect("subscribe");
    let rid = subscribes(&mut c)[0].0.clone();
    for request_id in [Some(rid), Some("req-other".to_owned()), None] {
        c.transport_mut().replies.push(Reply::Error {
            request_id,
            error: ErrorBody {
                code: error_code::INTERNAL.into(),
                message: "no".into(),
                retryable: true,
            },
        });
    }
    assert!(c.poll(0).is_empty());
    assert!(!c.is_lost("r1"));
    // Never-ending reconnect is the specified behaviour.
    c.transport_mut().inbox.push_back(Err(TransportError));
    c.transport_mut().reconnect_fails = 1_000;
    c.poll(0);
    let mut now = 0;
    for _ in 0..200 {
        now += 15_000;
        c.poll(now);
    }
    assert!(matches!(
        c.state(),
        ConnectionState::Reconnecting { attempt: 201, .. }
    ));
}

/// T09-F04: `subscribe(run, Some(s))` below the applied cursor keeps the cursor, so the server's
/// replay of 1..=3 is not applied again.
#[test]
fn subscribing_with_an_older_cursor_does_not_apply_events_twice() {
    let mut c = Client::new(Mock::default());
    c.subscribe("r1", None).expect("subscribe");
    feed(&mut c, (1..=3).map(|s| event_of("r1", s)));
    assert_eq!(applied(&c.poll(0)), vec![1, 2, 3]);
    c.subscribe("r1", Some(0)).expect("again");
    assert_eq!(c.last_seq("r1"), Some(3));
    assert_eq!(
        subscribes(&mut c).last().map(|s| s.2),
        Some(Some(3)),
        "the server is asked from the cursor, not from 0"
    );
    feed(&mut c, (1..=5).map(|s| event_of("r1", s)));
    assert_eq!(applied(&c.poll(1)), vec![4, 5]);
    // A newer cursor still moves it forward (resume from a saved cursor).
    c.subscribe("r1", Some(9)).expect("newer");
    assert_eq!(c.last_seq("r1"), Some(9));
}

/// T02-F02 at the client boundary: `seq` 0, an empty id or an impossible time are dropped, counted,
/// and never move a cursor.
#[test]
fn invalid_envelopes_are_dropped_and_counted() {
    let mut c = Client::new(Mock::default());
    c.subscribe("r1", None).expect("subscribe");
    let mut zero = event_of("r1", 1);
    zero.seq = 0;
    let mut empty = event_of("r1", 1);
    empty.event_id.clear();
    let mut time = event_of("r1", 1);
    time.occurred_at = "2026-13-45T99:99:99Z".into();
    feed(&mut c, [zero, empty, time, event_of("r1", 1)]);
    assert_eq!(applied(&c.poll(0)), vec![1], "only the valid one");
    assert_eq!(c.rejected_events(), 3);
    assert_eq!(c.last_seq("r1"), Some(1));
}

// ── T16c ─────────────────────────────────────────────────────────────────────────────────────

fn refusal(rid: String, code: &str) -> Reply {
    Reply::Error {
        request_id: Some(rid),
        error: ErrorBody {
            code: code.into(),
            message: "no".into(),
            retryable: false,
        },
    }
}

#[test]
fn thread_history_sends_one_command_with_its_cursor_and_limit() {
    let mut c = Client::new(Mock::default());
    let rid = c.thread_history("t-1", None, None).expect("first page");
    let rid2 = c
        .thread_history("t-1", Some("t-1:r-3"), Some(20))
        .expect("next page");
    assert_ne!(rid, rid2);
    assert_eq!(
        c.transport_mut().threads,
        [
            ThreadCommand::History {
                request_id: rid,
                thread_id: "t-1".into(),
                before: None,
                limit: None
            },
            ThreadCommand::History {
                request_id: rid2,
                thread_id: "t-1".into(),
                before: Some("t-1:r-3".into()),
                limit: Some(20)
            },
        ]
    );
}

#[test]
fn a_refusal_that_arrives_after_the_subscribe_ack_still_ends_the_run_as_lost() {
    // The server acks `run.subscribe` first and only later finds the run lost (T16c).
    let mut c = Client::new(Mock::default());
    c.subscribe("r1", None).expect("subscribe");
    let rid = subscribes(&mut c)[0].0.clone();
    c.transport_mut().replies.push(Reply::Ack {
        request_id: rid.clone(),
        result: AckResult::default(),
    });
    assert!(c.poll(0).is_empty());
    assert!(!c.is_lost("r1"));
    c.transport_mut()
        .replies
        .push(refusal(rid, error_code::REPLAY_UNAVAILABLE));
    let out = c.poll(1);
    assert_eq!(
        out.iter()
            .filter(|e| matches!(e, ClientEvent::RunLost { run_id } if run_id == "r1"))
            .count(),
        1
    );
    assert!(c.is_lost("r1"));
}

#[test]
fn the_subscribe_sent_on_reconnect_can_also_end_the_run_as_lost() {
    let mut c = Client::new(Mock::default());
    c.subscribe("r1", Some(2)).expect("subscribe");
    c.transport_mut().inbox.push_back(Err(TransportError));
    c.poll(0); // link drops
    let out = c.poll(1_000); // reconnects and resubscribes
    assert!(out.iter().any(|e| matches!(e, ClientEvent::Resumed)));
    let resub = c
        .transport_mut()
        .sent
        .iter()
        .rev()
        .find_map(|cmd| match cmd {
            Command::RunSubscribe {
                request_id, run_id, ..
            } if run_id == "r1" => Some(request_id.clone()),
            _ => None,
        })
        .expect("resubscribe");
    c.transport_mut()
        .replies
        .push(refusal(resub, error_code::REPLAY_UNAVAILABLE));
    let out = c.poll(1_001);
    assert!(
        out.iter()
            .any(|e| matches!(e, ClientEvent::RunLost { run_id } if run_id == "r1")),
        "{out:?}"
    );
}

#[test]
fn a_finished_run_is_not_resubscribed_after_a_reconnect() {
    let evs = fixture("normal-run");
    let run = evs[0].run_id.clone();
    let mut c = Client::new(Mock::default());
    c.subscribe(&run, None).expect("subscribe");
    feed(&mut c, evs);
    c.poll(0); // the terminal event arrives
    c.transport_mut().inbox.push_back(Err(TransportError));
    c.poll(1);
    let before = c.transport_mut().sent.len();
    let out = c.poll(1_001);
    assert!(out.iter().any(|e| matches!(e, ClientEvent::Resumed)));
    assert_eq!(
        c.transport_mut().sent.len(),
        before,
        "nothing to resubscribe for a run that already ended"
    );
    // Asking again for it (history replay) starts a fresh cursor-based subscription.
    c.subscribe(&run, None).expect("subscribe again");
    assert!(c.transport_mut().sent.len() > before);
}

// ── ADR-0022: child threads and the old-daemon check ─────────────────────────────────────────

fn created(rid: &str, parent: Option<&str>) -> Reply {
    Reply::Ack {
        request_id: rid.to_owned(),
        result: AckResult {
            thread: Some(emza_protocol::ThreadSummary {
                thread_id: "t-new".into(),
                group_id: "g".into(),
                title: "con".into(),
                parent_id: parent.map(str::to_owned),
                ..Default::default()
            }),
            ..AckResult::default()
        },
    }
}

#[test]
fn create_thread_in_sends_the_parent_and_a_matching_ack_passes_through() {
    let mut c = Client::new(Mock::default());
    let rid = c
        .create_thread_in("g", Some("t-day"), "con")
        .expect("create");
    assert!(matches!(
        c.transport_mut().threads.last(),
        Some(ThreadCommand::Create { parent_id: Some(p), .. }) if p == "t-day"
    ));
    c.transport_mut().replies.push(created(&rid, Some("t-day")));
    c.poll(0);
    let replies = c.take_replies();
    assert!(matches!(&replies[..], [Reply::Ack { .. }]), "{replies:?}");
    // A root thread: no parent asked, none reported.
    let rid = c.create_thread("g", "gốc").expect("create root");
    c.transport_mut().replies.push(created(&rid, None));
    c.poll(1);
    assert!(matches!(&c.take_replies()[..], [Reply::Ack { .. }]));
}

#[test]
fn an_old_daemon_that_made_a_root_instead_of_the_child_is_reported_as_unsupported() {
    let mut c = Client::new(Mock::default());
    let rid = c
        .create_thread_in("g", Some("t-day"), "con")
        .expect("create");
    // An old daemon ignores `parent_id` and answers a perfectly good ack for a root thread.
    c.transport_mut().replies.push(created(&rid, None));
    c.poll(0);
    let replies = c.take_replies();
    match &replies[..] {
        [Reply::Error { request_id, error }] => {
            assert_eq!(request_id.as_deref(), Some(rid.as_str()));
            assert_eq!(error.code, error_code::UNSUPPORTED);
            assert!(!error.retryable);
        }
        other => panic!("expected one unsupported error, got {other:?}"),
    }
    // The check applies once: a later unrelated ack with the same id shape is left alone.
    let rid2 = c.create_thread("g", "gốc").expect("root");
    c.transport_mut().replies.push(created(&rid2, None));
    c.poll(1);
    assert!(matches!(&c.take_replies()[..], [Reply::Ack { .. }]));
}

#[test]
fn a_refusal_of_a_child_create_passes_through_and_forgets_the_request() {
    let mut c = Client::new(Mock::default());
    let rid = c
        .create_thread_in("g", Some("t-day"), "con")
        .expect("create");
    c.transport_mut().replies.push(Reply::Error {
        request_id: Some(rid.clone()),
        error: ErrorBody {
            code: error_code::INVALID_REQUEST.into(),
            message: "invalid parent thread".into(),
            retryable: false,
        },
    });
    c.poll(0);
    let replies = c.take_replies();
    assert!(
        matches!(&replies[..], [Reply::Error { error, .. }] if error.code == error_code::INVALID_REQUEST),
        "{replies:?}"
    );
}
