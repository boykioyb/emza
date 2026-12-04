//! M2-T03 acceptance: version on new/reopened DB, replay after restart, duplicate seq rejected,
//! every query scoped by group/thread, rollback path, newer DB refused.
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns

use emza_application::ports::{Author, StoredEvent, ThreadRepository};
use emza_domain::ids::{GroupId, RunId, ThreadId};
use emza_domain::run::RunState;
use emza_storage::{Clock, MIGRATIONS, SCHEMA_VERSION, SqliteStore};
use rusqlite::Connection;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

struct Tick(Rc<Cell<i64>>);
impl Clock for Tick {
    fn now_ms(&self) -> i64 {
        let v = self.0.get() + 1;
        self.0.set(v);
        v
    }
}
fn clock() -> Box<dyn Clock> {
    Box::new(Tick(Rc::new(Cell::new(1_000))))
}

struct TmpDb(PathBuf);
impl TmpDb {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("emza-storage-{}-{tag}.db", std::process::id()));
        Self::wipe(&p);
        Self(p)
    }
    fn wipe(p: &Path) {
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", p.display()));
        }
    }
}
impl Drop for TmpDb {
    fn drop(&mut self) {
        Self::wipe(&self.0);
    }
}

fn g(s: &str) -> GroupId {
    GroupId::parse(s).expect("group id")
}
fn t(s: &str) -> ThreadId {
    ThreadId::parse(s).expect("thread id")
}
fn r(s: &str) -> RunId {
    RunId::parse(s).expect("run id")
}
fn ev(run: &RunId, seq: u64, kind: &str, payload: &str) -> StoredEvent {
    StoredEvent {
        run: run.clone(),
        seq,
        kind: kind.to_owned(),
        payload: payload.to_owned(),
        at_ms: 5_000 + i64::try_from(seq).expect("seq"),
    }
}
fn code<T: std::fmt::Debug>(res: Result<T, emza_application::ports::PortError>) -> &'static str {
    res.expect_err("expected an error").code
}

fn seeded(s: &mut SqliteStore) {
    s.create_group(&g("g1"), "general").expect("g1");
    s.create_group(&g("g2"), "research").expect("g2");
    s.create_thread(&g("g1"), &t("t1"), "Sửa lỗi login")
        .expect("t1");
    s.create_thread(&g("g2"), &t("t2"), "日本語のスレッド")
        .expect("t2");
    s.create_run(&t("t1"), &r("r1"), "hỏi t1").expect("r1");
    s.create_run(&t("t2"), &r("r2"), "hỏi t2").expect("r2");
}

#[test]
fn new_and_reopened_db_report_the_same_version() {
    let db = TmpDb::new("version");
    {
        let s = SqliteStore::open_with_clock(&db.0, clock()).expect("open new");
        assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
    }
    let s = SqliteStore::open_with_clock(&db.0, clock()).expect("reopen");
    assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
    assert_eq!(
        SCHEMA_VERSION,
        u32::try_from(MIGRATIONS.len()).expect("few steps")
    );
}

#[test]
fn restart_replays_every_event_and_since_seq_is_exclusive() {
    let db = TmpDb::new("replay");
    {
        let mut s = SqliteStore::open_with_clock(&db.0, clock()).expect("open");
        seeded(&mut s);
        for seq in 1..=5 {
            s.append_run_event(&ev(
                &r("r1"),
                seq,
                "message.delta",
                &format!("{{\"n\":{seq}}}"),
            ))
            .expect("append");
        }
        s.record_run_state(&r("r1"), RunState::Streaming)
            .expect("state");
        s.append_message(&t("t1"), Author::User, "xin chào")
            .expect("msg");
    } // connection dropped = process restart for storage purposes
    let s = SqliteStore::open_with_clock(&db.0, clock()).expect("reopen");
    let all = s
        .replay_run_events(&t("t1"), &r("r1"), None, 256)
        .expect("replay");
    assert_eq!(
        all.iter().map(|e| e.seq).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5]
    );
    assert_eq!(all[2].payload, "{\"n\":3}");
    let tail = s
        .replay_run_events(&t("t1"), &r("r1"), Some(3), 256)
        .expect("tail");
    assert_eq!(tail.iter().map(|e| e.seq).collect::<Vec<_>>(), [4, 5]);
    let none = s
        .replay_run_events(&t("t1"), &r("r1"), Some(5), 256)
        .expect("none");
    assert!(none.is_empty());
    assert!(
        s.replay_run_events(&t("t1"), &r("r1"), Some(u64::MAX), 256)
            .expect("huge")
            .is_empty()
    );
    assert_eq!(
        s.run_state(&t("t1"), &r("r1")).expect("st"),
        RunState::Streaming
    );
    let msgs = s.list_messages(&t("t1"), None, 100).expect("msgs");
    // The run's own user message comes first (T16c), then the one appended by hand.
    assert_eq!(msgs.len(), 2);
    assert_eq!(msgs[0].body, "hỏi t1");
    assert_eq!(msgs[1].body, "xin chào");
}

