//! Contract 11 in storage: projects (schema v4), the groups of a project, and the project's
//! activity. The migration rebuilds `grp` with foreign keys off; these tests start from real v3
//! databases with data and check that nothing was lost, that enforcement is back on, and that the
//! way back works.
#![allow(clippy::expect_used, clippy::panic)]

use emza_application::ports::{
    Author, GroupCursor, GroupSummary, PortError, ProjectCursor, ProjectSummary, ThreadRepository,
};
use emza_domain::ids::{GroupId, ProjectId, RunId, ThreadId};
use emza_storage::{
    Clock, DEFAULT_PROJECT_ID, DEFAULT_PROJECT_TITLE, MIGRATIONS, SCHEMA_VERSION, SqliteStore,
};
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
        let p = std::env::temp_dir().join(format!("emza-proj-{}-{tag}.db", std::process::id()));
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
fn p(s: &str) -> ProjectId {
    ProjectId::parse(s).expect("project")
}
fn r(s: &str) -> RunId {
    RunId::parse(s).expect("run")
}
fn dp() -> ProjectId {
    p(DEFAULT_PROJECT_ID)
}

fn open_at(db: &Tmp, now: i64) -> (SqliteStore, Rc<Cell<i64>>) {
    let cell = Rc::new(Cell::new(now));
    let s = SqliteStore::open_with_clock(&db.0, Box::new(Clk(Rc::clone(&cell)))).expect("open");
    (s, cell)
}

/// A schema v3 file with data in every table, written by the real steps 1 to 3.
fn v3_database(db: &Tmp) {
    let c = Connection::open(&db.0).expect("raw");
    for m in &MIGRATIONS[..3] {
        c.execute_batch(m.up).expect("step");
    }
    c.pragma_update(None, "user_version", 3).expect("version");
    c.execute_batch(
        "INSERT INTO grp VALUES ('g1','một',100), ('g2','hai',200);
         INSERT INTO thread(id, group_id, title, created_ms, last_activity_ms) VALUES
             ('day','g1','ngày',110,900), ('other','g2','khác',210,300);
         INSERT INTO thread(id, group_id, title, created_ms, last_activity_ms, parent_id)
             VALUES ('kid','g1','con',120,900,'day');
         INSERT INTO message(thread_id, author, body, created_ms, run_id) VALUES ('kid','user','hỏi',130,'r1');
         INSERT INTO run VALUES ('r1','kid','completed',130,140);
         INSERT INTO run_event VALUES ('r1',1,'run.completed','{}',140);",
    )
    .expect("v3 rows");
}

fn count(c: &Connection, sql: &str) -> i64 {
    c.query_row(sql, [], |row| row.get(0)).expect("count")
}

fn group_ids(groups: &[GroupSummary]) -> Vec<String> {
    groups.iter().map(|x| x.id.as_str().to_owned()).collect()
}

fn project_ids(projects: &[ProjectSummary]) -> Vec<String> {
    projects.iter().map(|x| x.id.as_str().to_owned()).collect()
}

fn whole_projects(s: &SqliteStore) -> Vec<ProjectSummary> {
    s.list_project_page(None, 10_000).expect("whole").projects
}

fn whole_groups(s: &SqliteStore, project: &ProjectId) -> Vec<GroupSummary> {
    s.list_group_page(project, None, 10_000)
        .expect("whole")
        .groups
}

// ---- the migration --------------------------------------------------------------------------

