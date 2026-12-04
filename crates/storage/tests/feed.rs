//! Contract 10 in storage: the group list and the feed of a group or of a parent. Both are
//! paged by a position cursor; the group order follows activity (so a group can move while a
//! client pages), the feed order follows creation (which cannot).
#![allow(clippy::expect_used, clippy::panic)]

use emza_application::ports::{
    Author, CreatedCursor, GroupCursor, GroupSummary, PortError, ThreadCard, ThreadRepository,
    ThreadScope,
};
use emza_domain::ids::{GroupId, ProjectId, RunId, ThreadId};
use emza_domain::run::RunState;
use emza_storage::{Clock, SqliteStore};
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
        let p = std::env::temp_dir().join(format!("emza-feed-{}-{tag}.db", std::process::id()));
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
/// The project a group is made in when none is named.
fn dp() -> ProjectId {
    ProjectId::parse(emza_storage::DEFAULT_PROJECT_ID).expect("default project id")
}
fn r(s: &str) -> RunId {
    RunId::parse(s).expect("run")
}

fn open_at(db: &Tmp, now: i64) -> (SqliteStore, Rc<Cell<i64>>) {
    let cell = Rc::new(Cell::new(now));
    let s = SqliteStore::open_with_clock(&db.0, Box::new(Clk(Rc::clone(&cell)))).expect("open");
    (s, cell)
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

// ---- groups ---------------------------------------------------------------------------------

fn group_ids(groups: &[GroupSummary]) -> Vec<String> {
    groups.iter().map(|x| x.id.as_str().to_owned()).collect()
}

fn group_pages(s: &SqliteStore, limit: u32) -> Vec<Vec<GroupSummary>> {
    let mut out = Vec::new();
    let mut before: Option<GroupCursor> = None;
    loop {
        let page = s
            .list_group_page(&dp(), before.as_ref(), limit)
            .expect("page");
        assert!(page.groups.len() <= limit as usize);
        assert!(!page.groups.is_empty(), "a page always makes progress");
        before = page.groups.last().map(GroupSummary::cursor);
        out.push(page.groups);
        if !page.more {
            return out;
        }
        assert!(out.len() <= 5_000, "paging never ends");
    }
}

fn whole_groups(s: &SqliteStore) -> Vec<GroupSummary> {
    s.list_group_page(&dp(), None, 10_000)
        .expect("whole")
        .groups
}

#[test]
fn groups_are_listed_by_activity_then_id_with_counts_and_the_preview_title() {
    let db = Tmp::new("groups");
    let (mut s, clock) = open_at(&db, 100);
    // `empty` has no thread: its activity is its creation. `busy` and `quiet` have threads.
    s.create_group(&g("quiet"), "Yên tĩnh").expect("quiet");
    clock.set(200);
    s.create_group(&g("busy"), "Bận").expect("busy");
    clock.set(300);
    s.create_group(&g("empty"), "Trống").expect("empty");
    clock.set(400);
    s.create_thread(&g("quiet"), &t("q1"), "Một").expect("q1");
    clock.set(500);
    s.create_thread(&g("busy"), &t("b1"), "Gốc cũ").expect("b1");
    clock.set(600);
    s.create_thread(&g("busy"), &t("b2"), "Gốc mới")
        .expect("b2");
    s.create_child_thread(&g("busy"), &t("b1"), &t("b1c"), "Con")
        .expect("child");
    let all = whole_groups(&s);
    assert_eq!(
        group_ids(&all),
        ["busy", "quiet", "empty"].map(str::to_owned)
    );
    let busy = &all[0];
    assert_eq!(busy.title, "Bận");
    assert_eq!(busy.created_ms, 200);
    assert_eq!(busy.last_activity_ms, 600);
    assert_eq!(busy.thread_count, 2, "roots only: the child is not counted");
    // b1 and b2 both moved at 600 (the child lifted b1); on a tie the thread listed first by the
    // sidebar order is the one by id.
    assert_eq!(busy.latest_thread_title.as_deref(), Some("Gốc cũ"));
    assert_eq!(all[1].last_activity_ms, 400);
    assert_eq!(all[1].latest_thread_title.as_deref(), Some("Một"));
    // The empty group: activity is its creation, no preview, no threads.
    assert_eq!(all[2].last_activity_ms, 300);
    assert_eq!(
        (all[2].thread_count, all[2].latest_thread_title.clone()),
        (0, None)
    );
}

#[test]
fn a_childs_activity_lifts_its_parents_title_into_the_preview() {
    let db = Tmp::new("preview");
    let (mut s, clock) = open_at(&db, 100);
    s.create_group(&g("g"), "g").expect("g");
    clock.set(200);
    s.create_thread(&g("g"), &t("old"), "Cũ").expect("old");
    clock.set(300);
    s.create_thread(&g("g"), &t("new"), "Mới").expect("new");
    assert_eq!(
        whole_groups(&s)[0].latest_thread_title.as_deref(),
        Some("Mới")
    );
    clock.set(400);
    s.create_child_thread(&g("g"), &t("old"), &t("kid"), "Con")
        .expect("kid");
    let g1 = whole_groups(&s).remove(0);
    assert_eq!(g1.last_activity_ms, 400);
    assert_eq!(g1.latest_thread_title.as_deref(), Some("Cũ"));
}

fn busy_groups(db: &Tmp) -> (SqliteStore, Rc<Cell<i64>>) {
    let (mut s, clock) = open_at(db, 1_000);
    let mut rng = Lcg(11);
    let mut made = 0;
    let mut roots: Vec<(String, String)> = Vec::new();
    for step in 0..320u64 {
        if rng.next(3) == 0 {
            clock.set(clock.get() + 1 + rng.next(2) as i64);
        }
        match rng.next(10) {
            0..=2 => {
                let id = format!("g{made:03}");
                made += 1;
                s.create_group(&g(&id), &format!("Nhóm {id}"))
                    .expect("group");
            }
            3..=6 if made > 0 => {
                let grp = format!("g{:03}", rng.next(made));
                let id = format!("r{step}");
                s.create_thread(&g(&grp), &t(&id), &format!("Gốc {id}"))
                    .expect("root");
                roots.push((id, grp));
            }
            _ if !roots.is_empty() => {
                let (id, _) = &roots[rng.next(roots.len() as u64) as usize];
                s.append_message(&t(id), Author::User, "hi")
                    .expect("message");
            }
            _ => {}
        }
    }
    assert!(made > 30, "enough groups to page: {made}");
    (s, clock)
}

#[test]
fn group_pages_concatenate_to_the_whole_order_for_every_limit() {
    let db = Tmp::new("group-pages");
    let (s, _) = busy_groups(&db);
    let want = group_ids(&whole_groups(&s));
    for limit in [1, 2, 3, 7, 50, 255] {
        let got: Vec<String> = group_pages(&s, limit)
            .iter()
            .flat_map(|p| group_ids(p))
            .collect();
        assert_eq!(got, want, "limit {limit}");
    }
}

#[test]
fn group_more_is_exact_and_a_new_group_does_not_shift_later_pages() {
    let db = Tmp::new("group-more");
    let (mut s, clock) = open_at(&db, 10);
    for (i, id) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
        clock.set(10 + i as i64);
        s.create_group(&g(id), id).expect("group");
    }
    let full = s.list_group_page(&dp(), None, 5).expect("page");
    assert_eq!((full.groups.len(), full.more), (5, false));
    let short = s.list_group_page(&dp(), None, 4).expect("page");
    assert_eq!((short.groups.len(), short.more), (4, true));
    let cursor = short.groups.last().map(GroupSummary::cursor);
    let rest = s.list_group_page(&dp(), cursor.as_ref(), 4).expect("rest");
    assert_eq!(group_ids(&rest.groups), ["a"]);
    // A newer group sorts before the cursor, so the page that follows it is unchanged.
    clock.set(99);
    s.create_group(&g("newest"), "n").expect("new");
    let again = s
        .list_group_page(&dp(), cursor.as_ref(), 4)
        .expect("rest again");
    assert_eq!(group_ids(&again.groups), ["a"]);
}

