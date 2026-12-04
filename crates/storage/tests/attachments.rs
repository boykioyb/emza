//! Contract 12 in storage: schema v5, attachment rows, how they go onto a message, how old ones
//! expire. The files themselves are `blobs.rs`.
#![allow(clippy::expect_used, clippy::panic)]

use emza_application::ports::{PortError, ThreadRepository};
use emza_domain::ids::{AttachmentId, GroupId, RunId, ThreadId};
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
        let p = std::env::temp_dir().join(format!("emza-att-{}-{tag}.db", std::process::id()));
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

fn open_at(db: &Tmp, now: i64) -> (SqliteStore, Rc<Cell<i64>>) {
    let cell = Rc::new(Cell::new(now));
    let s = SqliteStore::open_with_clock(&db.0, Box::new(Clk(Rc::clone(&cell)))).expect("open");
    (s, cell)
}

fn a(id: &str) -> AttachmentId {
    AttachmentId::parse(id).expect("attachment id")
}
fn t(id: &str) -> ThreadId {
    ThreadId::parse(id).expect("thread id")
}
fn r(id: &str) -> RunId {
    RunId::parse(id).expect("run id")
}
fn sha(n: u8) -> String {
    format!("{n:02x}").repeat(32)
}

fn code(e: PortError) -> &'static str {
    e.code
}

/// A store with one thread, at time 10 000.
fn with_thread(tag: &str) -> (Tmp, SqliteStore, Rc<Cell<i64>>) {
    let db = Tmp::new(tag);
    let (mut s, clock) = open_at(&db, 10_000);
    s.create_group(&GroupId::parse("g1").expect("group"), "g")
        .expect("group");
    s.create_thread(&GroupId::parse("g1").expect("group"), &t("t1"), "t")
        .expect("thread");
    (db, s, clock)
}

fn raw(db: &Tmp) -> Connection {
    Connection::open(&db.0).expect("raw")
}

#[test]
fn schema_v5_adds_the_attachment_table_and_its_way_back_keeps_everything_else() {
    let (db, mut s, clock) = with_thread("migrate");
    assert_eq!(
        SCHEMA_VERSION,
        u32::try_from(MIGRATIONS.len()).expect("few steps")
    );
    clock.set(11_000);
    s.create_run(&t("t1"), &r("r1"), "xin chào").expect("run");
    s.create_attachment(&a("a1"), "f.txt", 3, None, &sha(1))
        .expect("attachment");
    s.migrate_down_to(4).expect("v5 -> v4");
    drop(s);
    let c = raw(&db);
    let version: u32 = c
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .expect("version");
    assert_eq!(version, 4);
    let tables: i64 = c
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name = 'attachment'",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(tables, 0, "the table is gone");
    for table in ["grp", "thread", "run", "message", "project"] {
        let n: i64 = c
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .expect("count");
        assert!(n >= 1, "{table} kept its rows");
    }
    drop(c);
    // And forward again: the step is plain, the table comes back empty.
    let (s, _) = open_at(&db, 12_000);
    assert!(s.attachment(&a("a1")).is_err());
    let history = s.list_run_page(&t("t1"), None, 10).expect("history");
    assert_eq!(history.runs.len(), 1);
    assert!(history.runs[0].attachments.is_empty());
    let steps: Vec<u32> = MIGRATIONS.iter().map(|m| m.version).collect();
    let expected: Vec<u32> = (1..=SCHEMA_VERSION).collect();
    assert_eq!(steps, expected, "one step per version, in order");
}

#[test]
fn an_attachment_row_is_checked_by_the_database_itself() {
    let (db, mut s, _) = with_thread("checks");
    s.create_run(&t("t1"), &r("r1"), "x").expect("run");
    drop(s);
    let c = raw(&db);
    c.pragma_update(None, "foreign_keys", "ON").expect("fk");
    let bad = |sql: &str| {
        c.execute(sql, []).expect_err(sql);
    };
    let good = format!(
        "INSERT INTO attachment(id, name, size, sha256, created_ms) VALUES ('x', 'n', 1, '{}', 1)",
        sha(9)
    );
    c.execute(&good, []).expect("a plain row");
    // A file is on a message with a position, or on none without one; never half of that.
    bad(&format!(
        "INSERT INTO attachment(id, name, size, sha256, created_ms, run_id) VALUES ('y', 'n', 1, '{}', 1, 'r1')",
        sha(9)
    ));
    bad(&format!(
        "INSERT INTO attachment(id, name, size, sha256, created_ms, position) VALUES ('y', 'n', 1, '{}', 1, 0)",
        sha(9)
    ));
    // Not nothing, not a hash that is not 64 characters, and a message that exists.
    bad(&format!(
        "INSERT INTO attachment(id, name, size, sha256, created_ms) VALUES ('y', '', 1, '{}', 1)",
        sha(9)
    ));
    bad(&format!(
        "INSERT INTO attachment(id, name, size, sha256, created_ms) VALUES ('y', 'n', 0, '{}', 1)",
        sha(9)
    ));
    bad(
        "INSERT INTO attachment(id, name, size, sha256, created_ms) VALUES ('y', 'n', 1, 'abc', 1)",
    );
    bad(&format!(
        "INSERT INTO attachment(id, name, size, sha256, created_ms, run_id, position) VALUES ('y', 'n', 1, '{}', 1, 'ghost', 0)",
        sha(9)
    ));
}

