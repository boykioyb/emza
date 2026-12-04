//! M2-T16c at the daemon: one daemon per database, the start-up `lost` scan (no events), and the
//! `thread.history` backend over real SQLite and the real mock provider.

use super::*;
use emza_application::ports::ThreadRepository;
use emza_protocol::RunStatus;
use emza_transport::{Backend, RunEnd};

impl TestDb {
    fn config(&self, scenario: &str) -> ProviderConfig {
        let args: Vec<OsString> = ["--scenario", scenario, "--clock", "real"]
            .into_iter()
            .map(Into::into)
            .collect();
        ProviderConfig::new("test", "mock", mock_binary().to_owned(), args)
            .expect("allow the mock in the test channel")
    }

    fn path(&self) -> PathBuf {
        self.0.join("daemon.sqlite")
    }

    fn backend(&self, scenario: &str) -> impl Backend {
        reopen(|| super::super::worker::test_backend(self.path(), self.config(scenario)))
            .expect("open a daemon backend")
    }
}

/// Opens again right after the previous holder was dropped. Another test in this process may be
/// between `fork` and `exec` of a provider at that very moment, holding a copy of the lock's
/// descriptor until its `exec` closes it (the kernel releases the lock only then), so a brief
/// `db_locked` is retried. A daemon never reopens its own database in the same breath.
fn reopen<T>(
    mut open: impl FnMut() -> Result<T, emza_protocol::ErrorBody>,
) -> Result<T, emza_protocol::ErrorBody> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match open() {
            Err(e) if e.code == "db_locked" && Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            other => return other,
        }
    }
}

fn code<T: std::fmt::Debug>(r: Result<T, emza_protocol::ErrorBody>) -> String {
    r.expect_err("expected an error").code
}

#[test]
fn a_second_daemon_on_the_same_database_is_refused_and_the_first_one_is_untouched() {
    let db = TestDb::new();
    let mut first = db.open("usage");
    let run_id = start(&mut first);
    let mut events = Vec::new();
    drive_until(&mut first, &run_id, &mut events, |e| {
        matches!(e, Event::RunStarted { .. })
    });
    let before = first.replay(&run_id, None).expect("replay");

    // Daemon B on the very same file (it would use another socket in real life).
    let refused = Wiring::open(&db.path(), db.config("usage"), NonZeroUsize::MIN);
    assert_eq!(refused.expect_err("must be refused").code, "db_locked");

    // A's run was not touched by B's start-up: still unfinished, same log.
    let (thread, run) = super::super::parse_run_handle(&run_id).expect("handle");
    let state = first
        .service
        .repository()
        .run_state(&thread, &run)
        .expect("state");
    assert!(
        !state.is_terminal(),
        "the live run of daemon A was changed: {state:?}"
    );
    assert_eq!(first.replay(&run_id, None).expect("replay"), before);

    // Once A is gone the database is free again.
    drop(first);
    drop(
        reopen(|| Wiring::open(&db.path(), db.config("usage"), NonZeroUsize::MIN))
            .expect("free after A"),
    );
}

#[test]
fn a_run_left_unfinished_by_a_dead_daemon_becomes_lost_without_any_event() {
    let db = TestDb::new();
    let mut first = db.open("usage");
    let run_id = start(&mut first);
    let mut events = Vec::new();
    drive_until(&mut first, &run_id, &mut events, |e| {
        matches!(e, Event::RunStarted { .. })
    });
    let logged = events.len();
    drop(first); // the daemon dies mid-run: provider killed, run still `starting`

    let backend = db.backend("usage");
    let page = backend.thread_history(THREAD, None, 10).expect("history");
    assert_eq!(page.runs.len(), 1);
    let run = &page.runs[0];
    assert_eq!(run.run_id, run_id);
    assert_eq!(run.state, RunStatus::Lost);
    assert_eq!(run.user_text.as_deref(), Some("hello wiring"));
    assert_eq!(run.duration_ms, None, "a lost run has no known duration");
    assert_eq!(
        run.last_seq as usize, logged,
        "no event was added by the scan"
    );

    // Subscribers learn it from the end marker, not from an invented event.
    let replay = backend.run_events(&run_id, None, 256).expect("events");
    assert_eq!(replay.events.len(), logged);
    assert!(replay.events.iter().all(|e| !terminal(&e.event)));
    assert_eq!(replay.end, RunEnd::Lost);
    assert_eq!(replay.last_seq as usize, logged);
}