#[test]
fn a_v3_database_upgrades_to_v4_and_every_group_lands_in_the_default_project() {
    let db = Tmp::new("upgrade");
    v3_database(&db);
    let (s, _) = open_at(&db, 60_000);
    assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
    let default = s
        .project_summary(&dp())
        .expect("the default project exists");
    assert_eq!(default.title, DEFAULT_PROJECT_TITLE);
    assert_eq!(default.group_count, 2);
    assert_eq!(default.created_ms, 100, "dated from its oldest group");
    assert_eq!(
        default.last_activity_ms, 900,
        "and its newest thread, not the clock"
    );
    assert_eq!(group_ids(&whole_groups(&s, &dp())).len(), 2);
    assert_eq!(
        s.list_messages(&t("kid"), None, 100)
            .expect("messages")
            .len(),
        1
    );
    // Threads, the child link, the run and its events survived the rebuild of `grp`.
    drop(s);
    let c = Connection::open(&db.0).expect("raw");
    assert_eq!(count(&c, "SELECT count(*) FROM thread"), 3);
    assert_eq!(
        count(&c, "SELECT count(*) FROM thread WHERE parent_id = 'day'"),
        1
    );
    assert_eq!(count(&c, "SELECT count(*) FROM run"), 1);
    assert_eq!(count(&c, "SELECT count(*) FROM run_event"), 1);
    assert_eq!(
        count(&c, "SELECT count(*) FROM pragma_foreign_key_check"),
        0
    );
    // The indexes of v4 are there, the partial ones on `thread` among them.
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM sqlite_master WHERE name IN ('project_by_activity','grp_by_project','thread_roots_by_created','thread_children_by_created')"
        ),
        4
    );
    // The v3 triggers are still there, and `thread` still points at the (new) `grp`.
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM sqlite_master WHERE name LIKE 'thread_parent_%'"
        ),
        2
    );
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM pragma_foreign_key_list('thread') WHERE \"table\" = 'grp'"
        ),
        1
    );
}

#[test]
fn the_rebuilt_grp_has_a_not_null_project_foreign_key_and_the_connection_enforces_it() {
    let db = Tmp::new("shape");
    v3_database(&db);
    let (mut s, _) = open_at(&db, 60_000);
    drop(s.group_summary(&g("g1")).expect("g1"));
    // The store's own connection has enforcement back on after the step.
    let e = s
        .create_group_in(&p("p-ghost"), &g("new"), "x")
        .expect_err("a project that does not exist");
    assert_eq!(
        (e.code, e.message.as_str(), e.retryable),
        ("E_INVALID_PROJECT", "invalid project", false)
    );
    drop(s);
    let c = Connection::open(&db.0).expect("raw");
    let notnull: i64 = count(
        &c,
        "SELECT \"notnull\" FROM pragma_table_info('grp') WHERE name = 'project_id'",
    );
    assert_eq!(notnull, 1, "NOT NULL in the schema, not in a trigger");
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM pragma_foreign_key_list('grp') WHERE \"table\" = 'project'"
        ),
        1
    );
    // A raw connection with enforcement on cannot put a group in no project either.
    c.pragma_update(None, "foreign_keys", "ON").expect("on");
    assert!(
        c.execute(
            "INSERT INTO grp(id, title, created_ms, project_id) VALUES ('x','x',1,'p-nope')",
            []
        )
        .is_err()
    );
    assert!(
        c.execute(
            "INSERT INTO grp(id, title, created_ms, project_id) VALUES ('x','x',1,NULL)",
            []
        )
        .is_err()
    );
}

#[test]
fn an_empty_v3_database_and_a_new_one_get_a_default_project_dated_by_the_clock() {
    let db = Tmp::new("empty");
    {
        let c = Connection::open(&db.0).expect("raw");
        for m in &MIGRATIONS[..3] {
            c.execute_batch(m.up).expect("step");
        }
        c.pragma_update(None, "user_version", 3).expect("version");
    }
    let (s, _) = open_at(&db, 7_000);
    let default = s.project_summary(&dp()).expect("default");
    assert_eq!(
        (default.created_ms, default.last_activity_ms),
        (7_000, 7_000)
    );
    assert_eq!(default.group_count, 0);
    drop(s);
    // Reopening later does not restamp it.
    let (s, _) = open_at(&db, 9_000);
    assert_eq!(s.project_summary(&dp()).expect("default").created_ms, 7_000);
    let fresh = Tmp::new("fresh");
    let (s, _) = open_at(&fresh, 1_000);
    assert_eq!(s.project_summary(&dp()).expect("default").created_ms, 1_000);
    assert_eq!(whole_projects(&s).len(), 1);
}