#[test]
fn a_group_that_moves_while_paging_is_missed_at_worst_never_listed_twice() {
    let db = Tmp::new("group-moving");
    let (mut s, clock) = open_at(&db, 10);
    for (i, id) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
        clock.set(10 + i as i64);
        s.create_group(&g(id), id).expect("group");
    }
    // Order: e d c b a. Page 1 = e, d.
    let page1 = s.list_group_page(&dp(), None, 2).expect("p1");
    assert_eq!(group_ids(&page1.groups), ["e", "d"]);
    let cursor = page1.groups.last().map(GroupSummary::cursor);
    // The group of the cursor and an unseen one both get activity and jump to the top.
    clock.set(500);
    s.create_thread(&g("d"), &t("td"), "x").expect("td");
    s.create_thread(&g("b"), &t("tb"), "x").expect("tb");
    let page2 = s.list_group_page(&dp(), cursor.as_ref(), 10).expect("p2");
    assert_eq!(
        group_ids(&page2.groups),
        ["c", "a"],
        "the position held; b moved above it"
    );
}

#[test]
fn a_bad_group_cursor_is_one_error() {
    let db = Tmp::new("group-cursor");
    let (mut s, _) = open_at(&db, 10);
    s.create_group(&g("a"), "a").expect("a");
    let cursor = |ms: i64, id: &str| GroupCursor {
        last_activity_ms: ms,
        id: g(id),
    };
    let e: PortError = s
        .list_group_page(&dp(), Some(&cursor(10, "ghost")), 10)
        .expect_err("unknown group");
    assert_eq!(
        (e.code, e.message.as_str(), e.retryable),
        ("E_INVALID_CURSOR", "invalid cursor", false)
    );
    // The activity of a real group is not checked: groups move.
    s.list_group_page(&dp(), Some(&cursor(7, "a")), 10)
        .expect("a stale position is a position");
}

