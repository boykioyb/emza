//! Contract 9: `thread.list` pages. The order is `last_activity_ms` newest first, a root before a
//! child on a tie, then `id`; a cursor is a position in that order, not a row.
#![allow(clippy::expect_used, clippy::panic)]

use emza_application::ports::{Author, PortError, ThreadCursor, ThreadRepository, ThreadSummary};
use emza_domain::ids::{GroupId, ThreadId};
use emza_storage::{Clock, SqliteStore};
use std::cell::Cell;
use std::collections::BTreeMap;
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
        let p = std::env::temp_dir().join(format!("emza-page-{}-{tag}.db", std::process::id()));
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

fn open_at(db: &Tmp, now: i64) -> (SqliteStore, Rc<Cell<i64>>) {
    let cell = Rc::new(Cell::new(now));
    let s = SqliteStore::open_with_clock(&db.0, Box::new(Clk(Rc::clone(&cell)))).expect("open");
    (s, cell)
}

fn ids(threads: &[ThreadSummary]) -> Vec<String> {
    threads.iter().map(|x| x.id.as_str().to_owned()).collect()
}

/// Every page of the order for `limit`, following cursors; asserts each page makes progress.
fn pages(s: &SqliteStore, group: Option<&GroupId>, limit: u32) -> Vec<Vec<ThreadSummary>> {
    let mut out = Vec::new();
    let mut before: Option<ThreadCursor> = None;
    loop {
        let page = s
            .list_local_thread_page(group, before.as_ref(), limit)
            .expect("page");
        assert!(page.threads.len() <= limit as usize, "page over its limit");
        assert!(!page.threads.is_empty(), "a page always makes progress");
        before = page.threads.last().map(ThreadSummary::cursor);
        out.push(page.threads);
        if !page.more {
            return out;
        }
        // A cursor that does not advance would loop for ever: fail instead of hanging.
        assert!(out.len() <= 5_000, "paging never ends");
    }
}

