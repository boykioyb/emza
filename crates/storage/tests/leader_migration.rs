//! M3-T05 / ADR-0032 #8 and #12: the step that adds Leaders upgrades a database that has projects,
//! groups, threads and runs, keeps every one of them and makes no Leader for them.
#![allow(clippy::expect_used)]

use emza_storage::{MIGRATIONS, migrate_connection_to};
use rusqlite::Connection;

fn step_version(name: &str) -> u32 {
    MIGRATIONS
        .iter()
        .find(|m| m.name == name)
        .expect("step exists")
        .version
}

#[test]
fn an_old_database_gets_the_leader_step_and_no_leader() {
    let leader = step_version("leader");
    let mut c = Connection::open_in_memory().expect("db");
    c.pragma_update(None, "foreign_keys", "ON").expect("fk");
    migrate_connection_to(&mut c, leader - 1).expect("up to the step before");
    c.execute_batch(
        "INSERT INTO project(id, title, created_ms, last_activity_ms) VALUES ('p2', 'old', 1, 1);
         INSERT INTO grp(id, title, created_ms, project_id) VALUES ('g1', 'g', 1, 'p2');
         INSERT INTO thread(id, group_id, title, created_ms, last_activity_ms)
             VALUES ('t1', 'g1', 't', 1, 1);
         INSERT INTO run(id, thread_id, state, created_ms, updated_ms)
             VALUES ('r1', 't1', 'completed', 1, 1);",
    )
    .expect("data");
    migrate_connection_to(&mut c, leader).expect("the step");
    let (projects, with_leader): (i64, i64) = c
        .query_row(
            "SELECT count(*), count(primary_leader_membership_id) FROM project",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .expect("counts");
    assert!(projects >= 2, "the upgrade kept the projects");
    assert_eq!(with_leader, 0, "no Leader is made for an old project");
    let kept: i64 = c
        .query_row("SELECT count(*) FROM run WHERE id = 'r1'", [], |r| r.get(0))
        .expect("n");
    assert_eq!(kept, 1);
    let members: i64 = c
        .query_row("SELECT count(*) FROM membership", [], |r| r.get(0))
        .expect("n");
    assert_eq!(members, 0);
    // The foreign keys of the whole database still hold.
    let broken: i64 = c
        .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
            r.get(0)
        })
        .expect("n");
    assert_eq!(broken, 0);
}