#[test]
fn rolling_back_v4_to_v3_drops_projects_and_keeps_everything_else() {
    let db = Tmp::new("rollback");
    let (mut s, clock) = open_at(&db, 1_000);
    s.create_project(&p("p-a"), "A").expect("project");
    s.create_group_in(&p("p-a"), &g("ga"), "nhóm A")
        .expect("group");
    s.create_group(&g("gd"), "nhóm mặc định").expect("group");
    clock.set(2_000);
    s.create_thread(&g("ga"), &t("ta"), "gốc").expect("thread");
    s.create_run(&t("ta"), &r("r1"), "hỏi").expect("run");
    s.migrate_down_to(3).expect("v4 -> v3");
    assert_eq!(s.schema_version().expect("v"), 3);
    drop(s);
    let c = Connection::open(&db.0).expect("raw");
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM sqlite_master WHERE name IN ('project','project_by_activity','grp_by_project')"
        ),
        0
    );
    assert_eq!(
        count(
            &c,
            "SELECT count(*) FROM pragma_table_info('grp') WHERE name = 'project_id'"
        ),
        0
    );
    assert_eq!(count(&c, "SELECT count(*) FROM grp"), 2);
    assert_eq!(count(&c, "SELECT count(*) FROM thread"), 1);
    assert_eq!(count(&c, "SELECT count(*) FROM run"), 1);
    assert_eq!(count(&c, "SELECT count(*) FROM message"), 1);
    drop(c);
    // Forward again: both groups are in the default project (which one they were in is lost).
    let (s, _) = open_at(&db, 3_000);
    assert_eq!(s.schema_version().expect("v"), SCHEMA_VERSION);
    assert_eq!(whole_groups(&s, &dp()).len(), 2);
    assert_eq!(whole_projects(&s).len(), 1);
}

// ---- projects and their groups --------------------------------------------------------------

#[test]
fn projects_are_listed_by_activity_then_id_with_group_counts() {
    let db = Tmp::new("order");
    let (mut s, clock) = open_at(&db, 1_000);
    // The default project is dated 1000 (the clock at first open).
    clock.set(2_000);
    s.create_project(&p("p-b"), "B").expect("b");
    s.create_project(&p("p-a"), "A").expect("a");
    clock.set(3_000);
    s.create_group_in(&p("p-b"), &g("gb1"), "b1").expect("gb1");
    s.create_group_in(&p("p-b"), &g("gb2"), "b2").expect("gb2");
    let all = whole_projects(&s);
    // p-b moved to 3000; p-a (2000, ties with nothing but sorts by id after p-b's move); default 1000.
    assert_eq!(project_ids(&all), ["p-b", "p-a", DEFAULT_PROJECT_ID]);
    assert_eq!(all[0].group_count, 2);
    assert_eq!(all[1].group_count, 0);
    assert_eq!((all[1].created_ms, all[1].last_activity_ms), (2_000, 2_000));
    // A tie is broken by id.
    s.create_group_in(&p("p-a"), &g("ga1"), "a1").expect("ga1");
    assert_eq!(project_ids(&whole_projects(&s))[..2], ["p-a", "p-b"]);
}

#[test]
fn a_projects_activity_follows_every_write_that_touches_one_of_its_threads() {
    let db = Tmp::new("activity");
    let (mut s, clock) = open_at(&db, 1_000);
    s.create_project(&p("p-a"), "A").expect("a");
    s.create_group_in(&p("p-a"), &g("ga"), "ga").expect("ga");
    let at = |s: &SqliteStore| s.project_summary(&p("p-a")).expect("a").last_activity_ms;
    assert_eq!(at(&s), 1_000);
    clock.set(2_000);
    s.create_thread(&g("ga"), &t("root"), "gốc").expect("root");
    assert_eq!(at(&s), 2_000, "a thread");
    clock.set(3_000);
    s.create_child_thread(&g("ga"), &t("root"), &t("kid"), "con")
        .expect("kid");
    assert_eq!(at(&s), 3_000, "a child thread");
    clock.set(4_000);
    s.append_message(&t("kid"), Author::User, "hi")
        .expect("message");
    assert_eq!(at(&s), 4_000, "a message");
    clock.set(5_000);
    s.create_run(&t("root"), &r("r1"), "hỏi").expect("run");
    assert_eq!(at(&s), 5_000, "a run");
    clock.set(6_000);
    s.create_group_in(&p("p-a"), &g("gb"), "gb").expect("gb");
    assert_eq!(at(&s), 6_000, "a group");
    // The other project did not move.
    assert_eq!(
        s.project_summary(&dp()).expect("default").last_activity_ms,
        1_000
    );
}

/// Deterministic pseudo-random numbers (no dependency, same data on every run).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % bound
    }
}