fn whole(s: &SqliteStore, group: Option<&GroupId>) -> Vec<ThreadSummary> {
    s.list_local_threads(group, 10_000).expect("whole")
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

/// 3 groups, ~60 roots, ~100 children and ~300 messages, with many threads sharing one
/// millisecond so every level of the tie-break is exercised.
fn busy_store(db: &Tmp) -> (SqliteStore, Rc<Cell<i64>>) {
    let (mut s, clock) = open_at(db, 1_000);
    for grp in ["g1", "g2", "g3"] {
        s.create_group(&g(grp), grp).expect("group");
    }
    let mut rng = Lcg(7);
    let mut roots: Vec<(String, &str)> = Vec::new();
    let mut all: Vec<String> = Vec::new();
    for step in 0..460u64 {
        // The clock advances only some of the time: the rest of the steps tie.
        if rng.next(3) == 0 {
            clock.set(clock.get() + 1 + rng.next(3) as i64);
        }
        let grp = ["g1", "g2", "g3"][rng.next(3) as usize];
        match rng.next(10) {
            0..=2 => {
                let id = format!("r{step}");
                s.create_thread(&g(grp), &t(&id), "root").expect("root");
                roots.push((id.clone(), grp));
                all.push(id);
            }
            3..=5 if !roots.is_empty() => {
                let (parent, pgrp) = &roots[rng.next(roots.len() as u64) as usize];
                let id = format!("c{step}");
                s.create_child_thread(&g(pgrp), &t(parent), &t(&id), "child")
                    .expect("child");
                all.push(id);
            }
            _ if !all.is_empty() => {
                let id = &all[rng.next(all.len() as u64) as usize];
                s.append_message(&t(id), Author::User, "hi").expect("msg");
            }
            _ => {}
        }
    }
    assert!(all.len() > 120, "enough threads to page: {}", all.len());
    (s, clock)
}

#[test]
fn pages_concatenate_to_the_whole_order_for_every_limit() {
    let db = Tmp::new("concat");
    let (s, _) = busy_store(&db);
    let g1 = g("g1");
    for group in [None, Some(&g1)] {
        let want = ids(&whole(&s, group));
        assert!(want.len() > 40);
        for limit in [1, 2, 3, 7, 50, 255] {
            let got: Vec<String> = pages(&s, group, limit)
                .iter()
                .flat_map(|p| ids(p))
                .collect();
            assert_eq!(got, want, "limit {limit}, group {group:?}");
        }
    }
}

#[test]
fn ties_are_ordered_activity_then_root_before_child_then_id() {
    let db = Tmp::new("ties");
    let (mut s, clock) = open_at(&db, 500);
    s.create_group(&g("g1"), "g1").expect("g1");
    // One millisecond for everything: only the tie-break decides.
    clock.set(900);
    for id in ["root-b", "root-a", "root-c"] {
        s.create_thread(&g("g1"), &t(id), id).expect("root");
    }
    // Children whose ids sort *before* every root: kind still puts them after all roots.
    s.create_child_thread(&g("g1"), &t("root-c"), &t("a-child-of-c"), "x")
        .expect("child");
    s.create_child_thread(&g("g1"), &t("root-a"), &t("b-child-of-a"), "x")
        .expect("child");
    // A strictly newer thread leads, a strictly older one trails.
    clock.set(901);
    s.create_thread(&g("g1"), &t("newer"), "newer").expect("n");
    clock.set(100);
    s.create_thread(&g("g1"), &t("older"), "older").expect("o");
    let want = [
        "newer",
        // root-a/root-c were touched by their children at 900, root-b was not touched at 901.
        "root-a",
        "root-b",
        "root-c",
        "a-child-of-c",
        "b-child-of-a",
        "older",
    ];
    assert_eq!(ids(&whole(&s, None)), want);
    for limit in 1..=8 {
        let got: Vec<String> = pages(&s, None, limit).iter().flat_map(|p| ids(p)).collect();
        assert_eq!(got, want, "limit {limit}");
    }
}

#[test]
fn a_parent_is_never_after_its_child_in_the_order_or_on_a_later_page() {
    let db = Tmp::new("parent-first");
    let (s, _) = busy_store(&db);
    let all = whole(&s, None);
    let children = all.iter().filter(|x| x.parent.is_some()).count();
    assert!(children > 30, "the data has children: {children}");
    for x in all.iter().filter(|x| x.parent.is_some()) {
        let parent = all
            .iter()
            .find(|p| Some(&p.id) == x.parent.as_ref())
            .expect("parent listed");
        assert!(
            parent.last_activity_ms >= x.last_activity_ms,
            "parent {} is older than child {}",
            parent.id,
            x.id
        );
    }
    for limit in [1, 2, 3, 7, 50] {
        let mut page_of: BTreeMap<String, usize> = BTreeMap::new();
        let mut at: BTreeMap<String, usize> = BTreeMap::new();
        for (n, page) in pages(&s, None, limit).iter().enumerate() {
            for x in page {
                page_of.insert(x.id.as_str().to_owned(), n);
                at.insert(x.id.as_str().to_owned(), at.len());
            }
        }
        for x in all.iter().filter(|x| x.parent.is_some()) {
            let (child, parent) = (x.id.as_str(), x.parent.as_ref().expect("parent").as_str());
            assert!(
                page_of[parent] <= page_of[child],
                "limit {limit}: parent {parent} is on a later page than child {child}"
            );
            assert!(
                at[parent] < at[child],
                "limit {limit}: {parent} after {child}"
            );
        }
    }
}

#[test]
fn more_is_exact_at_the_page_boundary() {
    let db = Tmp::new("more");
    let (mut s, clock) = open_at(&db, 10);
    s.create_group(&g("g1"), "g1").expect("g1");
    for (i, id) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
        clock.set(10 + i as i64);
        s.create_thread(&g("g1"), &t(id), id).expect("thread");
    }
    let exact = s.list_local_thread_page(None, None, 5).expect("page");
    assert_eq!((exact.threads.len(), exact.more), (5, false));
    let short = s.list_local_thread_page(None, None, 4).expect("page");
    assert_eq!((short.threads.len(), short.more), (4, true));
    let over = s.list_local_thread_page(None, None, 100).expect("page");
    assert_eq!((over.threads.len(), over.more), (5, false));
    let last = short.threads.last().map(ThreadSummary::cursor);
    let rest = s
        .list_local_thread_page(None, last.as_ref(), 4)
        .expect("rest");
    assert_eq!(ids(&rest.threads), ["a"]);
    assert!(!rest.more);
}

