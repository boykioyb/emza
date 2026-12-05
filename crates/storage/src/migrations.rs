//! Versioned schema steps (`PRAGMA user_version`), adapted from P14 (copied, not imported).
//! Each step runs in one transaction; a failure rolls back and leaves `user_version` unchanged.

use rusqlite::{Connection, Transaction, params};

/// One schema step with its way back.
#[derive(Debug, Clone, Copy)]
pub struct Migration {
    /// Stable name of the step, recorded in `schema_step` from v6 on. Never changes once released.
    pub name: &'static str,
    pub version: u32,
    pub up: &'static str,
    pub down: &'static str,
    /// The step drops and recreates a table other tables point at. SQLite cannot do that with
    /// foreign keys on and inside a transaction (deferring the checks does not help: they fail at
    /// `COMMIT`), so the runner switches enforcement off around the step, checks every foreign
    /// key before committing, and switches it back on whatever happens (the procedure of
    /// <https://sqlite.org/lang_altertable.html#otheralter>). Only `up` runs this way.
    pub rebuilds_tables: bool,
}

/// The title of the project every database gets with schema v4 (and every group made before
/// that lives in). One place: the migration text and the Rust constant both come from here. A
/// database that has already migrated keeps the title it got; there is no rename yet.
macro_rules! default_project_title {
    () => {
        "Emza"
    };
}

/// Id of the default project. Fixed, so that "the project a group is made in when none is named"
/// needs no lookup; every other project gets `p-<32 hex>`.
macro_rules! default_project_id {
    () => {
        "p-default"
    };
}

/// See [`default_project_title`]: the title of the default project on a new database.
pub const DEFAULT_PROJECT_TITLE: &str = default_project_title!();
/// See [`default_project_id`]: the id of the default project.
pub const DEFAULT_PROJECT_ID: &str = default_project_id!();

mod v10_vault;
mod v11_account;
mod v12_leader;
mod v13_thread_session;
mod v14_goal;
mod v1_threads;
mod v2_run_link;
mod v3_child_threads;
mod v4_projects;
mod v5_attachments;
mod v6_schema_step;
mod v7_audit_event;
mod v8_settings;
mod v9_package_registry;

/// All steps, in order. Never edit a released step: add the next version instead (one module per
/// step, ADR-0018).
pub const MIGRATIONS: &[Migration] = &[
    v1_threads::STEP,
    v2_run_link::STEP,
    v3_child_threads::STEP,
    v4_projects::STEP,
    v5_attachments::STEP,
    v6_schema_step::STEP,
    v7_audit_event::STEP,
    v8_settings::STEP,
    v9_package_registry::STEP,
    v10_vault::STEP,
    v11_account::STEP,
    v12_leader::STEP,
    v13_thread_session::STEP,
    v14_goal::STEP,
];

/// Why a migration did not run.
#[derive(Debug)]
pub enum MigrateError {
    /// No step exists for this version.
    MissingStep,
    /// A step that rebuilds tables left a foreign key violated; nothing was committed.
    ForeignKeys,
    /// The `schema_step` ledger does not match this build's steps (`E_SCHEMA_MISMATCH`).
    Mismatch,
    Sql(rusqlite::Error),
}

impl From<rusqlite::Error> for MigrateError {
    fn from(e: rusqlite::Error) -> Self {
        MigrateError::Sql(e)
    }
}

/// Current `user_version`.
pub fn user_version(c: &Connection) -> Result<u32, rusqlite::Error> {
    c.query_row("PRAGMA user_version", [], |r| r.get(0))
}

/// Moves the schema up or down to `target`, one transaction per step.
pub fn migrate_to(c: &mut Connection, target: u32, set: &[Migration]) -> Result<(), MigrateError> {
    loop {
        let cur = user_version(c)?;
        if cur == target {
            return Ok(());
        }
        if cur < target {
            let m = set
                .iter()
                .find(|m| m.version == cur + 1)
                .ok_or(MigrateError::MissingStep)?;
            run_step(c, m.up, m.version, m.rebuilds_tables, Ledger::Up(set))?;
        } else {
            let m = set
                .iter()
                .find(|m| m.version == cur)
                .ok_or(MigrateError::MissingStep)?;
            run_step(c, m.down, m.version - 1, false, Ledger::Down(m.version))?;
        }
    }
}

