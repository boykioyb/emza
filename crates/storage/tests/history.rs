//! M2-T16c storage: migration v2, atomic run+message, newest-first history inside one thread,
//! the start-up `lost` scan (no events written), and the one-daemon-per-database lock.
#![allow(clippy::expect_used, clippy::panic)]

use emza_application::ports::{PortError, StoredEvent, ThreadRepository};
use emza_domain::ids::{GroupId, RunId, ThreadId};
use emza_domain::run::RunState;
use emza_storage::{Clock, DbLock, MIGRATIONS, SCHEMA_VERSION, SqliteStore};
use rusqlite::Connection;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Every call returns the same instant unless moved: lets a test put many runs in one millisecond.
struct Fixed(Rc<Cell<i64>>);
impl Clock for Fixed {
    fn now_ms(&self) -> i64 {
        self.0.get()
    }
}

struct Tmp(PathBuf);
impl Tmp {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("emza-hist-{}-{tag}.db", std::process::id()));
        Self::wipe(&p);
        Self(p)
    }
    fn wipe(p: &Path) {
        for ext in ["", "-wal", "-shm", ".lock"] {
            let _ = std::fs::remove_file(format!("{}{ext}", p.display()));
        }
    }
}
impl Drop for Tmp {
    fn drop(&mut self) {
        Self::wipe(&self.0);
    }
}

fn g(s: &str) -> GroupId {
    GroupId::parse(s).expect("group")
}
fn t(s: &str) -> ThreadId {
    ThreadId::parse(s).expect("thread")
}
fn r(s: &str) -> RunId {
    RunId::parse(s).expect("run")
}
fn code<T: std::fmt::Debug>(res: Result<T, PortError>) -> &'static str {
    res.expect_err("expected an error").code
}

fn open(db: &Tmp, now: i64) -> (SqliteStore, Rc<Cell<i64>>) {
    let cell = Rc::new(Cell::new(now));
    let s = SqliteStore::open_with_clock(&db.0, Box::new(Fixed(Rc::clone(&cell)))).expect("open");
    (s, cell)
}

fn seed(s: &mut SqliteStore) {
    s.create_group(&g("g1"), "general").expect("g");
    s.create_thread(&g("g1"), &t("t1"), "một").expect("t1");
    s.create_thread(&g("g1"), &t("t2"), "hai").expect("t2");
}

fn event(run: &str, seq: u64, kind: &str) -> StoredEvent {
    StoredEvent {
        run: r(run),
        seq,
        kind: kind.to_owned(),
        payload: "{}".to_owned(),
        at_ms: 9_000 + seq as i64,
    }
}

#[test]
fn a_fresh_database_is_at_the_current_version_with_the_run_link() {
    let db = Tmp::new("fresh");
    let (s, _) = open(&db, 1_000);
    assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
    assert_eq!(
        SCHEMA_VERSION,
        u32::try_from(MIGRATIONS.len()).expect("few steps")
    );
    drop(s);
    let c = Connection::open(&db.0).expect("raw");
    let cols: Vec<String> = c
        .prepare("SELECT name FROM pragma_table_info('message')")
        .expect("prep")
        .query_map([], |row| row.get(0))
        .expect("q")
        .map(|x| x.expect("col"))
        .collect();
    assert!(cols.contains(&"run_id".to_owned()), "{cols:?}");
}

#[test]
fn a_v1_database_upgrades_in_place_and_old_runs_have_no_text() {
    let db = Tmp::new("upgrade");
    {
        let c = Connection::open(&db.0).expect("raw");
        c.execute_batch(MIGRATIONS[0].up).expect("v1 schema");
        c.pragma_update(None, "user_version", 1).expect("version");
        c.execute_batch(
            "INSERT INTO grp VALUES ('g1','general',1);
             INSERT INTO thread VALUES ('t1','g1','cũ',1,1);
             INSERT INTO message(thread_id, author, body, created_ms) VALUES ('t1','user','tin cũ',5);
             INSERT INTO run VALUES ('r-old','t1','completed',10,20);
             INSERT INTO run_event VALUES ('r-old',1,'run.completed','{}',20);
             INSERT INTO run VALUES ('r-orphan','t1','streaming',30,40);",
        )
        .expect("v1 rows");
    }
    let (mut s, _) = open(&db, 50_000);
    assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
    let msgs = s.list_messages(&t("t1"), None, 100).expect("messages");
    assert_eq!(msgs.len(), 1, "the old message survives the upgrade");
    let page = s.list_run_page(&t("t1"), None, 10).expect("page");
    let ids: Vec<_> = page.runs.iter().map(|x| x.run.as_str()).collect();
    assert_eq!(ids, ["r-orphan", "r-old"]);
    assert!(page.runs.iter().all(|x| x.user_text.is_none()));
    assert_eq!(page.runs[1].last_seq, 1);
    assert!(page.runs[1].ended_by_event);
    // The old unfinished run is picked up by the start-up scan like any other.
    assert_eq!(s.mark_unfinished_runs_lost().expect("scan"), 1);
    assert_eq!(
        s.run_state(&t("t1"), &r("r-orphan")).expect("state"),
        RunState::Lost
    );
    // New runs work on the upgraded file.
    s.create_run(&t("t1"), &r("r-new"), "mới").expect("new run");
}