#[test]
fn duplicate_seq_is_rejected_and_keeps_the_first_event() {
    let mut s = SqliteStore::open_in_memory(clock()).expect("open");
    seeded(&mut s);
    s.append_run_event(&ev(&r("r1"), 1, "a", "first"))
        .expect("first");
    assert_eq!(
        code(s.append_run_event(&ev(&r("r1"), 1, "b", "second"))),
        "E_DUPLICATE_SEQ"
    );
    let got = s
        .replay_run_events(&t("t1"), &r("r1"), None, 256)
        .expect("replay");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].payload, "first");
    // the same seq on another run is fine
    s.append_run_event(&ev(&r("r2"), 1, "a", "other"))
        .expect("other run");
}

#[test]
fn invalid_input_and_unknown_parents_are_refused() {
    let mut s = SqliteStore::open_in_memory(clock()).expect("open");
    seeded(&mut s);
    assert_eq!(
        code(s.append_run_event(&ev(&r("r1"), 0, "a", "x"))),
        "E_INVALID_INPUT"
    );
    let big = "x".repeat(emza_storage::MAX_PAYLOAD_BYTES + 1);
    assert_eq!(
        code(s.append_run_event(&ev(&r("r1"), 1, "a", &big))),
        "E_INVALID_INPUT"
    );
    assert_eq!(
        code(s.append_run_event(&ev(&r("nope"), 1, "a", "x"))),
        "E_NOT_FOUND"
    );
    assert_eq!(
        code(s.append_message(&t("nope"), Author::Bot, "x")),
        "E_NOT_FOUND"
    );
    assert_eq!(
        code(s.create_thread(&g("nope"), &t("t9"), "x")),
        "E_NOT_FOUND"
    );
    assert_eq!(code(s.create_group(&g("g1"), "again")), "E_ALREADY_EXISTS");
    assert_eq!(code(s.create_group(&g("g3"), "  ")), "E_INVALID_INPUT");
    assert_eq!(
        code(s.record_run_state(&r("nope"), RunState::Failed)),
        "E_NOT_FOUND"
    );
}

#[test]
fn queries_never_cross_group_or_thread_scope() {
    let mut s = SqliteStore::open_in_memory(clock()).expect("open");
    seeded(&mut s);
    s.append_message(&t("t1"), Author::User, "bí mật của t1")
        .expect("m1");
    s.append_message(&t("t2"), Author::User, "bí mật của t2")
        .expect("m2");
    s.append_run_event(&ev(&r("r1"), 1, "a", "payload-r1"))
        .expect("e1");

    let g1: Vec<_> = s
        .list_threads(&g("g1"), 1000)
        .expect("g1")
        .into_iter()
        .map(|x| x.id)
        .collect();
    assert_eq!(g1, [t("t1")]);
    // right run id, wrong thread: nothing leaks, and it is reported as not found
    assert!(
        s.replay_run_events(&t("t2"), &r("r1"), None, 256)
            .expect("x")
            .is_empty()
    );
    assert_eq!(code(s.run_state(&t("t2"), &r("r1"))), "E_NOT_FOUND");
    // messages are per thread
    let m2 = s.list_messages(&t("t2"), None, 100).expect("m2");
    assert_eq!(m2.len(), 2, "the run's message and the appended one");
    assert!(
        m2.iter()
            .all(|m| m.body.contains("t2") && m.thread == t("t2"))
    );
    assert_eq!(code(s.list_messages(&t("nope"), None, 100)), "E_NOT_FOUND");
    assert!(s.list_threads(&g("nope"), 1000).expect("empty").is_empty());
}

#[test]
fn threads_are_ordered_by_latest_activity_and_unicode_survives() {
    let mut s = SqliteStore::open_in_memory(clock()).expect("open");
    s.create_group(&g("g1"), "general").expect("g");
    s.create_thread(&g("g1"), &t("a"), "Báo cáo tuần")
        .expect("a");
    s.create_thread(&g("g1"), &t("b"), "日本語").expect("b");
    // newest created first, then activity on `a` moves it to the top
    let order = |s: &SqliteStore| -> Vec<String> {
        s.list_threads(&g("g1"), 1000)
            .expect("list")
            .iter()
            .map(|x| x.id.to_string())
            .collect()
    };
    assert_eq!(order(&s), ["b", "a"]);
    s.append_message(&t("a"), Author::User, "hi").expect("msg");
    assert_eq!(order(&s), ["a", "b"]);
    let titles: Vec<_> = s
        .list_threads(&g("g1"), 1000)
        .expect("list")
        .into_iter()
        .map(|x| x.title)
        .collect();
    assert_eq!(titles, ["Báo cáo tuần", "日本語"]);
}

