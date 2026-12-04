//! M2-R2-01 / ADR-0018: the `schema_step` ledger and the cases `persistence.md` asks of every
//! step from v6 on: a new install, an upgrade from the step before, an upgrade from v1, a refused
//! database that is newer (`store.rs`, `database_from_a_newer_build_is_refused_untouched`), and a
//! step cut off half way (unit tests in `src/migrations.rs`). The ledger names are checked here.
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns

use emza_domain::ids::{GroupId, ThreadId};
use emza_storage::{MIGRATIONS, SCHEMA_VERSION, SqliteStore, migrate_connection_to};
use rusqlite::Connection;
use std::path::{Path, PathBuf};

struct TmpDb(PathBuf);
impl TmpDb {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("emza-steps-{}-{tag}.db", std::process::id()));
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

fn open(db: &TmpDb) -> Result<SqliteStore, emza_application::ports::PortError> {
    SqliteStore::open(&db.0)
}

fn raw(db: &TmpDb) -> Connection {
    let c = Connection::open(&db.0).expect("raw");
    c.pragma_update(None, "foreign_keys", "ON").expect("fk");
    c
}

fn ledger(c: &Connection) -> Vec<(u32, String, i64)> {
    let mut st = c
        .prepare("SELECT version, name, applied_ms FROM schema_step ORDER BY version")
        .expect("prepare");
    st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .expect("query")
        .map(|r| r.expect("row"))
        .collect()
}

fn version(c: &Connection) -> u32 {
    c.query_row("PRAGMA user_version", [], |r| r.get(0))
        .expect("v")
}

/// A database as a build with only the first `n` steps left it, holding one group and one thread.
fn seed(db: &TmpDb, n: u32) {
    let mut c = raw(db);
    migrate_connection_to(&mut c, n).expect("steps");
    c.execute("INSERT INTO grp(id, title, created_ms) VALUES ('g1', 'old group', 1)", [])
        .or_else(|_| {
            // v4 and later: a group belongs to the default project, which exists from v4.
            c.execute(
                "INSERT INTO grp(id, title, created_ms, project_id) VALUES ('g1', 'old group', 1, 'p-default')",
                [],
            )
        })
        .expect("group");
    c.execute(
        "INSERT INTO thread(id, group_id, title, created_ms, last_activity_ms) VALUES ('t1', 'g1', 'old thread', 1, 1)",
        [],
    )
    .expect("thread");
}

fn expected_names(upto: u32) -> Vec<(u32, String)> {
    MIGRATIONS
        .iter()
        .filter(|m| m.version <= upto)
        .map(|m| (m.version, m.name.to_owned()))
        .collect()
}

#[test]
fn a_new_install_records_every_step_by_name() {
    let db = TmpDb::new("fresh");
    drop(open(&db).expect("open"));
    let c = raw(&db);
    assert_eq!(version(&c), SCHEMA_VERSION);
    let rows = ledger(&c);
    let names: Vec<(u32, String)> = rows.iter().map(|(v, n, _)| (*v, n.clone())).collect();
    assert_eq!(names, expected_names(SCHEMA_VERSION));
    assert!(rows.iter().all(|(_, _, at)| *at >= 0));
    let applied_now = rows.iter().find(|(v, _, _)| *v == 6).expect("v6").2;
    assert!(applied_now > 0, "the step that made the ledger has a time");
}

#[test]
fn every_step_from_the_ledger_on_upgrades_from_the_step_before() {
    for n in 6..=SCHEMA_VERSION {
        let db = TmpDb::new(&format!("prev{n}"));
        seed(&db, n - 1);
        let s = open(&db).expect("upgrade");
        assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
        drop(s);
        let c = raw(&db);
        let names: Vec<(u32, String)> = ledger(&c).into_iter().map(|(v, n, _)| (v, n)).collect();
        assert_eq!(names, expected_names(SCHEMA_VERSION), "from v{}", n - 1);
        let title: String = c
            .query_row("SELECT title FROM thread WHERE id = 't1'", [], |r| r.get(0))
            .expect("kept");
        assert_eq!(title, "old thread", "the upgrade kept the data");
    }
}

#[test]
fn a_database_from_v1_upgrades_through_every_step() {
    let db = TmpDb::new("from-v1");
    seed(&db, 1);
    let s = open(&db).expect("upgrade");
    assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
    let gid = GroupId::parse("g1").expect("group");
    let threads = s.list_local_threads(Some(&gid), 10).expect("threads");
    assert_eq!(threads.len(), 1);
    assert_eq!(threads[0].id, ThreadId::parse("t1").expect("thread"));
    drop(s);
    let c = raw(&db);
    let names: Vec<(u32, String)> = ledger(&c).into_iter().map(|(v, n, _)| (v, n)).collect();
    assert_eq!(names, expected_names(SCHEMA_VERSION));
    let before_ledger: i64 = c
        .query_row(
            "SELECT count(*) FROM schema_step WHERE version < 6 AND applied_ms <> 0",
            [],
            |r| r.get(0),
        )
        .expect("n");
    assert_eq!(
        before_ledger, 0,
        "steps from before the ledger have no time"
    );
}