#[test]
fn a_finished_run_reports_its_state_duration_and_ended_marker() {
    let db = TestDb::new();
    let mut first = db.open("usage");
    let run_id = start(&mut first);
    let mut events = Vec::new();
    drive_until(&mut first, &run_id, &mut events, terminal);
    drop(first);
    let backend = db.backend("usage");
    let run = backend
        .thread_history(THREAD, None, 10)
        .expect("history")
        .runs
        .remove(0);
    assert_eq!(run.state, RunStatus::Completed);
    assert!(run.duration_ms.is_some());
    assert_eq!(run.last_seq as usize, events.len());
    assert_eq!(
        backend
            .run_events(&run_id, Some(run.last_seq), 256)
            .expect("tail")
            .end,
        RunEnd::Ended
    );
}

#[test]
fn history_pages_by_cursor_inside_one_thread_and_returns_whole_text() {
    let db = TestDb::new();
    let backend = db.backend("usage");
    let thread = backend
        .thread_create("g-hist", None, "một")
        .expect("thread");
    let other = backend.thread_create("g-hist", None, "hai").expect("other");
    let text = |i: usize| format!("câu {i}: {}", "ä".repeat(10_000));
    let mut runs = Vec::new();
    for i in 0..6 {
        runs.push(
            backend
                .run_start(&thread.thread_id, &text(i))
                .expect("start"),
        );
    }
    let foreign = backend
        .run_start(&other.thread_id, "của thread khác")
        .expect("other run");

    let first = backend
        .thread_history(&thread.thread_id, None, 4)
        .expect("page 1");
    assert_eq!(first.runs.len(), 4);
    let cursor = first.next_before.clone().expect("more pages");
    assert_eq!(cursor, first.runs[3].run_id);
    let second = backend
        .thread_history(&thread.thread_id, Some(&cursor), 4)
        .expect("page 2");
    assert_eq!(second.runs.len(), 2);
    assert!(second.next_before.is_none());
    let ids: Vec<_> = first
        .runs
        .iter()
        .chain(&second.runs)
        .map(|r| r.run_id.clone())
        .collect();
    let mut expect = runs.clone();
    expect.reverse();
    assert_eq!(ids, expect, "newest first, exact order of start");
    assert_eq!(first.runs[0].user_text.as_deref(), Some(text(5).as_str()));

    // The cursor of another thread's run is not accepted, and its run never shows up here.
    assert_eq!(
        code(backend.thread_history(&thread.thread_id, Some(&foreign), 4)),
        "invalid_request"
    );
    assert!(!ids.contains(&foreign));
    assert_eq!(
        code(backend.thread_history("t-missing", None, 4)),
        "invalid_request"
    );
    assert_eq!(
        code(backend.thread_history(&thread.thread_id, Some("not-a-handle"), 4)),
        "invalid_request"
    );
}

// ── ADR-0022: two-level threads through the real backend ─────────────────────────────────────

