//! Headless E2E driver for `scripts/e2e-slice.sh` (M2-T16b). Not shipped; example only.
//!
//! Subcommands (all flags are `--name value`):
//! - `run`: start a run over the UDS, write every applied event to `--out` (JSON lines), exit 0
//!   only if seq is contiguous from 1 and the last event is terminal.
//! - `resume`: `run.subscribe` an existing run with `--since`, same checks but starting at
//!   `since+1`.
//! - `watch-disconnect`: like `run`, but exit 0 as soon as the link drop is reported
//!   (`Disconnected` then `Reconnecting`); exit 1 on timeout.
//! - `interrupt`: like `run`, then send `run.interrupt` after `--after` events. `--expect
//!   interrupted` (default): the run must end with `run.interrupted`. `--expect unsupported`: the
//!   interrupt must be refused with `interrupt_unsupported` and the run still completes.
//! - `watch-reconnect`: like `run`, but the daemon is restarted (same socket, same DB) while the
//!   run streams: exit 0 once the client reports `Disconnected`, `Reconnecting` and `Resumed`,
//!   `--idle-ms` pass with no further event, and every applied seq was contiguous (no gap, no
//!   duplicate, never `RunLost` unless `--expect lost`: T16c, the restarted daemon answers the
//!   resubscribe of the run it lost with an error reply, and that is then the expected end). The
//!   run itself need not finish: its provider died with the old daemon.
//! - `history`: `thread.history` of `--thread` (all pages) as JSON lines into `--out`.
//! - `replay`: `run.subscribe` an existing run from `--since` (default 0), write what the daemon
//!   replays, exit 0 once `--idle-ms` pass with no event and at least one arrived, contiguous
//!   from `since + 1` (events persisted by the daemon survive its restart).
//! - `list-threads`: `--create N` threads in `--group` first (default none), then `thread.list` of
//!   every group (or `--group` with `--scoped 1`) page by page with `--limit` (default: the
//!   daemon's), one thread id per line into `--out`. Exit 0 only when every page was an `ack`, no
//!   id repeats, `--expect-count` threads came back and at least `--min-pages` pages were needed.
//! - `feed-check`: contract 10 against the real daemon: two groups (one titled in NFD, which must
//!   come back in NFC), threads and a child, then `group.list` page by page (limit 1), the roots of
//!   a group with limit 2 and the children of a root, checking order, counts, card fields and that
//!   nothing repeats. Exit 0 only when every check holds.
//! - `project-check`: contract 11 against the real daemon: the default project exists, a project
//!   titled in NFD comes back in NFC, a group made in it is listed in it and only in it (the default
//!   project's list does not show it), a thread in that group moves the project to the top of
//!   `project.list`, the default project is renamed (title in NFC, activity and order untouched),
//!   and a project that is not one, or a title that is not one, is refused with the right sentence.
//!   Exit 0 only when every check holds.
//! - `attachment-check`: contract 12 against the real daemon, in two phases with a restart between
//!   them (the script restarts the daemon). `--phase upload --state FILE --max-bytes N --max-files N`:
//!   `attachment.limits` says what the daemon was started with, a file over the limit, an empty one
//!   and one with no name are refused with the right sentence before a byte is sent, and two files
//!   (a text and a pasted image, names with a path in them) are uploaded in chunks and stored with
//!   their hash and a clean name; their ids go to FILE. `--phase attach --state FILE --max-files N`
//!   (on the restarted daemon): the stored files are still there; a ghost id and too many ids are
//!   refused; `run.start` with both files is acked with the echo in order; the mock's answer names
//!   each file with its size and the first eight digits of its SHA-256; a second use of the files is
//!   refused; the history shows them on the message. Exit 0 only when every check holds.
//! - `package-check`: contract 15 against the real daemon (R2-44), over the client's `package_*` calls: the
//!   built-in package `emza/mock-provider` is listed `enabled` with its grant and a digest; a page of one
//!   package pages (limit 1); a package that is not there is `package_unknown` for enable, disable and
//!   uninstall; a relative path and the reserved publisher cannot be installed; no reply carries a path.
//!   Exit 0 only when every check holds.
//! - `fake-daemon`: tiny stand-in server for the harness self-check (NOT the real daemon); the
//!   scenario is fixed per process by `--scenario`, like the real daemon's mock provider.
//!
//! Wire assumption (T08 not final): client -> server one `emza_protocol::Command` JSON per line;
//! server -> client one `EventEnvelope` JSON per line. Lines that are not envelopes are ignored.
//! Exit codes: 0 ok, 1 check failed, 2 usage/IO error.

use emza_client::uds::UdsTransport;
use emza_client::{
    AttachmentUpload, Client, ClientEvent, ConnectionState, GroupPager, PackageError, PagerStep,
    ProjectPager, ThreadPager, UploadStatus, package_disable, package_enable, package_install,
    package_list, package_uninstall,
};
use emza_protocol::{
    AckResult, AttachmentLimits, Command, Event, EventEnvelope, Reply, ThreadCommand, sha256_hex,
};
use std::collections::HashMap;
use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::ExitCode;
use std::time::{Duration, Instant};