#[test]
fn a_single_group_is_read_as_the_list_shows_it() {
    let db = Tmp::new("group-one");
    let (mut s, clock) = open_at(&db, 10);
    s.create_group(&g("a"), "Dự án Emza").expect("a");
    clock.set(20);
    s.create_thread(&g("a"), &t("t1"), "Một").expect("t1");
    let one = s.group_summary(&g("a")).expect("summary");
    assert_eq!(one, whole_groups(&s).remove(0));
    assert_eq!(
        s.group_summary(&g("ghost")).expect_err("none").code,
        "E_NOT_FOUND"
    );
}

// ---- the feed -------------------------------------------------------------------------------

fn card_ids(cards: &[ThreadCard]) -> Vec<String> {
    cards
        .iter()
        .map(|c| c.summary.id.as_str().to_owned())
        .collect()
}

fn whole_cards(s: &SqliteStore, scope: &ThreadScope) -> Vec<ThreadCard> {
    s.list_thread_card_page(scope, None, 10_000)
        .expect("whole")
        .cards
}

fn card_pages(s: &SqliteStore, scope: &ThreadScope, limit: u32) -> Vec<Vec<ThreadCard>> {
    let mut out = Vec::new();
    let mut before: Option<CreatedCursor> = None;
    loop {
        let page = s
            .list_thread_card_page(scope, before.as_ref(), limit)
            .expect("page");
        assert!(page.cards.len() <= limit as usize);
        assert!(!page.cards.is_empty(), "a page always makes progress");
        before = page.cards.last().map(ThreadCard::cursor);
        out.push(page.cards);
        if !page.more {
            return out;
        }
        assert!(out.len() <= 5_000, "paging never ends");
    }
}

fn roots(grp: &str) -> ThreadScope {
    ThreadScope::Roots(g(grp))
}
fn children(parent: &str) -> ThreadScope {
    ThreadScope::Children {
        parent: t(parent),
        group: None,
    }
}