#[test]
fn rolling_back_to_v1_keeps_messages_and_runs_and_forward_again_works() {
    let db = Tmp::new("rollback");
    let (mut s, _) = open(&db, 1_000);
    seed(&mut s);
    s.create_run(&t("t1"), &r("r1"), "xin chào").expect("run");
    s.migrate_down_to(1).expect("v2 -> v1");
    assert_eq!(s.schema_version().expect("v"), 1);
    assert_eq!(
        s.list_messages(&t("t1"), None, 100).expect("messages")[0].body,
        "xin chào",
        "the message stays; only its run link is dropped"
    );
    assert_eq!(
        s.run_state(&t("t1"), &r("r1")).expect("state"),
        RunState::Queued
    );
    drop(s);
    let (s, _) = open(&db, 2_000);
    assert_eq!(
        s.schema_version().expect("v"),
        SCHEMA_VERSION,
        "reopening migrates forward again"
    );
    let page = s.list_run_page(&t("t1"), None, 10).expect("page");
    assert_eq!(
        page.runs[0].user_text, None,
        "the link was lost in the rollback (documented)"
    );
}

#[test]
fn creating_a_run_writes_its_message_atomically() {
    let db = Tmp::new("atomic");
    let (mut s, _) = open(&db, 1_000);
    seed(&mut s);
    s.create_run(&t("t1"), &r("r1"), "một").expect("first");
    // Same run id again: the run insert fails, so the message must not be left behind.
    assert_eq!(
        code(s.create_run(&t("t1"), &r("r1"), "hai")),
        "E_ALREADY_EXISTS"
    );
    // Unknown thread: foreign key on run fails, nothing is written.
    assert_eq!(
        code(s.create_run(&t("nope"), &r("r2"), "ba")),
        "E_NOT_FOUND"
    );
    let bodies: Vec<_> = s
        .list_messages(&t("t1"), None, 100)
        .expect("messages")
        .into_iter()
        .map(|m| m.body)
        .collect();
    assert_eq!(bodies, ["một"]);
}

#[test]
fn history_is_newest_first_stable_within_a_millisecond_and_pages_by_cursor() {
    let db = Tmp::new("pages");
    let (mut s, now) = open(&db, 5_000);
    seed(&mut s);
    // Eight runs at the very same instant, and one after the clock stepped back.
    for i in 1..=8 {
        s.create_run(&t("t1"), &r(&format!("r-{i}")), &format!("hỏi {i}"))
            .expect("run");
    }
    now.set(1_000);
    s.create_run(&t("t1"), &r("r-9"), "hỏi 9")
        .expect("run after clock step");
    s.create_run(&t("t2"), &r("other"), "thread khác")
        .expect("other thread");

    let mut seen = Vec::new();
    let mut before: Option<RunId> = None;
    loop {
        let page = s.list_run_page(&t("t1"), before.as_ref(), 4).expect("page");
        assert!(page.runs.len() <= 4);
        seen.extend(page.runs.iter().map(|x| x.run.as_str().to_owned()));
        if !page.more {
            break;
        }
        before = page.runs.last().map(|x| x.run.clone());
    }
    let expect: Vec<String> = (1..=9).rev().map(|i| format!("r-{i}")).collect();
    assert_eq!(
        seen, expect,
        "creation order, newest first, no repeat, no gap"
    );
    let all = s.list_run_page(&t("t1"), None, 50).expect("all");
    assert_eq!(all.runs[0].user_text.as_deref(), Some("hỏi 9"));
    assert!(
        !all.runs.iter().any(|x| x.run.as_str() == "other"),
        "scoped to the thread"
    );
}

#[test]
fn history_never_crosses_threads() {
    let db = Tmp::new("scope");
    let (mut s, _) = open(&db, 1_000);
    seed(&mut s);
    s.create_run(&t("t1"), &r("a"), "của t1").expect("a");
    s.create_run(&t("t2"), &r("b"), "của t2").expect("b");
    assert_eq!(
        code(s.list_run_page(&t("t1"), Some(&r("b")), 10)),
        "E_NOT_FOUND"
    );
    assert_eq!(code(s.list_run_page(&t("zzz"), None, 10)), "E_NOT_FOUND");
    let p = s.list_run_page(&t("t2"), None, 10).expect("t2");
    assert_eq!(p.runs.len(), 1);
    assert_eq!(p.runs[0].user_text.as_deref(), Some("của t2"));
}