#[test]
fn rolling_back_forgets_the_steps_and_going_forward_records_them_again() {
    let db = TmpDb::new("down-up");
    let mut s = open(&db).expect("open");
    s.migrate_down_to(6).expect("down to v6");
    drop(s);
    let c = raw(&db);
    let names: Vec<(u32, String)> = ledger(&c).into_iter().map(|(v, n, _)| (v, n)).collect();
    assert_eq!(names, expected_names(6), "a step rolled back leaves no row");
    drop(c);
    let mut s = open(&db).expect("forward again");
    s.migrate_down_to(5).expect("down below the ledger");
    drop(s);
    let c = raw(&db);
    let table: i64 = c
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name = 'schema_step'",
            [],
            |r| r.get(0),
        )
        .expect("n");
    assert_eq!(table, 0, "the ledger goes with the step that made it");
    drop(c);
    drop(open(&db).expect("forward again"));
    assert_eq!(
        ledger(&raw(&db))
            .into_iter()
            .map(|(v, n, _)| (v, n))
            .collect::<Vec<_>>(),
        expected_names(SCHEMA_VERSION)
    );
}

fn refused_untouched(db: &TmpDb, tamper: &str) {
    drop(open(db).expect("open"));
    let c = raw(db);
    c.execute_batch(tamper).expect("tamper");
    let before = ledger_or_empty(&c);
    let v = version(&c);
    drop(c);
    let err = open(db).expect_err("a ledger that names other steps is refused");
    assert_eq!(err.code, "E_SCHEMA_MISMATCH");
    assert!(!err.retryable);
    let c = raw(db);
    assert_eq!(version(&c), v, "refusing must not move the version");
    assert_eq!(
        ledger_or_empty(&c),
        before,
        "refusing must not repair the ledger"
    );
}

fn ledger_or_empty(c: &Connection) -> Vec<(u32, String, i64)> {
    let has: i64 = c
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name = 'schema_step'",
            [],
            |r| r.get(0),
        )
        .expect("n");
    if has == 0 { Vec::new() } else { ledger(c) }
}

#[test]
fn schema_step_mismatch_is_refused() {
    // The step numbered 4 was another step on the database that wrote it.
    refused_untouched(
        &TmpDb::new("mismatch-name"),
        "UPDATE schema_step SET name = 'something_else' WHERE version = 4;",
    );
    // A row is missing.
    refused_untouched(
        &TmpDb::new("mismatch-missing"),
        "DELETE FROM schema_step WHERE version = 2;",
    );
    // A row for a step this build does not have at that version.
    refused_untouched(
        &TmpDb::new("mismatch-extra"),
        "INSERT INTO schema_step(version, name, applied_ms) VALUES (99, 'future', 1);",
    );
    // The table itself is gone while `user_version` says it exists.
    refused_untouched(&TmpDb::new("mismatch-table"), "DROP TABLE schema_step;");
}

fn has_table(c: &Connection, name: &str) -> bool {
    let n: i64 = c
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name = ?1",
            [name],
            |r| r.get(0),
        )
        .expect("n");
    n > 0
}

/// The tables a step creates, for the steps from v8 on, by the step's name.
fn step_tables(name: &str) -> &'static [&'static str] {
    match name {
        "settings" => &["setting_value"],
        "account" => &["account", "account_model"],
        "leader" => &["bot_definition", "membership"],
        "thread_session_and_run_snapshot" => &["thread_session", "run_snapshot"],
        "vault" => &[
            "vault",
            "vault_project",
            "vault_thread",
            "vault_doc",
            "vault_acl",
            "vault_doc_fts",
        ],
        "package_registry" => &[
            "package",
            "package_version",
            "package_version_capability",
            "package_grant",
            "package_pin",
        ],
        _ => &[],
    }
}

#[test]
fn a_step_that_adds_tables_creates_them_and_its_way_back_drops_them() {
    for m in MIGRATIONS
        .iter()
        .filter(|m| !step_tables(m.name).is_empty())
    {
        let db = TmpDb::new(&format!("tables-{}", m.name));
        seed(&db, m.version - 1);
        let mut s = open(&db).expect("upgrade");
        for t in step_tables(m.name) {
            assert!(
                has_table(&raw(&db), t),
                "{t} exists after step {}",
                m.version
            );
        }
        s.migrate_down_to(m.version - 1).expect("down one step");
        drop(s);
        let c = raw(&db);
        for t in step_tables(m.name) {
            assert!(
                !has_table(&c, t),
                "{t} is gone after step {} goes back",
                m.version
            );
        }
        drop(c);
        drop(open(&db).expect("forward again"));
        let c = raw(&db);
        for t in step_tables(m.name) {
            assert!(has_table(&c, t), "{t} is back after step {}", m.version);
        }
    }
}