/// g1: roots `day1` (t=100), `day2` (t=200, two ties at 200: `day2` and `day2b`), `day3` (t=300);
/// children `c1`, `c2`, `c3` of `day2` at 210, 220, 220; g2: root `other` (t=250).
fn feed_store(db: &Tmp) -> (SqliteStore, Rc<Cell<i64>>) {
    let (mut s, clock) = open_at(db, 50);
    s.create_group(&g("g1"), "g1").expect("g1");
    s.create_group(&g("g2"), "g2").expect("g2");
    for (at, id) in [(100, "day1"), (200, "day2"), (200, "day2b"), (300, "day3")] {
        clock.set(at);
        s.create_thread(&g("g1"), &t(id), id).expect("root");
    }
    clock.set(250);
    s.create_thread(&g("g2"), &t("other"), "other")
        .expect("other");
    for (at, id) in [(210, "c1"), (220, "c2"), (220, "c3")] {
        clock.set(at);
        s.create_child_thread(&g("g1"), &t("day2"), &t(id), id)
            .expect("child");
    }
    (s, clock)
}

#[test]
fn roots_are_newest_created_first_with_id_descending_on_a_tie() {
    let db = Tmp::new("roots-order");
    let (s, _) = feed_store(&db);
    let got = whole_cards(&s, &roots("g1"));
    assert_eq!(card_ids(&got), ["day3", "day2b", "day2", "day1"]);
    // Children are not roots, other groups' threads are not this group's.
    assert!(
        !card_ids(&got)
            .iter()
            .any(|id| id.starts_with('c') || id == "other")
    );
    // Creation order is the order, not activity: day2 moved (its children), it did not jump.
    assert_eq!(got[2].summary.last_activity_ms, 220);
    assert_eq!(got[2].summary.created_ms, 200);
    assert_eq!(card_ids(&whole_cards(&s, &roots("g2"))), ["other"]);
}

#[test]
fn children_are_of_their_parent_only_newest_created_first() {
    let db = Tmp::new("children-order");
    let (s, _) = feed_store(&db);
    let got = whole_cards(&s, &children("day2"));
    assert_eq!(card_ids(&got), ["c3", "c2", "c1"]);
    assert!(
        got.iter()
            .all(|c| c.summary.parent.as_ref().map(ThreadId::as_str) == Some("day2"))
    );
    assert!(
        whole_cards(&s, &children("day1")).is_empty(),
        "a root without children is an empty feed"
    );
    // A group given with the parent is checked, and may be repeated.
    let scoped = ThreadScope::Children {
        parent: t("day2"),
        group: Some(g("g1")),
    };
    assert_eq!(card_ids(&whole_cards(&s, &scoped)), ["c3", "c2", "c1"]);
}

#[test]
fn feed_pages_concatenate_to_the_whole_order_for_every_limit() {
    let db = Tmp::new("feed-pages");
    let (s, _) = feed_store(&db);
    for scope in [roots("g1"), children("day2")] {
        let want = card_ids(&whole_cards(&s, &scope));
        for limit in 1..=6 {
            let got: Vec<String> = card_pages(&s, &scope, limit)
                .iter()
                .flat_map(|p| card_ids(p))
                .collect();
            assert_eq!(got, want, "limit {limit} {scope:?}");
        }
    }
}

#[test]
fn feed_more_is_exact_at_the_boundary() {
    let db = Tmp::new("feed-more");
    let (s, _) = feed_store(&db);
    let full = s
        .list_thread_card_page(&roots("g1"), None, 4)
        .expect("page");
    assert_eq!((full.cards.len(), full.more), (4, false));
    let short = s
        .list_thread_card_page(&roots("g1"), None, 3)
        .expect("page");
    assert_eq!((short.cards.len(), short.more), (3, true));
    let cursor = short.cards.last().map(ThreadCard::cursor);
    let rest = s
        .list_thread_card_page(&roots("g1"), cursor.as_ref(), 3)
        .expect("rest");
    assert_eq!(card_ids(&rest.cards), ["day1"]);
}