#[test]
fn messages_keep_insertion_order_with_distinct_ids() {
    let mut s = SqliteStore::open_in_memory(clock()).expect("open");
    seeded(&mut s);
    let a = s.append_message(&t("t1"), Author::User, "một").expect("1");
    let b = s.append_message(&t("t1"), Author::Bot, "hai").expect("2");
    assert_ne!(a, b);
    let got = s.list_messages(&t("t1"), None, 100).expect("list");
    assert_eq!(
        got.iter().map(|m| m.body.as_str()).collect::<Vec<_>>(),
        ["hỏi t1", "một", "hai"]
    );
    assert_eq!((&got[1].id, &got[2].id), (&a, &b));
    assert_eq!(got[2].author, Author::Bot);
    assert!(got[1].created_ms < got[2].created_ms);
}

#[test]
fn terminal_run_state_cannot_be_overwritten() {
    let mut s = SqliteStore::open_in_memory(clock()).expect("open");
    seeded(&mut s);
    assert_eq!(
        s.run_state(&t("t1"), &r("r1")).expect("q"),
        RunState::Queued
    );
    s.record_run_state(&r("r1"), RunState::Streaming)
        .expect("stream");
    s.record_run_state(&r("r1"), RunState::Interrupted)
        .expect("interrupted");
    assert_eq!(
        code(s.record_run_state(&r("r1"), RunState::Completed)),
        "E_INVALID_STATE"
    );
    s.record_run_state(&r("r1"), RunState::Interrupted)
        .expect("idempotent");
    assert_eq!(
        s.run_state(&t("t1"), &r("r1")).expect("end"),
        RunState::Interrupted
    );
}

#[test]
fn migration_rolls_back_to_zero_and_forward_again() {
    let db = TmpDb::new("down");
    let mut s = SqliteStore::open_with_clock(&db.0, clock()).expect("open");
    seeded(&mut s);
    s.migrate_down_to(0).expect("down");
    assert_eq!(s.schema_version().expect("v"), 0);
    drop(s);
    let c = Connection::open(&db.0).expect("raw");
    let n: i64 = c
        .query_row("SELECT count(*) FROM sqlite_master WHERE name IN ('grp','thread','message','run','run_event')", [], |r| r.get(0))
        .expect("count");
    assert_eq!(n, 0, "down must drop every table");
    drop(c);
    let mut s = SqliteStore::open_with_clock(&db.0, clock()).expect("open again");
    assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
    s.create_group(&g("g1"), "again")
        .expect("works after re-migrate");
}

#[test]
fn database_from_a_newer_build_is_refused_untouched() {
    let db = TmpDb::new("newer");
    drop(SqliteStore::open_with_clock(&db.0, clock()).expect("open"));
    let c = Connection::open(&db.0).expect("raw");
    c.pragma_update(None, "user_version", 99).expect("bump");
    drop(c);
    assert_eq!(
        code(SqliteStore::open_with_clock(&db.0, clock())),
        "E_SCHEMA_NEWER"
    );
    let c = Connection::open(&db.0).expect("raw");
    let v: i64 = c
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .expect("v");
    assert_eq!(v, 99, "refusing must not downgrade the file");
}

#[test]
fn errors_carry_no_sql_or_path() {
    let mut s = SqliteStore::open_in_memory(clock()).expect("open");
    seeded(&mut s);
    s.append_run_event(&ev(&r("r1"), 1, "a", "x")).expect("ok");
    let e = s
        .append_run_event(&ev(&r("r1"), 1, "a", "x"))
        .expect_err("dup");
    let text = e.to_string();
    for bad in ["run_event", "INSERT", "UNIQUE", "/"] {
        assert!(!text.contains(bad), "leaked {bad:?} in {text:?}");
    }
}

