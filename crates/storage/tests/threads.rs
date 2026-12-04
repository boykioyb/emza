//! ADR-0022: two-level threads. The depth/group/parent rules live in triggers (migration v3), so
//! they hold for every writer; `create_child_thread` adds the parent's activity in the same
//! transaction. Migration: fresh, v2 -> v3, rollback v3 -> v2.
#![allow(clippy::expect_used, clippy::panic)]

use emza_application::ports::{PortError, ThreadRepository};
use emza_domain::ids::{GroupId, RunId, ThreadId};
use emza_storage::{Clock, MIGRATIONS, SCHEMA_VERSION, SqliteStore};
use rusqlite::Connection;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

struct Clk(Rc<Cell<i64>>);
impl Clock for Clk {
    fn now_ms(&self) -> i64 {
        self.0.get()
    }
}

struct Tmp(PathBuf);
impl Tmp {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("emza-thr-{}-{tag}.db", std::process::id()));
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
fn code<T: std::fmt::Debug>(res: Result<T, PortError>) -> PortError {
    res.expect_err("expected an error")
}

fn open_at(db: &Tmp, now: i64) -> (SqliteStore, Rc<Cell<i64>>) {
    let cell = Rc::new(Cell::new(now));
    let s = SqliteStore::open_with_clock(&db.0, Box::new(Clk(Rc::clone(&cell)))).expect("open");
    (s, cell)
}

/// Groups g1, g2; roots `day` (g1) and `other-day` (g2); child `work` under `day`.
fn seed(s: &mut SqliteStore) {
    s.create_group(&g("g1"), "một").expect("g1");
    s.create_group(&g("g2"), "hai").expect("g2");
    s.create_thread(&g("g1"), &t("day"), "02-12-2026")
        .expect("day");
    s.create_thread(&g("g2"), &t("other-day"), "03-12-2026")
        .expect("other");
    s.create_child_thread(&g("g1"), &t("day"), &t("work"), "Sửa lỗi login")
        .expect("child");
}

fn parent_of(s: &SqliteStore, id: &str) -> Option<String> {
    s.list_local_threads(None, 100)
        .expect("list")
        .into_iter()
        .find(|x| x.id.as_str() == id)
        .expect("thread listed")
        .parent
        .map(|p| p.as_str().to_owned())
}

#[test]
fn a_child_is_listed_flat_with_its_parent_and_roots_have_none() {
    let db = Tmp::new("list");
    let (mut s, _) = open_at(&db, 1_000);
    seed(&mut s);
    assert_eq!(parent_of(&s, "work").as_deref(), Some("day"));
    assert_eq!(parent_of(&s, "day"), None);
    assert_eq!(parent_of(&s, "other-day"), None);
    // Scoped listing keeps the flat shape: both levels of the group, nothing of the other group.
    let g1: Vec<_> = s
        .list_threads(&g("g1"), 1000)
        .expect("g1")
        .into_iter()
        .map(|x| x.id.as_str().to_owned())
        .collect();
    assert_eq!(g1.len(), 2);
    assert!(g1.contains(&"day".to_owned()) && g1.contains(&"work".to_owned()));
}

#[test]
fn every_wrong_parent_is_the_same_error_with_the_same_message() {
    let db = Tmp::new("errors");
    let (mut s, _) = open_at(&db, 1_000);
    seed(&mut s);
    let cases = [
        // parent does not exist
        s.create_child_thread(&g("g1"), &t("ghost"), &t("c1"), "x"),
        // parent is itself a child (a third level)
        s.create_child_thread(&g("g1"), &t("work"), &t("c2"), "x"),
        // parent lives in another group
        s.create_child_thread(&g("g1"), &t("other-day"), &t("c3"), "x"),
        // the group does not exist
        s.create_child_thread(&g("nope"), &t("day"), &t("c4"), "x"),
    ];
    let errors: Vec<PortError> = cases.into_iter().map(code).collect();
    for e in &errors {
        assert_eq!(
            (e.code, e.message.as_str()),
            ("E_INVALID_PARENT", "invalid parent thread")
        );
        assert!(!e.retryable);
    }
    // Nothing was created by the failed attempts.
    assert_eq!(s.list_local_threads(None, 100).expect("list").len(), 3);
    // A duplicate id is still a plain "already exists".
    assert_eq!(
        code(s.create_child_thread(&g("g1"), &t("day"), &t("work"), "again")).code,
        "E_ALREADY_EXISTS"
    );
}

