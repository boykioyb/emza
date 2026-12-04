use p10_daemon_ipc::client::*;
use p10_daemon_ipc::proto::*;
use p10_daemon_ipc::{TempDir, tls};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type Shared<T> = Arc<Mutex<Vec<T>>>;

struct Daemon {
    dir: TempDir,
    child: Child,
}
impl Daemon {
    fn start_in(dir: TempDir, retention: usize, write_pki: bool) -> Daemon {
        if write_pki {
            tls::write_pki(&dir.0, &tls::gen_pki());
        }
        let _ = std::fs::remove_file(dir.0.join("ready"));
        let child = Command::new(env!("CARGO_BIN_EXE_p10-daemon"))
            .arg(&dir.0)
            .arg(retention.to_string())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let t0 = Instant::now();
        while !dir.0.join("ready").exists() {
            assert!(t0.elapsed() < Duration::from_secs(10), "daemon not ready");
            std::thread::sleep(Duration::from_millis(20));
        }
        Daemon { dir, child }
    }
    fn start(tag: &str, retention: usize) -> Daemon {
        Self::start_in(TempDir::new(tag), retention, true)
    }
    fn uds(&self) -> Target {
        Target::Uds(self.dir.0.join("daemon.sock"))
    }
    fn mtls_with(&self, client: Option<(Vec<u8>, Vec<u8>)>) -> Target {
        let port = std::fs::read_to_string(self.dir.0.join("tcp.port")).unwrap();
        Target::Mtls {
            addr: format!("127.0.0.1:{port}"),
            ca: std::fs::read(self.dir.0.join("ca.der")).unwrap(),
            client,
        }
    }
    fn mtls(&self) -> Target {
        let id = tls::read_ident(&self.dir.0, "client");
        self.mtls_with(Some((id.cert, id.key)))
    }
    fn target(&self, kind: &str) -> Target {
        if kind == "uds" {
            self.uds()
        } else {
            self.mtls()
        }
    }
    fn kill(mut self) -> TempDir {
        let _ = self.child.kill();
        let _ = self.child.wait();
        std::mem::replace(
            &mut self.dir,
            TempDir(std::path::PathBuf::from("/tmp/p10-moved-unused")),
        )
    }
}
impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