#[test]
fn cards_carry_run_count_child_count_and_the_state_of_the_newest_run() {
    let db = Tmp::new("stats");
    let (mut s, clock) = feed_store(&db);
    clock.set(400);
    s.create_run(&t("day2"), &r("r1"), "một").expect("r1");
    s.record_run_state(&r("r1"), RunState::Streaming)
        .expect("state");
    s.record_run_state(&r("r1"), RunState::Completed)
        .expect("state");
    clock.set(410);
    s.create_run(&t("day2"), &r("r2"), "hai").expect("r2");
    s.record_run_state(&r("r2"), RunState::Failed)
        .expect("state");
    clock.set(420);
    s.create_run(&t("day2"), &r("r3"), "ba").expect("r3");
    s.create_run(&t("c1"), &r("rc"), "con").expect("rc");
    let cards = whole_cards(&s, &roots("g1"));
    let day2 = cards
        .iter()
        .find(|c| c.summary.id.as_str() == "day2")
        .expect("day2");
    assert_eq!(day2.run_count, 3, "its own runs, not its children's");
    assert_eq!(day2.child_count, 3);
    assert_eq!(
        day2.last_run_state,
        Some(RunState::Queued),
        "the newest run, r3"
    );
    let day1 = cards
        .iter()
        .find(|c| c.summary.id.as_str() == "day1")
        .expect("day1");
    assert_eq!(
        (day1.run_count, day1.child_count, day1.last_run_state),
        (0, 0, None)
    );
    let kids = whole_cards(&s, &children("day2"));
    let c1 = kids
        .iter()
        .find(|c| c.summary.id.as_str() == "c1")
        .expect("c1");
    assert_eq!(
        (c1.run_count, c1.child_count, c1.last_run_state),
        (1, 0, Some(RunState::Queued))
    );
    // A thread read on its own has the same card.
    assert_eq!(s.thread_card(&t("day2")).expect("card"), *day2);
    assert_eq!(
        s.thread_card(&t("ghost")).expect_err("none").code,
        "E_NOT_FOUND"
    );
}

#[test]
fn every_wrong_scope_is_the_same_error_with_the_same_message() {
    let db = Tmp::new("scope-errors");
    let (s, _) = feed_store(&db);
    let wrong = |scope: ThreadScope| {
        s.list_thread_card_page(&scope, None, 10)
            .expect_err("scope must be refused")
    };
    let errors = [
        // a group that does not exist
        wrong(roots("nope")),
        // a parent that does not exist
        wrong(children("ghost")),
        // a parent that is itself a child
        wrong(children("c1")),
        // a parent that lives in another group than the one given
        wrong(ThreadScope::Children {
            parent: t("day2"),
            group: Some(g("g2")),
        }),
        // ... and one that is in no group at all
        wrong(ThreadScope::Children {
            parent: t("day2"),
            group: Some(g("nope")),
        }),
    ];
    for e in &errors {
        assert_eq!(
            (e.code, e.message.as_str(), e.retryable),
            ("E_INVALID_SCOPE", "invalid list request", false)
        );
    }
}

fn bad_cursor(s: &SqliteStore, scope: &ThreadScope, ms: i64, id: &str) -> PortError {
    s.list_thread_card_page(
        scope,
        Some(&CreatedCursor {
            created_ms: ms,
            id: t(id),
        }),
        10,
    )
    .expect_err("cursor must be refused")
}

#[test]
fn every_bad_feed_cursor_is_the_same_error_with_the_same_message() {
    let db = Tmp::new("cursor-errors");
    let (s, _) = feed_store(&db);
    let errors = [
        // no such thread
        bad_cursor(&s, &roots("g1"), 200, "ghost"),
        // a thread of another group, in the roots feed
        bad_cursor(&s, &roots("g1"), 250, "other"),
        // a child, in the roots feed; a root, in a children feed
        bad_cursor(&s, &roots("g1"), 210, "c1"),
        bad_cursor(&s, &children("day2"), 300, "day3"),
        // a child of another parent (none other exists: use a root's own id as "other parent")
        bad_cursor(&s, &children("day1"), 210, "c1"),
        // a real card, but not created at that time
        bad_cursor(&s, &roots("g1"), 201, "day2"),
    ];
    for e in &errors {
        assert_eq!(
            (e.code, e.message.as_str(), e.retryable),
            ("E_INVALID_CURSOR", "invalid cursor", false)
        );
    }
    // The right cursor of each feed works, and a cursor of one feed is no cursor of another.
    s.list_thread_card_page(
        &roots("g1"),
        Some(&CreatedCursor {
            created_ms: 200,
            id: t("day2"),
        }),
        10,
    )
    .expect("a root of the group");
    s.list_thread_card_page(
        &children("day2"),
        Some(&CreatedCursor {
            created_ms: 220,
            id: t("c2"),
        }),
        10,
    )
    .expect("a child of the parent");
}