#[test]
fn the_database_itself_refuses_a_bad_parent_whoever_writes() {
    let db = Tmp::new("triggers");
    let (mut s, _) = open_at(&db, 1_000);
    seed(&mut s);
    drop(s);
    let c = Connection::open(&db.0).expect("raw");
    c.pragma_update(None, "foreign_keys", "ON").expect("fk");
    let insert = |id: &str, group: &str, parent: &str| {
        c.execute(
            "INSERT INTO thread(id, group_id, title, created_ms, last_activity_ms, parent_id)
             VALUES (?1, ?2, 't', 1, 1, ?3)",
            [id, group, parent],
        )
    };
    assert!(insert("a1", "g1", "work").is_err(), "child of a child");
    assert!(insert("a2", "g2", "day").is_err(), "different group");
    assert!(insert("a3", "g1", "nobody").is_err(), "unknown parent");
    assert!(insert("a4", "g1", "day").is_ok(), "the legal one");
    let update = |sql: &str| c.execute(sql, []);
    // Moving a thread that has children under another thread would make three levels.
    assert!(update("UPDATE thread SET parent_id = 'other-day' WHERE id = 'day'").is_err());
    // A thread cannot be its own parent.
    assert!(update("UPDATE thread SET parent_id = 'other-day' WHERE id = 'other-day'").is_err());
    // A root cannot be re-parented into another group, nor to a child.
    assert!(update("UPDATE thread SET parent_id = 'day' WHERE id = 'other-day'").is_err());
    assert!(update("UPDATE thread SET parent_id = 'work' WHERE id = 'a4'").is_err());
    // A group cannot change under a parent/child pair.
    assert!(update("UPDATE thread SET group_id = 'g2' WHERE id = 'day'").is_err());
    assert!(update("UPDATE thread SET group_id = 'g2' WHERE id = 'work'").is_err());
    // Detaching a child (making it a root) is fine, and so is a legal re-parent.
    assert!(update("UPDATE thread SET parent_id = NULL WHERE id = 'a4'").is_ok());
    assert!(update("UPDATE thread SET parent_id = 'day' WHERE id = 'a4'").is_ok());
    // The error message is the same for all of it.
    let msg = insert("a5", "g1", "work").expect_err("refused").to_string();
    assert!(msg.contains("invalid parent thread"), "{msg}");
}

#[test]
fn a_child_moves_its_parents_activity_in_the_same_transaction() {
    let db = Tmp::new("activity");
    let (mut s, now) = open_at(&db, 1_000);
    s.create_group(&g("g1"), "một").expect("g1");
    s.create_thread(&g("g1"), &t("old"), "ngày cũ")
        .expect("old");
    now.set(2_000);
    s.create_thread(&g("g1"), &t("day"), "ngày").expect("day");
    now.set(3_000);
    // Creating a child: the parent becomes the most recently active.
    s.create_child_thread(&g("g1"), &t("day"), &t("work"), "việc")
        .expect("child");
    let order = |s: &SqliteStore| -> Vec<String> {
        s.list_local_threads(None, 100)
            .expect("list")
            .into_iter()
            .map(|x| x.id.as_str().to_owned())
            .collect()
    };
    assert_eq!(
        order(&s)[..2],
        ["day".to_owned(), "work".to_owned()],
        "{:?}",
        order(&s)
    );
    // Work in an older root, then in the child: the child's run puts its parent on top again.
    now.set(4_000);
    s.append_message(&t("old"), emza_application::ports::Author::User, "hi")
        .expect("msg");
    assert_eq!(order(&s)[0], "old");
    now.set(5_000);
    s.create_run(&t("work"), &r("r1"), "câu hỏi").expect("run");
    let o = order(&s);
    assert_eq!(
        o[..2],
        ["day".to_owned(), "work".to_owned()],
        "run.start in the child: {o:?}"
    );
    // Activity never moves backwards.
    now.set(1);
    s.create_run(&t("work"), &r("r2"), "sau").expect("run 2");
    assert_eq!(order(&s)[0], "day");
}

#[test]
fn a_failed_child_creation_leaves_the_parent_activity_alone() {
    let db = Tmp::new("atomic");
    let (mut s, now) = open_at(&db, 1_000);
    s.create_group(&g("g1"), "một").expect("g1");
    s.create_thread(&g("g1"), &t("a"), "a").expect("a");
    now.set(2_000);
    s.create_thread(&g("g1"), &t("b"), "b").expect("b");
    now.set(9_000);
    assert!(
        s.create_child_thread(&g("g1"), &t("a"), &t("x"), "   ")
            .is_err()
    ); // empty title
    assert!(
        s.create_child_thread(&g("g1"), &t("ghost"), &t("y"), "y")
            .is_err()
    );
    let first = s.list_local_threads(None, 10).expect("list")[0]
        .id
        .as_str()
        .to_owned();
    assert_eq!(first, "b", "a refused child must not touch `a`");
}

#[test]
fn a_fresh_database_is_v3_with_the_parent_column_index_and_triggers() {
    let db = Tmp::new("fresh");
    let (s, _) = open_at(&db, 1_000);
    assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
    assert_eq!(
        SCHEMA_VERSION,
        u32::try_from(MIGRATIONS.len()).expect("few steps")
    );
    drop(s);
    let c = Connection::open(&db.0).expect("raw");
    let names: Vec<String> = c
        .prepare("SELECT name FROM sqlite_master WHERE name LIKE 'thread_%' OR name = 'thread_by_parent'")
        .expect("prep")
        .query_map([], |row| row.get(0))
        .expect("q")
        .map(|x| x.expect("name"))
        .collect();
    for want in [
        "thread_by_parent",
        "thread_parent_insert",
        "thread_parent_update",
    ] {
        assert!(names.iter().any(|n| n == want), "{want} missing: {names:?}");
    }
}