/// Polls until the reply to `rid` arrives (or `deadline`). Events seen meanwhile are not lost:
/// the caller only uses this before it starts a run.
fn wait_reply(
    c: &mut Client<UdsTransport>,
    rid: &str,
    t0: Instant,
    limit: Duration,
) -> Option<Reply> {
    while t0.elapsed() < limit {
        let now = u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX);
        let _ = c.poll(now);
        for r in c.take_replies() {
            let id = match &r {
                Reply::Ack { request_id, .. } => Some(request_id.as_str()),
                Reply::Error { request_id, .. } => request_id.as_deref(),
            };
            if id == Some(rid) {
                return Some(r);
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    None
}

fn is_terminal(e: &Event) -> bool {
    matches!(
        e,
        Event::RunCompleted | Event::RunFailed { .. } | Event::RunInterrupted
    )
}

fn flags(args: &[String]) -> HashMap<String, String> {
    let mut m = HashMap::new();
    let mut it = args.iter();
    while let Some(k) = it.next() {
        if let Some(name) = k.strip_prefix("--") {
            m.insert(name.to_owned(), it.next().cloned().unwrap_or_default());
        }
    }
    m
}

fn num(f: &HashMap<String, String>, k: &str, d: u64) -> u64 {
    f.get(k).and_then(|v| v.parse().ok()).unwrap_or(d)
}

enum Mode {
    Stream,
    WatchDisconnect,
    Interrupt { after: u64, unsupported: bool },
    WatchReconnect { idle: Duration },
    Replay { idle: Duration },
}

fn drive(
    f: &HashMap<String, String>,
    start: impl FnOnce(&mut Client<UdsTransport>, &str) -> Result<String, emza_client::ClientError>,
    first_seq: u64,
    mode: Mode,
) -> ExitCode {
    let mut f2 = HashMap::new();
    // T16c: after a daemon restart the run it lost is *expected* to be reported as lost.
    let expect_lost = f.get("expect").is_some_and(|v| v == "lost");
    let Some(sock) = f.get("socket") else {
        eprintln!("usage: --socket PATH required");
        return ExitCode::from(2);
    };
    let Some(out_path) = f.get("out") else {
        eprintln!("usage: --out FILE required");
        return ExitCode::from(2);
    };
    let Ok(mut out) = std::fs::File::create(out_path) else {
        eprintln!("cannot create --out");
        return ExitCode::from(2);
    };
    let Ok(transport) = UdsTransport::connect(sock) else {
        eprintln!("connect failed");
        return ExitCode::from(2);
    };
    let mut client = Client::new(transport);
    if f.get("thread").is_some_and(|t| t == "auto") && f.get("run").is_none() {
        let t0 = Instant::now();
        let thread = client
            .create_thread("e2e", "e2e")
            .ok()
            .and_then(|rid| wait_reply(&mut client, &rid, t0, Duration::from_secs(5)))
            .and_then(|r| match r {
                Reply::Ack { result, .. } => result.thread.map(|t| t.thread_id),
                Reply::Error { .. } => None,
            });
        let Some(t) = thread else {
            eprintln!("thread.create failed");
            return ExitCode::from(2);
        };
        f2 = f.clone();
        f2.insert("thread".to_owned(), t);
    }
    let f = &f2;
    let thread = f.get("thread").cloned().unwrap_or_default();
    let Ok(start_rid) = start(&mut client, &thread) else {
        eprintln!("start failed");
        return ExitCode::from(2);
    };
    let mut acked_run: Option<String> = None;
    let start_rid_needs_ack = f.contains_key("text");
    let timeout = Duration::from_millis(num(f, "timeout-ms", 30_000));
    let t0 = Instant::now();
    let mut expected = first_seq;
    let mut saw_disconnected = false;
    let mut saw_reconnecting = false;
    let mut resumed = false;
    let mut last_event_at = Instant::now();
    let mut interrupt_rid: Option<String> = None;
    let mut interrupt_error: Option<String> = None;
    loop {
        let now_ms = u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX);
        let evs = client.poll(now_ms);
        for r in client.take_replies() {
            match r {
                Reply::Ack { request_id, result } if request_id == start_rid => {
                    acked_run = result.run_id;
                }
                Reply::Error { request_id, error } if request_id.as_deref() == Some(&start_rid) => {
                    eprintln!("FAIL start rejected: {}", error.code);
                    return ExitCode::from(1);
                }
                Reply::Error { request_id, error }
                    if request_id.is_some() && request_id == interrupt_rid =>
                {
                    interrupt_error = Some(error.code);
                }
                _ => {}
            }
        }
        for ev in evs {
            match ev {
                ClientEvent::Applied(env) => {
                    if let Some(r) = &acked_run
                        && *r != env.run_id
                    {
                        eprintln!("FAIL ack run_id {r} != event run_id {}", env.run_id);
                        return ExitCode::from(1);
                    }
                    if env.seq != expected {
                        eprintln!("FAIL seq {} expected {expected}", env.seq);
                        return ExitCode::from(1);
                    }
                    expected += 1;
                    last_event_at = Instant::now();
                    if let Ok(line) = serde_json::to_string(&env) {
                        let _ = writeln!(out, "{line}");
                        let _ = out.flush();
                    }
                    if let Mode::Interrupt { after, unsupported } = mode {
                        if interrupt_rid.is_none() && env.seq >= after {
                            match client.interrupt(&env.run_id) {
                                Ok(rid) => interrupt_rid = Some(rid),
                                Err(_) => {
                                    eprintln!("FAIL interrupt could not be sent");
                                    return ExitCode::from(1);
                                }
                            }
                        }
                        if is_terminal(&env.event) {
                            let ended_ok = if unsupported {
                                interrupt_error.as_deref() == Some("interrupt_unsupported")
                                    && matches!(env.event, Event::RunCompleted)
                            } else {
                                matches!(env.event, Event::RunInterrupted)
                            };
                            if !ended_ok {
                                eprintln!(
                                    "FAIL interrupt outcome: last={:?} interrupt_error={interrupt_error:?}",
                                    env.event
                                );
                                return ExitCode::from(1);
                            }
                            println!("OK interrupt last_seq={}", env.seq);
                            return ExitCode::SUCCESS;
                        }
                    }
                    if matches!(mode, Mode::Stream) && is_terminal(&env.event) {
                        if matches!(mode, Mode::Stream)
                            && start_rid_needs_ack
                            && acked_run.is_none()
                        {
                            eprintln!("FAIL run.start was never acked with run_id");
                            return ExitCode::from(1);
                        }
                        println!("OK last_seq={}", env.seq);
                        return ExitCode::SUCCESS;
                    }
                }
                ClientEvent::State(ConnectionState::Disconnected) => saw_disconnected = true,
                ClientEvent::State(ConnectionState::Reconnecting { .. }) if saw_disconnected => {
                    saw_reconnecting = true;
                    if matches!(mode, Mode::WatchDisconnect) {
                        println!("OK disconnected->reconnecting last_seq={}", expected - 1);
                        return ExitCode::SUCCESS;
                    }
                }
                ClientEvent::Resumed => {
                    resumed = true;
                    last_event_at = Instant::now();
                }
                ClientEvent::RunLost { run_id } => {
                    // Lost is only a valid end when asked for, and for a reconnect only after the
                    // client really went down and came back.
                    let allowed = expect_lost
                        && match mode {
                            Mode::WatchReconnect { .. } => resumed && saw_reconnecting,
                            Mode::Replay { .. } => true,
                            _ => false,
                        };
                    if allowed {
                        println!("OK run lost {run_id} last_seq={}", expected - 1);
                        return ExitCode::SUCCESS;
                    }
                    eprintln!("FAIL run lost {run_id}");
                    return ExitCode::from(1);
                }
                _ => {}
            }
        }
        match mode {
            Mode::WatchReconnect { idle }
                if resumed && saw_reconnecting && last_event_at.elapsed() >= idle =>
            {
                println!(
                    "OK disconnected->reconnecting->resumed, contiguous to last_seq={}",
                    expected - 1
                );
                return ExitCode::SUCCESS;
            }
            Mode::Replay { idle } if expected > first_seq && last_event_at.elapsed() >= idle => {
                println!(
                    "OK replay count={} last_seq={}",
                    expected - first_seq,
                    expected - 1
                );
                return ExitCode::SUCCESS;
            }
            _ => {}
        }
        if t0.elapsed() > timeout {
            eprintln!("FAIL timeout, last_seq={}", expected - 1);
            return ExitCode::from(1);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn envelope(run: &str, seq: u64, event: Event) -> EventEnvelope {
    EventEnvelope {
        event_id: format!("{run}-e{seq}"),
        run_id: run.to_owned(),
        seq,
        occurred_at: "2026-12-01T09:00:00.000Z".to_owned(),
        event,
    }
}

fn fake_events(run: &str, n: u64, scenario: &str) -> Vec<EventEnvelope> {
    (1..=n)
        .map(|s| {
            let ev = if s == 1 {
                Event::RunStarted {
                    thread_id: "t-1".to_owned(),
                    snapshot: None,
                }
            } else if s == n && matches!(scenario, "error" | "disconnect") {
                Event::RunFailed {
                    error: emza_protocol::ErrorBody {
                        code: emza_protocol::error_code::PROVIDER_FAILED.to_owned(),
                        message: "fake".to_owned(),
                        retryable: false,
                    },
                }
            } else if s == n {
                Event::RunCompleted
            } else if s == n - 1 && scenario == "usage" {
                Event::Usage {
                    input: Some(1),
                    output: Some(1),
                    source: emza_protocol::UsageSource::Provider,
                }
            } else {
                Event::MessageDelta {
                    text: format!("chunk {s}"),
                }
            };
            envelope(run, s, ev)
        })
        .collect()
}

/// Sends events `from..=n` with a delay; stops quietly when the peer is gone.
fn stream(s: &mut UnixStream, run: &str, from: u64, n: u64, delay: u64, scenario: &str) {
    for env in fake_events(run, n, scenario)
        .into_iter()
        .filter(|e| e.seq >= from)
    {
        let Ok(mut line) = serde_json::to_vec(&env) else {
            return;
        };
        line.push(b'\n');
        if s.write_all(&line).is_err() {
            return;
        }
        std::thread::sleep(Duration::from_millis(delay));
    }
}

fn fake_daemon(f: &HashMap<String, String>) -> ExitCode {
    let Some(sock) = f.get("socket") else {
        return ExitCode::from(2);
    };
    let (n, delay) = (num(f, "events", 12), num(f, "delay-ms", 40));
    let Ok(listener) = UnixListener::bind(sock) else {
        return ExitCode::from(2);
    };
    let scenario = f.get("scenario").cloned().unwrap_or_default();
    for conn in listener.incoming() {
        let Ok(stream_conn) = conn else { continue };
        let sc = scenario.clone();
        std::thread::spawn(move || {
            let Ok(mut w) = stream_conn.try_clone() else {
                return;
            };
            let r = std::io::BufReader::new(stream_conn);
            for line in std::io::BufRead::lines(r) {
                let Ok(line) = line else { return };
                if let Ok(ThreadCommand::Create {
                    request_id,
                    group_id,
                    title,
                    ..
                }) = serde_json::from_str::<ThreadCommand>(&line)
                {
                    let ack = serde_json::json!({"type":"ack","request_id":request_id,
                        "result":{"thread":{"thread_id":"t-1","group_id":group_id,"title":title}}});
                    let _ = writeln!(w, "{ack}");
                    continue;
                }
                match serde_json::from_str::<Command>(&line) {
                    Ok(Command::RunStart { request_id, .. }) => {
                        let ack = serde_json::json!({"type":"ack","request_id":request_id,"result":{"run_id":"r-1"}});
                        let _ = writeln!(w, "{ack}");
                        stream(&mut w, "r-1", 1, n, delay, &sc);
                    }
                    Ok(Command::RunSubscribe {
                        request_id,
                        run_id,
                        since_seq,
                    }) => {
                        let ack = serde_json::json!({"type":"ack","request_id":request_id});
                        let _ = writeln!(w, "{ack}");
                        stream(&mut w, &run_id, since_seq.unwrap_or(0) + 1, n, delay, &sc);
                    }
                    _ => {}
                }
            }
        });
    }
    ExitCode::SUCCESS
}

/// `thread.history` of `--thread`: one JSON line per run (newest first) into `--out`, following
/// `next_before` until the last page. Exit 0 when every page was answered.
fn history(f: &HashMap<String, String>) -> ExitCode {
    let (Some(sock), Some(thread), Some(out_path)) =
        (f.get("socket"), f.get("thread"), f.get("out"))
    else {
        eprintln!("usage: --socket PATH --thread ID --out FILE");
        return ExitCode::from(2);
    };
    let Ok(mut out) = std::fs::File::create(out_path) else {
        eprintln!("cannot create --out");
        return ExitCode::from(2);
    };
    let Ok(transport) = UdsTransport::connect(sock) else {
        eprintln!("connect failed");
        return ExitCode::from(2);
    };
    let mut client = Client::new(transport);
    let limit = u32::try_from(num(f, "limit", 50)).ok();
    let (mut before, mut runs, mut pages) = (None::<String>, 0usize, 0usize);
    loop {
        let t0 = Instant::now();
        let reply = client
            .thread_history(thread, before.as_deref(), limit)
            .ok()
            .and_then(|rid| wait_reply(&mut client, &rid, t0, Duration::from_secs(10)));
        let Some(Reply::Ack { result, .. }) = reply else {
            eprintln!("FAIL history page {pages}: {reply:?}");
            return ExitCode::from(1);
        };
        let Some(page) = result.history else {
            eprintln!("FAIL ack without history");
            return ExitCode::from(1);
        };
        for run in &page.runs {
            let Ok(line) = serde_json::to_string(run) else {
                return ExitCode::from(1);
            };
            if writeln!(out, "{line}").is_err() {
                return ExitCode::from(2);
            }
        }
        runs += page.runs.len();
        pages += 1;
        match page.next_before {
            Some(next) if pages < 1_000 => before = Some(next),
            _ => break,
        }
    }
    println!("OK history runs={runs} pages={pages}");
    ExitCode::SUCCESS
}

/// Creates `--create` threads, then lists them page by page (contract 9). See the header.
fn list_threads(f: &HashMap<String, String>) -> ExitCode {
    let (Some(sock), Some(out_path)) = (f.get("socket"), f.get("out")) else {
        eprintln!("usage: --socket PATH --out FILE [--create N] [--group G] [--limit N]");
        return ExitCode::from(2);
    };
    let Ok(mut out) = std::fs::File::create(out_path) else {
        eprintln!("cannot create --out");
        return ExitCode::from(2);
    };
    let Ok(transport) = UdsTransport::connect(sock) else {
        eprintln!("connect failed");
        return ExitCode::from(2);
    };
    let mut client = Client::new(transport);
    let group = f.get("group").map_or("e2e-list", String::as_str);
    for i in 0..num(f, "create", 0) {
        let t0 = Instant::now();
        let created = client
            .create_thread(group, &format!("e2e list {i}"))
            .ok()
            .and_then(|rid| wait_reply(&mut client, &rid, t0, Duration::from_secs(10)));
        if !matches!(created, Some(Reply::Ack { .. })) {
            eprintln!("FAIL thread.create {i}: {created:?}");
            return ExitCode::from(1);
        }
    }
    let scope = f.get("scoped").is_some_and(|v| v == "1").then_some(group);
    let limit = f.get("limit").and_then(|v| v.parse::<u32>().ok());
    let mut pager = ThreadPager::new();
    let mut before: Option<String> = None;
    loop {
        let t0 = Instant::now();
        let reply = client
            .list_threads_page(scope, before.as_deref(), limit)
            .ok()
            .and_then(|rid| wait_reply(&mut client, &rid, t0, Duration::from_secs(10)));
        let Some(Reply::Ack { result, .. }) = reply else {
            eprintln!("FAIL thread.list page {}: {reply:?}", pager.pages() + 1);
            return ExitCode::from(1);
        };
        match pager.accept(&result) {
            Ok(PagerStep::More { before: next }) => before = Some(next),
            Ok(PagerStep::Done) => break,
            Err(e) => {
                eprintln!("FAIL pager stopped: {e:?}");
                return ExitCode::from(1);
            }
        }
    }
    let pages = pager.pages();
    let ids: Vec<String> = pager
        .into_threads()
        .into_iter()
        .map(|t| t.thread_id)
        .collect();
    for id in &ids {
        if writeln!(out, "{id}").is_err() {
            return ExitCode::from(2);
        }
    }
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    if unique.len() != ids.len() {
        eprintln!("FAIL a thread was listed twice");
        return ExitCode::from(1);
    }
    if f.get("expect-count")
        .is_some_and(|n| n.parse::<usize>().ok() != Some(ids.len()))
    {
        eprintln!(
            "FAIL {} threads, expected {:?}",
            ids.len(),
            f.get("expect-count")
        );
        return ExitCode::from(1);
    }
    if (pages as u64) < num(f, "min-pages", 1) {
        eprintln!(
            "FAIL {pages} pages, expected at least {}",
            num(f, "min-pages", 1)
        );
        return ExitCode::from(1);
    }
    println!("OK list threads={} pages={pages}", ids.len());
    ExitCode::SUCCESS
}

/// Sends one request and waits for its `ack`; an `error` reply becomes `Err("code: message")`.
fn call(
    client: &mut Client<UdsTransport>,
    send: impl FnOnce(&mut Client<UdsTransport>) -> Result<String, emza_client::ClientError>,
) -> Result<AckResult, String> {
    let t0 = Instant::now();
    let rid = send(client).map_err(|_| "send failed".to_owned())?;
    match wait_reply(client, &rid, t0, Duration::from_secs(10)) {
        Some(Reply::Ack { result, .. }) => Ok(result),
        Some(Reply::Error { error, .. }) => Err(format!("{}: {}", error.code, error.message)),
        None => Err("no reply".to_owned()),
    }
}

fn check(ok: bool, what: &str) -> Result<(), String> {
    if ok {
        Ok(())
    } else {
        Err(format!("check failed: {what}"))
    }
}

/// Contract 10 against the real daemon. See the header.
fn feed_check(f: &HashMap<String, String>) -> ExitCode {
    let Some(sock) = f.get("socket") else {
        eprintln!("usage: --socket PATH");
        return ExitCode::from(2);
    };
    let Ok(transport) = UdsTransport::connect(sock) else {
        eprintln!("connect failed");
        return ExitCode::from(2);
    };
    let mut c = Client::new(transport);
    let run = |c: &mut Client<UdsTransport>| -> Result<(usize, usize, usize), String> {
        // The title of group A is written decomposed (NFD); the daemon stores NFC.
        let a = call(c, |c| c.create_group("Vie\u{323}\u{302}t A"))?
            .group
            .ok_or("no group")?;
        check(a.title == "Vi\u{1ec7}t A", "the title came back in NFC")?;
        check(
            a.thread_count == 0 && a.latest_thread_title.is_none(),
            "a new group is empty",
        )?;
        let b = call(c, |c| c.create_group("Nhóm B"))?
            .group
            .ok_or("no group")?;
        let pause = || std::thread::sleep(Duration::from_millis(4));
        let mut roots = Vec::new();
        for i in 1..=3 {
            pause();
            let t = call(c, |c| c.create_thread(&a.group_id, &format!("ngày {i}")))?
                .thread
                .ok_or("no thread")?;
            check(
                t.created_at.is_some() && t.run_count == Some(0) && t.child_count == Some(0),
                "the create ack is a card",
            )?;
            roots.push(t.thread_id);
        }
        pause();
        let kid = call(c, |c| {
            c.create_thread_in(&a.group_id, Some(&roots[0]), "con")
        })?
        .thread
        .ok_or("no thread")?;
        pause();
        call(c, |c| c.create_thread(&b.group_id, "một mình"))?;
        // group.list, one group per page: B (newest activity), then A, nothing repeated.
        let mut pager = GroupPager::new();
        let mut before: Option<String> = None;
        loop {
            let result = call(c, |c| c.list_groups(before.as_deref(), Some(1)))?;
            match pager.accept(&result).map_err(|e| format!("{e:?}"))? {
                PagerStep::More { before: next } => before = Some(next),
                PagerStep::Done => break,
            }
        }
        let groups = pager.into_groups();
        let ids: Vec<&str> = groups.iter().map(|g| g.group_id.as_str()).collect();
        check(
            ids == [b.group_id.as_str(), a.group_id.as_str()],
            "groups by activity, newest first",
        )?;
        check(groups[1].thread_count == 3, "roots only are counted")?;
        check(
            groups[1].latest_thread_title.as_deref() == Some("ngày 1"),
            "a child's activity lifts its parent into the preview",
        )?;
        // The roots of A, two per page: newest created first, with the card fields.
        let mut pager = ThreadPager::new();
        let mut before: Option<String> = None;
        loop {
            let result = call(c, |c| {
                c.list_root_threads(&a.group_id, before.as_deref(), Some(2))
            })?;
            match pager.accept(&result).map_err(|e| format!("{e:?}"))? {
                PagerStep::More { before: next } => before = Some(next),
                PagerStep::Done => break,
            }
        }
        check(
            pager.pages() == 2,
            "three roots at two per page are two pages",
        )?;
        let cards = pager.into_threads();
        let order: Vec<&str> = cards.iter().map(|t| t.thread_id.as_str()).collect();
        check(
            order == [roots[2].as_str(), roots[1].as_str(), roots[0].as_str()],
            "roots newest created first",
        )?;
        check(
            cards[2].child_count == Some(1) && cards[0].child_count == Some(0),
            "child counts",
        )?;
        check(
            cards.iter().all(|t| t.parent_id.is_none()),
            "no child among the roots",
        )?;
        let kids = call(c, |c| c.list_child_threads(&roots[0], None, None, None))?
            .threads
            .ok_or("no threads")?;
        check(
            kids.len() == 1 && kids[0].thread_id == kid.thread_id,
            "the child of the first root",
        )?;
        check(
            kids[0].parent_id.as_deref() == Some(roots[0].as_str()),
            "it names its parent",
        )?;
        Ok((groups.len(), cards.len(), kids.len()))
    };
    match run(&mut c) {
        Ok((groups, roots, children)) => {
            println!("OK feed groups={groups} roots={roots} children={children}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("FAIL {e}");
            ExitCode::from(1)
        }
    }
}

/// Contract 11 against the real daemon. See the header.
fn project_check(f: &HashMap<String, String>) -> ExitCode {
    let Some(sock) = f.get("socket") else {
        eprintln!("usage: --socket PATH");
        return ExitCode::from(2);
    };
    let Ok(transport) = UdsTransport::connect(sock) else {
        eprintln!("connect failed");
        return ExitCode::from(2);
    };
    let mut c = Client::new(transport);
    let run = |c: &mut Client<UdsTransport>| -> Result<(usize, usize), String> {
        let list =
            |c: &mut Client<UdsTransport>| -> Result<Vec<emza_protocol::ProjectSummary>, String> {
                let mut pager = ProjectPager::new();
                let mut before: Option<String> = None;
                loop {
                    let result = call(c, |c| c.list_projects(before.as_deref(), Some(1)))?;
                    match pager.accept(&result).map_err(|e| format!("{e:?}"))? {
                        PagerStep::More { before: next } => before = Some(next),
                        PagerStep::Done => return Ok(pager.into_projects()),
                    }
                }
            };
        let first = list(c)?;
        check(
            first.len() == 1,
            "a new daemon has exactly the default project",
        )?;
        let default = first[0].clone();
        check(
            !default.title.is_empty() && default.group_count == 0,
            "it has a title and no groups",
        )?;
        // A project titled in NFD comes back in NFC.
        let p = call(c, |c| c.create_project("Vie\u{323}\u{302}t P"))?
            .project
            .ok_or("no project")?;
        check(
            p.title == "Vi\u{1ec7}t P" && p.group_count == 0,
            "the project title came back in NFC",
        )?;
        // A group made in it, and where it shows up.
        let made = call(c, |c| c.create_group_in(&p.project_id, "Nhóm trong dự án"))?;
        check(
            made.project_id.as_deref() == Some(p.project_id.as_str()),
            "the create ack names the project",
        )?;
        let group = made.group.ok_or("no group")?;
        let mut pager = GroupPager::new();
        let mut before: Option<String> = None;
        loop {
            let result = call(c, |c| {
                c.list_groups_in(&p.project_id, before.as_deref(), Some(1))
            })?;
            check(
                result.project_id.as_deref() == Some(p.project_id.as_str()),
                "the list ack names the project",
            )?;
            match pager.accept(&result).map_err(|e| format!("{e:?}"))? {
                PagerStep::More { before: next } => before = Some(next),
                PagerStep::Done => break,
            }
        }
        let in_p = pager.into_groups();
        check(
            in_p.len() == 1 && in_p[0].group_id == group.group_id,
            "the project lists its group",
        )?;
        let in_default = call(c, |c| c.list_groups(None, None))?;
        check(
            in_default.project_id.as_deref() == Some(default.project_id.as_str())
                && in_default
                    .groups
                    .as_deref()
                    .is_some_and(|g| g.iter().all(|x| x.group_id != group.group_id)),
            "the default project does not list it",
        )?;
        // A thread in that group moves the project to the top.
        std::thread::sleep(Duration::from_millis(4));
        call(c, |c| c.create_thread(&group.group_id, "gốc"))?;
        let after = list(c)?;
        check(
            after.len() == 2 && after[0].project_id == p.project_id,
            "the project with the newest activity leads",
        )?;
        check(
            after[0].group_count == 1 && after[1].project_id == default.project_id,
            "counts and order",
        )?;
        // Renaming the default project (the owner's way to call it something else): NFC, and not
        // activity, so neither the stamp nor the order moves.
        let renamed = call(c, |c| {
            c.rename_project(&default.project_id, "Emza Vie\u{323}\u{302}t")
        })?
        .project
        .ok_or("no project in the rename ack")?;
        check(
            renamed.project_id == default.project_id
                && renamed.title == "Emza Vi\u{1ec7}t"
                && renamed.last_activity_at == default.last_activity_at,
            "the rename ack is the default project, title in NFC, activity untouched",
        )?;
        let renamed_list = list(c)?;
        check(
            renamed_list.len() == 2
                && renamed_list[0].project_id == p.project_id
                && renamed_list[1].title == renamed.title
                && renamed_list[1].last_activity_at == default.last_activity_at,
            "project.list shows the new title and keeps the order",
        )?;
        let bad_rename = call(c, |c| c.rename_project("p-ghost", "x"))
            .err()
            .unwrap_or_default();
        check(
            bad_rename.contains("invalid project") && !bad_rename.contains("title"),
            "project.rename of an unknown project",
        )?;
        let bad_rename_title = call(c, |c| c.rename_project(&p.project_id, "   "))
            .err()
            .unwrap_or_default();
        check(
            bad_rename_title.contains("invalid project title"),
            "project.rename with a blank title",
        )?;
        // A project that is not one.
        let bad_list = call(c, |c| c.list_groups_in("p-ghost", None, None))
            .err()
            .unwrap_or_default();
        check(
            bad_list.contains("invalid list request"),
            "group.list in an unknown project",
        )?;
        let bad_create = call(c, |c| c.create_group_in("p-ghost", "x"))
            .err()
            .unwrap_or_default();
        check(
            bad_create.contains("invalid project"),
            "group.create in an unknown project",
        )?;
        let bad_title = call(c, |c| c.create_project("   "))
            .err()
            .unwrap_or_default();
        check(
            bad_title.contains("invalid project title"),
            "project.create with a blank title",
        )?;
        Ok((after.len(), in_p.len()))
    };
    match run(&mut c) {
        Ok((projects, groups)) => {
            println!("OK project projects={projects} groups={groups}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("FAIL {e}");
            ExitCode::from(1)
        }
    }
}

/// A text file the check uploads: Vietnamese lines, about 100 000 bytes.
fn attachment_text() -> Vec<u8> {
    let line = "Dòng văn bản thử nghiệm cho đính kèm của Emza.\n";
    line.repeat(100_000 / line.len() + 1).into_bytes()
}

/// A "pasted image": a PNG signature and a pattern, 70 000 bytes (three chunks).
fn attachment_image() -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend((0..70_000 - 8).map(|n| (n * 7 % 251) as u8));
    bytes
}

/// Drives one upload the way a UI does (poll, hand over the replies) until it ends.
fn finish_upload(
    c: &mut Client<UdsTransport>,
    mut up: AttachmentUpload,
) -> Result<(UploadStatus, u64), String> {
    let t0 = Instant::now();
    while !up.is_finished() {
        up.drive(c).map_err(|_| "the link dropped".to_owned())?;
        let now = u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX);
        let _ = c.poll(now);
        for reply in c.take_replies() {
            if !up.accept(&reply) {
                return Err(format!("a reply nobody owns: {reply:?}"));
            }
        }
        if t0.elapsed() > Duration::from_secs(30) {
            return Err("the upload took more than 30 s".to_owned());
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    Ok((up.status(), up.bytes_sent()))
}

fn failed_with(status: &UploadStatus, sentence: &str) -> bool {
    matches!(status, UploadStatus::Failed(why) if why.code == "invalid_request" && why.message == sentence)
}

fn attachment_check(f: &HashMap<String, String>) -> ExitCode {
    let (Some(sock), Some(phase), Some(state)) = (f.get("socket"), f.get("phase"), f.get("state"))
    else {
        eprintln!("usage: --socket PATH --phase upload|attach --state FILE");
        return ExitCode::from(2);
    };
    let Ok(transport) = UdsTransport::connect(sock) else {
        eprintln!("connect failed");
        return ExitCode::from(2);
    };
    let mut c = Client::new(transport);
    let max_bytes = num(f, "max-bytes", 20 * 1024 * 1024);
    let max_files = num(f, "max-files", 10);
    let result = match phase.as_str() {
        "upload" => attachment_upload_phase(&mut c, state, max_bytes, max_files),
        "attach" => attachment_attach_phase(&mut c, state, max_files),
        other => Err(format!("unknown phase {other}")),
    };
    match result {
        Ok(summary) => {
            println!("OK attachments {phase} {summary}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("FAIL {e}");
            ExitCode::from(1)
        }
    }
}

fn attachment_upload_phase(
    c: &mut Client<UdsTransport>,
    state: &str,
    max_bytes: u64,
    max_files: u64,
) -> Result<String, String> {
    let limits = call(c, |c| c.attachment_limits())?
        .attachment_limits
        .ok_or("no attachment_limits in the ack")?;
    check(
        limits
            == AttachmentLimits {
                max_bytes,
                max_per_message: u32::try_from(max_files).unwrap_or(u32::MAX),
                chunk_bytes: 32 * 1024,
            },
        "attachment.limits says what the daemon was started with",
    )?;
    // Refused at the begin, before a byte is sent.
    let too_big = vec![1u8; usize::try_from(max_bytes + 1).map_err(|_| "limit too large")?];
    let (status, sent) = finish_upload(c, AttachmentUpload::new("quá lớn.bin", None, too_big))?;
    check(
        failed_with(&status, "attachment too large") && sent == 0,
        "a file over the limit is refused before a byte is sent",
    )?;
    let (status, sent) = finish_upload(c, AttachmentUpload::new("rỗng.txt", None, Vec::new()))?;
    check(
        failed_with(&status, "attachment is empty") && sent == 0,
        "an empty file is refused",
    )?;
    let (status, _) = finish_upload(c, AttachmentUpload::new("  /  ", None, vec![1, 2, 3]))?;
    check(
        failed_with(&status, "invalid attachment name"),
        "a name that is nothing once cleaned is refused",
    )?;
    // Two files, names that carry a path.
    let mut lines = Vec::new();
    for (given, clean, media, bytes) in [
        (
            "../../tài liệu/văn bản.txt",
            "văn bản.txt",
            "text/plain",
            attachment_text(),
        ),
        (
            "C:\\Users\\demo\\ảnh dán.png",
            "ảnh dán.png",
            "image/png",
            attachment_image(),
        ),
    ] {
        let up = AttachmentUpload::new(given, Some(media), bytes.clone());
        let (status, sent) = finish_upload(c, up)?;
        let UploadStatus::Done(stored) = status else {
            return Err(format!("{given}: {status:?}"));
        };
        check(
            stored.name == clean
                && stored.size == bytes.len() as u64
                && stored.sha256 == sha256_hex(&bytes)
                && stored.media_type.as_deref() == Some(media)
                && sent == bytes.len() as u64,
            "a file is stored with a clean name, its size, type and hash",
        )?;
        lines.push(format!(
            "{}\t{}\t{}\t{}",
            stored.attachment_id, stored.name, stored.size, stored.sha256
        ));
    }
    std::fs::write(state, lines.join("\n")).map_err(|e| format!("cannot write state: {e}"))?;
    // An upload the client walks away from (no cancel, no finish), as a crash would: the daemon
    // keeps its part file until it is restarted (the script counts it before and after).
    let mut half = AttachmentUpload::new("dở dang.bin", None, vec![9u8; 100_000]);
    let t0 = Instant::now();
    while !matches!(half.status(), UploadStatus::InProgress { confirmed, .. } if confirmed > 0) {
        half.drive(c).map_err(|_| "the link dropped".to_owned())?;
        let _ = c.poll(u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX));
        for reply in c.take_replies() {
            half.accept(&reply);
        }
        if half.is_finished() || t0.elapsed() > Duration::from_secs(10) {
            return Err("the half upload did not get going".to_owned());
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    drop(half);
    Ok(format!("files=2 limit={max_bytes}"))
}

fn attachment_attach_phase(
    c: &mut Client<UdsTransport>,
    state: &str,
    max_files: u64,
) -> Result<String, String> {
    let text = std::fs::read_to_string(state).map_err(|e| format!("cannot read state: {e}"))?;
    let files: Vec<Vec<String>> = text
        .lines()
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect();
    check(
        files.len() == 2 && files.iter().all(|f| f.len() == 4),
        "the state file",
    )?;
    let ids: Vec<String> = files.iter().map(|f| f[0].clone()).collect();
    let thread = call(c, |c| c.create_thread("e2e", "e2e"))?
        .thread
        .ok_or("no thread")?
        .thread_id;
    // A ghost and too many: one sentence each, nothing starts.
    let ghost = call(c, |c| {
        c.start_run_with(&thread, "x", &["a-ghost".to_owned()])
    })
    .err()
    .unwrap_or_default();
    check(
        ghost.contains("invalid attachment"),
        "a ghost id is refused",
    )?;
    let many: Vec<String> = (0..=max_files).map(|n| format!("a-{n}")).collect();
    let many_err = call(c, |c| c.start_run_with(&thread, "x", &many))
        .err()
        .unwrap_or_default();
    check(
        many_err.contains("too many attachments"),
        "too many ids are refused",
    )?;
    // The real thing: both files, in the other order than they were uploaded.
    let order = [ids[1].clone(), ids[0].clone()];
    let rid = c
        .start_run_with(&thread, "xem hai file", &order)
        .map_err(|_| "send failed")?;
    let t0 = Instant::now();
    let mut echo: Option<Vec<String>> = None;
    let mut said = String::new();
    let mut capabilities: Option<Option<bool>> = None;
    let mut done = false;
    while !done {
        let now = u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX);
        for event in c.poll(now) {
            if let ClientEvent::Applied(env) = event {
                match env.event {
                    Event::MessageDelta { text } => said.push_str(&text),
                    Event::ProviderCapabilities { capabilities: caps } => {
                        capabilities = Some(caps.attachments);
                    }
                    e if is_terminal(&e) => done = matches!(e, Event::RunCompleted),
                    _ => {}
                }
            }
        }
        for reply in c.take_replies() {
            match reply {
                Reply::Ack { request_id, result } if request_id == rid => {
                    echo = result
                        .attachments
                        .map(|list| list.into_iter().map(|a| a.attachment_id).collect());
                }
                Reply::Error { request_id, error }
                    if request_id.as_deref() == Some(rid.as_str()) =>
                {
                    return Err(format!("run.start refused: {}", error.message));
                }
                _ => {}
            }
        }
        if t0.elapsed() > Duration::from_secs(30) {
            return Err("the run did not complete in 30 s".to_owned());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    check(
        echo.as_deref() == Some(order.as_slice()),
        "the ack echoes the files in order",
    )?;
    check(
        capabilities == Some(None),
        "a provider that never said is unknown: no attachments flag on the wire",
    )?;
    check(
        said.starts_with("Đã nhận 2 tệp:\n"),
        "the mock says how many files it read",
    )?;
    for f in &files {
        let line = format!("- {}: {} byte, sha256 {}", f[1], f[2], &f[3][..8]);
        check(
            said.contains(&line),
            &format!("the mock read {} (looked for {line:?} in {said:?})", f[1]),
        )?;
    }
    check(
        !said.contains("KHÔNG"),
        "what the mock read is what the message declared",
    )?;
    // The files are on that message for good.
    let again = call(c, |c| c.start_run_with(&thread, "lại", &order))
        .err()
        .unwrap_or_default();
    check(
        again.contains("invalid attachment"),
        "the same files cannot go on a second message",
    )?;
    // The history shows them.
    let history = call(c, |c| c.thread_history(&thread, None, None))?
        .history
        .ok_or("no history")?;
    let run = history.runs.first().ok_or("no run in the history")?;
    check(
        run.attachments
            .iter()
            .map(|a| a.attachment_id.clone())
            .collect::<Vec<_>>()
            == order,
        "the history shows the attachments of the message, in order",
    )?;
    check(
        run.attachments[0].name == files[1][1] && run.attachments[1].sha256 == files[0][3],
        "with their names and hashes",
    )?;
    Ok(format!("files=2 text_bytes={}", said.len()))
}

/// Contract 15 against the real daemon. See the header.
fn package_check(f: &HashMap<String, String>) -> ExitCode {
    let Some(sock) = f.get("socket") else {
        eprintln!("usage: --socket PATH");
        return ExitCode::from(2);
    };
    let sock = std::path::Path::new(sock);
    let t = Duration::from_secs(10);
    let refused = |r: Result<emza_protocol::PackageSummary, PackageError>| match r {
        Err(PackageError::Refused(e)) => Ok(e),
        other => Err(format!("a refusal was expected, got {other:?}")),
    };
    let run = || -> Result<String, String> {
        let page = package_list(sock, t, None, None).map_err(|e| format!("list: {e:?}"))?;
        let mock = page
            .items
            .iter()
            .find(|p| p.id == "emza/mock-provider")
            .ok_or("the built-in package is not listed")?;
        check(
            mock.state == emza_protocol::PackageState::Enabled && mock.digest.len() == 64,
            "built-in package is enabled and has a digest",
        )?;
        check(
            mock.granted == mock.capabilities && !mock.capabilities.is_empty(),
            "built-in package is granted what it needs",
        )?;
        let one = package_list(sock, t, None, Some(1)).map_err(|e| format!("list 1: {e:?}"))?;
        check(one.items.len() == 1, "a page of one package")?;
        let gone = refused(package_enable(sock, t, "acme/none", &[]))?;
        check(
            gone.code == "package_unknown",
            "enable of an unknown package",
        )?;
        let gone = refused(package_disable(sock, t, "acme/none"))?;
        check(
            gone.code == "package_unknown",
            "disable of an unknown package",
        )?;
        match package_uninstall(sock, t, "acme/none") {
            Err(PackageError::Refused(e)) => check(
                e.code == "package_unknown",
                "uninstall of an unknown package",
            )?,
            other => return Err(format!("a refusal was expected, got {other:?}")),
        }
        let relative = refused(package_install(
            sock,
            t,
            std::path::Path::new("relative/dir"),
        ))?;
        check(
            relative.code == "invalid_request",
            "a relative path is refused",
        )?;
        let text = format!("{page:?} {gone:?} {relative:?}");
        check(!text.contains("/tmp"), "no reply names a path")?;
        Ok(format!("packages={}", page.items.len()))
    };
    match run() {
        Ok(summary) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((cmd, rest)) = args.split_first() else {
        eprintln!(
            "usage: e2e_client run|resume|replay|history|list-threads|feed-check|project-check|attachment-check|package-check|interrupt|watch-disconnect|watch-reconnect|fake-daemon --flags"
        );
        return ExitCode::from(2);
    };
    let f = flags(rest);
    let get = |k: &str| f.get(k).cloned().unwrap_or_default();
    match cmd.as_str() {
        "run" => drive(&f, |c, t| c.start_run(t, &get("text")), 1, Mode::Stream),
        "interrupt" => drive(
            &f,
            |c, t| c.start_run(t, &get("text")),
            1,
            Mode::Interrupt {
                after: num(&f, "after", 3),
                unsupported: get("expect") == "unsupported",
            },
        ),
        "watch-reconnect" => drive(
            &f,
            |c, t| c.start_run(t, &get("text")),
            1,
            Mode::WatchReconnect {
                idle: Duration::from_millis(num(&f, "idle-ms", 1_500)),
            },
        ),
        "replay" => {
            let since = num(&f, "since", 0);
            drive(
                &f,
                |c, _| {
                    c.subscribe(&get("run"), Some(since))
                        .map(|()| String::new())
                },
                since + 1,
                Mode::Replay {
                    idle: Duration::from_millis(num(&f, "idle-ms", 1_500)),
                },
            )
        }
        "watch-disconnect" => drive(
            &f,
            |c, t| c.start_run(t, &get("text")),
            1,
            Mode::WatchDisconnect,
        ),
        "resume" => {
            let since = num(&f, "since", 0);
            drive(
                &f,
                |c, _| {
                    c.subscribe(&get("run"), Some(since))
                        .map(|()| String::new())
                },
                since + 1,
                Mode::Stream,
            )
        }
        "history" => history(&f),
        "list-threads" => list_threads(&f),
        "feed-check" => feed_check(&f),
        "project-check" => project_check(&f),
        "attachment-check" => attachment_check(&f),
        "package-check" => package_check(&f),
        "fake-daemon" => fake_daemon(&f),
        _ => ExitCode::from(2),
    }
}