/// T03-F02: the event log of a run is gapless from 1: seq 1, 9, 3 used to be accepted (all
/// three), so a client saw gaps that were never there.
#[test]
fn a_runs_log_is_gapless_and_starts_at_one() {
    let mut s = SqliteStore::open_in_memory(clock()).expect("open");
    seeded(&mut s);
    assert_eq!(
        code(s.append_run_event(&ev(&r("r1"), 2, "a", "x"))),
        "E_SEQ_GAP",
        "the first event is seq 1"
    );
    s.append_run_event(&ev(&r("r1"), 1, "a", "x")).expect("1");
    assert_eq!(
        code(s.append_run_event(&ev(&r("r1"), 9, "a", "x"))),
        "E_SEQ_GAP",
        "no skipping ahead"
    );
    s.append_run_event(&ev(&r("r1"), 2, "a", "x")).expect("2");
    assert_eq!(
        code(s.append_run_event(&ev(&r("r1"), 1, "a", "again"))),
        "E_DUPLICATE_SEQ"
    );
    assert_eq!(
        code(s.append_run_event(&ev(&r("r1"), 2, "a", "again"))),
        "E_DUPLICATE_SEQ"
    );
    s.append_run_event(&ev(&r("r1"), 3, "a", "x")).expect("3");
    // Nothing the refused calls sent was stored.
    let stored = s
        .replay_run_events(&t("t1"), &r("r1"), None, 256)
        .expect("replay");
    assert_eq!(stored.iter().map(|e| e.seq).collect::<Vec<_>>(), [1, 2, 3]);
    assert_eq!(stored[0].payload, "x");
    // The log of another run counts on its own.
    s.append_run_event(&ev(&r("r2"), 1, "a", "other"))
        .expect("r2");
}

/// T03-F02: after the terminal state is recorded, the run takes no more events. The runtime
/// appends the terminal event first and records the state after it, so that order stays valid.
#[test]
fn a_finished_run_takes_no_more_events() {
    let mut s = SqliteStore::open_in_memory(clock()).expect("open");
    seeded(&mut s);
    s.append_run_event(&ev(&r("r1"), 1, "run.started", "x"))
        .expect("1");
    s.append_run_event(&ev(&r("r1"), 2, "run.completed", "x"))
        .expect("terminal event first");
    s.record_run_state(&r("r1"), RunState::Completed)
        .expect("then the state");
    assert_eq!(
        code(s.append_run_event(&ev(&r("r1"), 3, "message.delta", "late"))),
        "E_INVALID_STATE"
    );
    let stored = s
        .replay_run_events(&t("t1"), &r("r1"), None, 256)
        .expect("replay");
    assert_eq!(stored.len(), 2, "the late event was not stored");
}

mod private_files {
    //! T03-F01: the crate itself keeps the database file and its directory private.
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn mode(p: &Path) -> u32 {
        std::fs::metadata(p).expect("metadata").permissions().mode() & 0o777
    }

    fn scratch(tag: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("emza-storage-priv-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn a_new_db_and_its_new_directory_are_private_wal_and_shm_too() {
        let dir = scratch("new");
        let db = dir.join("nested").join("emza.sqlite");
        let mut s = SqliteStore::open_with_clock(&db, clock()).expect("open creates dirs");
        s.create_group(&g("g1"), "general").expect("write");
        assert_eq!(mode(&dir), 0o700, "first created directory");
        assert_eq!(mode(&dir.join("nested")), 0o700, "parent of the db");
        assert_eq!(mode(&db), 0o600, "db file");
        for ext in ["-wal", "-shm"] {
            let side = PathBuf::from(format!("{}{ext}", db.display()));
            assert!(side.exists(), "{ext} exists while the store is open");
            assert_eq!(mode(&side), 0o600, "{ext} file");
        }
        drop(s);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_loose_existing_file_is_tightened_and_a_shared_directory_is_left_alone() {
        let dir = scratch("loose");
        std::fs::create_dir_all(&dir).expect("mkdir");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).expect("chmod");
        let db = dir.join("old.sqlite");
        drop(Connection::open(&db).expect("pre-create"));
        std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o644)).expect("chmod");
        let s = SqliteStore::open_with_clock(&db, clock()).expect("open");
        assert_eq!(mode(&db), 0o600);
        assert_eq!(
            mode(&dir),
            0o755,
            "an existing directory is not ours to change"
        );
        drop(s);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_symlink_or_directory_at_the_path_is_refused_and_not_followed() {
        let dir = scratch("link");
        std::fs::create_dir_all(&dir).expect("mkdir");
        let target = dir.join("target.sqlite");
        std::fs::write(&target, b"").expect("target");
        let link = dir.join("link.sqlite");
        std::os::unix::fs::symlink(&target, &link).expect("symlink");
        assert_eq!(
            code(SqliteStore::open_with_clock(&link, clock())),
            "E_DB_ACCESS"
        );
        assert_eq!(
            code(SqliteStore::open_with_clock(&dir, clock())),
            "E_DB_ACCESS"
        );
        assert_eq!(
            std::fs::metadata(&target).expect("target").len(),
            0,
            "the link target must stay untouched"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