async fn status(t: &Target) -> Resp {
    let (mut c, _, _) = connect(t).await.unwrap();
    rpc(&mut c, &Req::Status).await.unwrap()
}
fn side_effect_lines(d: &Daemon) -> Vec<String> {
    std::fs::read_to_string(d.dir.0.join("side-effects.log"))
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

/// Spawn the UI as a separate OS process; collect "EV n" lines.
fn spawn_ui(
    d: &Daemon,
    kind: &str,
    after: u64,
    key: &str,
    ticks: u64,
    interval: u64,
) -> (Child, Shared<u64>, Shared<String>) {
    let mut ch = Command::new(env!("CARGO_BIN_EXE_p10-ui"))
        .args([
            d.dir.0.to_str().unwrap(),
            kind,
            &after.to_string(),
            key,
            &ticks.to_string(),
            &interval.to_string(),
        ])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let evs = Arc::new(Mutex::new(vec![]));
    let other = Arc::new(Mutex::new(vec![]));
    let (e2, o2) = (evs.clone(), other.clone());
    let out = ch.stdout.take().unwrap();
    std::thread::spawn(move || {
        for l in BufReader::new(out).lines().map_while(Result::ok) {
            if let Some(n) = l.strip_prefix("EV ") {
                e2.lock().unwrap().push(n.parse().unwrap());
            } else {
                o2.lock().unwrap().push(l);
            }
        }
    });
    (ch, evs, other)
}

/// Core P10 scenario. Job: `ticks` x `interval` ms. UI process is SIGKILLed mid-job, reopened later.
async fn close_ui_scenario(kind: &str, ticks: u64, interval: u64, away_ms: u64) {
    let d = Daemon::start(&format!("close-{kind}"), 100_000);
    let t = d.target(kind);
    let t_job = Instant::now();
    // UI #1: starts the job and streams
    let (mut ui1, evs1, _) = spawn_ui(&d, kind, 0, "job-A", ticks, interval);
    while evs1.lock().unwrap().len() < 5 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(t_job.elapsed() < Duration::from_secs(20));
    }
    ui1.kill().unwrap(); // "close the UI": SIGKILL, no goodbye
    ui1.wait().unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    let seen1 = evs1.lock().unwrap().clone();
    let last1 = *seen1.last().unwrap();
    let lines_at_kill = side_effect_lines(&d).len() as u64;
    println!(
        "[{kind}] UI#1 killed after cursor {last1}; side-effect lines at kill={lines_at_kill}"
    );

    // While UI is gone the job must keep progressing in the daemon
    tokio::time::sleep(Duration::from_millis(away_ms)).await;
    let lines_after = side_effect_lines(&d).len() as u64;
    let Resp::Status { latest, jobs, .. } = status(&t).await else {
        panic!()
    };
    println!(
        "[{kind}] while UI closed: side-effect lines {lines_at_kill} -> {lines_after}, daemon latest cursor {latest}, jobs={jobs:?}"
    );
    assert!(lines_after > lines_at_kill, "job stalled while UI closed");
    assert!(
        latest > last1,
        "daemon cursor did not advance while UI closed"
    );

    // UI #2 (reopen): resumes after last cursor seen by UI #1; does NOT start the job again ("-")
    let (mut ui2, evs2, other2) = spawn_ui(&d, kind, last1, "-", 0, 0);
    let st = ui2.wait().unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let seen2 = evs2.lock().unwrap().clone();
    println!(
        "[{kind}] UI#2 exit={st:?} replayed+live {} events: first={:?} last={:?} end={:?}",
        seen2.len(),
        seen2.first(),
        seen2.last(),
        other2.lock().unwrap()
    );
    assert!(st.success());
    // no loss / no duplicate across the two UI sessions
    let mut all = seen1.clone();
    all.extend(&seen2);
    let expected: Vec<u64> = (1..=ticks + 1).collect(); // ticks + 1 "done"
    assert_eq!(all, expected, "events lost or duplicated across UI restart");
    assert_eq!(seen2.first().copied(), Some(last1 + 1));
    // exactly one job, each tick executed exactly once
    let Resp::Status { jobs, .. } = status(&t).await else {
        panic!()
    };
    assert_eq!(jobs.len(), 1);
    assert!(jobs[0].done && jobs[0].ticks_done == ticks);
    let lines = side_effect_lines(&d);
    assert_eq!(lines.len() as u64, ticks);
    let uniq: std::collections::HashSet<_> = lines.iter().collect();
    assert_eq!(uniq.len() as u64, ticks, "tick executed twice");
    println!(
        "[{kind}] total={ticks}s*{interval}ms wall={:?} events={} side_effects={} jobs=1",
        t_job.elapsed(),
        all.len(),
        lines.len()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn close_ui_job_continues_replay_uds_30s() {
    close_ui_scenario("uds", 60, 500, 8000).await
}

#[tokio::test(flavor = "multi_thread")]
async fn close_ui_job_continues_replay_mtls_30s() {
    close_ui_scenario("mtls", 60, 500, 8000).await
}

#[tokio::test(flavor = "multi_thread")]
async fn socket_drop_reconnect_loop_no_loss_no_dup() {
    for kind in ["uds", "mtls"] {
        let d = Daemon::start(&format!("drop-{kind}"), 100_000);
        let t = d.target(kind);
        let (mut c, _, _) = connect(&t).await.unwrap();
        rpc(
            &mut c,
            &Req::StartJob {
                key: "j".into(),
                ticks: 100,
                interval_ms: 20,
            },
        )
        .await
        .unwrap();
        drop(c);
        let mut led = Ledger::default();
        let mut drops = 0;
        loop {
            // drop the socket every 7 events (abrupt close mid-stream)
            match stream_once(&t, &mut led, &Stop::AfterEvents(7), &mut |_| {})
                .await
                .unwrap()
            {
                Outcome::Dropped => drops += 1,
                o => panic!("unexpected {o:?}"),
            }
            if led.got.len() >= 101 {
                break;
            }
            if led.got.len() + 7 > 101 {
                // last partial leg: run to done
                assert_eq!(
                    stream_once(&t, &mut led, &Stop::JobDone, &mut |_| {})
                        .await
                        .unwrap(),
                    Outcome::Done
                );
                break;
            }
        }
        println!(
            "[{kind}] reconnects={drops} events={} dup_dropped={} gaps={}",
            led.got.len(),
            led.duplicates_dropped,
            led.gaps_detected
        );
        assert_eq!(led.got, (1..=101).collect::<Vec<u64>>());
        assert_eq!(led.duplicates_dropped, 0);
        assert_eq!(led.gaps_detected, 0);
        assert_eq!(side_effect_lines(&d).len(), 100);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn start_job_is_idempotent_across_reconnect_and_retry() {
    let d = Daemon::start("idem", 1000);
    let t = d.uds();
    let mut created = vec![];
    for _ in 0..5 {
        // simulated client timeout-retry / reconnect storm with the same key
        let (mut c, _, _) = connect(&t).await.unwrap();
        let Resp::JobStarted { created: c1, .. } = rpc(
            &mut c,
            &Req::StartJob {
                key: "same".into(),
                ticks: 10,
                interval_ms: 10,
            },
        )
        .await
        .unwrap() else {
            panic!()
        };
        created.push(c1);
    }
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(created, vec![true, false, false, false, false]);
    let Resp::Status { jobs, .. } = status(&t).await else {
        panic!()
    };
    assert_eq!(jobs.len(), 1);
    assert_eq!(side_effect_lines(&d).len(), 10);
}

#[tokio::test(flavor = "multi_thread")]
async fn gap_is_reported_not_silent_and_resync_works() {
    let d = Daemon::start("gap", 5); // retain only 5 events
    let t = d.uds();
    let (mut c, _, _) = connect(&t).await.unwrap();
    rpc(
        &mut c,
        &Req::StartJob {
            key: "g".into(),
            ticks: 20,
            interval_ms: 0,
        },
    )
    .await
    .unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let mut led = Ledger::default();
    let o = stream_once(&t, &mut led, &Stop::JobDone, &mut |_| {})
        .await
        .unwrap();
    let Outcome::Gap { oldest, latest } = o else {
        panic!("expected gap, got {o:?}")
    };
    assert!(oldest > 1 && latest == 21);
    assert_eq!(led.gaps_detected, 1);
    assert!(
        led.got.is_empty(),
        "must not deliver events as if contiguous after a gap"
    );
    // resync: snapshot, then continue from latest
    let Resp::Status {
        latest: l2, jobs, ..
    } = status(&t).await
    else {
        panic!()
    };
    led.last = l2;
    assert!(jobs[0].done);
    println!(
        "gap: requested after=0, oldest={oldest}, latest={latest}; resynced from snapshot cursor {l2}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn stale_cursor_replay_is_deduplicated_client_side() {
    let d = Daemon::start("dedup", 1000);
    let t = d.uds();
    let (mut c, _, _) = connect(&t).await.unwrap();
    rpc(
        &mut c,
        &Req::StartJob {
            key: "d".into(),
            ticks: 10,
            interval_ms: 0,
        },
    )
    .await
    .unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    let mut led = Ledger::default();
    let mut cnt = 0;
    // client "forgets" its cursor between sessions and replays from 0 twice (accidental duplicate delivery)
    for _ in 0..2 {
        let mut l2 = Ledger {
            epoch: led.epoch,
            ..Default::default()
        };
        stream_once(&t, &mut l2, &Stop::JobDone, &mut |_| cnt += 1)
            .await
            .unwrap();
        for c in l2.got {
            led.accept(c);
        }
        led.epoch = l2.epoch;
    }
    assert_eq!(led.got.len(), 11);
    assert_eq!(led.duplicates_dropped, 11);
    assert_eq!(cnt, 22); // transport delivered twice; ledger dropped and COUNTED the duplicates
}

#[tokio::test(flavor = "multi_thread")]
async fn mtls_rejects_bad_clients_before_application_layer() {
    let d = Daemon::start("mtls-neg", 1000);
    // (a) no client cert, (b) cert from untrusted CA, (c) client that does not trust the server CA
    let rogue = tls::gen_rogue_client();
    let wrong_ca = tls::gen_pki().ca;
    let port = std::fs::read_to_string(d.dir.0.join("tcp.port")).unwrap();
    let addr = format!("127.0.0.1:{port}");
    let good_ca = std::fs::read(d.dir.0.join("ca.der")).unwrap();
    let cases: Vec<(&str, Target)> = vec![
        (
            "no_client_cert",
            Target::Mtls {
                addr: addr.clone(),
                ca: good_ca.clone(),
                client: None,
            },
        ),
        (
            "untrusted_client_cert",
            Target::Mtls {
                addr: addr.clone(),
                ca: good_ca.clone(),
                client: Some((rogue.cert, rogue.key)),
            },
        ),
        (
            "client_distrusts_server",
            Target::Mtls {
                addr: addr.clone(),
                ca: wrong_ca,
                client: Some({
                    let i = tls::read_ident(&d.dir.0, "client");
                    (i.cert, i.key)
                }),
            },
        ),
    ];
    for (name, t) in cases {
        // TLS 1.3: a client-cert failure surfaces on first read, so exercise a full hello attempt
        let r = connect(&t).await;
        println!(
            "mtls case {name}: {:?}",
            r.as_ref()
                .map(|_| "CONNECTED")
                .map_err(|e| format!("{e:?}"))
        );
        assert!(r.is_err(), "{name} must not reach application layer");
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    // good client works; daemon counters prove rejects never produced app requests
    let Resp::Status {
        requests_total,
        tls_rejected,
        ..
    } = status(&d.mtls()).await
    else {
        panic!()
    };
    println!(
        "requests_total={requests_total} (hello+status of good client only) tls_rejected={tls_rejected}"
    );
    assert_eq!(requests_total, 2);
    assert!(tls_rejected >= 2, "rejects should be counted at handshake");
}

#[tokio::test(flavor = "multi_thread")]
async fn uds_permissions_and_stale_socket() {
    use std::os::unix::fs::PermissionsExt;
    let d = Daemon::start("perm", 10);
    let m = std::fs::metadata(d.dir.0.join("daemon.sock"))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    let dm = std::fs::metadata(&d.dir.0).unwrap().permissions().mode() & 0o777;
    let km = std::fs::metadata(d.dir.0.join("server.key.der"))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    println!("socket mode {m:o}, dir mode {dm:o}, key mode {km:o}");
    assert_eq!(m, 0o600);
    assert_eq!(dm, 0o700);
    assert_eq!(km, 0o600);
    let (_, _, principal) = connect(&d.uds()).await.unwrap();
    assert!(principal.starts_with("uds:uid="));
    // kill -9 leaves a stale socket file; a new daemon in the same dir must replace it
    let dir = d.kill();
    assert!(dir.0.join("daemon.sock").exists());
    let d2 = Daemon::start_in(dir, 10, false);
    connect(&d2.uds()).await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn protocol_hardening() {
    let d = Daemon::start("proto", 10);
    let t = d.uds();
    // version mismatch -> stable error code
    let mut c = dial(&t).await.unwrap();
    c.send(&Req::Hello { min: 2, max: 3 }).await.unwrap();
    assert_eq!(
        c.recv::<Resp>().await.unwrap(),
        Resp::Error {
            code: "version_unsupported".into()
        }
    );
    // request before hello is refused
    let mut c = dial(&t).await.unwrap();
    c.send(&Req::Status).await.unwrap();
    assert_eq!(
        c.recv::<Resp>().await.unwrap(),
        Resp::Error {
            code: "handshake_required".into()
        }
    );
    // oversize frame -> closed with error, daemon survives
    use tokio::io::AsyncWriteExt;
    let mut raw = tokio::net::UnixStream::connect(d.dir.0.join("daemon.sock"))
        .await
        .unwrap();
    let _ = raw.write_all(&vec![b'x'; MAX_FRAME + 10]).await;
    let _ = raw.write_all(b"\n").await;
    // garbage frame
    let mut raw2 = tokio::net::UnixStream::connect(d.dir.0.join("daemon.sock"))
        .await
        .unwrap();
    raw2.write_all(b"{not json}\n").await.unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    connect(&t)
        .await
        .expect("daemon must survive hostile frames");
}

#[tokio::test(flavor = "multi_thread")]
async fn daemon_restart_changes_epoch_client_detects() {
    let d = Daemon::start("epoch", 100);
    let t = d.uds();
    let (mut c, _, _) = connect(&t).await.unwrap();
    rpc(
        &mut c,
        &Req::StartJob {
            key: "e".into(),
            ticks: 3,
            interval_ms: 0,
        },
    )
    .await
    .unwrap();
    let mut led = Ledger::default();
    tokio::time::sleep(Duration::from_millis(100)).await;
    stream_once(&t, &mut led, &Stop::JobDone, &mut |_| {})
        .await
        .unwrap();
    let dir = d.kill();
    let d2 = Daemon::start_in(dir, 100, false);
    let r = stream_once(&d2.uds(), &mut led, &Stop::JobDone, &mut |_| {}).await;
    println!("after daemon restart: {r:?}");
    assert!(matches!(r, Err(ClientError::Server(ref c)) if c == "epoch_changed"));
}

#[tokio::test(flavor = "multi_thread")]
async fn slow_reader_does_not_block_job_and_backpressure_is_bounded() {
    let d = Daemon::start("slow", 100_000);
    let t = d.uds();
    let (mut c, _, _) = connect(&t).await.unwrap();
    rpc(
        &mut c,
        &Req::StartJob {
            key: "burst".into(),
            ticks: 20_000,
            interval_ms: 0,
        },
    )
    .await
    .unwrap();
    // slow reader: subscribes then does not read for 1s
    let (mut slow, _, _) = connect(&t).await.unwrap();
    slow.send(&Req::Subscribe { after: 0 }).await.unwrap();
    tokio::time::sleep(Duration::from_millis(1000)).await;
    let Resp::Status { jobs, .. } = status(&t).await else {
        panic!()
    };
    println!("job done while slow reader stalled: {}", jobs[0].done);
    assert!(jobs[0].done, "slow reader blocked the job");
    let mut led = Ledger::default();
    let mut n = 0;
    while led.last < 20_001 {
        if let Resp::Event(e) = slow.recv::<Resp>().await.unwrap() {
            assert!(led.accept(e.cursor));
            n += 1
        }
    }
    assert_eq!(n, 20_001);
    assert_eq!(led.gaps_detected + led.duplicates_dropped, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn latency_ping_uds_vs_mtls() {
    let d = Daemon::start("lat", 10);
    for kind in ["uds", "mtls"] {
        let (mut c, _, _) = connect(&d.target(kind)).await.unwrap();
        let mut v = vec![];
        for n in 0..2000u64 {
            let t0 = Instant::now();
            assert_eq!(
                rpc(&mut c, &Req::Ping { n }).await.unwrap(),
                Resp::Pong { n }
            );
            v.push(t0.elapsed().as_micros());
        }
        v.sort();
        println!(
            "[{kind}] ping RTT us p50={} p99={} max={} (debug build, loopback, 2000 samples)",
            v[1000], v[1980], v[1999]
        );
    }
}

/// Raw subscribe with an explicit cursor; returns the first frame the daemon answers with.
async fn first_frame_after(t: &Target, after: u64) -> Option<Resp> {
    let (mut c, _, _) = connect(t).await.unwrap();
    c.send(&Req::Subscribe { after }).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), c.recv::<Resp>())
        .await
        .ok()
        .and_then(|r| r.ok())
}

#[tokio::test(flavor = "multi_thread")]
async fn future_cursor_is_an_explicit_error_not_caught_up() {
    let d = Daemon::start("future", 100);
    let t0 = d.uds();
    let (mut c, _, _) = connect(&t0).await.unwrap();
    rpc(
        &mut c,
        &Req::StartJob {
            key: "f".into(),
            ticks: 60,
            interval_ms: 0,
        },
    )
    .await
    .unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let Resp::Status { latest, epoch, .. } = status(&t0).await else {
        panic!()
    };
    assert_eq!(latest, 61);
    for kind in ["uds", "mtls"] {
        let t = d.target(kind);
        // after == latest: legitimately caught up
        assert_eq!(
            first_frame_after(&t, latest).await,
            Some(Resp::CaughtUp { cursor: latest }),
            "{kind}: after == latest"
        );
        // after > latest: explicit error with enough data to resync
        for bad in [latest + 1, 1000, u64::MAX] {
            let f = first_frame_after(&t, bad).await;
            println!("{kind}: after={bad} -> {f:?}");
            assert_eq!(
                f,
                Some(Resp::FutureCursor {
                    requested_after: bad,
                    latest,
                    epoch
                }),
                "{kind}: after={bad}"
            );
        }
        // client helper maps it to an Outcome and counts it; ledger is not advanced
        let mut led = Ledger {
            last: 1000,
            ..Default::default()
        };
        let o = stream_once(&t, &mut led, &Stop::JobDone, &mut |_| {})
            .await
            .unwrap();
        assert_eq!(
            o,
            Outcome::FutureCursor {
                requested_after: 1000,
                latest
            }
        );
        assert_eq!(led.future_cursors, 1);
        assert!(led.got.is_empty());
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn stale_cursor_after_daemon_restart_is_future_cursor_with_new_epoch() {
    let d = Daemon::start("future-restart", 100);
    let t = d.uds();
    let (mut c, _, _) = connect(&t).await.unwrap();
    rpc(
        &mut c,
        &Req::StartJob {
            key: "r".into(),
            ticks: 10,
            interval_ms: 0,
        },
    )
    .await
    .unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    let dir = d.kill();
    // fresh daemon, empty log: a client holding cursor 11 from the old life must be told
    let d2 = Daemon::start_in(dir, 100, false);
    let Resp::Status { epoch, latest, .. } = status(&d2.uds()).await else {
        panic!()
    };
    assert_eq!(latest, 0);
    assert_eq!(
        first_frame_after(&d2.uds(), 11).await,
        Some(Resp::FutureCursor {
            requested_after: 11,
            latest: 0,
            epoch
        })
    );
}