#[test]
fn a_new_thread_does_not_shift_the_pages_that_follow() {
    let db = Tmp::new("stable");
    let (mut s, clock) = open_at(&db, 1_000);
    s.create_group(&g("g1"), "g1").expect("g1");
    for i in 0..9 {
        clock.set(1_000 + i);
        s.create_thread(&g("g1"), &t(&format!("t{i}")), "x")
            .expect("thread");
    }
    let first = s.list_local_thread_page(None, None, 3).expect("p1");
    let cursor = first.threads.last().map(ThreadSummary::cursor);
    let baseline = ids(&s
        .list_local_thread_page(None, cursor.as_ref(), 3)
        .expect("p2")
        .threads);
    clock.set(5_000);
    s.create_thread(&g("g1"), &t("brand-new"), "x")
        .expect("new");
    s.append_message(&t("t0"), Author::User, "bump the oldest")
        .expect("bump");
    let after = s
        .list_local_thread_page(None, cursor.as_ref(), 3)
        .expect("p2 again");
    // The new thread and the bumped oldest one both sort before the cursor, so page 2 is exactly
    // what it was.
    assert_eq!(baseline, ["t5", "t4", "t3"]);
    assert_eq!(ids(&after.threads), baseline);
}

#[test]
fn a_thread_that_moves_while_paging_is_missed_at_worst_never_listed_twice() {
    let db = Tmp::new("moving");
    let (mut s, clock) = open_at(&db, 1_000);
    s.create_group(&g("g1"), "g1").expect("g1");
    s.create_thread(&g("g1"), &t("day"), "day").expect("day");
    for i in 0..6 {
        clock.set(1_001 + i);
        s.create_thread(&g("g1"), &t(&format!("t{i}")), "x")
            .expect("thread");
    }
    clock.set(2_000);
    s.create_child_thread(&g("g1"), &t("day"), &t("work"), "child")
        .expect("child");
    // Order now: day (2000, the parent leads its child on the tie), work (2000), t5 ... t0.
    let page1 = s.list_local_thread_page(None, None, 2).expect("p1");
    assert_eq!(ids(&page1.threads), ["day", "work"]);
    let cursor = page1.threads.last().map(ThreadSummary::cursor);
    // While the client is between pages: the cursor's own thread moves up (a message in the
    // child bumps parent and child), and an unseen one moves up too.
    clock.set(3_000);
    s.append_message(&t("work"), Author::User, "hello")
        .expect("msg");
    s.append_message(&t("t2"), Author::User, "hello")
        .expect("msg");
    let page2 = s
        .list_local_thread_page(None, cursor.as_ref(), 3)
        .expect("p2");
    // Not the top of the list again (that would repeat day/work/t2): the position held.
    assert_eq!(ids(&page2.threads), ["t5", "t4", "t3"]);
    let mut seen = ids(&page1.threads);
    seen.extend(ids(&page2.threads));
    let rest = s
        .list_local_thread_page(
            None,
            page2.threads.last().map(ThreadSummary::cursor).as_ref(),
            10,
        )
        .expect("p3");
    seen.extend(ids(&rest.threads));
    let mut unique = seen.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(
        unique.len(),
        seen.len(),
        "a thread was listed twice: {seen:?}"
    );
    assert!(
        !seen.contains(&"t2".to_owned()),
        "t2 moved above the cursor and is missed"
    );
}

fn bad(s: &SqliteStore, group: Option<&GroupId>, cursor: ThreadCursor) -> PortError {
    s.list_local_thread_page(group, Some(&cursor), 10)
        .expect_err("cursor must be refused")
}

