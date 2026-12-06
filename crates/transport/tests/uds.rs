//! M2-T08a acceptance at the socket level (raw JSON lines, no client crate):
//! frame limit, socket mode, cursor semantics, ordering, stale/duplicate daemon handling.
#![allow(clippy::expect_used, clippy::panic)]

use emza_protocol::{ErrorBody, Event, EventEnvelope};
use emza_transport::memory::MemoryBackend;
use emza_transport::{
    Backend, BindError, NullLog, RunEnd, RunEvents, Server, ThreadListPage, bind,
};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

static N: AtomicU32 = AtomicU32::new(0);

fn tmp_sock() -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    PathBuf::from(format!("/tmp/emza-t-{}-{n}/s.sock", std::process::id()))
}

struct Daemon {
    server: Arc<Server>,
    path: PathBuf,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Daemon {
    fn start(backend: Arc<dyn Backend>) -> Self {
        Self::start_with(backend, |s| s)
    }

    fn start_with(backend: Arc<dyn Backend>, tune: impl FnOnce(Server) -> Server) -> Self {
        let path = tmp_sock();
        let server = Arc::new(tune(bind(&path, backend, Arc::new(NullLog)).expect("bind")));
        let s2 = Arc::clone(&server);
        let thread = Some(std::thread::spawn(move || {
            s2.serve().expect("serve");
        }));
        Self {
            server,
            path,
            thread,
        }
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        self.server.stop_handle().stop();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        if let Some(d) = self.path.parent() {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}

struct Peer {
    s: UnixStream,
    r: BufReader<UnixStream>,
}

impl Peer {
    fn new(path: &Path) -> Self {
        let s = UnixStream::connect(path).expect("connect");
        s.set_read_timeout(Some(Duration::from_secs(5)))
            .expect("timeout");
        let r = BufReader::new(s.try_clone().expect("clone"));
        Self { s, r }
    }
    fn send(&mut self, v: Value) {
        writeln!(self.s, "{v}").expect("write");
    }
    fn recv(&mut self) -> Option<Value> {
        let mut l = String::new();
        match self.r.read_line(&mut l) {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(serde_json::from_str(&l).expect("json")),
        }
    }
    /// Next frame whose `type` matches.
    fn recv_type(&mut self, ty: &str) -> Value {
        loop {
            let v = self.recv().expect("frame");
            if v["type"] == ty {
                return v;
            }
        }
    }
}

fn mem() -> Arc<MemoryBackend> {
    Arc::new(MemoryBackend::new(5, Duration::from_millis(20)))
}

fn create_thread(p: &mut Peer) -> String {
    p.send(json!({"type":"thread.create","request_id":"c1","group_id":"g1","title":"Chat"}));
    p.recv_type("ack")["result"]["thread"]["thread_id"]
        .as_str()
        .expect("id")
        .to_owned()
}

#[test]
fn account_and_leader_frames_parse_and_an_old_backend_answers_unsupported() {
    let d = Daemon::start(mem());
    let mut p = Peer::new(&d.path);
    p.send(json!({"type":"account.list","request_id":"a1","limit":20}));
    let error = p.recv().expect("account error");
    assert_eq!(error["type"], "error");
    assert_eq!(error["request_id"], "a1");
    assert_eq!(error["error"]["code"], "invalid_request");
    assert_eq!(error["error"]["message"], "unknown command type");

    p.send(json!({"type":"leader.get","request_id":"l1","project_id":"p-default"}));
    let error = p.recv().expect("leader error");
    assert_eq!(error["type"], "error");
    assert_eq!(error["request_id"], "l1");
    assert_eq!(error["error"]["message"], "unknown command type");
}

#[test]
fn socket_is_0600_in_a_0700_dir() {
    let d = Daemon::start(mem());
    let sock = std::fs::metadata(&d.path)
        .expect("sock")
        .permissions()
        .mode()
        & 0o777;
    let dir = std::fs::metadata(d.path.parent().expect("dir"))
        .expect("dir")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(sock, 0o600, "socket mode {sock:o}");
    assert_eq!(dir, 0o700, "dir mode {dir:o}");
}

#[test]
fn refuses_a_directory_open_to_group_or_other() {
    let path = tmp_sock();
    let dir = path.parent().expect("dir").to_path_buf();
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let r = bind(&path, mem(), Arc::new(NullLog));
    assert!(matches!(r, Err(BindError::InsecureDir(_, 0o755))), "{r:?}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn oversized_frame_is_rejected_and_connection_closed() {
    let d = Daemon::start(mem());
    let mut p = Peer::new(&d.path);
    // Terminated frame of 64 KiB + 1 bytes.
    let big = format!(
        r#"{{"type":"thread.list","request_id":"{}"}}"#,
        "x".repeat(64 * 1024)
    );
    p.s.write_all(big.as_bytes()).expect("write");
    p.s.write_all(b"\n").expect("nl");
    let e = p.recv().expect("error frame");
    assert_eq!(e["type"], "error");
    assert!(
        e["error"]["message"]
            .as_str()
            .expect("msg")
            .contains("65536"),
        "{e}"
    );
    assert!(
        p.recv().is_none(),
        "server must close after an oversized frame"
    );
}

#[test]
fn unterminated_flood_is_cut_off_without_unbounded_buffering() {
    let d = Daemon::start(mem());
    let mut p = Peer::new(&d.path);
    let junk = vec![b'a'; 200 * 1024];
    let _ = p.s.write_all(&junk); // may fail with EPIPE once the server hangs up
    let e = p.recv();
    assert!(e.is_none_or(|v| v["type"] == "error"));
    let mut rest = Vec::new();
    let _ = p.r.read_to_end(&mut rest);
    let q = Peer::new(&d.path); // daemon still serves others
    drop(q);
}

#[test]
fn frame_of_exactly_64_kib_is_accepted() {
    let d = Daemon::start(mem());
    let mut p = Peer::new(&d.path);
    let prefix = r#"{"type":"thread.list","request_id":"p","pad":""#;
    let suffix = r#""}"#;
    let pad = 64 * 1024 - prefix.len() - suffix.len();
    p.s.write_all(format!("{prefix}{}{suffix}\n", "x".repeat(pad)).as_bytes())
        .expect("write");
    assert_eq!(p.recv().expect("frame")["type"], "ack");
}

#[test]
fn bad_json_and_unknown_type_get_errors_and_connection_survives() {
    let d = Daemon::start(mem());
    let mut p = Peer::new(&d.path);
    p.s.write_all(b"{not json\n").expect("write");
    assert_eq!(p.recv().expect("e1")["error"]["code"], "invalid_request");
    p.send(json!({"type":"run.teleport","request_id":"q9"}));
    let e = p.recv().expect("e2");
    assert_eq!(
        (e["type"].as_str(), e["request_id"].as_str()),
        (Some("error"), Some("q9"))
    );
    p.send(json!({"type":"thread.list","request_id":"ok"}));
    assert_eq!(p.recv().expect("ack")["type"], "ack");
}

#[test]
fn run_start_streams_ordered_events_ending_in_completed() {
    let d = Daemon::start(mem());
    let mut p = Peer::new(&d.path);
    let t = create_thread(&mut p);
    p.send(json!({"type":"run.start","request_id":"s1","thread_id":t,"text":"hi"}));
    let run_id = p.recv_type("ack")["result"]["run_id"]
        .as_str()
        .expect("run")
        .to_owned();
    let mut seqs = Vec::new();
    loop {
        let v = p.recv().expect("event");
        assert_eq!(v["run_id"], run_id.as_str());
        seqs.push(v["seq"].as_u64().expect("seq"));
        if v["type"] == "run.completed" {
            break;
        }
    }
    assert_eq!(
        seqs,
        (1..=seqs.len() as u64).collect::<Vec<_>>(),
        "gap or reorder: {seqs:?}"
    );
    assert_eq!(seqs.len(), 8, "started + 5 deltas + usage + completed");
}

#[test]
fn subscribe_with_cursor_is_exclusive_and_replays_the_rest() {
    let d = Daemon::start(mem());
    let mut p = Peer::new(&d.path);
    let t = create_thread(&mut p);
    p.send(json!({"type":"run.start","request_id":"s1","thread_id":t,"text":"hi"}));
    let run_id = p.recv_type("ack")["result"]["run_id"]
        .as_str()
        .expect("run")
        .to_owned();
    while p.recv().expect("ev")["type"] != "run.completed" {}
    let mut q = Peer::new(&d.path);
    q.send(json!({"type":"run.subscribe","request_id":"u1","run_id":run_id,"since_seq":3}));
    let _ = q.recv_type("ack");
    let first = q.recv().expect("ev");
    assert_eq!(first["seq"], 4, "since_seq is exclusive: next is 4");
    let mut n = 1;
    while q.recv().expect("ev")["type"] != "run.completed" {
        n += 1;
    }
    assert_eq!(
        n + 1,
        5,
        "events 4..=8 exactly once (last is run.completed)"
    );
}

#[test]
fn subscribe_with_cursor_from_the_future_is_an_error_not_caught_up() {
    let d = Daemon::start(mem());
    let mut p = Peer::new(&d.path);
    let t = create_thread(&mut p);
    p.send(json!({"type":"run.start","request_id":"s1","thread_id":t,"text":"hi"}));
    let run_id = p.recv_type("ack")["result"]["run_id"]
        .as_str()
        .expect("run")
        .to_owned();
    p.send(json!({"type":"run.subscribe","request_id":"f1","run_id":run_id,"since_seq":1000}));
    let e = p.recv_type("error");
    assert_eq!(e["request_id"], "f1");
    assert!(
        e["error"]["message"]
            .as_str()
            .expect("m")
            .contains("future"),
        "{e}"
    );
    p.send(json!({"type":"run.subscribe","request_id":"f2","run_id":"nope","since_seq":0}));
    assert_eq!(p.recv_type("error")["error"]["code"], "invalid_request");
}

#[test]
fn interrupt_yields_run_interrupted_and_no_events_after() {
    let b = Arc::new(MemoryBackend::new(200, Duration::from_millis(20)));
    let d = Daemon::start(b);
    let mut p = Peer::new(&d.path);
    let t = create_thread(&mut p);
    p.send(json!({"type":"run.start","request_id":"s1","thread_id":t,"text":"hi"}));
    let run_id = p.recv_type("ack")["result"]["run_id"]
        .as_str()
        .expect("run")
        .to_owned();
    p.recv_type("message.delta");
    p.send(json!({"type":"run.interrupt","request_id":"i1","run_id":run_id}));
    let last = loop {
        let v = p.recv().expect("frame");
        if v["type"] == "run.interrupted" {
            break v["seq"].as_u64().expect("seq");
        }
    };
    // Server drops the subscription after the terminal event; nothing else may arrive for the run.
    p.s.set_read_timeout(Some(Duration::from_millis(300)))
        .expect("t");
    let mut extra = Vec::new();
    while let Some(v) = p.recv() {
        if v["run_id"] == run_id.as_str() {
            extra.push(v);
        }
    }
    assert!(
        extra.is_empty(),
        "events after interrupt ack (last {last}): {extra:?}"
    );
}

#[test]
fn second_daemon_on_a_live_socket_is_refused_and_stale_socket_is_replaced() {
    let d = Daemon::start(mem());
    let r = bind(&d.path, mem(), Arc::new(NullLog));
    assert!(matches!(r, Err(BindError::AlreadyRunning(_))), "{r:?}");
    // Stale: a socket file with nobody listening.
    let path = tmp_sock();
    let dir = path.parent().expect("dir").to_path_buf();
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).expect("chmod");
    drop(std::os::unix::net::UnixListener::bind(&path).expect("stale bind"));
    assert!(path.exists());
    let s = bind(&path, mem(), Arc::new(NullLog)).expect("replaces stale socket");
    drop(s);
    assert!(!path.exists(), "socket removed on drop");
    // A regular file is never deleted.
    std::fs::write(&path, b"x").expect("file");
    assert!(matches!(
        bind(&path, mem(), Arc::new(NullLog)),
        Err(BindError::NotASocket(_))
    ));
    assert!(path.exists());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn many_idle_clients_do_not_block_a_new_one() {
    let d = Daemon::start(mem());
    let idle: Vec<UnixStream> = (0..20)
        .map(|_| UnixStream::connect(&d.path).expect("c"))
        .collect();
    let t0 = Instant::now();
    let mut p = Peer::new(&d.path);
    p.send(json!({"type":"thread.list","request_id":"l"}));
    assert_eq!(p.recv().expect("ack")["type"], "ack");
    assert!(t0.elapsed() < Duration::from_secs(1));
    drop(idle);
}

/// Effective uid of this test process: the owner of a socket it just bound.
fn own_uid(d: &Daemon) -> u32 {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(&d.path).expect("sock").uid()
}

#[test]
fn a_peer_of_another_uid_is_refused_and_the_daemon_keeps_serving() {
    // Default policy: the daemon's own uid is admitted (every other test relies on this).
    let ok = Daemon::start(mem());
    let mine = own_uid(&ok);
    let mut p = Peer::new(&ok.path);
    p.send(json!({"type":"thread.list","request_id":"mine"}));
    assert_eq!(p.recv().expect("own uid is served")["type"], "ack");

    // A different admitted uid stands in for "a peer that is not the daemon's user": the
    // connection is closed without a single frame, and nothing is executed.
    let backend = mem();
    let d = Daemon::start_with(backend.clone(), |s| s.with_peer_uid(mine.wrapping_add(1)));
    let mut stranger = Peer::new(&d.path);
    let _ = writeln!(
        stranger.s,
        "{}",
        json!({"type":"thread.create","request_id":"x","group_id":"g1","title":"nope"})
    );
    assert!(stranger.recv().is_none(), "refused peer must get no reply");
    let threads = backend
        .thread_list(None, None, 256)
        .expect("list")
        .into_threads();
    assert!(
        threads.is_empty(),
        "refused peer created a thread: {threads:?}"
    );
}

struct BadEvents(MemoryBackend);

impl Backend for BadEvents {
    fn health(&self) -> emza_protocol::Health {
        self.0.health()
    }
    fn thread_list(
        &self,
        g: Option<&str>,
        b: Option<&str>,
        l: usize,
    ) -> Result<ThreadListPage, ErrorBody> {
        self.0.thread_list(g, b, l)
    }
    fn thread_create(
        &self,
        g: &str,
        p: Option<&str>,
        t: &str,
    ) -> Result<emza_transport::ThreadDto, ErrorBody> {
        self.0.thread_create(g, p, t)
    }
    fn run_start(&self, _: &str, _: &str) -> Result<String, ErrorBody> {
        Ok("run-bad".to_owned())
    }
    fn run_interrupt(&self, _: &str) -> Result<(), ErrorBody> {
        Ok(())
    }
    fn run_last_seq(&self, _: &str) -> Result<u64, ErrorBody> {
        Ok(2)
    }
    fn run_events(&self, run: &str, _: Option<u64>, _: usize) -> Result<RunEvents, ErrorBody> {
        let env = |seq: u64, at: &str| EventEnvelope {
            event_id: format!("e{seq}"),
            run_id: run.to_owned(),
            seq,
            occurred_at: at.to_owned(),
            event: Event::RunStarted {
                thread_id: "t".to_owned(),
                snapshot: None,
            },
        };
        Ok(RunEvents {
            events: vec![
                env(1, "2026-12-01T09:00:00.000Z"),
                env(2, "2026-13-45T99:99:99Z"),
            ],
            last_seq: 2,
            end: RunEnd::Running,
        })
    }
}

#[test]
fn an_event_that_fails_validation_is_never_sent() {
    let d = Daemon::start(Arc::new(BadEvents(MemoryBackend::new(
        5,
        Duration::from_millis(20),
    ))));
    let mut p = Peer::new(&d.path);
    p.send(json!({"type":"run.start","request_id":"r","thread_id":"t","text":"hi"}));
    let mut seqs = Vec::new();
    let err = loop {
        let v = p.recv().expect("frame before the error");
        match v["type"].as_str() {
            Some("error") => break v,
            _ if v.get("event_id").is_some() => seqs.push(v["seq"].as_u64().expect("seq")),
            _ => {}
        }
    };
    assert_eq!(seqs, vec![1], "only the valid event goes out");
    assert_eq!(err["error"]["code"], "internal");
    assert_eq!(err["request_id"], "r");
    assert!(
        !err.to_string().contains("2026-13-45"),
        "error must not echo the bad frame: {err}"
    );
    // The connection survives and no event follows.
    p.send(json!({"type":"thread.list","request_id":"after"}));
    assert_eq!(p.recv_type("ack")["request_id"], "after");
}

// ── T16c: thread.history budget, lost runs, subscription end ─────────────────────────────────

use emza_protocol::{RunStatus, RunSummary, ThreadHistory};
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

/// `n` runs, newest first (`r-{n}` … `r-1`), each with `text_len` bytes of user text.
struct History {
    runs: Vec<RunSummary>,
    asked: Mutex<Vec<(Option<String>, usize)>>,
}

impl History {
    fn new(n: usize, text_len: usize) -> Self {
        let runs = (1..=n)
            .rev()
            .map(|i| RunSummary {
                run_id: format!("t-1:r-{i:03}"),
                state: RunStatus::Completed,
                user_text: Some(format!("{i:03}{}", "x".repeat(text_len))),
                created_at: "2026-12-02T01:02:03.456Z".to_owned(),
                last_seq: 3,
                duration_ms: Some(10),
                attachments: Vec::new(),
                snapshot: None,
            })
            .collect();
        Self {
            runs,
            asked: Mutex::new(Vec::new()),
        }
    }
}

impl Backend for History {
    fn health(&self) -> emza_protocol::Health {
        emza_protocol::Health::starting("test", 0)
    }
    fn thread_list(
        &self,
        _: Option<&str>,
        _: Option<&str>,
        _: usize,
    ) -> Result<ThreadListPage, ErrorBody> {
        Ok(ThreadListPage::default())
    }
    fn thread_create(
        &self,
        _: &str,
        _: Option<&str>,
        _: &str,
    ) -> Result<emza_transport::ThreadDto, ErrorBody> {
        Err(ErrorBody {
            code: "internal".into(),
            message: "unused".into(),
            retryable: false,
        })
    }
    fn run_start(&self, _: &str, _: &str) -> Result<String, ErrorBody> {
        Ok("r".into())
    }
    fn run_interrupt(&self, _: &str) -> Result<(), ErrorBody> {
        Ok(())
    }
    fn run_last_seq(&self, _: &str) -> Result<u64, ErrorBody> {
        Ok(0)
    }
    fn run_events(&self, _: &str, _: Option<u64>, _: usize) -> Result<RunEvents, ErrorBody> {
        Ok(RunEvents {
            events: Vec::new(),
            last_seq: 0,
            end: RunEnd::Running,
        })
    }
    fn thread_history(
        &self,
        thread: &str,
        before: Option<&str>,
        limit: usize,
    ) -> Result<ThreadHistory, ErrorBody> {
        self.asked
            .lock()
            .expect("lock")
            .push((before.map(str::to_owned), limit));
        if thread != "t-1" {
            return Err(ErrorBody {
                code: "invalid_request".into(),
                message: "unknown thread".into(),
                retryable: false,
            });
        }
        let start = match before {
            None => 0,
            Some(b) => self
                .runs
                .iter()
                .position(|r| r.run_id == b)
                .map(|i| i + 1)
                .ok_or_else(|| ErrorBody {
                    code: "invalid_request".into(),
                    message: "unknown run".into(),
                    retryable: false,
                })?,
        };
        let page: Vec<_> = self.runs.iter().skip(start).take(limit).cloned().collect();
        let more = start + page.len() < self.runs.len();
        let next_before = more
            .then(|| page.last().map(|r| r.run_id.clone()))
            .flatten();
        Ok(ThreadHistory {
            runs: page,
            next_before,
        })
    }
}

fn history_request(p: &mut Peer, id: &str, before: Option<&str>, limit: Option<u32>) -> Value {
    let mut v = json!({"type":"thread.history","request_id":id,"thread_id":"t-1"});
    if let Some(b) = before {
        v["before"] = json!(b);
    }
    if let Some(l) = limit {
        v["limit"] = json!(l);
    }
    p.send(v);
    p.recv_type_or_error(id)
}

impl Peer {
    /// Next ack/error answering `id`, and the raw size of its line.
    fn recv_type_or_error(&mut self, id: &str) -> Value {
        loop {
            let mut line = String::new();
            let n = self.r.read_line(&mut line).expect("read");
            assert!(n > 0, "connection closed while waiting for {id}");
            assert!(
                n <= 64 * 1024 + 1,
                "frame of {n} bytes exceeds the 64 KiB limit"
            );
            let v: Value = serde_json::from_str(&line).expect("json");
            if v["request_id"] == id {
                return v;
            }
        }
    }
}

#[test]
fn history_pages_follow_the_frame_budget_and_cover_every_run_once() {
    // 30 runs of ~40 KiB: at most one fits a frame, so the page is trimmed far below `limit`.
    let backend = Arc::new(History::new(30, 40 * 1024));
    let d = Daemon::start(backend);
    let mut p = Peer::new(&d.path);
    let mut seen = Vec::new();
    let mut before: Option<String> = None;
    let mut pages = 0;
    loop {
        let reply = history_request(&mut p, "h", before.as_deref(), Some(50));
        assert_eq!(reply["type"], "ack", "{reply}");
        let h = &reply["result"]["history"];
        let runs = h["runs"].as_array().expect("runs");
        assert!(!runs.is_empty(), "a page always makes progress");
        seen.extend(
            runs.iter()
                .map(|r| r["run_id"].as_str().expect("id").to_owned()),
        );
        pages += 1;
        match h["next_before"].as_str() {
            Some(next) => {
                assert_eq!(
                    next,
                    runs.last().expect("last")["run_id"],
                    "cursor is the last run"
                );
                before = Some(next.to_owned());
            }
            None => break,
        }
    }
    assert!(
        pages >= 15,
        "40 KiB runs must be split into many pages, got {pages}"
    );
    let expect: Vec<String> = (1..=30).rev().map(|i| format!("t-1:r-{i:03}")).collect();
    assert_eq!(seen, expect, "newest first, no gap, no repeat");
    // The connection is still healthy after all of that.
    p.send(json!({"type":"thread.list","request_id":"after"}));
    assert_eq!(p.recv_type("ack")["request_id"], "after");
}

#[test]
fn history_limit_is_defaulted_and_capped_and_small_pages_are_not_trimmed() {
    let backend = Arc::new(History::new(70, 10));
    let d = Daemon::start(backend.clone());
    let mut p = Peer::new(&d.path);
    assert_eq!(
        history_request(&mut p, "a", None, None)["result"]["history"]["runs"]
            .as_array()
            .expect("runs")
            .len(),
        20
    );
    assert_eq!(
        history_request(&mut p, "b", None, Some(500))["result"]["history"]["runs"]
            .as_array()
            .expect("runs")
            .len(),
        50
    );
    let r = history_request(&mut p, "c", None, Some(0));
    assert_eq!(
        r["result"]["history"]["runs"]
            .as_array()
            .expect("runs")
            .len(),
        1
    );
    let asked = backend.asked.lock().expect("lock").clone();
    assert_eq!(
        asked.iter().map(|(_, l)| *l).collect::<Vec<_>>(),
        [20, 50, 1],
        "limit default 20, cap 50, floor 1"
    );
}

#[test]
fn history_errors_stay_errors_and_the_last_page_has_no_cursor() {
    let d = Daemon::start(Arc::new(History::new(3, 10)));
    let mut p = Peer::new(&d.path);
    p.send(json!({"type":"thread.history","request_id":"x","thread_id":"t-other"}));
    let e = p.recv_type_or_error("x");
    assert_eq!(
        (e["type"].as_str(), e["error"]["code"].as_str()),
        (Some("error"), Some("invalid_request"))
    );
    let bad = history_request(&mut p, "y", Some("t-1:r-999"), None);
    assert_eq!(bad["error"]["code"], "invalid_request");
    let last = history_request(&mut p, "z", None, None);
    assert_eq!(
        last["result"]["history"]["runs"]
            .as_array()
            .expect("runs")
            .len(),
        3
    );
    assert!(
        last["result"]["history"].get("next_before").is_none(),
        "{last}"
    );
}

#[test]
fn a_backend_without_history_answers_invalid_request() {
    let d = Daemon::start(mem());
    let mut p = Peer::new(&d.path);
    let r = history_request(&mut p, "h", None, None);
    assert_eq!(r["error"]["code"], "invalid_request", "{r}");
}

/// A run whose answer to `run_events` is scripted, counting how often it was polled.
struct Scripted {
    events: Vec<EventEnvelope>,
    end: RunEnd,
    fail_first: AtomicUsize,
    polls: AtomicUsize,
}

impl Scripted {
    fn new(events: Vec<EventEnvelope>, end: RunEnd, fail_first: usize) -> Arc<Self> {
        Arc::new(Self {
            events,
            end,
            fail_first: AtomicUsize::new(fail_first),
            polls: AtomicUsize::new(0),
        })
    }
}

impl Backend for Scripted {
    fn health(&self) -> emza_protocol::Health {
        emza_protocol::Health::starting("test", 0)
    }
    fn thread_list(
        &self,
        _: Option<&str>,
        _: Option<&str>,
        _: usize,
    ) -> Result<ThreadListPage, ErrorBody> {
        Ok(ThreadListPage::default())
    }
    fn thread_create(
        &self,
        _: &str,
        _: Option<&str>,
        _: &str,
    ) -> Result<emza_transport::ThreadDto, ErrorBody> {
        Err(ErrorBody {
            code: "internal".into(),
            message: "x".into(),
            retryable: false,
        })
    }
    fn run_start(&self, _: &str, _: &str) -> Result<String, ErrorBody> {
        Ok("t-1:r-1".into())
    }
    fn run_interrupt(&self, _: &str) -> Result<(), ErrorBody> {
        Ok(())
    }
    fn run_last_seq(&self, _: &str) -> Result<u64, ErrorBody> {
        Ok(self.events.len() as u64)
    }
    fn run_events(
        &self,
        _: &str,
        since: Option<u64>,
        limit: usize,
    ) -> Result<RunEvents, ErrorBody> {
        self.polls.fetch_add(1, Ordering::SeqCst);
        if self
            .fail_first
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
            .is_ok()
        {
            return Err(ErrorBody {
                code: "queue_full".into(),
                message: "busy".into(),
                retryable: true,
            });
        }
        let from = usize::try_from(since.unwrap_or(0)).unwrap_or(usize::MAX);
        Ok(RunEvents {
            events: self.events.iter().skip(from).take(limit).cloned().collect(),
            last_seq: self.events.len() as u64,
            end: self.end,
        })
    }
}

fn started(seq: u64) -> EventEnvelope {
    EventEnvelope {
        event_id: format!("e{seq}"),
        run_id: "t-1:r-1".into(),
        seq,
        occurred_at: "2026-12-02T01:02:03.000Z".into(),
        event: Event::MessageDelta { text: "x".into() },
    }
}

fn polls_settle(b: &Scripted) -> usize {
    std::thread::sleep(Duration::from_millis(150));
    let a = b.polls.load(Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(150));
    let c = b.polls.load(Ordering::SeqCst);
    c - a
}

#[test]
fn a_lost_run_replays_its_events_then_gets_an_error_reply_and_no_invented_event() {
    let b = Scripted::new(vec![started(1), started(2)], RunEnd::Lost, 0);
    let d = Daemon::start(b.clone());
    let mut p = Peer::new(&d.path);
    p.send(json!({"type":"run.subscribe","request_id":"s1","run_id":"t-1:r-1"}));
    let mut seqs = Vec::new();
    let err = loop {
        let v = p.recv().expect("frame");
        if v["type"] == "error" {
            break v;
        }
        if v.get("event_id").is_some() {
            assert_eq!(
                v["type"], "message.delta",
                "no terminal event may be invented: {v}"
            );
            seqs.push(v["seq"].as_u64().expect("seq"));
        }
    };
    assert_eq!(seqs, [1, 2]);
    assert_eq!(err["request_id"], "s1");
    assert_eq!(err["error"]["code"], "replay_unavailable");
    assert_eq!(polls_settle(&b), 0, "a lost run stops being polled");
}

#[test]
fn a_finished_run_resubscribed_at_its_cursor_stops_being_polled() {
    let b = Scripted::new(vec![started(1), started(2)], RunEnd::Ended, 0);
    let d = Daemon::start(b.clone());
    let mut p = Peer::new(&d.path);
    p.send(json!({"type":"run.subscribe","request_id":"s1","run_id":"t-1:r-1","since_seq":2}));
    assert_eq!(p.recv_type("ack")["request_id"], "s1");
    assert_eq!(
        polls_settle(&b),
        0,
        "caught up with an ended run: no endless polling"
    );
}

#[test]
fn a_temporary_backend_error_keeps_the_subscription_alive() {
    let b = Scripted::new(vec![started(1)], RunEnd::Running, 5);
    let d = Daemon::start(b.clone());
    let mut p = Peer::new(&d.path);
    p.send(json!({"type":"run.subscribe","request_id":"s1","run_id":"t-1:r-1"}));
    let ev = p.recv_type_or_event();
    assert_eq!(
        ev["seq"], 1,
        "the event arrives after the retryable errors: {ev}"
    );
}

impl Peer {
    fn recv_type_or_event(&mut self) -> Value {
        loop {
            let v = self.recv().expect("frame");
            assert_ne!(
                v["type"], "error",
                "retryable errors are not forwarded: {v}"
            );
            if v.get("event_id").is_some() {
                return v;
            }
        }
    }
}

/// Collects every log line so a test can look for text that must never be there.
#[derive(Default)]
struct Recorder(Mutex<Vec<String>>);

impl emza_transport::Log for Recorder {
    fn log(&self, level: emza_transport::Level, msg: &str, fields: &[(&str, String)]) {
        self.0
            .lock()
            .expect("lock")
            .push(format!("{level:?} {msg} {fields:?}"));
    }
}

#[test]
fn history_text_never_reaches_the_daemon_log() {
    let path = tmp_sock();
    let log = Arc::new(Recorder::default());
    let history = History::new(3, 0);
    // The marker rides in the user text of every run.
    let mut backend = history;
    for run in &mut backend.runs {
        run.user_text = Some("MARKER-user-secret-text".to_owned());
    }
    let server = Arc::new(bind(&path, Arc::new(backend), log.clone()).expect("bind"));
    let s2 = Arc::clone(&server);
    let thread = std::thread::spawn(move || s2.serve().expect("serve"));
    let mut p = Peer::new(&path);
    let reply = history_request(&mut p, "h-1", None, None);
    assert!(
        reply.to_string().contains("MARKER-user-secret-text"),
        "the client does get the text"
    );
    // A refused request goes through the error path too.
    p.send(json!({"type":"thread.history","request_id":"h-2","thread_id":"MARKER-bad-thread"}));
    let _ = p.recv_type_or_error("h-2");
    server.stop_handle().stop();
    let _ = thread.join();
    let logged = log.0.lock().expect("lock").join("\n");
    assert!(
        logged.contains("thread.history"),
        "the request itself is logged: {logged}"
    );
    assert!(
        !logged.contains("MARKER"),
        "user text or ids leaked into the log: {logged}"
    );
    drop(server);
    if let Some(d) = path.parent() {
        let _ = std::fs::remove_dir_all(d);
    }
}

// ── ADR-0022: thread.create with parent_id over the socket ──────────────────────────────────

fn create_with(p: &mut Peer, id: &str, group: &str, parent: Option<&str>) -> Value {
    let mut v = json!({"type":"thread.create","request_id":id,"group_id":group,"title":"t"});
    if let Some(parent) = parent {
        v["parent_id"] = json!(parent);
    }
    p.send(v);
    p.recv_type_or_error(id)
}

#[test]
fn child_threads_over_the_wire_list_flat_and_every_wrong_parent_reads_the_same() {
    let d = Daemon::start(mem());
    let mut p = Peer::new(&d.path);
    let day = create_with(&mut p, "a", "g1", None);
    assert!(
        day["result"]["thread"].get("parent_id").is_none(),
        "a root has no parent_id: {day}"
    );
    let day_id = day["result"]["thread"]["thread_id"]
        .as_str()
        .expect("id")
        .to_owned();
    let other = create_with(&mut p, "b", "g2", None);
    let other_id = other["result"]["thread"]["thread_id"]
        .as_str()
        .expect("id")
        .to_owned();
    let child = create_with(&mut p, "c", "g1", Some(&day_id));
    assert_eq!(
        child["result"]["thread"]["parent_id"],
        day_id.as_str(),
        "{child}"
    );
    let child_id = child["result"]["thread"]["thread_id"]
        .as_str()
        .expect("id")
        .to_owned();

    // Unknown parent, a child as parent, a parent of another group: one answer each, identical.
    let answers = [
        create_with(&mut p, "e1", "g1", Some("t-ghost")),
        create_with(&mut p, "e2", "g1", Some(&child_id)),
        create_with(&mut p, "e3", "g1", Some(&other_id)),
    ];
    for a in &answers {
        assert_eq!(a["type"], "error", "{a}");
        assert_eq!(a["error"]["code"], "invalid_request");
        assert_eq!(a["error"]["message"], "invalid parent thread");
    }

    p.send(json!({"type":"thread.list","request_id":"l"}));
    let list = p.recv_type_or_error("l");
    let threads = list["result"]["threads"].as_array().expect("threads");
    assert_eq!(
        threads.len(),
        3,
        "flat, roots and children together: {list}"
    );
    let parents: Vec<_> = threads
        .iter()
        .filter_map(|t| t["parent_id"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(parents, [day_id]);
}

// ---- thread.list paging (contract 9) -------------------------------------------------------

/// What one `thread.list` asked of the backend: group, `before`, `limit`.
type ListAsk = (Option<String>, Option<String>, usize);

/// Delegates to a `MemoryBackend` and records what `thread.list` asked of the backend.
struct Recording {
    inner: MemoryBackend,
    asked: std::sync::Mutex<Vec<ListAsk>>,
    /// The `limit` each feed and each `group.list` reached the backend with.
    feed_limits: std::sync::Mutex<Vec<usize>>,
    group_limits: std::sync::Mutex<Vec<usize>>,
    project_limits: std::sync::Mutex<Vec<usize>>,
}

impl Backend for Recording {
    fn health(&self) -> emza_protocol::Health {
        self.inner.health()
    }
    fn thread_list(
        &self,
        g: Option<&str>,
        b: Option<&str>,
        l: usize,
    ) -> Result<ThreadListPage, ErrorBody> {
        self.asked
            .lock()
            .expect("lock")
            .push((g.map(str::to_owned), b.map(str::to_owned), l));
        self.inner.thread_list(g, b, l)
    }
    fn thread_feed(
        &self,
        scope: emza_transport::ThreadFeedScope<'_>,
        b: Option<&str>,
        l: usize,
    ) -> Result<ThreadListPage, ErrorBody> {
        self.feed_limits.lock().expect("lock").push(l);
        self.inner.thread_feed(scope, b, l)
    }
    fn group_list(
        &self,
        p: Option<&str>,
        b: Option<&str>,
        l: usize,
    ) -> Result<emza_transport::GroupListPage, ErrorBody> {
        self.group_limits.lock().expect("lock").push(l);
        self.inner.group_list(p, b, l)
    }
    fn group_create(
        &self,
        p: Option<&str>,
        title: &str,
    ) -> Result<emza_transport::GroupCreated, ErrorBody> {
        self.inner.group_create(p, title)
    }
    fn project_list(
        &self,
        b: Option<&str>,
        l: usize,
    ) -> Result<emza_transport::ProjectListPage, ErrorBody> {
        self.project_limits.lock().expect("lock").push(l);
        self.inner.project_list(b, l)
    }
    fn project_create(&self, title: &str) -> Result<emza_transport::ProjectDto, ErrorBody> {
        self.inner.project_create(title)
    }
    fn project_rename(
        &self,
        id: &str,
        title: &str,
    ) -> Result<emza_transport::ProjectDto, ErrorBody> {
        self.inner.project_rename(id, title)
    }
    fn thread_create(
        &self,
        g: &str,
        p: Option<&str>,
        t: &str,
    ) -> Result<emza_transport::ThreadDto, ErrorBody> {
        self.inner.thread_create(g, p, t)
    }
    fn run_start(&self, t: &str, x: &str) -> Result<String, ErrorBody> {
        self.inner.run_start(t, x)
    }
    fn run_interrupt(&self, r: &str) -> Result<(), ErrorBody> {
        self.inner.run_interrupt(r)
    }
    fn run_last_seq(&self, r: &str) -> Result<u64, ErrorBody> {
        self.inner.run_last_seq(r)
    }
    fn run_events(&self, r: &str, s: Option<u64>, l: usize) -> Result<RunEvents, ErrorBody> {
        self.inner.run_events(r, s, l)
    }
}

fn recording(threads: usize, title: &str) -> Arc<Recording> {
    let backend = Arc::new(Recording {
        inner: MemoryBackend::new(0, Duration::from_millis(1)),
        asked: std::sync::Mutex::new(Vec::new()),
        feed_limits: std::sync::Mutex::new(Vec::new()),
        group_limits: std::sync::Mutex::new(Vec::new()),
        project_limits: std::sync::Mutex::new(Vec::new()),
    });
    for _ in 0..threads {
        backend
            .thread_create("g1", None, title)
            .expect("create thread");
    }
    backend
}

fn list_request(p: &mut Peer, id: &str, before: Option<&str>, limit: Option<u32>) -> Value {
    let mut v = json!({"type":"thread.list","request_id":id});
    if let Some(b) = before {
        v["before"] = json!(b);
    }
    if let Some(l) = limit {
        v["limit"] = json!(l);
    }
    p.send(v);
    p.recv_type_or_error(id)
}

#[test]
fn list_pages_follow_the_frame_budget_and_cover_every_thread_once() {
    // The heaviest escaping a 512-byte title allows: a control character is 1 byte in the title
    // and 6 (`\u0001`) on the wire, so a thread is ~3 KiB and at most ~21 fit one frame.
    let title = "\u{1}".repeat(512);
    let backend = recording(100, &title);
    let d = Daemon::start(backend.clone());
    let mut p = Peer::new(&d.path);
    let mut seen = Vec::new();
    let mut before: Option<String> = None;
    let mut pages = 0;
    loop {
        let reply = list_request(&mut p, "l", before.as_deref(), Some(256));
        assert_eq!(reply["type"], "ack", "{reply}");
        let threads = reply["result"]["threads"].as_array().expect("threads");
        assert!(!threads.is_empty(), "a page always makes progress");
        assert!(
            threads.len() < 30,
            "the budget trims the page: {}",
            threads.len()
        );
        seen.extend(
            threads
                .iter()
                .map(|t| t["thread_id"].as_str().expect("id").to_owned()),
        );
        pages += 1;
        assert!(pages <= 500, "paging never ends");
        match reply["result"]["next_before"].as_str() {
            Some(next) => {
                assert_eq!(
                    next,
                    threads.last().expect("last")["thread_id"],
                    "the cursor follows the last thread kept"
                );
                before = Some(next.to_owned());
            }
            None => break,
        }
    }
    assert!(
        pages >= 4,
        "100 heavy threads need several pages, got {pages}"
    );
    let want: Vec<String> = (1..=100).map(|n| format!("t-{n}")).collect();
    assert_eq!(seen, want, "in order, no gap, no repeat");
    // The connection is healthy after all of that.
    p.send(json!({"type":"thread.list","request_id":"after","limit":1}));
    assert_eq!(p.recv_type("ack")["request_id"], "after");
}

#[test]
fn list_limit_defaults_to_the_old_ceiling_and_is_capped() {
    let backend = recording(3, "x");
    let d = Daemon::start(backend.clone());
    let mut p = Peer::new(&d.path);
    for (id, limit) in [
        ("a", None),
        ("b", Some(0)),
        ("c", Some(1)),
        ("d", Some(100_000)),
    ] {
        let reply = list_request(&mut p, id, None, limit);
        assert_eq!(reply["type"], "ack", "{reply}");
    }
    let asked: Vec<usize> = backend
        .asked
        .lock()
        .expect("lock")
        .iter()
        .map(|(_, _, limit)| *limit)
        .collect();
    assert_eq!(asked, [256, 1, 1, 256], "default 256, floor 1, cap 256");
}

#[test]
fn list_with_a_small_limit_gives_a_cursor_and_the_last_page_gives_none() {
    let backend = recording(5, "x");
    let d = Daemon::start(backend.clone());
    let mut p = Peer::new(&d.path);
    let first = list_request(&mut p, "p1", None, Some(2));
    assert_eq!(
        first["result"]["threads"]
            .as_array()
            .expect("threads")
            .len(),
        2
    );
    let next = first["result"]["next_before"].as_str().expect("cursor");
    let second = list_request(&mut p, "p2", Some(next), Some(10));
    assert_eq!(
        second["result"]["threads"]
            .as_array()
            .expect("threads")
            .len(),
        3
    );
    assert!(
        second["result"].get("next_before").is_none(),
        "no cursor on the last page: {second}"
    );
    // A pre-paging client sends neither field and sees everything that fits, no cursor.
    let old = list_request(&mut p, "old", None, None);
    assert_eq!(
        old["result"]["threads"].as_array().expect("threads").len(),
        5
    );
    assert!(old["result"].get("next_before").is_none());
}

#[test]
fn a_bad_cursor_is_an_invalid_request_and_the_connection_stays_up() {
    let backend = recording(3, "x");
    let d = Daemon::start(backend);
    let mut p = Peer::new(&d.path);
    let a = list_request(&mut p, "a", Some("garbage"), None);
    let b = list_request(&mut p, "b", Some("t-999"), None);
    for r in [&a, &b] {
        assert_eq!(r["type"], "error", "{r}");
        assert_eq!(r["error"]["code"], "invalid_request");
        assert_eq!(r["error"]["retryable"], false);
    }
    assert_eq!(
        a["error"], b["error"],
        "the same answer for every bad cursor"
    );
    let ok = list_request(&mut p, "ok", None, None);
    assert_eq!(ok["type"], "ack");
}

// ---- contract 10: groups and feeds ------------------------------------------------------------

fn request(p: &mut Peer, id: &str, mut frame: Value) -> Value {
    frame["request_id"] = json!(id);
    p.send(frame);
    p.recv_type_or_error(id)
}

fn error_of(v: &Value) -> (String, String) {
    assert_eq!(v["type"], "error", "{v}");
    (
        v["error"]["code"].as_str().expect("code").to_owned(),
        v["error"]["message"].as_str().expect("message").to_owned(),
    )
}

#[test]
fn group_list_pages_follow_the_frame_budget_and_cover_every_group_once() {
    // ~6 KiB per group once escaped (title and preview title of 512 control characters).
    let heavy = "\u{1}".repeat(512);
    let backend = recording(0, "x");
    let mut made = Vec::new();
    for _ in 0..60 {
        let group = backend.group_create(None, &heavy).expect("group").group;
        backend
            .thread_create(&group.group_id, None, &heavy)
            .expect("thread");
        made.push(group.group_id);
    }
    let d = Daemon::start(backend);
    let mut p = Peer::new(&d.path);
    let mut seen = Vec::new();
    let mut before: Option<String> = None;
    let mut pages = 0;
    loop {
        let mut frame = json!({"type":"group.list","limit":256});
        if let Some(b) = &before {
            frame["before"] = json!(b);
        }
        let reply = request(&mut p, "gl", frame);
        assert_eq!(reply["type"], "ack", "{reply}");
        let groups = reply["result"]["groups"].as_array().expect("groups");
        assert!(!groups.is_empty(), "a page always makes progress");
        assert!(
            groups.len() < 20,
            "the budget trims the page: {}",
            groups.len()
        );
        seen.extend(
            groups
                .iter()
                .map(|g| g["group_id"].as_str().expect("id").to_owned()),
        );
        pages += 1;
        assert!(pages <= 500, "paging never ends");
        match reply["result"]["next_before"].as_str() {
            Some(next) => {
                assert_eq!(next, groups.last().expect("last")["group_id"]);
                before = Some(next.to_owned());
            }
            None => break,
        }
    }
    assert!(
        pages >= 4,
        "60 heavy groups need several pages, got {pages}"
    );
    made.reverse(); // newest first
    assert_eq!(seen, made, "in order, no gap, no repeat");
}

#[test]
fn group_list_limit_defaults_to_100_and_is_capped_at_256() {
    let backend = recording(0, "x");
    let d = Daemon::start(backend.clone());
    let mut p = Peer::new(&d.path);
    for (id, limit) in [
        ("a", None),
        ("b", Some(0)),
        ("c", Some(7)),
        ("d", Some(100_000)),
    ] {
        let mut frame = json!({"type":"group.list"});
        if let Some(l) = limit {
            frame["limit"] = json!(l);
        }
        assert_eq!(request(&mut p, id, frame)["type"], "ack");
    }
    assert_eq!(
        *backend.group_limits.lock().expect("lock"),
        [100, 1, 7, 256]
    );
}

#[test]
fn group_create_returns_the_group_and_every_refusal_is_one_sentence() {
    let backend = recording(0, "x");
    let d = Daemon::start(backend);
    let mut p = Peer::new(&d.path);
    let ok = request(
        &mut p,
        "c1",
        json!({"type":"group.create","title":"Dự án Emza"}),
    );
    assert_eq!(ok["type"], "ack", "{ok}");
    assert_eq!(ok["result"]["group"]["title"], "Dự án Emza");
    assert_eq!(ok["result"]["group"]["thread_count"], 0);
    let refused = request(&mut p, "c2", json!({"type":"group.create","title":"   "}));
    assert_eq!(
        error_of(&refused),
        (
            "invalid_request".to_owned(),
            "invalid group title".to_owned()
        )
    );
    // A body that is not a group.create is malformed, a type nobody knows is unknown: only the
    // second is what an old client reads as "too old".
    let malformed = request(&mut p, "c3", json!({"type":"group.create"}));
    assert_eq!(error_of(&malformed).1, "malformed group command");
    let unknown = request(&mut p, "c4", json!({"type":"group.delete"}));
    assert_eq!(error_of(&unknown).1, "unknown command type");
}

#[test]
fn a_backend_that_does_not_serve_groups_answers_as_a_daemon_that_predates_them() {
    let d = Daemon::start(Scripted::new(Vec::new(), RunEnd::Ended, 0));
    let mut p = Peer::new(&d.path);
    for (id, frame) in [
        ("a", json!({"type":"group.list"})),
        ("b", json!({"type":"group.create","title":"x"})),
        (
            "d",
            json!({"type":"project.rename","project_id":"p-default","title":"x"}),
        ),
        (
            "c",
            json!({"type":"thread.list","kind":"roots","group_id":"g"}),
        ),
    ] {
        let r = request(&mut p, id, frame);
        assert_eq!(
            error_of(&r),
            (
                "invalid_request".to_owned(),
                "unknown command type".to_owned()
            ),
            "{id}"
        );
    }
}

#[test]
fn feeds_list_roots_and_children_newest_first_and_echo_their_kind() {
    let backend = recording(0, "x");
    let a = backend.thread_create("g1", None, "một").expect("a");
    let b = backend.thread_create("g1", None, "hai").expect("b");
    let c = backend
        .thread_create("g1", Some(&a.thread_id), "con")
        .expect("c");
    backend.thread_create("g2", None, "khác").expect("other");
    let d = Daemon::start(backend.clone());
    let mut p = Peer::new(&d.path);
    let roots = request(
        &mut p,
        "r",
        json!({"type":"thread.list","kind":"roots","group_id":"g1"}),
    );
    assert_eq!(roots["type"], "ack", "{roots}");
    assert_eq!(roots["result"]["list_kind"], "roots");
    let ids: Vec<&str> = roots["result"]["threads"]
        .as_array()
        .expect("threads")
        .iter()
        .map(|t| t["thread_id"].as_str().expect("id"))
        .collect();
    assert_eq!(ids, [b.thread_id.as_str(), a.thread_id.as_str()]);
    assert_eq!(
        roots["result"]["threads"][1]["child_count"], 1,
        "the card fields are there"
    );
    let kids = request(
        &mut p,
        "k",
        json!({"type":"thread.list","kind":"children","parent_id":a.thread_id}),
    );
    assert_eq!(kids["result"]["list_kind"], "children");
    assert_eq!(kids["result"]["threads"][0]["thread_id"], c.thread_id);
    // A group given with the parent is only a check.
    let scoped = request(
        &mut p,
        "s",
        json!({"type":"thread.list","kind":"children","parent_id":a.thread_id,"group_id":"g1"}),
    );
    assert_eq!(scoped["type"], "ack");
    // The default list is what it always was: flat, no card fields, no echo.
    let all = request(&mut p, "all", json!({"type":"thread.list"}));
    assert!(all["result"].get("list_kind").is_none(), "{all}");
    assert_eq!(
        all["result"]["threads"].as_array().expect("threads").len(),
        4
    );
    assert!(all["result"]["threads"][0].get("run_count").is_none());
    let explicit = request(
        &mut p,
        "all2",
        json!({"type":"thread.list","kind":"all","group_id":"g2"}),
    );
    assert_eq!(
        explicit["result"]["threads"]
            .as_array()
            .expect("threads")
            .len(),
        1
    );
    assert!(explicit["result"].get("list_kind").is_none());
}

#[test]
fn every_wrong_thread_list_combination_is_the_same_error_with_the_same_bytes() {
    let backend = recording(0, "x");
    let a = backend.thread_create("g1", None, "một").expect("a");
    let kid = backend
        .thread_create("g1", Some(&a.thread_id), "con")
        .expect("kid");
    backend.thread_create("g2", None, "khác").expect("other");
    let d = Daemon::start(backend);
    let mut p = Peer::new(&d.path);
    let wrong = [
        json!({"kind":"archived"}),
        json!({"kind":"roots"}),
        json!({"kind":"roots","group_id":"g1","parent_id":a.thread_id}),
        json!({"kind":"children"}),
        json!({"kind":"children","group_id":"g1"}),
        json!({"kind":"all","parent_id":a.thread_id}),
        // reaches the backend, which says no to each:
        json!({"kind":"roots","group_id":"nope"}),
        json!({"kind":"children","parent_id":"ghost"}),
        json!({"kind":"children","parent_id":kid.thread_id}),
        json!({"kind":"children","parent_id":a.thread_id,"group_id":"g2"}),
    ];
    let mut answers = Vec::new();
    for (n, mut frame) in wrong.into_iter().enumerate() {
        frame["type"] = json!("thread.list");
        let r = request(&mut p, &format!("w{n}"), frame.clone());
        answers.push((error_of(&r), frame));
    }
    for (e, frame) in &answers {
        assert_eq!(e, &answers[0].0, "{frame}");
    }
    assert_eq!(
        answers[0].0,
        (
            "invalid_request".to_owned(),
            "invalid list request".to_owned()
        )
    );
    // A cursor that is not one of the feed is the other sentence, whatever it looks like.
    for before in ["garbage", "t-999", "1:0:t-1"] {
        let r = request(
            &mut p,
            "bc",
            json!({"type":"thread.list","kind":"roots","group_id":"g1","before":before}),
        );
        assert_eq!(
            error_of(&r),
            ("invalid_request".to_owned(), "invalid cursor".to_owned()),
            "{before}"
        );
    }
    assert_eq!(
        request(&mut p, "ok", json!({"type":"thread.list"}))["type"],
        "ack",
        "still serving"
    );
}

#[test]
fn feed_pages_follow_the_frame_budget_and_the_limit_rules() {
    let heavy = "\u{1}".repeat(512);
    let backend = recording(0, "x");
    for _ in 0..100 {
        backend.thread_create("g1", None, &heavy).expect("thread");
    }
    let d = Daemon::start(backend.clone());
    let mut p = Peer::new(&d.path);
    let mut seen = Vec::new();
    let mut before: Option<String> = None;
    let mut pages = 0;
    loop {
        let mut frame = json!({"type":"thread.list","kind":"roots","group_id":"g1","limit":256});
        if let Some(b) = &before {
            frame["before"] = json!(b);
        }
        let reply = request(&mut p, "f", frame);
        assert_eq!(reply["type"], "ack", "{reply}");
        assert_eq!(
            reply["result"]["list_kind"], "roots",
            "every page echoes the kind"
        );
        let threads = reply["result"]["threads"].as_array().expect("threads");
        assert!(
            !threads.is_empty() && threads.len() < 30,
            "{}",
            threads.len()
        );
        seen.extend(
            threads
                .iter()
                .map(|t| t["thread_id"].as_str().expect("id").to_owned()),
        );
        pages += 1;
        assert!(pages <= 500, "paging never ends");
        match reply["result"]["next_before"].as_str() {
            Some(next) => before = Some(next.to_owned()),
            None => break,
        }
    }
    assert!(pages >= 4, "{pages}");
    // MemoryBackend ids count up, newest last: the feed must be strictly descending.
    assert_eq!(seen.len(), 100);
    let mut sorted = seen.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), 100, "no repeat");
    assert!(
        seen.windows(2).all(|w| num(&w[0]) > num(&w[1])),
        "newest first: {seen:?}"
    );
    // Limits of a feed: default 50, floor 1, cap 256.
    for (id, limit) in [("a", None), ("b", Some(0)), ("c", Some(100_000))] {
        let mut frame = json!({"type":"thread.list","kind":"roots","group_id":"g1"});
        if let Some(l) = limit {
            frame["limit"] = json!(l);
        }
        assert_eq!(request(&mut p, id, frame)["type"], "ack");
    }
    let asked = backend.feed_limits.lock().expect("lock").clone();
    assert_eq!(&asked[asked.len() - 3..], [50, 1, 256]);
}

fn num(id: &str) -> u64 {
    id.trim_start_matches("t-").parse().expect("number")
}

// ---- contract 11: projects --------------------------------------------------------------------

#[test]
fn project_list_pages_follow_the_frame_budget_and_cover_every_project_once() {
    // ~3 KiB per project once escaped (a title of 512 control characters).
    let heavy = "\u{1}".repeat(512);
    let backend = recording(0, "x");
    let mut made = Vec::new();
    for _ in 0..80 {
        made.push(backend.project_create(&heavy).expect("project").project_id);
    }
    let d = Daemon::start(backend);
    let mut p = Peer::new(&d.path);
    let mut seen = Vec::new();
    let mut before: Option<String> = None;
    let mut pages = 0;
    loop {
        let mut frame = json!({"type":"project.list","limit":256});
        if let Some(b) = &before {
            frame["before"] = json!(b);
        }
        let reply = request(&mut p, "pl", frame);
        assert_eq!(reply["type"], "ack", "{reply}");
        let projects = reply["result"]["projects"].as_array().expect("projects");
        assert!(
            !projects.is_empty() && projects.len() < 30,
            "{}",
            projects.len()
        );
        seen.extend(
            projects
                .iter()
                .map(|x| x["project_id"].as_str().expect("id").to_owned()),
        );
        pages += 1;
        assert!(pages <= 500, "paging never ends");
        match reply["result"]["next_before"].as_str() {
            Some(next) => {
                assert_eq!(next, projects.last().expect("last")["project_id"]);
                before = Some(next.to_owned());
            }
            None => break,
        }
    }
    assert!(
        pages >= 3,
        "80 heavy projects need several pages, got {pages}"
    );
    made.reverse(); // newest first, then the default project (created first)
    made.push("p-default".to_owned());
    assert_eq!(seen, made, "in order, no gap, no repeat");
}

#[test]
fn project_list_limit_defaults_to_100_and_is_capped_at_256() {
    let backend = recording(0, "x");
    let d = Daemon::start(backend.clone());
    let mut p = Peer::new(&d.path);
    for (id, limit) in [
        ("a", None),
        ("b", Some(0)),
        ("c", Some(7)),
        ("d", Some(100_000)),
    ] {
        let mut frame = json!({"type":"project.list"});
        if let Some(l) = limit {
            frame["limit"] = json!(l);
        }
        assert_eq!(request(&mut p, id, frame)["type"], "ack");
    }
    assert_eq!(
        *backend.project_limits.lock().expect("lock"),
        [100, 1, 7, 256]
    );
}

#[test]
fn project_create_returns_the_project_and_every_refusal_is_one_sentence() {
    let backend = recording(0, "x");
    let d = Daemon::start(backend);
    let mut p = Peer::new(&d.path);
    let ok = request(
        &mut p,
        "c1",
        json!({"type":"project.create","title":"Dự án Emza"}),
    );
    assert_eq!(ok["type"], "ack", "{ok}");
    assert_eq!(ok["result"]["project"]["title"], "Dự án Emza");
    assert_eq!(ok["result"]["project"]["group_count"], 0);
    let refused = request(&mut p, "c2", json!({"type":"project.create","title":"  "}));
    assert_eq!(
        error_of(&refused),
        (
            "invalid_request".to_owned(),
            "invalid project title".to_owned()
        )
    );
    let malformed = request(&mut p, "c3", json!({"type":"project.create"}));
    assert_eq!(error_of(&malformed).1, "malformed project command");
    let unknown = request(&mut p, "c4", json!({"type":"project.delete"}));
    assert_eq!(error_of(&unknown).1, "unknown command type");
}

#[test]
fn project_rename_returns_the_project_and_checks_the_project_before_the_title() {
    let backend = recording(0, "x");
    let made = backend.project_create("cũ").expect("project").project_id;
    let d = Daemon::start(backend);
    let mut p = Peer::new(&d.path);
    let ok = request(
        &mut p,
        "n1",
        json!({"type":"project.rename","project_id":made,"title":"mới"}),
    );
    assert_eq!(ok["type"], "ack", "{ok}");
    assert_eq!(ok["result"]["project"]["project_id"], json!(made));
    assert_eq!(ok["result"]["project"]["title"], "mới");
    // The default project is renamed like any other, and the list shows it.
    let default = request(
        &mut p,
        "n2",
        json!({"type":"project.rename","project_id":"p-default","title":"Emza Desktop"}),
    );
    assert_eq!(
        default["result"]["project"]["title"], "Emza Desktop",
        "{default}"
    );
    let list = request(&mut p, "n3", json!({"type":"project.list"}));
    let titles: Vec<&str> = list["result"]["projects"]
        .as_array()
        .expect("projects")
        .iter()
        .map(|x| x["title"].as_str().expect("title"))
        .collect();
    assert!(
        titles.contains(&"mới") && titles.contains(&"Emza Desktop"),
        "{titles:?}"
    );
    // One project sentence for an unknown project, whatever the title; one title sentence for a bad one.
    for (id, frame, want) in [
        (
            "n4",
            json!({"type":"project.rename","project_id":"p-ghost","title":"x"}),
            "invalid project",
        ),
        (
            "n5",
            json!({"type":"project.rename","project_id":"p-ghost","title":"  "}),
            "invalid project",
        ),
        (
            "n6",
            json!({"type":"project.rename","project_id":made,"title":"  "}),
            "invalid project title",
        ),
    ] {
        let r = request(&mut p, id, frame);
        assert_eq!(
            error_of(&r),
            ("invalid_request".to_owned(), want.to_owned()),
            "{id}"
        );
    }
    let malformed = request(&mut p, "n7", json!({"type":"project.rename","title":"x"}));
    assert_eq!(error_of(&malformed).1, "malformed project command");
    let no_title = request(
        &mut p,
        "n8",
        json!({"type":"project.rename","project_id":"p-default"}),
    );
    assert_eq!(error_of(&no_title).1, "malformed project command");
}

#[test]
fn group_calls_name_a_project_and_the_ack_echoes_it() {
    let backend = recording(0, "x");
    let a = backend.project_create("A").expect("project").project_id;
    let d = Daemon::start(backend);
    let mut p = Peer::new(&d.path);
    // No project: the default one, and the ack says so.
    let made = request(
        &mut p,
        "m1",
        json!({"type":"group.create","title":"mặc định"}),
    );
    assert_eq!(made["result"]["project_id"], "p-default", "{made}");
    let default_list = request(&mut p, "l1", json!({"type":"group.list"}));
    assert_eq!(default_list["result"]["project_id"], "p-default");
    assert_eq!(
        default_list["result"]["groups"]
            .as_array()
            .expect("groups")
            .len(),
        1
    );
    // A named project: its own groups, and the echo.
    let in_a = request(
        &mut p,
        "m2",
        json!({"type":"group.create","title":"của A","project_id":a}),
    );
    assert_eq!(in_a["result"]["project_id"], json!(a), "{in_a}");
    let list_a = request(&mut p, "l2", json!({"type":"group.list","project_id":a}));
    assert_eq!(list_a["result"]["project_id"], json!(a));
    let groups = list_a["result"]["groups"].as_array().expect("groups");
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["title"], "của A");
    // A project that is not one: the list says "invalid list request", the create "invalid project".
    let bad_list = request(
        &mut p,
        "l3",
        json!({"type":"group.list","project_id":"p-ghost"}),
    );
    assert_eq!(
        error_of(&bad_list),
        (
            "invalid_request".to_owned(),
            "invalid list request".to_owned()
        )
    );
    let bad_create = request(
        &mut p,
        "m3",
        json!({"type":"group.create","title":"x","project_id":"p-ghost"}),
    );
    assert_eq!(
        error_of(&bad_create),
        ("invalid_request".to_owned(), "invalid project".to_owned())
    );
}

// ---- contract 12: attachments -------------------------------------------------------------------

fn sha(bytes: &[u8]) -> String {
    emza_protocol::sha256_hex(bytes)
}

fn b64(bytes: &[u8]) -> String {
    emza_protocol::encode_chunk(bytes)
}

#[test]
fn a_backend_that_does_not_serve_attachments_answers_as_a_daemon_that_predates_them() {
    let d = Daemon::start(Scripted::new(Vec::new(), RunEnd::Ended, 0));
    let mut p = Peer::new(&d.path);
    for (id, frame) in [
        ("a", json!({"type":"attachment.limits"})),
        ("b", json!({"type":"attachment.begin","name":"x","size":1})),
        (
            "c",
            json!({"type":"attachment.chunk","upload_id":"u","offset":0,"data":"AA=="}),
        ),
        (
            "d",
            json!({"type":"attachment.finish","upload_id":"u","sha256":sha(b"x")}),
        ),
        ("e", json!({"type":"attachment.cancel","upload_id":"u"})),
        (
            "f",
            json!({"type":"run.start","thread_id":"t","text":"x","attachment_ids":["a-1"]}),
        ),
    ] {
        let r = request(&mut p, id, frame);
        assert_eq!(
            error_of(&r),
            (
                "invalid_request".to_owned(),
                "unknown command type".to_owned()
            ),
            "{id}"
        );
    }
}

#[test]
fn an_upload_goes_from_begin_through_chunks_to_a_stored_attachment_and_onto_a_run() {
    let backend = mem();
    let thread = backend
        .thread_create("g1", None, "t")
        .expect("thread")
        .thread_id;
    let d = Daemon::start(backend);
    let mut p = Peer::new(&d.path);
    let limits = request(&mut p, "l", json!({"type":"attachment.limits"}));
    assert_eq!(limits["type"], "ack", "{limits}");
    assert_eq!(
        limits["result"]["attachment_limits"]["max_bytes"],
        20 * 1024 * 1024
    );
    assert_eq!(limits["result"]["attachment_limits"]["max_per_message"], 10);
    assert_eq!(
        limits["result"]["attachment_limits"]["chunk_bytes"],
        32 * 1024
    );

    let bytes: Vec<u8> = (0..70_000u32).map(|n| (n % 253) as u8).collect();
    let begin = request(
        &mut p,
        "b",
        json!({"type":"attachment.begin","name":"../../etc/báo cáo.bin","size":bytes.len(),"media_type":"application/octet-stream"}),
    );
    assert_eq!(begin["type"], "ack", "{begin}");
    let upload = begin["result"]["upload"]["upload_id"]
        .as_str()
        .expect("upload id")
        .to_owned();
    assert_eq!(begin["result"]["upload"]["chunk_bytes"], 32 * 1024);

    // Three chunks, sent back to back before the first ack is read: the connection keeps order.
    let mut offset = 0usize;
    let mut sent = Vec::new();
    for (n, chunk) in bytes.chunks(32 * 1024).enumerate() {
        let id = format!("c{n}");
        let mut frame =
            json!({"type":"attachment.chunk","upload_id":upload,"offset":offset,"data":b64(chunk)});
        frame["request_id"] = json!(id);
        p.send(frame);
        offset += chunk.len();
        sent.push((id, offset));
    }
    for (id, received) in sent {
        let ack = p.recv_type_or_error(&id);
        assert_eq!(ack["type"], "ack", "{ack}");
        assert_eq!(ack["result"]["received"], received, "{id}");
    }

    let finish = request(
        &mut p,
        "f",
        json!({"type":"attachment.finish","upload_id":upload,"sha256":sha(&bytes)}),
    );
    assert_eq!(finish["type"], "ack", "{finish}");
    let stored = &finish["result"]["attachment"];
    assert_eq!(stored["name"], "báo cáo.bin", "a name, not a path");
    assert_eq!(stored["size"], bytes.len());
    assert_eq!(stored["sha256"], sha(&bytes));
    assert_eq!(stored["media_type"], "application/octet-stream");
    let attachment = stored["attachment_id"].as_str().expect("id").to_owned();

    // The upload is closed: another chunk, another finish, are "invalid upload"; cancel is fine.
    for (id, frame) in [
        (
            "g1",
            json!({"type":"attachment.chunk","upload_id":upload,"offset":0,"data":b64(b"x")}),
        ),
        (
            "g2",
            json!({"type":"attachment.finish","upload_id":upload,"sha256":sha(&bytes)}),
        ),
    ] {
        assert_eq!(
            error_of(&request(&mut p, id, frame)),
            ("invalid_request".to_owned(), "invalid upload".to_owned())
        );
    }
    assert_eq!(
        request(
            &mut p,
            "g3",
            json!({"type":"attachment.cancel","upload_id":upload})
        )["type"],
        "ack"
    );

    // The attachment goes onto a run once; the ack echoes it; a second use is "invalid attachment".
    let started = request(
        &mut p,
        "r",
        json!({"type":"run.start","thread_id":thread,"text":"xem","attachment_ids":[attachment]}),
    );
    assert_eq!(started["type"], "ack", "{started}");
    assert_eq!(
        started["result"]["attachments"][0]["attachment_id"],
        json!(attachment)
    );
    assert_eq!(started["result"]["attachments"][0]["sha256"], sha(&bytes));
    let again = request(
        &mut p,
        "r2",
        json!({"type":"run.start","thread_id":thread,"text":"lại","attachment_ids":[attachment]}),
    );
    assert_eq!(
        error_of(&again),
        (
            "invalid_request".to_owned(),
            "invalid attachment".to_owned()
        )
    );
    // A run without attachments has no echo at all.
    let plain = request(
        &mut p,
        "r3",
        json!({"type":"run.start","thread_id":thread,"text":"thường"}),
    );
    assert_eq!(plain["type"], "ack", "{plain}");
    assert!(plain["result"].get("attachments").is_none(), "{plain}");
}

#[test]
fn every_way_an_upload_can_be_wrong_is_one_fixed_sentence() {
    let limits = emza_protocol::AttachmentLimits {
        max_bytes: 100,
        max_per_message: 2,
        chunk_bytes: 8,
    };
    let backend =
        Arc::new(MemoryBackend::new(0, Duration::from_millis(1)).with_attachment_limits(limits));
    let thread = backend
        .thread_create("g1", None, "t")
        .expect("thread")
        .thread_id;
    let d = Daemon::start(backend);
    let mut p = Peer::new(&d.path);
    let say = |p: &mut Peer, id: &str, frame: Value| error_of(&request(p, id, frame)).1;

    // begin: size first (before any byte is written), then the name.
    assert_eq!(
        say(
            &mut p,
            "1",
            json!({"type":"attachment.begin","name":"x","size":0})
        ),
        "attachment is empty"
    );
    assert_eq!(
        say(
            &mut p,
            "2",
            json!({"type":"attachment.begin","name":"x","size":101})
        ),
        "attachment too large"
    );
    for name in ["", "   ", "dir/", "..", "\u{7}\u{8}"] {
        assert_eq!(
            say(
                &mut p,
                "3",
                json!({"type":"attachment.begin","name":name,"size":10})
            ),
            "invalid attachment name",
            "{name:?}"
        );
    }
    let open = |p: &mut Peer, size: u64| {
        request(
            p,
            "o",
            json!({"type":"attachment.begin","name":"f","size":size}),
        )["result"]["upload"]["upload_id"]
            .as_str()
            .expect("upload")
            .to_owned()
    };
    let up = open(&mut p, 10);
    // chunk: not base64 (or not padded), empty, over the chunk limit: one sentence, nothing taken.
    for (id, data) in [
        ("4", "not base64!"),
        ("5", ""),
        ("6", "AAAAAAAAAAAA"),
        ("7", "AA"),
    ] {
        let frame = json!({"type":"attachment.chunk","upload_id":up,"offset":0,"data":data});
        assert_eq!(say(&mut p, id, frame), "invalid upload data", "{id}");
    }
    let first = request(
        &mut p,
        "7b",
        json!({"type":"attachment.chunk","upload_id":up,"offset":0,"data":b64(b"x")}),
    );
    assert_eq!(
        first["result"]["received"], 1,
        "a good chunk after the bad ones"
    );
    assert_eq!(
        say(
            &mut p,
            "8",
            json!({"type":"attachment.chunk","upload_id":up,"offset":0,"data":b64(b"x")})
        ),
        "invalid upload offset",
        "1 byte is in: offset 0 is behind"
    );
    assert_eq!(
        say(
            &mut p,
            "9",
            json!({"type":"attachment.chunk","upload_id":up,"offset":3,"data":b64(b"x")})
        ),
        "invalid upload offset",
        "and offset 3 is ahead"
    );
    let big = request(
        &mut p,
        "10",
        json!({"type":"attachment.chunk","upload_id":up,"offset":1,"data":b64(b"12345678")}),
    );
    assert_eq!(big["result"]["received"], 9);
    assert_eq!(
        say(
            &mut p,
            "11",
            json!({"type":"attachment.chunk","upload_id":up,"offset":9,"data":b64(b"zz")})
        ),
        "upload exceeds its declared size"
    );
    // finish: one byte short, a hash that is not a hash, then the wrong one (which drops the upload).
    assert_eq!(
        say(
            &mut p,
            "12",
            json!({"type":"attachment.finish","upload_id":up,"sha256":sha(b"x")})
        ),
        "upload is incomplete"
    );
    request(
        &mut p,
        "13",
        json!({"type":"attachment.chunk","upload_id":up,"offset":9,"data":b64(b"z")}),
    );
    for (id, hash) in [("14", "nope".to_owned()), ("15", sha(b"another file"))] {
        let frame = json!({"type":"attachment.finish","upload_id":up,"sha256":hash});
        let sentence = say(&mut p, id, frame);
        assert_eq!(
            sentence,
            if id == "14" {
                "attachment checksum mismatch"
            } else {
                "invalid upload"
            },
            "{id}"
        );
    }
    // A mismatch keeps nothing: the upload is gone, there is nothing to attach.
    // run.start: unknown ids, too many, an unknown thread.
    assert_eq!(
        say(
            &mut p,
            "16",
            json!({"type":"run.start","thread_id":thread,"text":"x","attachment_ids":["a-nope"]})
        ),
        "invalid attachment"
    );
    assert_eq!(
        say(
            &mut p,
            "17",
            json!({"type":"run.start","thread_id":thread,"text":"x","attachment_ids":["a","b","c"]})
        ),
        "too many attachments"
    );
    assert_eq!(
        say(
            &mut p,
            "18",
            json!({"type":"run.start","thread_id":"t-nope","text":"x","attachment_ids":["a"]})
        ),
        "unknown thread"
    );
    // Too many open uploads: this backend keeps sixteen (the one above was dropped by its
    // mismatch, so none is open now); the seventeenth is refused.
    for _ in 0..16 {
        open(&mut p, 10);
    }
    assert_eq!(
        say(
            &mut p,
            "19",
            json!({"type":"attachment.begin","name":"f","size":10})
        ),
        "too many uploads"
    );
}

#[test]
fn an_attachment_command_with_a_bad_body_is_malformed_and_an_unknown_one_is_unknown() {
    let d = Daemon::start(mem());
    let mut p = Peer::new(&d.path);
    for (id, frame) in [
        ("a", json!({"type":"attachment.begin","name":"x"})),
        (
            "b",
            json!({"type":"attachment.chunk","upload_id":"u","data":"AA=="}),
        ),
        ("c", json!({"type":"attachment.finish","upload_id":"u"})),
        ("d", json!({"type":"attachment.cancel"})),
    ] {
        assert_eq!(
            error_of(&request(&mut p, id, frame)).1,
            "malformed attachment command",
            "{id}"
        );
    }
    assert_eq!(
        error_of(&request(
            &mut p,
            "e",
            json!({"type":"attachment.delete","upload_id":"u"})
        ))
        .1,
        "unknown command type"
    );
}

/// A backend that takes whatever chunk it is given and remembers its length: the transport's own
/// check of the data (base64, not empty, not over 32 KiB) is then the only thing between a hostile
/// frame and the backend.
struct Lenient {
    inner: MemoryBackend,
    chunk_sizes: std::sync::Mutex<Vec<usize>>,
}

impl Backend for Lenient {
    fn health(&self) -> emza_protocol::Health {
        self.inner.health()
    }
    fn thread_list(
        &self,
        g: Option<&str>,
        b: Option<&str>,
        l: usize,
    ) -> Result<emza_transport::ThreadListPage, ErrorBody> {
        self.inner.thread_list(g, b, l)
    }
    fn thread_create(
        &self,
        g: &str,
        p: Option<&str>,
        t: &str,
    ) -> Result<emza_transport::ThreadDto, ErrorBody> {
        self.inner.thread_create(g, p, t)
    }
    fn run_start(&self, t: &str, text: &str) -> Result<String, ErrorBody> {
        self.inner.run_start(t, text)
    }
    fn run_interrupt(&self, r: &str) -> Result<(), ErrorBody> {
        self.inner.run_interrupt(r)
    }
    fn run_last_seq(&self, r: &str) -> Result<u64, ErrorBody> {
        self.inner.run_last_seq(r)
    }
    fn run_events(
        &self,
        r: &str,
        s: Option<u64>,
        l: usize,
    ) -> Result<emza_transport::RunEvents, ErrorBody> {
        self.inner.run_events(r, s, l)
    }
    fn attachment_begin(
        &self,
        name: &str,
        size: u64,
        media_type: Option<&str>,
    ) -> Result<emza_protocol::UploadTicket, ErrorBody> {
        self.inner.attachment_begin(name, size, media_type)
    }
    fn attachment_chunk(&self, _: &str, offset: u64, data: &[u8]) -> Result<u64, ErrorBody> {
        self.chunk_sizes.lock().expect("lock").push(data.len());
        Ok(offset + data.len() as u64)
    }
}

#[test]
fn the_transport_alone_keeps_empty_and_oversized_chunks_from_the_backend() {
    let backend = Arc::new(Lenient {
        inner: MemoryBackend::new(0, Duration::from_millis(1)),
        chunk_sizes: std::sync::Mutex::new(Vec::new()),
    });
    let ticket = backend
        .attachment_begin("f", 1 << 20, None)
        .expect("begin")
        .upload_id;
    let d = Daemon::start(backend.clone());
    let mut p = Peer::new(&d.path);
    let chunk =
        |data: String| json!({"type":"attachment.chunk","upload_id":ticket,"offset":0,"data":data});
    let sentence = (
        "invalid_request".to_owned(),
        "invalid upload data".to_owned(),
    );
    // Empty, one byte over the limit, not base64, not padded, and much over the limit.
    for (id, data) in [
        ("1", String::new()),
        ("2", b64(&vec![1u8; 32 * 1024 + 1])),
        ("3", "!!!!".to_owned()),
        ("4", "AAA".to_owned()),
        ("5", b64(&vec![1u8; 40_000])), // a frame that fits, with a chunk that does not
    ] {
        assert_eq!(
            error_of(&request(&mut p, id, chunk(data))),
            sentence,
            "{id}"
        );
    }
    assert!(
        backend.chunk_sizes.lock().expect("lock").is_empty(),
        "nothing of that reached the backend: {:?}",
        backend.chunk_sizes.lock().expect("lock")
    );
    // The limit itself goes through.
    let ok = request(&mut p, "6", chunk(b64(&vec![1u8; 32 * 1024])));
    assert_eq!(ok["type"], "ack", "{ok}");
    assert_eq!(*backend.chunk_sizes.lock().expect("lock"), [32 * 1024]);
}