#[test]
fn a_projects_stored_activity_equals_the_newest_of_its_creation_and_its_groups_activity() {
    let db = Tmp::new("property");
    let (mut s, clock) = open_at(&db, 1_000);
    let mut rng = Lcg(21);
    let projects = ["p-a", "p-b", "p-c"];
    for id in projects {
        s.create_project(&p(id), id).expect("project");
    }
    let mut groups: Vec<(String, &str)> = Vec::new();
    let mut roots: Vec<String> = Vec::new();
    let mut all: Vec<String> = Vec::new();
    for step in 0..500u64 {
        if rng.next(3) == 0 {
            clock.set(clock.get() + 1 + rng.next(3) as i64);
        }
        match rng.next(10) {
            0..=1 => {
                let project = projects[rng.next(3) as usize];
                let id = format!("g{step}");
                s.create_group_in(&p(project), &g(&id), &id).expect("group");
                groups.push((id, project));
            }
            2 => {
                let id = format!("gd{step}");
                s.create_group(&g(&id), &id).expect("default group");
            }
            3..=5 if !groups.is_empty() => {
                let (grp, _) = &groups[rng.next(groups.len() as u64) as usize];
                let id = format!("r{step}");
                s.create_thread(&g(grp), &t(&id), &id).expect("root");
                groups_root(&mut roots, &id, grp);
                all.push(id);
            }
            6 if !roots.is_empty() => {
                let entry = roots[rng.next(roots.len() as u64) as usize].clone();
                let (root, grp) = entry.split_once('|').expect("pair");
                let id = format!("c{step}");
                s.create_child_thread(&g(grp), &t(root), &t(&id), &id)
                    .expect("child");
                all.push(id);
            }
            _ if !all.is_empty() => {
                let id = &all[rng.next(all.len() as u64) as usize];
                s.append_message(&t(id), Author::User, "hi")
                    .expect("message");
            }
            _ => {}
        }
    }
    assert!(
        groups.len() > 20 && all.len() > 40,
        "{} {}",
        groups.len(),
        all.len()
    );
    let mut checked = 0;
    for project in whole_projects(&s) {
        let newest_group = whole_groups(&s, &project.id)
            .iter()
            .map(|x| x.last_activity_ms)
            .max()
            .unwrap_or(0);
        assert_eq!(
            project.last_activity_ms,
            project.created_ms.max(newest_group),
            "{}",
            project.id
        );
        assert_eq!(
            project.group_count as usize,
            whole_groups(&s, &project.id).len(),
            "{}",
            project.id
        );
        checked += 1;
    }
    assert_eq!(checked, 4, "three projects and the default");
}

fn groups_root(roots: &mut Vec<String>, id: &str, group: &str) {
    roots.push(format!("{id}|{group}"));
}

#[test]
fn groups_are_listed_per_project_and_a_cursor_is_only_good_in_its_own() {
    let db = Tmp::new("scoped");
    let (mut s, clock) = open_at(&db, 1_000);
    s.create_project(&p("p-a"), "A").expect("a");
    for (i, id) in ["a1", "a2", "a3"].into_iter().enumerate() {
        clock.set(2_000 + i as i64);
        s.create_group_in(&p("p-a"), &g(id), id).expect("group");
    }
    clock.set(3_000);
    s.create_group(&g("d1"), "d1").expect("default group");
    assert_eq!(group_ids(&whole_groups(&s, &p("p-a"))), ["a3", "a2", "a1"]);
    assert_eq!(group_ids(&whole_groups(&s, &dp())), ["d1"]);
    // Pages of one project concatenate to its whole list.
    for limit in 1..=4 {
        let mut seen = Vec::new();
        let mut before: Option<GroupCursor> = None;
        for turn in 0..20 {
            let page = s
                .list_group_page(&p("p-a"), before.as_ref(), limit)
                .expect("page");
            seen.extend(group_ids(&page.groups));
            before = page.groups.last().map(GroupSummary::cursor);
            if !page.more {
                break;
            }
            assert!(turn < 19, "paging never ends");
        }
        assert_eq!(seen, ["a3", "a2", "a1"], "limit {limit}");
    }
    // A cursor taken in one project is invalid in another, and so is one naming no group.
    let foreign = whole_groups(&s, &dp())[0].cursor();
    let errors: Vec<PortError> = [
        s.list_group_page(&p("p-a"), Some(&foreign), 10)
            .expect_err("foreign cursor"),
        s.list_group_page(
            &p("p-a"),
            Some(&GroupCursor {
                last_activity_ms: 1,
                id: g("ghost"),
            }),
            10,
        )
        .expect_err("unknown group"),
    ]
    .into();
    for e in &errors {
        assert_eq!(
            (e.code, e.message.as_str(), e.retryable),
            ("E_INVALID_CURSOR", "invalid cursor", false)
        );
    }
    // A project that does not exist is a scope error, one message whatever the id.
    let e = s
        .list_group_page(&p("p-ghost"), None, 10)
        .expect_err("no project");
    assert_eq!(
        (e.code, e.message.as_str()),
        ("E_INVALID_SCOPE", "invalid list request")
    );
}