#[test]
fn child_threads_are_created_listed_and_refused_with_one_and_the_same_error() {
    let db = TestDb::new();
    let backend = db.backend("usage");
    let day = backend
        .thread_create("g-day", None, "02-12-2026")
        .expect("root");
    let other = backend
        .thread_create("g-other", None, "khác")
        .expect("other group");
    let child = backend
        .thread_create("g-day", Some(&day.thread_id), "Sửa lỗi login")
        .expect("child");
    assert_eq!(child.parent_id.as_deref(), Some(day.thread_id.as_str()));
    assert_eq!(child.group_id, "g-day");
    assert_eq!(day.parent_id, None);

    let wrong = |parent: &str| {
        backend
            .thread_create("g-day", Some(parent), "x")
            .expect_err("refused")
    };
    let unknown = wrong("t-ghost");
    let grandchild = wrong(&child.thread_id);
    let foreign = wrong(&other.thread_id);
    let garbage = wrong("not a thread id!");
    for e in [&grandchild, &foreign, &garbage] {
        assert_eq!(e, &unknown, "the answer must not say which rule failed");
    }
    assert_eq!(
        (unknown.code.as_str(), unknown.message.as_str()),
        ("invalid_request", "invalid parent thread")
    );
    // A child never creates its group on the way.
    let e = backend
        .thread_create("g-new", Some(&day.thread_id), "x")
        .expect_err("refused");
    assert_eq!(e, unknown);
    assert!(
        list_all(&backend, Some("g-new")).is_empty(),
        "no group was created by a refused child"
    );

    let all = list_all(&backend, None);
    assert_eq!(all.len(), 3, "roots and children, flat");
    let parent_of = |id: &str| {
        all.iter()
            .find(|t| t.thread_id == id)
            .expect("listed")
            .parent_id
            .clone()
    };
    assert_eq!(
        parent_of(&child.thread_id).as_deref(),
        Some(day.thread_id.as_str())
    );
    assert_eq!(parent_of(&day.thread_id), None);
}

#[test]
fn each_thread_chats_on_its_own_and_a_childs_run_lifts_its_parent() {
    let db = TestDb::new();
    let backend = db.backend("usage");
    let a = backend.thread_create("g", None, "a").expect("a");
    let day = backend.thread_create("g", None, "day").expect("day");
    let work = backend
        .thread_create("g", Some(&day.thread_id), "work")
        .expect("work");
    std::thread::sleep(Duration::from_millis(5));
    // `a` was created first and `day` later; now chat in the child of `day`.
    let run = backend
        .run_start(&work.thread_id, "hỏi con")
        .expect("run in the child");
    // History is per thread: the child has its run, the parent and `a` have none.
    let child_runs = backend
        .thread_history(&work.thread_id, None, 10)
        .expect("history");
    assert_eq!(child_runs.runs.len(), 1);
    assert_eq!(child_runs.runs[0].run_id, run);
    assert!(
        backend
            .thread_history(&day.thread_id, None, 10)
            .expect("history")
            .runs
            .is_empty()
    );
    assert!(
        backend
            .thread_history(&a.thread_id, None, 10)
            .expect("history")
            .runs
            .is_empty()
    );
    // And the parent is the most recently active thread of the list.
    let order: Vec<_> = list_all(&backend, None)
        .into_iter()
        .map(|t| t.thread_id)
        .collect();
    assert_eq!(order[0], day.thread_id, "{order:?}");
}

/// Contract 11: schema v4 is one way, so a daemon that meets a database from a newer version must
/// say so in the one sentence the person at the terminal reads, never as `internal error`.
#[test]
fn a_database_from_a_newer_version_fails_the_start_with_the_fixed_sentence_and_is_not_changed() {
    let db = TestDb::new();
    drop(emza_storage::SqliteStore::open(&db.path()).expect("create"));
    let mut bytes = fs::read(db.path()).expect("read");
    // `PRAGMA user_version` is the 4 bytes at offset 60 of the file header.
    bytes[60..64].copy_from_slice(&(emza_storage::SCHEMA_VERSION + 1).to_be_bytes());
    fs::write(db.path(), &bytes).expect("write");
    let error = reopen(|| super::super::worker::test_backend(db.path(), db.config("usage")))
        .err()
        .expect("a newer database is refused");
    assert_eq!(error.code, super::super::SCHEMA_NEWER);
    assert_eq!(error.message, super::super::SCHEMA_NEWER_MESSAGE);
    assert!(!error.retryable);
    for never in ["internal", "E_SCHEMA_NEWER", "sqlite", "SQL"] {
        assert!(!error.message.contains(never), "{}", error.message);
    }
    assert_eq!(
        fs::read(db.path()).expect("after"),
        bytes,
        "the file is as it was"
    );
}