#[test]
fn a_new_thread_does_not_shift_the_pages_that_follow_and_activity_does_not_reorder() {
    let db = Tmp::new("feed-stable");
    let (mut s, clock) = feed_store(&db);
    let first = s.list_thread_card_page(&roots("g1"), None, 2).expect("p1");
    assert_eq!(card_ids(&first.cards), ["day3", "day2b"]);
    let cursor = first.cards.last().map(ThreadCard::cursor);
    // Activity in the oldest thread: it stays where it was created.
    clock.set(900);
    s.append_message(&t("day1"), Author::User, "bump")
        .expect("bump");
    // A new root is newer than everything, so it sorts before the cursor.
    s.create_thread(&g("g1"), &t("brand-new"), "new")
        .expect("new");
    let rest = s
        .list_thread_card_page(&roots("g1"), cursor.as_ref(), 10)
        .expect("p2");
    assert_eq!(card_ids(&rest.cards), ["day2", "day1"]);
    let top = whole_cards(&s, &roots("g1"));
    assert_eq!(card_ids(&top)[0], "brand-new");
}

#[test]
fn a_busy_group_pages_to_the_same_order_for_odd_limits() {
    let db = Tmp::new("feed-busy");
    let (mut s, clock) = open_at(&db, 1_000);
    s.create_group(&g("g"), "g").expect("g");
    let mut rng = Lcg(5);
    let mut ids = Vec::new();
    for i in 0..120 {
        if rng.next(2) == 0 {
            clock.set(clock.get() + 1);
        }
        let id = format!("r{i:03}");
        s.create_thread(&g("g"), &t(&id), &id).expect("root");
        ids.push(id);
    }
    let want = card_ids(&whole_cards(&s, &roots("g")));
    assert_eq!(want.len(), 120);
    for limit in [1, 2, 3, 7, 50, 119, 120, 121] {
        let got: Vec<String> = card_pages(&s, &roots("g"), limit)
            .iter()
            .flat_map(|p| card_ids(p))
            .collect();
        assert_eq!(got, want, "limit {limit}");
    }
}