#[test]
fn project_pages_concatenate_and_the_cursor_is_a_position() {
    let db = Tmp::new("project-pages");
    let (mut s, clock) = open_at(&db, 1_000);
    for (i, id) in ["p-a", "p-b", "p-c", "p-d", "p-e"].into_iter().enumerate() {
        clock.set(2_000 + i as i64);
        s.create_project(&p(id), id).expect("project");
    }
    // Order: e d c b a default. Page 1 = e, d.
    let whole = project_ids(&whole_projects(&s));
    assert_eq!(
        whole,
        ["p-e", "p-d", "p-c", "p-b", "p-a", DEFAULT_PROJECT_ID]
    );
    for limit in [1, 2, 3, 6, 7] {
        let mut seen = Vec::new();
        let mut before: Option<ProjectCursor> = None;
        for turn in 0..20 {
            let page = s.list_project_page(before.as_ref(), limit).expect("page");
            assert!(page.projects.len() <= limit as usize && !page.projects.is_empty());
            seen.extend(project_ids(&page.projects));
            before = page.projects.last().map(ProjectSummary::cursor);
            if !page.more {
                break;
            }
            assert!(turn < 19, "paging never ends");
        }
        assert_eq!(seen, whole, "limit {limit}");
    }
    let exact = s.list_project_page(None, 6).expect("page");
    assert_eq!((exact.projects.len(), exact.more), (6, false));
    let short = s.list_project_page(None, 5).expect("page");
    assert_eq!((short.projects.len(), short.more), (5, true));
    // The cursor's own project and an unseen one both move to the top: the position holds.
    let cursor = s
        .list_project_page(None, 2)
        .expect("p1")
        .projects
        .last()
        .map(ProjectSummary::cursor);
    clock.set(9_000);
    s.create_group_in(&p("p-d"), &g("gd"), "x")
        .expect("lift the cursor's project");
    s.create_group_in(&p("p-a"), &g("ga"), "x")
        .expect("lift an unseen one");
    let page2 = s.list_project_page(cursor.as_ref(), 10).expect("p2");
    assert_eq!(
        project_ids(&page2.projects),
        ["p-c", "p-b", DEFAULT_PROJECT_ID]
    );
    // A cursor naming no project is one error.
    let e = s
        .list_project_page(
            Some(&ProjectCursor {
                last_activity_ms: 1,
                id: p("p-ghost"),
            }),
            10,
        )
        .expect_err("unknown project");
    assert_eq!(
        (e.code, e.message.as_str()),
        ("E_INVALID_CURSOR", "invalid cursor")
    );
}

#[test]
fn a_group_made_without_a_project_goes_to_the_default_one_and_titles_are_checked() {
    let db = Tmp::new("default-group");
    let (mut s, _) = open_at(&db, 1_000);
    s.create_group(&g("g1"), "mặc định").expect("group");
    assert_eq!(group_ids(&whole_groups(&s, &dp())), ["g1"]);
    s.create_project(&p("p-a"), "A").expect("a");
    assert_eq!(
        s.create_project(&p("p-a"), "again")
            .expect_err("used id")
            .code,
        "E_ALREADY_EXISTS"
    );
    assert_eq!(
        s.create_project(&p("p-b"), "  ").expect_err("blank").code,
        "E_INVALID_INPUT"
    );
    assert_eq!(
        s.create_project(&p("p-b"), &"x".repeat(emza_storage::MAX_TITLE_BYTES + 1))
            .expect_err("long")
            .code,
        "E_INVALID_INPUT"
    );
    assert_eq!(
        s.project_summary(&p("p-ghost")).expect_err("none").code,
        "E_NOT_FOUND"
    );
}