#[test]
fn the_history_query_uses_the_thread_index() {
    let db = Tmp::new("plan");
    let (mut s, _) = open(&db, 1_000);
    seed(&mut s);
    s.create_run(&t("t1"), &r("a"), "x").expect("a");
    drop(s);
    let c = Connection::open(&db.0).expect("raw");
    let plan: Vec<String> = c
        .prepare(
            "EXPLAIN QUERY PLAN SELECT r.id FROM run r WHERE r.thread_id = 't1'
             AND (1 IS NULL OR (r.created_ms, r.id) < (5, 'z'))
             ORDER BY r.created_ms DESC, r.id DESC LIMIT 5",
        )
        .expect("prep")
        .query_map([], |row| row.get::<_, String>(3))
        .expect("q")
        .map(|x| x.expect("row"))
        .collect();
    let joined = plan.join(" | ");
    assert!(joined.contains("run_by_thread_created"), "{joined}");
    assert!(!joined.contains("TEMP B-TREE"), "no sort step: {joined}");
}

#[test]
fn the_start_up_scan_marks_lost_from_the_log_and_writes_no_event() {
    let db = Tmp::new("scan");
    let (mut s, _) = open(&db, 1_000);
    seed(&mut s);
    for id in [
        "streaming",
        "queued",
        "gone-done",
        "gone-failed",
        "finished",
        "lost-already",
    ] {
        s.create_run(&t("t1"), &r(id), "x").expect("run");
    }
    s.record_run_state(&r("streaming"), RunState::Streaming)
        .expect("s");
    s.append_run_event(&event("streaming", 1, "run.started"))
        .expect("e");
    s.append_run_event(&event("streaming", 2, "message.delta"))
        .expect("e");
    // The runtime logs the terminal event first and writes the state after: a crash in between.
    s.append_run_event(&event("gone-done", 1, "run.started"))
        .expect("e");
    s.append_run_event(&event("gone-done", 2, "run.completed"))
        .expect("e");
    s.append_run_event(&event("gone-failed", 1, "run.failed"))
        .expect("e");
    s.append_run_event(&event("finished", 1, "run.completed"))
        .expect("e");
    s.record_run_state(&r("finished"), RunState::Completed)
        .expect("f");
    s.record_run_state(&r("lost-already"), RunState::Lost)
        .expect("l");

    assert_eq!(s.mark_unfinished_runs_lost().expect("scan"), 4);
    let state = |run: &str| s.run_state(&t("t1"), &r(run)).expect("state");
    assert_eq!(state("streaming"), RunState::Lost);
    assert_eq!(state("queued"), RunState::Lost);
    assert_eq!(
        state("gone-done"),
        RunState::Completed,
        "the log says it finished"
    );
    assert_eq!(state("gone-failed"), RunState::Failed);
    // A repaired run ends when its terminal event was logged, not when the daemon restarted.
    let page = s.list_run_page(&t("t1"), None, 50).expect("page");
    let done = page
        .runs
        .iter()
        .find(|x| x.run.as_str() == "gone-done")
        .expect("run");
    assert_eq!(
        done.updated_ms, 9_002,
        "the time of its run.completed event"
    );
    assert_eq!(state("finished"), RunState::Completed);
    // No event was invented: the log of the lost run is exactly what the provider wrote.
    let events = s
        .replay_run_events(&t("t1"), &r("streaming"), None, 256)
        .expect("replay");
    assert_eq!(events.iter().map(|e| e.seq).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(
        code(s.append_run_event(&event("streaming", 3, "run.failed"))),
        "E_INVALID_STATE",
        "a lost run takes no more events"
    );
    assert_eq!(
        s.mark_unfinished_runs_lost().expect("again"),
        0,
        "idempotent"
    );
}

#[test]
fn only_one_holder_per_database_and_the_lock_is_released_on_drop() {
    let db = Tmp::new("lock");
    let first = DbLock::acquire(&db.0).expect("first");
    assert_eq!(code(DbLock::acquire(&db.0)), "E_LOCKED");
    let other = Tmp::new("lock-other");
    let _unrelated = DbLock::acquire(&other.0).expect("another database is independent");
    drop(first);
    let _again = DbLock::acquire(&db.0).expect("free after drop");
}

#[test]
fn a_checkpointed_copy_is_a_working_backup() {
    let db = Tmp::new("backup");
    let (mut s, _) = open(&db, 1_000);
    seed(&mut s);
    s.create_run(&t("t1"), &r("r1"), "giữ lại").expect("run");
    let c = Connection::open(&db.0).expect("raw");
    c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .expect("checkpoint");
    drop(c);
    let copy = Tmp::new("backup-copy");
    std::fs::copy(&db.0, &copy.0).expect("copy");
    let (restored, _) = open(&copy, 9_000);
    let page = restored.list_run_page(&t("t1"), None, 5).expect("page");
    assert_eq!(page.runs[0].user_text.as_deref(), Some("giữ lại"));
}