/// The first step that has the `schema_step` ledger.
const LEDGER_FROM: u32 = 6;

/// What a step does to the ledger, inside its own transaction.
#[derive(Clone, Copy)]
enum Ledger<'a> {
    /// A step up: record it (and, at the step that creates the ledger, every earlier one).
    Up(&'a [Migration]),
    /// A step down from this version: forget it.
    Down(u32),
}

fn record(
    tx: &Transaction<'_>,
    version_after: u32,
    ledger: Ledger<'_>,
) -> Result<(), MigrateError> {
    match ledger {
        Ledger::Up(set) if version_after >= LEDGER_FROM => {
            for m in set.iter().filter(|m| m.version <= version_after) {
                // Steps before the ledger have no recorded time: 0. The step being applied gets
                // SQLite's own clock, so the runner needs none.
                let at = if m.version == version_after {
                    "CAST(strftime('%s', 'now') AS INTEGER) * 1000"
                } else {
                    "0"
                };
                tx.execute(
                    &format!(
                        "INSERT OR IGNORE INTO schema_step(version, name, applied_ms) \
                         VALUES (?1, ?2, {at})"
                    ),
                    params![m.version, m.name],
                )?;
            }
        }
        // Rolling back the step that made the ledger drops the table with it.
        Ledger::Down(version) if version > LEDGER_FROM => {
            tx.execute("DELETE FROM schema_step WHERE version = ?1", [version])?;
        }
        _ => {}
    }
    Ok(())
}

/// Checks that the ledger of a database at its `user_version` names exactly this build's steps,
/// one row per step from v1 to its version: a missing table or row, an extra row or a different
/// name is [`MigrateError::Mismatch`]. A database below v6 has no ledger yet and passes.
pub fn verify_steps(c: &Connection, set: &[Migration]) -> Result<(), MigrateError> {
    let version = user_version(c)?;
    if version < LEDGER_FROM {
        return Ok(());
    }
    let has_table: bool = c.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'schema_step')",
        [],
        |r| r.get(0),
    )?;
    if !has_table {
        return Err(MigrateError::Mismatch);
    }
    let mut st = c.prepare("SELECT version, name FROM schema_step ORDER BY version")?;
    let rows = st
        .query_map([], |r| Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    let expected: Vec<(u32, &str)> = set
        .iter()
        .filter(|m| m.version <= version)
        .map(|m| (m.version, m.name))
        .collect();
    let same = rows.len() == expected.len()
        && rows
            .iter()
            .zip(&expected)
            .all(|((v, n), (ev, en))| v == ev && n == en);
    if same {
        Ok(())
    } else {
        Err(MigrateError::Mismatch)
    }
}

/// Test support: moves `c` to `target` with this build's steps (no `SqliteStore` around it), so a
/// test can build a database as an older build left it.
#[doc(hidden)]
pub fn migrate_connection_to(c: &mut Connection, target: u32) -> Result<(), MigrateError> {
    migrate_to(c, target, MIGRATIONS)
}