#[test]
fn renaming_a_project_changes_its_title_and_nothing_else() {
    let db = Tmp::new("rename");
    let (mut s, clock) = open_at(&db, 1_000);
    clock.set(2_000);
    s.create_project(&p("p-a"), "A").expect("a");
    clock.set(3_000);
    s.create_group_in(&p("p-a"), &g("ga1"), "a1").expect("ga1");
    clock.set(9_000);
    let before = whole_projects(&s);
    assert_eq!(
        project_ids(&before),
        ["p-a", DEFAULT_PROJECT_ID],
        "a moved to 3000"
    );
    // The default project is the one the owner wants to rename.
    s.rename_project(&dp(), "Emza Desktop")
        .expect("rename default");
    s.rename_project(&p("p-a"), "A mới").expect("rename a");
    let after = whole_projects(&s);
    assert_eq!(project_ids(&after), project_ids(&before), "same order");
    assert_eq!(after[0].title, "A mới");
    assert_eq!(after[1].title, "Emza Desktop");
    for (b, a) in before.iter().zip(&after) {
        assert_eq!(
            (b.created_ms, b.last_activity_ms, b.group_count),
            (a.created_ms, a.last_activity_ms, a.group_count),
            "{}: a rename is not activity",
            a.id
        );
    }
    assert_eq!(s.project_summary(&dp()).expect("one").title, "Emza Desktop");
    // The same title again is fine and still changes nothing else.
    s.rename_project(&dp(), "Emza Desktop").expect("same title");
    // It is on disk, not in a cache.
    drop(s);
    let (s, _) = open_at(&db, 10_000);
    assert_eq!(whole_projects(&s)[1].title, "Emza Desktop");
    let c = Connection::open(&db.0).expect("raw");
    assert_eq!(
        count(&c, "SELECT COUNT(*) FROM project WHERE title = 'A'"),
        0
    );
}

#[test]
fn a_rename_names_a_project_first_then_a_title() {
    let db = Tmp::new("rename-errors");
    let (mut s, _) = open_at(&db, 1_000);
    let long = "x".repeat(emza_storage::MAX_TITLE_BYTES + 1);
    // Unknown project: one code, whatever the title is.
    for title in ["ok", "  ", long.as_str()] {
        let e = s.rename_project(&p("p-ghost"), title).expect_err("ghost");
        assert_eq!(
            (e.code, e.message.as_str(), e.retryable),
            ("E_INVALID_PROJECT", "invalid project", false),
            "{title:?}"
        );
    }
    // A project that exists with a title that is refused: the title's code, nothing changed.
    for title in ["", "  ", "\n\t", long.as_str()] {
        assert_eq!(
            s.rename_project(&dp(), title).expect_err("title").code,
            "E_INVALID_INPUT",
            "{title:?}"
        );
    }
    assert_eq!(
        s.project_summary(&dp()).expect("default").title,
        DEFAULT_PROJECT_TITLE,
        "a refused rename leaves the title alone"
    );
    // A title of exactly the limit is accepted.
    let edge = "y".repeat(emza_storage::MAX_TITLE_BYTES);
    s.rename_project(&dp(), &edge).expect("limit");
    assert_eq!(s.project_summary(&dp()).expect("default").title, edge);
}

