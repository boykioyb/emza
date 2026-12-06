//! M2-T09b: `UdsTransport` + `Client` against a scripted socket peer (no daemon needed).
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns
use emza_client::uds::UdsTransport;
use emza_client::{Client, ClientEvent, ConnectionState, LeaderSet};
use emza_protocol::{AccountMode, Event, Reply};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const EV1: &str = r#"{"event_id":"e1","run_id":"r-1","seq":1,"occurred_at":"2026-12-01T09:00:00Z","type":"run.started","thread_id":"t-1"}"#;
const EV2: &str = r#"{"event_id":"e2","run_id":"r-1","seq":2,"occurred_at":"2026-12-01T09:00:01Z","type":"future.thing","x":1}"#;

/// Temp dir removed on drop; short path (UDS paths are limited to ~100 bytes).
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("emza-uds-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).expect("mkdir");
        Self(p)
    }
    fn sock(&self) -> PathBuf {
        self.0.join("s.sock")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn pump(c: &mut Client<UdsTransport>, done: impl Fn(&[ClientEvent]) -> bool) -> Vec<ClientEvent> {
    let t0 = Instant::now();
    let mut all = Vec::new();
    while t0.elapsed() < Duration::from_secs(5) {
        let now = u64::try_from(t0.elapsed().as_millis()).expect("ms");
        all.extend(c.poll(now));
        if done(&all) {
            return all;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("timeout; got {all:?}");
}

fn applied(evs: &[ClientEvent]) -> usize {
    evs.iter()
        .filter(|e| matches!(e, ClientEvent::Applied(_)))
        .count()
}

#[test]
fn replies_reach_the_ui_and_never_look_like_events() {
    let d = Dir::new("replies");
    let l = UnixListener::bind(d.sock()).expect("bind");
    let peer = std::thread::spawn(move || {
        let (s, _) = l.accept().expect("accept");
        let mut w = s.try_clone().expect("clone");
        let mut r = BufReader::new(s);
        let mut rids = Vec::new();
        for _ in 0..3 {
            let mut line = String::new();
            r.read_line(&mut line).expect("read");
            let v: serde_json::Value = serde_json::from_str(&line).expect("json");
            rids.push(v["request_id"].as_str().expect("rid").to_owned());
        }
        let out = format!(
            concat!(
                r#"{{"type":"ack","request_id":"{}","result":{{"threads":[{{"thread_id":"t-1","group_id":"g","title":"a"}}]}}}}"#,
                "\n",
                r#"{{"type":"ack","request_id":"{}","result":{{"thread":{{"thread_id":"t-2","group_id":"g","title":"b"}}}}}}"#,
                "\n",
                r#"{{"type":"ack","request_id":"{}","result":{{"run_id":"r-1"}}}}"#,
                "\n",
                r#"{{"type":"error","request_id":null,"error":{{"code":"invalid_request","message":"x","retryable":false}}}}"#,
                "\n",
                "not json\n{}\n{}\n"
            ),
            rids[0], rids[1], rids[2], EV1, EV2
        );
        w.write_all(out.as_bytes()).expect("write");
        std::thread::sleep(Duration::from_millis(300));
    });
    let mut c = Client::new(UdsTransport::connect(d.sock()).expect("connect"));
    let r_list = c.list_threads(None).expect("list");
    let r_create = c.create_thread("g", "b").expect("create");
    let r_run = c.start_run("t-1", "xin chào").expect("run");
    let evs = pump(&mut c, |e| applied(e) == 2);
    // The unknown event type is applied (cursor advances); reply frames are not events.
    assert!(matches!(&evs[1], ClientEvent::Applied(e) if e.event == Event::Unknown));
    assert!(
        !evs.iter().any(|e| matches!(e, ClientEvent::State(_))),
        "a reply must not drop the link"
    );
    assert_eq!(c.state(), ConnectionState::Connected);
    let replies = c.take_replies();
    assert_eq!(replies.len(), 4);
    let ack = |rid: &str| {
        replies
            .iter()
            .find_map(|r| match r {
                Reply::Ack { request_id, result } if request_id == rid => Some(result.clone()),
                _ => None,
            })
            .expect("ack")
    };
    assert_eq!(ack(&r_list).threads.expect("threads")[0].thread_id, "t-1");
    assert_eq!(ack(&r_create).thread.expect("thread").title, "b");
    assert_eq!(ack(&r_run).run_id.as_deref(), Some("r-1"));
    assert!(replies.iter().any(|r| matches!(
        r,
        Reply::Error {
            request_id: None,
            ..
        }
    )));
    assert!(c.take_replies().is_empty(), "replies are taken once");
    assert_eq!(c.last_seq("r-1"), Some(2));
    peer.join().expect("peer");
}

#[test]
fn thread_commands_are_sent_in_the_protocol_shape() {
    let d = Dir::new("shape");
    let l = UnixListener::bind(d.sock()).expect("bind");
    let peer = std::thread::spawn(move || {
        let (s, _) = l.accept().expect("accept");
        let mut r = BufReader::new(s);
        let (mut a, mut b) = (String::new(), String::new());
        r.read_line(&mut a).expect("read");
        r.read_line(&mut b).expect("read");
        (a, b)
    });
    let mut c = Client::new(UdsTransport::connect(d.sock()).expect("connect"));
    c.list_threads(Some("g-1")).expect("list");
    c.create_thread("g-1", "Thử tiếng Việt").expect("create");
    let (a, b) = peer.join().expect("peer");
    assert_eq!(
        a.trim(),
        r#"{"type":"thread.list","request_id":"req-1","group_id":"g-1"}"#
    );
    assert_eq!(
        b.trim(),
        r#"{"type":"thread.create","request_id":"req-2","group_id":"g-1","title":"Thử tiếng Việt"}"#
    );
}

#[test]
fn package_list_is_sent_in_the_protocol_shape() {
    let d = Dir::new("package-shape");
    let l = UnixListener::bind(d.sock()).expect("bind");
    let peer = std::thread::spawn(move || {
        let (s, _) = l.accept().expect("accept");
        let mut r = BufReader::new(s);
        let mut line = String::new();
        r.read_line(&mut line).expect("read");
        line.trim().to_owned()
    });
    let mut c = Client::new(UdsTransport::connect(d.sock()).expect("connect"));
    c.package_list(Some("emza/mock"), Some(25)).expect("send");
    assert_eq!(
        peer.join().expect("peer"),
        r#"{"type":"package.list","request_id":"req-1","after":"emza/mock","limit":25}"#
    );
}

#[test]
fn account_and_leader_commands_are_sent_in_the_protocol_shape() {
    let d = Dir::new("account-leader-shape");
    let l = UnixListener::bind(d.sock()).expect("bind");
    let peer = std::thread::spawn(move || {
        let (s, _) = l.accept().expect("accept");
        let mut r = BufReader::new(s);
        let (mut a, mut b) = (String::new(), String::new());
        r.read_line(&mut a).expect("read account");
        r.read_line(&mut b).expect("read leader");
        (a, b)
    });
    let mut c = Client::new(UdsTransport::connect(d.sock()).expect("connect"));
    c.account_list(None, Some(10)).expect("send account");
    c.leader_get("p-1").expect("send leader");
    let (a, b) = peer.join().expect("peer");
    assert_eq!(
        a.trim(),
        r#"{"type":"account.list","request_id":"req-1","limit":10}"#
    );
    assert_eq!(
        b.trim(),
        r#"{"type":"leader.get","request_id":"req-2","project_id":"p-1"}"#
    );
}

#[test]
fn account_and_leader_mutation_commands_are_sent_in_the_protocol_shape() {
    let d = Dir::new("account-leader-mutations");
    let l = UnixListener::bind(d.sock()).expect("bind");
    let peer = std::thread::spawn(move || {
        let (s, _) = l.accept().expect("accept");
        let mut r = BufReader::new(s);
        (0..5)
            .map(|_| {
                let mut line = String::new();
                r.read_line(&mut line).expect("read");
                line.trim().to_owned()
            })
            .collect::<Vec<_>>()
    });
    let mut c = Client::new(UdsTransport::connect(d.sock()).expect("connect"));
    c.account_create("mock", "work", AccountMode::Subscription)
        .expect("create");
    c.account_check("acct-1").expect("check");
    c.account_remove("acct-1", 7).expect("remove");
    c.account_models("acct-1", true, None, Some(10))
        .expect("models");
    c.leader_set(
        "p-1",
        &LeaderSet {
            name: "Leader One".into(),
            provider: "mock".into(),
            account_id: Some("acct-1".into()),
            default_model: Some("model-a".into()),
            avatar_key: Some("leader".into()),
            expected_bot_version: Some(3),
        },
    )
    .expect("leader set");
    let lines = peer.join().expect("peer");
    assert_eq!(
        lines,
        [
            r#"{"type":"account.create","request_id":"req-1","provider":"mock","label":"work","mode":"subscription"}"#,
            r#"{"type":"account.check","request_id":"req-2","account_id":"acct-1"}"#,
            r#"{"type":"account.remove","request_id":"req-3","account_id":"acct-1","expected_version":7}"#,
            r#"{"type":"account.models","request_id":"req-4","account_id":"acct-1","refresh":true,"limit":10}"#,
            r#"{"type":"leader.set","request_id":"req-5","project_id":"p-1","name":"Leader One","provider":"mock","account_id":"acct-1","default_model":"model-a","avatar_key":"leader","expected_bot_version":3}"#,
        ]
    );
}

#[test]
fn a_list_page_is_sent_with_before_and_limit_and_the_first_page_is_the_old_frame() {
    let d = Dir::new("page");
    let l = UnixListener::bind(d.sock()).expect("bind");
    let peer = std::thread::spawn(move || {
        let (s, _) = l.accept().expect("accept");
        let mut r = BufReader::new(s);
        let (mut a, mut b) = (String::new(), String::new());
        r.read_line(&mut a).expect("read");
        r.read_line(&mut b).expect("read");
        (a, b)
    });
    let mut c = Client::new(UdsTransport::connect(d.sock()).expect("connect"));
    c.list_threads_page(None, None, None).expect("first page");
    c.list_threads_page(Some("g-1"), Some("100:0:t-a"), Some(50))
        .expect("next page");
    let (a, b) = peer.join().expect("peer");
    assert_eq!(
        a.trim(),
        r#"{"type":"thread.list","request_id":"req-1","group_id":null}"#,
        "no paging field: exactly what a pre-paging client sends"
    );
    assert_eq!(
        b.trim(),
        r#"{"type":"thread.list","request_id":"req-2","group_id":"g-1","before":"100:0:t-a","limit":50}"#
    );
}

#[test]
fn peer_close_is_reported_and_commands_are_locked_while_down() {
    let d = Dir::new("down");
    let l = UnixListener::bind(d.sock()).expect("bind");
    let mut c = Client::new(UdsTransport::connect(d.sock()).expect("connect"));
    drop(l.accept().expect("accept")); // peer closes at once
    let evs = pump(&mut c, |e| {
        e.iter()
            .any(|x| matches!(x, ClientEvent::State(ConnectionState::Reconnecting { .. })))
    });
    assert!(
        evs.iter()
            .any(|e| matches!(e, ClientEvent::State(ConnectionState::Disconnected)))
    );
    assert!(c.list_threads(None).is_err(), "send is locked while down");
    assert!(c.take_replies().is_empty());
}