/// One step in one transaction. With `rebuilds_tables` foreign keys are switched off before the
/// transaction starts (the pragma does nothing inside one), every foreign key is checked before
/// the commit, and they are switched on again on every way out.
fn run_step(
    c: &mut Connection,
    sql: &str,
    version_after: u32,
    rebuilds_tables: bool,
    ledger: Ledger<'_>,
) -> Result<(), MigrateError> {
    if rebuilds_tables {
        c.pragma_update(None, "foreign_keys", "OFF")?;
    }
    let result = (|| {
        let tx = c.transaction()?;
        tx.execute_batch(sql)?;
        record(&tx, version_after, ledger)?;
        tx.pragma_update(None, "user_version", version_after)?;
        if rebuilds_tables {
            let violations: i64 =
                tx.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
                    r.get(0)
                })?;
            if violations > 0 {
                return Err(MigrateError::ForeignKeys);
            }
        }
        tx.commit()?;
        Ok(())
    })();
    if rebuilds_tables {
        // On every path: a failed step must not leave the connection with enforcement off.
        let restored = c.pragma_update(None, "foreign_keys", "ON");
        result?;
        restored?;
        Ok(())
    } else {
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failing_step_rolls_back_and_leaves_the_version_alone() {
        let mut c = Connection::open_in_memory().expect("db");
        let broken = [
            Migration {
                name: "t",
                version: 1,
                rebuilds_tables: false,
                up: "CREATE TABLE a(x INTEGER);",
                down: "DROP TABLE a;",
            },
            Migration {
                name: "t",
                version: 2,
                rebuilds_tables: false,
                up: "CREATE TABLE b(x INTEGER); ALTER TABLE nope ADD COLUMN y TEXT;",
                down: "DROP TABLE b;",
            },
        ];
        assert!(migrate_to(&mut c, 2, &broken).is_err());
        assert_eq!(
            user_version(&c).expect("v"),
            1,
            "version stays at the last good step"
        );
        let b: i64 = c
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name = 'b'",
                [],
                |r| r.get(0),
            )
            .expect("count");
        assert_eq!(b, 0, "the half-applied step left nothing behind");
    }

    fn fk(c: &Connection) -> i64 {
        c.query_row("PRAGMA foreign_keys", [], |r| r.get(0))
            .expect("fk")
    }

    /// Two tables, the child pointing at the parent: the shape a rebuilding step has to survive.
    fn parent_child() -> Connection {
        let c = Connection::open_in_memory().expect("db");
        c.pragma_update(None, "foreign_keys", "ON").expect("on");
        c.execute_batch(
            "CREATE TABLE parent(id TEXT PRIMARY KEY) STRICT;
             CREATE TABLE child(id TEXT PRIMARY KEY, p TEXT NOT NULL REFERENCES parent(id)) STRICT;
             INSERT INTO parent VALUES ('a');
             INSERT INTO child VALUES ('c1', 'a');",
        )
        .expect("schema");
        c.pragma_update(None, "user_version", 1).expect("v");
        c
    }

    const REBUILD: &str = "CREATE TABLE parent_new(id TEXT PRIMARY KEY, extra TEXT) STRICT;
         INSERT INTO parent_new(id) SELECT id FROM parent;
         DROP TABLE parent;
         ALTER TABLE parent_new RENAME TO parent;";

    #[test]
    fn a_rebuilding_step_runs_with_foreign_keys_off_and_leaves_them_on() {
        let mut c = parent_child();
        let set = [Migration {
            name: "t",
            version: 2,
            rebuilds_tables: true,
            up: REBUILD,
            down: "ALTER TABLE parent DROP COLUMN extra;",
        }];
        migrate_to(&mut c, 2, &set).expect("the rebuild works though `child` points at `parent`");
        assert_eq!(user_version(&c).expect("v"), 2);
        assert_eq!(fk(&c), 1, "enforcement is back on");
        let n: i64 = c
            .query_row("SELECT count(*) FROM child WHERE p = 'a'", [], |r| r.get(0))
            .expect("n");
        assert_eq!(n, 1);
        // And it really is on: a dangling child is refused.
        assert!(
            c.execute("INSERT INTO child VALUES ('c2', 'nope')", [])
                .is_err()
        );
    }

    #[test]
    fn a_step_without_the_flag_cannot_rebuild_a_referenced_table() {
        // The reason for the flag: with enforcement on, the same SQL fails at commit.
        let mut c = parent_child();
        let set = [Migration {
            name: "t",
            version: 2,
            rebuilds_tables: false,
            up: REBUILD,
            down: "",
        }];
        assert!(migrate_to(&mut c, 2, &set).is_err());
        assert_eq!(user_version(&c).expect("v"), 1);
    }

    #[test]
    fn a_failing_rebuilding_step_rolls_back_and_leaves_foreign_keys_on() {
        let mut c = parent_child();
        let set = [Migration {
            name: "t",
            version: 2,
            rebuilds_tables: true,
            up: "CREATE TABLE parent_new(id TEXT PRIMARY KEY) STRICT;
                 DROP TABLE parent;
                 ALTER TABLE nope ADD COLUMN y TEXT;",
            down: "",
        }];
        assert!(matches!(
            migrate_to(&mut c, 2, &set),
            Err(MigrateError::Sql(_))
        ));
        assert_eq!(user_version(&c).expect("v"), 1);
        assert_eq!(fk(&c), 1, "enforcement is back on after a failure too");
        let parents: i64 = c
            .query_row("SELECT count(*) FROM parent", [], |r| r.get(0))
            .expect("n");
        assert_eq!(parents, 1, "the half-done step left the table alone");
        let leftovers: i64 = c
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name = 'parent_new'",
                [],
                |r| r.get(0),
            )
            .expect("n");
        assert_eq!(leftovers, 0);
    }

    #[test]
    fn a_rebuilding_step_that_leaves_a_dangling_row_is_refused_before_the_commit() {
        let mut c = parent_child();
        let set = [Migration {
            name: "t",
            version: 2,
            rebuilds_tables: true,
            // Forgets to copy the rows: `child` is left pointing at nothing.
            up: "CREATE TABLE parent_new(id TEXT PRIMARY KEY) STRICT;
                 DROP TABLE parent;
                 ALTER TABLE parent_new RENAME TO parent;",
            down: "",
        }];
        assert!(matches!(
            migrate_to(&mut c, 2, &set),
            Err(MigrateError::ForeignKeys)
        ));
        assert_eq!(user_version(&c).expect("v"), 1, "nothing was committed");
        assert_eq!(fk(&c), 1);
        let parents: i64 = c
            .query_row("SELECT count(*) FROM parent", [], |r| r.get(0))
            .expect("n");
        assert_eq!(parents, 1);
    }

    #[test]
    fn the_real_v4_step_on_a_broken_v3_schema_changes_nothing() {
        // A v3 file whose `thread` table is missing: the INSERT that dates the default project
        // fails, so the step rolls back whole and the version stays 3.
        let mut c = Connection::open_in_memory().expect("db");
        c.pragma_update(None, "foreign_keys", "ON").expect("on");
        c.execute_batch("CREATE TABLE grp(id TEXT PRIMARY KEY, title TEXT NOT NULL, created_ms INTEGER NOT NULL) STRICT;")
            .expect("grp only");
        c.pragma_update(None, "user_version", 3).expect("v");
        assert!(migrate_to(&mut c, 4, MIGRATIONS).is_err());
        assert_eq!(user_version(&c).expect("v"), 3);
        assert_eq!(fk(&c), 1);
        let cols: i64 = c
            .query_row("SELECT count(*) FROM pragma_table_info('grp')", [], |r| {
                r.get(0)
            })
            .expect("n");
        assert_eq!(cols, 3, "`grp` is as it was");
        let extra: i64 = c
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name IN ('project','grp_v4')",
                [],
                |r| r.get(0),
            )
            .expect("n");
        assert_eq!(extra, 0);
    }

    type Snapshot = Vec<(String, String, Option<String>)>;

    fn snapshot(c: &Connection) -> Snapshot {
        let mut st = c
            .prepare("SELECT type, name, sql FROM sqlite_master ORDER BY name")
            .expect("prepare");
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .expect("query")
            .map(|r| r.expect("row"))
            .collect()
    }

    fn ledger_rows(c: &Connection) -> Vec<(u32, String)> {
        c.prepare("SELECT version, name FROM schema_step ORDER BY version")
            .expect("prepare")
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .expect("query")
            .map(|r| r.expect("row"))
            .collect()
    }

    #[test]
    fn a_real_step_cut_off_half_way_changes_nothing() {
        // For every step from the ledger on: the step's own SQL runs to its end, then something
        // fails (the same as a crash before COMMIT). The transaction must take all of it back,
        // including the rows the runner writes into the ledger, and `user_version` stays.
        let last = u32::try_from(MIGRATIONS.len()).expect("few steps");
        for cut in LEDGER_FROM..=last {
            let mut set: Vec<Migration> = MIGRATIONS.to_vec();
            let at = (cut - 1) as usize;
            let broken: &'static str =
                Box::leak(format!("{}\nSELECT * FROM no_such_table;", set[at].up).into_boxed_str());
            set[at].up = broken;
            let mut c = Connection::open_in_memory().expect("db");
            c.pragma_update(None, "foreign_keys", "ON").expect("on");
            migrate_to(&mut c, cut - 1, MIGRATIONS).expect("up to the step before");
            let before = snapshot(&c);
            let ledger_before = (cut > LEDGER_FROM).then(|| ledger_rows(&c));
            assert!(
                migrate_to(&mut c, cut, &set).is_err(),
                "step {cut} is cut off"
            );
            assert_eq!(user_version(&c).expect("v"), cut - 1, "step {cut}");
            assert_eq!(snapshot(&c), before, "step {cut} left nothing behind");
            if let Some(rows) = ledger_before {
                assert_eq!(ledger_rows(&c), rows, "step {cut} left the ledger alone");
            }
        }
    }
}