/// Measurement for the evidence (not part of the suite). The rule was fixed before measuring: if
/// any one page of the shapes below takes more than 10 ms in a release build, that shape gets an
/// index and a migration; otherwise the numbers are recorded and nothing is added. Run:
/// `cargo test -p emza-storage --test projects --release -- --ignored --nocapture`.
#[test]
#[ignore = "measurement for docs/delivery/runs/M2/evidence/project-wire"]
fn measure_the_project_and_group_pages() {
    use std::time::{Duration, Instant};
    let db = Tmp::new("measure");
    let (mut s, clock) = open_at(&db, 1_000);
    let mut rng = Lcg(4);
    // 2 000 projects; 100 groups in each of 5 of them; one project with 5 000 groups; 20 000 threads.
    for i in 0..2_000u64 {
        clock.set(1_000 + rng.next(50_000) as i64);
        s.create_project(&p(&format!("p-{i:04}")), &format!("Dự án {i}"))
            .expect("project");
    }
    s.create_project(&p("p-big"), "big").expect("big");
    for i in 0..5_000u64 {
        clock.set(60_000 + i as i64);
        s.create_group_in(&p("p-big"), &g(&format!("gb{i}")), "x")
            .expect("group");
    }
    for k in 0..5u64 {
        for i in 0..100u64 {
            clock.set(70_000 + (k * 100 + i) as i64);
            s.create_group_in(&p(&format!("p-{k:04}")), &g(&format!("g{k}-{i}")), "x")
                .expect("group");
        }
    }
    for i in 0..20_000u64 {
        clock.set(80_000 + rng.next(10_000) as i64);
        let gid = format!("gb{}", i % 5_000);
        s.create_thread(&g(&gid), &t(&format!("t{i}")), "x")
            .expect("thread");
    }
    let report = |name: &str, times: &[Duration]| {
        let total: Duration = times.iter().sum();
        let max = times.iter().max().copied().unwrap_or_default();
        println!(
            "{name}: {} pages, {:?} total, {:?} per page, {:?} slowest page",
            times.len(),
            total,
            total / u32::try_from(times.len()).expect("pages"),
            max
        );
    };
    let mut times = Vec::new();
    let mut before: Option<ProjectCursor> = None;
    loop {
        let started = Instant::now();
        let page = s.list_project_page(before.as_ref(), 100).expect("page");
        times.push(started.elapsed());
        before = page.projects.last().map(ProjectSummary::cursor);
        if !page.more {
            break;
        }
    }
    report("project.list, 2 002 projects, limit 100", &times);
    for (name, project) in [
        (
            "group.list, one project among many, 100 groups, limit 100",
            p("p-0001"),
        ),
        (
            "group.list, one project with 5 000 groups (20 000 threads), limit 100",
            p("p-big"),
        ),
    ] {
        let mut times = Vec::new();
        let mut before: Option<GroupCursor> = None;
        loop {
            let started = Instant::now();
            let page = s
                .list_group_page(&project, before.as_ref(), 100)
                .expect("page");
            times.push(started.elapsed());
            before = page.groups.last().map(GroupSummary::cursor);
            if !page.more {
                break;
            }
        }
        report(name, &times);
    }
    let conn = Connection::open(&db.0).expect("open");
    let plan = |label: &str, sql: &str, args: &[&dyn rusqlite::ToSql]| {
        let mut st = conn
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .expect("plan");
        let rows = st
            .query_map(args, |row| row.get::<_, String>(3))
            .expect("rows");
        for row in rows {
            println!("plan ({label}): {}", row.expect("row"));
        }
    };
    plan(
        "projects",
        "SELECT p.id, p.title, p.created_ms, p.last_activity_ms,
                (SELECT COUNT(*) FROM grp g WHERE g.project_id = p.id)
           FROM project p
          WHERE (?1 IS NULL OR p.last_activity_ms < ?1 OR (p.last_activity_ms = ?1 AND p.id > ?2))
            AND (?3 IS NULL OR p.id = ?3)
          ORDER BY p.last_activity_ms DESC, p.id LIMIT ?4",
        &[&30_000i64, &"p-0100", &Option::<String>::None, &101i64],
    );
    plan(
        "groups in a project",
        "WITH act AS (
             SELECT g.id AS id,
                    MAX(g.created_ms, COALESCE(
                        (SELECT MAX(t.last_activity_ms) FROM thread t WHERE t.group_id = g.id),
                        g.created_ms)) AS activity
               FROM grp g WHERE (?3 IS NULL OR g.id = ?3) AND (?5 IS NULL OR g.project_id = ?5))
         SELECT p.id FROM (SELECT id, activity FROM act
                  WHERE (?1 IS NULL OR activity < ?1 OR (activity = ?1 AND id > ?2))
                  ORDER BY activity DESC, id LIMIT ?4) p",
        &[
            &Option::<i64>::None,
            &Option::<String>::None,
            &Option::<String>::None,
            &101i64,
            &"p-big",
        ],
    );
}
