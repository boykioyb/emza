//! M2-T08a acceptance with the real T09 client over a real Unix socket (no mocks of the link):
//! ordered events, and reconnect + resubscribe after the daemon goes away.
#![allow(clippy::expect_used, clippy::panic)]

use emza_client::uds::UdsTransport;
use emza_client::{Client, ClientEvent, ConnectionState};
use emza_protocol::{AckResult, Event, Reply};
use emza_transport::memory::MemoryBackend;
use emza_transport::{Backend, NullLog, Server, bind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Daemon {
    server: Arc<Server>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Daemon {
    fn start(path: &Path, backend: Arc<dyn Backend>) -> Self {
        let server = Arc::new(bind(path, backend, Arc::new(NullLog)).expect("bind"));
        let s2 = Arc::clone(&server);
        let thread = Some(std::thread::spawn(move || {
            s2.serve().expect("serve");
        }));
        Self { server, thread }
    }
    /// Stops accepting, drops every connection, removes the socket file.
    fn kill(mut self) {
        self.server.stop_handle().stop();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn sock(tag: &str) -> PathBuf {
    PathBuf::from(format!("/tmp/emza-h-{}-{tag}/s.sock", std::process::id()))
}

/// Polls with real time (the client takes `now_ms`) until `done` or 10 s.
fn pump(
    c: &mut Client<UdsTransport>,
    t0: Instant,
    out: &mut Vec<ClientEvent>,
    done: impl Fn(&[ClientEvent]) -> bool,
) {
    while t0.elapsed() < Duration::from_secs(10) {
        out.extend(c.poll(u64::try_from(t0.elapsed().as_millis()).expect("ms")));
        if done(out) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("timeout; got {out:?}");
}

fn applied(out: &[ClientEvent]) -> Vec<(u64, &Event)> {
    out.iter()
        .filter_map(|e| match e {
            ClientEvent::Applied(env) => Some((env.seq, &env.event)),
            _ => None,
        })
        .collect()
}

fn start_run(
    c: &mut Client<UdsTransport>,
    backend: &MemoryBackend,
    out: &mut Vec<ClientEvent>,
) -> String {
    let t = backend.thread_create("g1", None, "Chat").expect("thread");
    c.start_run(&t.thread_id, "hi").expect("start");
    let t0 = Instant::now();
    loop {
        out.extend(c.poll(0));
        for r in c.take_replies() {
            if let Reply::Ack {
                result: AckResult {
                    run_id: Some(run), ..
                },
                ..
            } = r
            {
                return run;
            }
        }
        assert!(
            t0.elapsed() < Duration::from_secs(5),
            "no ack for run.start"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn client_gets_ordered_events_over_a_real_uds() {
    let path = sock("order");
    let backend = Arc::new(MemoryBackend::new(8, Duration::from_millis(15)));
    let d = Daemon::start(&path, backend.clone());
    let mut c = Client::new(UdsTransport::connect(&path).expect("connect"));
    let mut out = Vec::new();
    let run = start_run(&mut c, &backend, &mut out);
    let t0 = Instant::now();
    pump(&mut c, t0, &mut out, |o| {
        applied(o)
            .iter()
            .any(|(_, e)| matches!(e, Event::RunCompleted))
    });
    let ev = applied(&out);
    assert_eq!(
        ev.iter().map(|(s, _)| *s).collect::<Vec<_>>(),
        (1..=11).collect::<Vec<u64>>()
    );
    assert!(matches!(ev[0].1, Event::RunStarted { .. }));
    assert_eq!(c.last_seq(&run), Some(11));
    assert_eq!(c.state(), ConnectionState::Connected);
    d.kill();
    let _ = std::fs::remove_dir_all(path.parent().expect("dir"));
}

#[test]
fn daemon_gone_client_reconnects_and_resubscribes_without_loss_or_duplicates() {
    let path = sock("reco");
    // Slow run: ~40 events over ~1.2 s, so the socket dies mid-stream.
    let backend = Arc::new(MemoryBackend::new(40, Duration::from_millis(30)));
    let d1 = Daemon::start(&path, backend.clone());
    let mut c = Client::new(UdsTransport::connect(&path).expect("connect"));
    let mut out = Vec::new();
    let run = start_run(&mut c, &backend, &mut out);
    let t0 = Instant::now();
    pump(&mut c, t0, &mut out, |o| applied(o).len() >= 5);
    let before = applied(&out).len();
    assert!(before < 42, "must still be streaming when the daemon dies");

    d1.kill(); // socket file removed, every connection closed; the run lives on in the backend
    pump(&mut c, t0, &mut out, |o| {
        o.iter()
            .any(|e| matches!(e, ClientEvent::State(ConnectionState::Reconnecting { .. })))
    });
    assert!(
        out.iter()
            .any(|e| matches!(e, ClientEvent::State(ConnectionState::Disconnected)))
    );

    // Daemon comes back on the same path with the same backend; client retries after 1 s backoff.
    let d2 = Daemon::start(&path, backend.clone());
    pump(&mut c, t0, &mut out, |o| {
        o.iter().any(|e| matches!(e, ClientEvent::Resumed))
    });
    pump(&mut c, t0, &mut out, |o| {
        applied(o)
            .iter()
            .any(|(_, e)| matches!(e, Event::RunCompleted))
    });

    let seqs: Vec<u64> = applied(&out).iter().map(|(s, _)| *s).collect();
    assert_eq!(
        seqs,
        (1..=43).collect::<Vec<u64>>(),
        "every seq exactly once, in order: {seqs:?}"
    );
    assert_eq!(c.last_seq(&run), Some(43));
    assert_eq!(c.state(), ConnectionState::Connected);
    let pos = |pred: fn(&ClientEvent) -> bool| out.iter().position(pred).expect("event");
    assert!(
        pos(|e| matches!(e, ClientEvent::State(ConnectionState::Disconnected)))
            < pos(|e| matches!(e, ClientEvent::Resumed)),
        "disconnected → reconnecting → resumed order"
    );
    d2.kill();
    let _ = std::fs::remove_dir_all(path.parent().expect("dir"));
}