#[test]
fn an_attachment_is_stored_with_what_it_is_and_the_clocks_time() {
    let (_db, mut s, clock) = with_thread("create");
    clock.set(12_345);
    let stored = s
        .create_attachment(
            &a("a1"),
            "báo cáo.pdf",
            2048,
            Some("application/pdf"),
            &sha(1),
        )
        .expect("attachment");
    assert_eq!(
        (
            stored.name.as_str(),
            stored.size,
            stored.media_type.as_deref(),
            stored.created_ms
        ),
        ("báo cáo.pdf", 2048, Some("application/pdf"), 12_345)
    );
    assert_eq!(stored.sha256, sha(1));
    assert_eq!(s.attachment(&a("a1")).expect("read"), stored);
    // Refusals, one code each.
    assert_eq!(
        code(s.attachment(&a("ghost")).expect_err("none")),
        "E_NOT_FOUND"
    );
    assert_eq!(
        code(
            s.create_attachment(&a("a1"), "again", 1, None, &sha(2))
                .expect_err("used")
        ),
        "E_ALREADY_EXISTS"
    );
    let long = "x".repeat(256);
    for (name, size, media_type, hash) in [
        ("", 1u64, None, sha(1)),
        (long.as_str(), 1, None, sha(1)),
        ("n", 0, None, sha(1)),
        ("n", 1, Some(long.as_str()), sha(1)),
        ("n", 1, None, "ABC".to_owned()),
        ("n", 1, None, sha(10).to_uppercase()), // letters: upper case is not lowercase hex
        ("n", 1, None, sha(1)[1..].to_owned()),
    ] {
        assert_eq!(
            code(
                s.create_attachment(&a("b1"), name, size, media_type, &hash)
                    .expect_err("refused")
            ),
            "E_INVALID_INPUT",
            "{name:?} {size} {media_type:?} {hash}"
        );
    }
    assert!(
        s.attachment(&a("b1")).is_err(),
        "a refused attachment is not stored"
    );
}