#[test]
fn every_bad_cursor_is_the_same_error_with_the_same_message() {
    let db = Tmp::new("bad-cursor");
    let (mut s, _) = open_at(&db, 1_000);
    s.create_group(&g("g1"), "g1").expect("g1");
    s.create_group(&g("g2"), "g2").expect("g2");
    s.create_thread(&g("g1"), &t("day"), "day").expect("day");
    s.create_child_thread(&g("g1"), &t("day"), &t("work"), "w")
        .expect("child");
    s.create_thread(&g("g2"), &t("other"), "o").expect("other");
    let cur = |ms: i64, is_child: bool, id: &str| ThreadCursor {
        last_activity_ms: ms,
        is_child,
        id: t(id),
    };
    let g1 = g("g1");
    let errors = [
        // no such thread
        bad(&s, None, cur(1_000, false, "ghost")),
        // a real thread, but not of the group asked for
        bad(&s, Some(&g1), cur(1_000, false, "other")),
        // the kind of the thread is wrong: a root claimed to be a child, and the other way round
        bad(&s, None, cur(1_000, true, "day")),
        bad(&s, None, cur(1_000, false, "work")),
    ];
    for e in &errors {
        assert_eq!(
            (e.code, e.message.as_str(), e.retryable),
            ("E_INVALID_CURSOR", "invalid cursor", false)
        );
    }
    // A real thread is a valid place even when its activity moved on since (ms is not checked).
    s.list_local_thread_page(None, Some(&cur(7, false, "day")), 10)
        .expect("a stale ms is still a position");
    // And a cursor taken in one group is fine when listing all groups.
    s.list_local_thread_page(None, Some(&cur(1_000, false, "other")), 10)
        .expect("valid in the unscoped listing");
}

/// Measurement for the evidence (not part of the suite): plan and time of one page over many
/// threads. Run: `cargo test -p emza-storage --test thread_page -- --ignored --nocapture`.
#[test]
#[ignore = "measurement for docs/delivery/runs/M2/evidence/thread-list-paging"]
fn measure_one_page_over_many_threads() {
    let db = Tmp::new("measure");
    let (mut s, clock) = open_at(&db, 1_000);
    s.create_group(&g("g1"), "g1").expect("g1");
    let mut rng = Lcg(3);
    for i in 0..20_000u64 {
        clock.set(1_000 + rng.next(50_000) as i64);
        s.create_thread(&g("g1"), &t(&format!("t{i}")), "x")
            .expect("thread");
    }
    let started = std::time::Instant::now();
    let mut count = 0;
    let mut before: Option<ThreadCursor> = None;
    let mut pages = 0u32;
    loop {
        let page = s
            .list_local_thread_page(None, before.as_ref(), 256)
            .expect("page");
        count += page.threads.len();
        pages += 1;
        before = page.threads.last().map(ThreadSummary::cursor);
        if !page.more {
            break;
        }
    }
    let elapsed = started.elapsed();
    println!(
        "20000 threads: {pages} pages, {count} rows, {elapsed:?} total, {:?} per page",
        elapsed / pages
    );
    // The plan of the page statement, with and without a group.
    let conn = rusqlite::Connection::open(&db.0).expect("open");
    for (label, group) in [("all groups", None), ("one group", Some("g1"))] {
        let mut st = conn
            .prepare(
                "EXPLAIN QUERY PLAN SELECT id, group_id, title, parent_id, last_activity_ms
                   FROM thread
                  WHERE (?1 IS NULL OR group_id = ?1)
                    AND (?2 IS NULL
                         OR last_activity_ms < ?2
                         OR (last_activity_ms = ?2
                             AND ((parent_id IS NOT NULL) > ?3
                                  OR ((parent_id IS NOT NULL) = ?3 AND id > ?4))))
                  ORDER BY last_activity_ms DESC, (parent_id IS NOT NULL), id
                  LIMIT ?5",
            )
            .expect("plan");
        let rows = st
            .query_map(
                rusqlite::params![group, 20_000i64, 0i64, "t5", 257i64],
                |r| r.get::<_, String>(3),
            )
            .expect("rows");
        for row in rows {
            println!("plan ({label}): {}", row.expect("row"));
        }
    }
}