fn v2_database(db: &Tmp) {
    let c = Connection::open(&db.0).expect("raw");
    c.execute_batch(MIGRATIONS[0].up).expect("v1");
    c.execute_batch(MIGRATIONS[1].up).expect("v2");
    c.pragma_update(None, "user_version", 2).expect("version");
    c.execute_batch(
        "INSERT INTO grp VALUES ('g1','general',1);
         INSERT INTO thread VALUES ('t1','g1','cũ',1,50);
         INSERT INTO message(thread_id, author, body, created_ms, run_id) VALUES ('t1','user','hỏi',5,'r1');
         INSERT INTO run VALUES ('r1','t1','completed',10,20);
         INSERT INTO run_event VALUES ('r1',1,'run.completed','{}',20);",
    )
    .expect("v2 rows");
}

#[test]
fn a_v2_database_upgrades_to_v3_with_every_thread_a_root() {
    let db = Tmp::new("upgrade");
    v2_database(&db);
    let (mut s, _) = open_at(&db, 60_000);
    assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
    assert_eq!(parent_of(&s, "t1"), None, "old threads are roots");
    assert_eq!(
        s.list_messages(&t("t1"), None, 100)
            .expect("messages")
            .len(),
        1
    );
    // The upgraded file takes children and keeps history working.
    s.create_child_thread(&g("g1"), &t("t1"), &t("c1"), "con")
        .expect("child");
    assert_eq!(
        s.list_run_page(&t("t1"), None, 10)
            .expect("page")
            .runs
            .len(),
        1
    );
}

#[test]
fn rolling_back_v3_to_v2_turns_children_into_roots_and_keeps_messages_and_runs() {
    let db = Tmp::new("rollback");
    let (mut s, now) = open_at(&db, 1_000);
    seed(&mut s);
    now.set(2_000);
    s.create_run(&t("work"), &r("r1"), "hỏi con")
        .expect("run in the child");
    s.migrate_down_to(2).expect("v3 -> v2");
    assert_eq!(s.schema_version().expect("v"), 2);
    drop(s);
    let c = Connection::open(&db.0).expect("raw");
    let cols: Vec<String> = c
        .prepare("SELECT name FROM pragma_table_info('thread')")
        .expect("prep")
        .query_map([], |row| row.get(0))
        .expect("q")
        .map(|x| x.expect("col"))
        .collect();
    assert!(!cols.contains(&"parent_id".to_owned()), "{cols:?}");
    let objects: i64 = c
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name IN ('thread_by_parent','thread_parent_insert','thread_parent_update')",
            [],
            |r| r.get(0),
        )
        .expect("count");
    assert_eq!(objects, 0, "index and triggers are gone");
    let threads: i64 = c
        .query_row("SELECT count(*) FROM thread", [], |r| r.get(0))
        .expect("n");
    assert_eq!(threads, 3, "the child survives as a thread of its own");
    let msgs: i64 = c
        .query_row("SELECT count(*) FROM message", [], |r| r.get(0))
        .expect("n");
    let runs: i64 = c
        .query_row("SELECT count(*) FROM run", [], |r| r.get(0))
        .expect("n");
    assert_eq!((msgs, runs), (1, 1), "messages and runs are untouched");
    drop(c);
    // Forward again: still works, and everything is a root.
    let (s, _) = open_at(&db, 3_000);
    assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
    assert_eq!(parent_of(&s, "work"), None);
}

#[test]
fn a_failing_v3_step_would_leave_the_database_at_v2() {
    // The step is one transaction (see migrations::tests); here the real v3 step is run against a
    // schema that lacks the table it alters, and the version must not move.
    let mut c = Connection::open_in_memory().expect("db");
    c.execute_batch("CREATE TABLE other(x INTEGER);")
        .expect("t");
    c.pragma_update(None, "user_version", 2).expect("v");
    let r = c.transaction().and_then(|tx| {
        tx.execute_batch(MIGRATIONS[2].up)?;
        tx.commit()
    });
    assert!(r.is_err());
    let v: u32 = c
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .expect("v");
    assert_eq!(v, 2);
}

#[test]
fn on_a_tie_a_parent_comes_before_its_children() {
    let db = Tmp::new("tie");
    let (mut s, _) = open_at(&db, 1_000); // the clock never moves: everything ties
    s.create_group(&g("g1"), "một").expect("g1");
    s.create_thread(&g("g1"), &t("zz-parent"), "p")
        .expect("parent");
    s.create_child_thread(&g("g1"), &t("zz-parent"), &t("aa-child"), "c")
        .expect("child");
    let ids: Vec<_> = s
        .list_local_threads(None, 10)
        .expect("list")
        .into_iter()
        .map(|x| x.id.as_str().to_owned())
        .collect();
    assert_eq!(
        ids,
        ["zz-parent", "aa-child"],
        "not by id: the parent leads its children"
    );
}