/// Measurement for the evidence (not part of the suite). The rule was fixed before measuring:
/// if any one page of the four shapes below takes more than 10 ms in a release build at 20 000
/// threads, that shape gets an index and migration v4; otherwise the numbers are recorded and
/// nothing is added. Run:
/// `cargo test -p emza-storage --test feed --release -- --ignored --nocapture`.
#[test]
#[ignore = "measurement for docs/delivery/runs/M2/evidence/group-feed-wire"]
fn measure_the_pages_over_20000_threads() {
    use std::time::{Duration, Instant};
    let db = Tmp::new("measure");
    let (mut s, clock) = open_at(&db, 1_000);
    let mut rng = Lcg(9);
    // A: 200 groups, 100 root threads each = 20 000 threads.
    for gi in 0..200 {
        s.create_group(&g(&format!("g{gi:03}")), &format!("Nhóm {gi}"))
            .expect("group");
    }
    s.create_group(&g("big"), "big").expect("big");
    for i in 0..20_000u64 {
        clock.set(1_000 + rng.next(100_000) as i64);
        let grp = format!("g{:03}", i % 200);
        s.create_thread(&g(&grp), &t(&format!("a{i}")), "x")
            .expect("thread");
    }
    // B: one group with 20 000 root threads, 1..3 runs on every fourth.
    for i in 0..20_000u64 {
        clock.set(200_000 + i as i64);
        s.create_thread(&g("big"), &t(&format!("b{i}")), "x")
            .expect("thread");
        if i % 4 == 0 {
            for k in 0..=(i / 4 % 3) {
                s.create_run(&t(&format!("b{i}")), &r(&format!("r{i}-{k}")), "hỏi")
                    .expect("run");
            }
        }
    }
    // C: one root with 5 000 children.
    clock.set(300_000);
    s.create_thread(&g("big"), &t("parent"), "parent")
        .expect("parent");
    for i in 0..5_000u64 {
        clock.set(300_001 + i as i64);
        s.create_child_thread(&g("big"), &t("parent"), &t(&format!("c{i}")), "x")
            .expect("child");
        if i % 10 == 0 {
            s.create_run(&t(&format!("c{i}")), &r(&format!("cr{i}")), "hỏi")
                .expect("run");
        }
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
    // A: group.list, default page of 100.
    let mut times = Vec::new();
    let mut before: Option<GroupCursor> = None;
    loop {
        let started = Instant::now();
        let page = s
            .list_group_page(&dp(), before.as_ref(), 100)
            .expect("page");
        times.push(started.elapsed());
        before = page.groups.last().map(GroupSummary::cursor);
        if !page.more {
            break;
        }
    }
    report("group.list, 201 groups / 45 000 threads, limit 100", &times);
    // B and C: the feeds, pages of 50 (the feed default).
    for (name, scope) in [
        (
            "roots of one group, 20 000 roots, limit 50",
            ThreadScope::Roots(g("big")),
        ),
        (
            "children of one parent, 5 000 children, limit 50",
            children("parent"),
        ),
    ] {
        let mut times = Vec::new();
        let mut before: Option<CreatedCursor> = None;
        loop {
            let started = Instant::now();
            let page = s
                .list_thread_card_page(&scope, before.as_ref(), 50)
                .expect("page");
            times.push(started.elapsed());
            before = page.cards.last().map(ThreadCard::cursor);
            if !page.more {
                break;
            }
        }
        report(name, &times);
    }
    // The plans, from the same statements (copied: keep them in step with `lib.rs`).
    let conn = rusqlite::Connection::open(&db.0).expect("open");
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
    for (label, scope) in [
        ("roots", ThreadScope::Roots(g("big"))),
        ("children", children("parent")),
    ] {
        for (when, after) in [("first page", false), ("page after a cursor", true)] {
            for line in s.explain_card_page(&scope, after).expect("plan") {
                println!("plan ({label}, {when}): {line}");
            }
        }
    }
    plan(
        "groups",
        "WITH act AS (
             SELECT g.id AS id,
                    MAX(g.created_ms, COALESCE(
                        (SELECT MAX(t.last_activity_ms) FROM thread t WHERE t.group_id = g.id),
                        g.created_ms)) AS activity
               FROM grp g WHERE (?3 IS NULL OR g.id = ?3))
         SELECT p.id, g.title, g.created_ms, p.activity,
                (SELECT COUNT(*) FROM thread t WHERE t.group_id = p.id AND t.parent_id IS NULL),
                (SELECT t.title FROM thread t WHERE t.group_id = p.id AND t.parent_id IS NULL
                  ORDER BY t.last_activity_ms DESC, t.id LIMIT 1)
           FROM (SELECT id, activity FROM act
                  WHERE (?1 IS NULL OR activity < ?1 OR (activity = ?1 AND id > ?2))
                  ORDER BY activity DESC, id LIMIT ?4) p
           JOIN grp g ON g.id = p.id ORDER BY p.activity DESC, p.id",
        &[&100_000i64, &"g050", &Option::<String>::None, &101i64],
    );
}

#[test]
fn the_feeds_use_their_partial_indexes_and_never_sort_a_group() {
    let db = Tmp::new("plans");
    let (mut s, _) = open_at(&db, 1_000);
    s.create_group(&g("g"), "g").expect("g");
    s.create_thread(&g("g"), &t("root"), "r").expect("root");
    s.create_child_thread(&g("g"), &t("root"), &t("kid"), "k")
        .expect("kid");
    for (scope, index) in [
        (roots("g"), "thread_roots_by_created"),
        (children("root"), "thread_children_by_created"),
    ] {
        for after in [false, true] {
            let plan = s
                .explain_card_page(&scope, after)
                .expect("plan")
                .join(" | ");
            assert!(plan.contains(index), "{scope:?} after={after}: {plan}");
            assert!(
                !plan.contains("TEMP B-TREE"),
                "{scope:?} after={after} sorts: {plan}"
            );
        }
        // After a cursor the keyset is a range of the index: the pages already read are skipped.
        let plan = s.explain_card_page(&scope, true).expect("plan").join(" | ");
        assert!(plan.contains("(created_ms,id)<(?,?)"), "{plan}");
    }
}