#[test]
fn a_run_takes_its_attachments_in_order_and_the_history_shows_them() {
    let (_db, mut s, clock) = with_thread("attach");
    for (n, id) in ["a1", "a2", "a3"].iter().enumerate() {
        s.create_attachment(
            &a(id),
            &format!("f{n}"),
            10 + n as u64,
            None,
            &sha(n as u8 + 1),
        )
        .expect("attachment");
    }
    clock.set(11_000);
    let attached = s
        .create_run_with_attachments(&t("t1"), &r("r1"), "xem", &[a("a3"), a("a1")], 60_000)
        .expect("run with two");
    assert_eq!(
        attached.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
        ["a3", "a1"],
        "in the order asked"
    );
    // A run without any is as before, and the other attachment is still free.
    s.create_run(&t("t1"), &r("r2"), "không có")
        .expect("plain run");
    let history = s.list_run_page(&t("t1"), None, 10).expect("history");
    let by_run = |run: &str| {
        history
            .runs
            .iter()
            .find(|x| x.run.as_str() == run)
            .expect("run")
            .attachments
            .iter()
            .map(|x| x.id.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(by_run("r1"), ["a3", "a1"]);
    assert!(by_run("r2").is_empty());
    assert_eq!(s.attachments_of_run(&r("r1")).expect("of run").len(), 2);
    // `a2` was never attached: it can go on a later message, once.
    s.create_run_with_attachments(&t("t1"), &r("r3"), "sau", &[a("a2")], 60_000)
        .expect("a2 is free");
    // Attached files are on that message for good: no second message takes them.
    for id in ["a1", "a2", "a3"] {
        assert_eq!(
            code(
                s.create_run_with_attachments(&t("t1"), &r("r9"), "lại", &[a(id)], 60_000)
                    .expect_err("already attached")
            ),
            "E_INVALID_ATTACHMENT",
            "{id}"
        );
    }
}

#[test]
fn a_run_that_cannot_take_all_its_attachments_is_not_made_at_all() {
    let (db, mut s, clock) = with_thread("atomic");
    s.create_attachment(&a("a1"), "f", 1, None, &sha(1))
        .expect("a1");
    s.create_attachment(&a("a2"), "g", 1, None, &sha(2))
        .expect("a2");
    clock.set(11_000);
    let activity = |s: &SqliteStore| {
        s.list_threads(&GroupId::parse("g1").expect("group"), 1000)
            .expect("threads")[0]
            .last_activity_ms
    };
    let before = activity(&s);
    for (what, ids) in [
        ("an unknown id", vec![a("a1"), a("ghost")]),
        ("the same id twice", vec![a("a1"), a("a1")]),
    ] {
        let failure = s
            .create_run_with_attachments(&t("t1"), &r("r1"), "x", &ids, 60_000)
            .expect_err(what);
        assert_eq!(code(failure), "E_INVALID_ATTACHMENT", "{what}");
    }
    // Nothing was written: no run, no message, the thread did not move, the files are free.
    assert!(
        s.list_run_page(&t("t1"), None, 10)
            .expect("history")
            .runs
            .is_empty()
    );
    assert_eq!(
        s.list_messages(&t("t1"), None, 100)
            .expect("messages")
            .len(),
        0
    );
    assert_eq!(activity(&s), before);
    drop(s);
    let c = raw(&db);
    let attached: i64 = c
        .query_row(
            "SELECT COUNT(*) FROM attachment WHERE run_id IS NOT NULL",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(attached, 0);
    // And the same run id is still free for a good attempt.
    let (mut s, _) = open_at(&db, 12_000);
    s.create_run_with_attachments(&t("t1"), &r("r1"), "x", &[a("a1"), a("a2")], 60_000)
        .expect("a good attempt");
}

#[test]
fn an_attachment_older_than_the_age_limit_cannot_go_onto_a_message() {
    let (_db, mut s, clock) = with_thread("age");
    clock.set(20_000);
    s.create_attachment(&a("a1"), "f", 1, None, &sha(1))
        .expect("a1");
    // Exactly the limit old is still fine; one millisecond more is expired.
    clock.set(20_000 + 60_000);
    s.create_run_with_attachments(&t("t1"), &r("r1"), "x", &[a("a1")], 60_000)
        .expect("exactly as old as allowed");
    s.create_attachment(&a("a2"), "g", 1, None, &sha(2))
        .expect("a2");
    clock.set(20_000 + 60_000 + 60_001);
    assert_eq!(
        code(
            s.create_run_with_attachments(&t("t1"), &r("r2"), "y", &[a("a2")], 60_000)
                .expect_err("expired")
        ),
        "E_INVALID_ATTACHMENT"
    );
}

#[test]
fn only_old_unattached_attachments_expire_and_their_content_is_in_use_until_the_last_goes() {
    let (_db, mut s, clock) = with_thread("expire");
    clock.set(1_000);
    s.create_attachment(&a("old1"), "f", 1, None, &sha(1))
        .expect("old1");
    s.create_attachment(&a("old2"), "g", 1, None, &sha(1))
        .expect("same content");
    s.create_attachment(&a("kept"), "h", 1, None, &sha(2))
        .expect("attached");
    clock.set(20_000);
    s.create_attachment(&a("young"), "i", 1, None, &sha(3))
        .expect("young");
    s.create_run_with_attachments(&t("t1"), &r("r1"), "x", &[a("kept")], 60_000)
        .expect("run");
    clock.set(70_000);
    let gone = s.expire_attachments(60_000).expect("expire");
    assert_eq!(
        gone.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
        ["old1", "old2"],
        "oldest first; the attached one and the young one stay"
    );
    assert!(s.attachment(&a("old1")).is_err() && s.attachment(&a("kept")).is_ok());
    assert!(s.attachment(&a("young")).is_ok());
    assert!(
        !s.blob_in_use(&sha(1)).expect("blob"),
        "no row has that content any more"
    );
    assert!(
        s.blob_in_use(&sha(2)).expect("blob"),
        "the attached one is still used"
    );
    assert!(s.blob_in_use(&sha(3)).expect("blob"));
    // A blob two rows share stays in use until the second one goes.
    let (_db2, mut s2, clock2) = with_thread("expire2");
    clock2.set(1_000);
    s2.create_attachment(&a("p"), "f", 1, None, &sha(7))
        .expect("p");
    clock2.set(2_000);
    s2.create_attachment(&a("q"), "g", 1, None, &sha(7))
        .expect("q");
    clock2.set(62_000);
    s2.expire_attachments(60_500).expect("expire p");
    assert!(s2.attachment(&a("p")).is_err() && s2.attachment(&a("q")).is_ok());
    assert!(
        s2.blob_in_use(&sha(7)).expect("blob"),
        "q still points at it"
    );
    // Nothing to expire is an empty answer, not an error.
    assert!(s2.expire_attachments(60_500).expect("again").is_empty());
}
