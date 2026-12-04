//! Contract 10 at the daemon: `group.create`, `group.list` and the feeds of `thread.list` over
//! real SQLite. Fixed sentences are compared byte for byte.

use super::*;
use emza_protocol::{ErrorBody, is_rfc3339_utc};
use emza_transport::{Backend, GroupDto, ThreadFeedScope};

impl TestDb {
    fn feed_backend(&self) -> impl Backend {
        let config = ProviderConfig::new(
            "test",
            "mock",
            mock_binary().to_owned(),
            ["--scenario", "usage"].map(OsString::from).to_vec(),
        )
        .expect("allow the mock in the test channel");
        super::super::worker::test_backend(self.0.join("feed.sqlite"), config)
            .expect("open a daemon backend")
    }
}

/// A group made in the default project, as `group.create` without a project does.
fn make_group(backend: &impl Backend, title: &str) -> Result<GroupDto, ErrorBody> {
    backend.group_create(None, title).map(|made| made.group)
}

fn roots(group: &str) -> ThreadFeedScope<'_> {
    ThreadFeedScope::Roots { group_id: group }
}

fn children(parent: &str) -> ThreadFeedScope<'_> {
    ThreadFeedScope::Children {
        parent_id: parent,
        group_id: None,
    }
}

fn group_ids(page: &emza_transport::GroupListPage) -> Vec<String> {
    page.entries
        .iter()
        .map(|e| e.group.group_id.clone())
        .collect()
}

fn thread_ids(page: &emza_transport::ThreadListPage) -> Vec<String> {
    page.entries
        .iter()
        .map(|e| e.thread.thread_id.clone())
        .collect()
}

fn refused<T: std::fmt::Debug>(result: Result<T, ErrorBody>) -> (String, String, bool) {
    let e = result.expect_err("expected a refusal");
    (e.code, e.message, e.retryable)
}

#[test]
fn a_group_is_made_with_a_valid_id_and_its_title_in_nfc() {
    let db = TestDb::new();
    let backend = db.feed_backend();
    // "Việt" written as `e` + dot below + circumflex + ... (NFD): what a keyboard of another system
    // may send.
    let nfd = "Vie\u{323}\u{302}t Nam";
    let nfc = "Vi\u{1ec7}t Nam";
    assert_ne!(nfd, nfc);
    let group = make_group(&backend, nfd).expect("group");
    assert_eq!(group.title, nfc, "stored, measured and echoed in NFC");
    assert!(
        group.group_id.starts_with("g-") && group.group_id.len() == 34,
        "{}",
        group.group_id
    );
    assert!(is_rfc3339_utc(&group.created_at), "{}", group.created_at);
    assert_eq!(group.created_at, group.last_activity_at);
    assert_eq!(
        (group.thread_count, group.latest_thread_title.clone()),
        (0, None)
    );
    // The id is a valid id for everything else the daemon does with groups.
    backend
        .thread_create(&group.group_id, None, "một")
        .expect("a thread in the new group");
    let listed = backend.group_list(None, None, 10).expect("list");
    assert_eq!(listed.entries[0].group.title, nfc);
    assert_eq!(listed.entries[0].group.thread_count, 1);
    // Titles are not unique: the same title makes another group.
    let again = make_group(&backend, nfd).expect("again");
    assert_ne!(again.group_id, group.group_id);
}

#[test]
fn every_refused_title_is_one_sentence_and_the_limit_is_measured_after_nfc() {
    let db = TestDb::new();
    let backend = db.feed_backend();
    let max = emza_storage::MAX_TITLE_BYTES;
    let refusals = [
        refused(make_group(&backend, "")),
        refused(make_group(&backend, "  \t\n ")),
        refused(make_group(&backend, &"x".repeat(max + 1))),
        // 300 x "e" + combining acute: 900 bytes raw, 600 as NFC: over the limit either way
        refused(make_group(&backend, &"e\u{301}".repeat(300))),
    ];
    for r in &refusals {
        assert_eq!(r, &refusals[0]);
    }
    assert_eq!(
        refusals[0],
        (
            "invalid_request".to_owned(),
            "invalid group title".to_owned(),
            false
        )
    );
    // Exactly the limit is accepted; so is a title that is over it only until normalized
    // (200 x "e" + combining acute: 600 bytes raw, 400 as NFC).
    backend
        .group_create(None, &"x".repeat(max))
        .expect("exactly the limit");
    let composed = backend
        .group_create(None, &"e\u{301}".repeat(200))
        .expect("short enough once normalized");
    assert_eq!(composed.group.title, "\u{e9}".repeat(200));
    assert!(
        backend
            .group_list(None, None, 100)
            .expect("none created by refusals")
            .entries
            .len()
            == 2
    );
}

#[test]
fn groups_are_listed_by_activity_with_root_counts_and_pages_cover_each_once() {
    let db = TestDb::new();
    let backend = db.feed_backend();
    let mut made = Vec::new();
    for i in 0..9 {
        made.push(
            backend
                .group_create(None, &format!("Nhóm {i}"))
                .expect("group")
                .group
                .group_id,
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    // A thread in the oldest group lifts it to the top; a child counts for activity, not count.
    let root = backend.thread_create(&made[0], None, "Gốc").expect("root");
    backend
        .thread_create(&made[0], Some(&root.thread_id), "Con")
        .expect("child");
    let whole = backend.group_list(None, None, 100).expect("whole");
    let first = &whole.entries[0].group;
    assert_eq!(first.group_id, made[0]);
    assert_eq!(first.thread_count, 1, "roots only");
    assert_eq!(first.latest_thread_title.as_deref(), Some("Gốc"));
    assert!(first.last_activity_at > first.created_at, "{first:?}");
    assert_eq!(
        group_ids(&whole)[1..],
        made[1..].iter().rev().cloned().collect::<Vec<_>>()
    );
    for limit in [1, 2, 3, 4, 9, 10] {
        let mut seen = Vec::new();
        let mut before: Option<String> = None;
        for turn in 0..50 {
            let page = backend
                .group_list(None, before.as_deref(), limit)
                .expect("page");
            assert!(page.entries.len() <= limit && !page.entries.is_empty());
            seen.extend(group_ids(&page));
            before = page.entries.last().map(|e| e.next_before.clone());
            if !page.more {
                break;
            }
            assert!(turn < 49, "paging never ends");
        }
        assert_eq!(seen, group_ids(&whole), "limit {limit}");
    }
}

#[test]
fn every_bad_group_cursor_is_the_same_sentence() {
    let db = TestDb::new();
    let backend = db.feed_backend();
    let group = make_group(&backend, "a").expect("group");
    let thread = backend
        .thread_create(&group.group_id, None, "t")
        .expect("thread");
    let flat = backend
        .thread_list(None, None, 10)
        .expect("flat")
        .entries
        .remove(0)
        .next_before;
    let cases = [
        "garbage".to_owned(),
        String::new(),
        "5:".to_owned(),
        "5:g-ghost".to_owned(),
        "+5:g-x".to_owned(),
        format!("5:{}", thread.thread_id), // a thread id is not a group
        flat,                              // a cursor of the flat list
    ];
    let answers: Vec<_> = cases
        .iter()
        .map(|c| refused(backend.group_list(None, Some(c), 10)))
        .collect();
    for (a, case) in answers.iter().zip(&cases) {
        assert_eq!(a, &answers[0], "{case:?}");
    }
    assert_eq!(
        answers[0],
        (
            "invalid_request".to_owned(),
            "invalid cursor".to_owned(),
            false
        )
    );
}

#[test]
fn feeds_list_roots_and_children_newest_first_with_the_card_fields() {
    let db = TestDb::new();
    let backend = db.feed_backend();
    let group = make_group(&backend, "g").expect("group").group_id;
    let mut roots_made = Vec::new();
    for i in 0..4 {
        roots_made.push(
            backend
                .thread_create(&group, None, &format!("ngày {i}"))
                .expect("root"),
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    let parent = &roots_made[1];
    let mut kids = Vec::new();
    for i in 0..3 {
        kids.push(
            backend
                .thread_create(&group, Some(&parent.thread_id), &format!("con {i}"))
                .expect("kid"),
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    let run = backend.run_start(&kids[0].thread_id, "hỏi").expect("run");
    assert!(run.starts_with(&kids[0].thread_id));
    let feed = backend.thread_feed(roots(&group), None, 50).expect("roots");
    let want: Vec<String> = roots_made
        .iter()
        .rev()
        .map(|t| t.thread_id.clone())
        .collect();
    assert_eq!(
        thread_ids(&feed),
        want,
        "newest created first; children are not roots"
    );
    let card = feed
        .entries
        .iter()
        .find(|e| e.thread.thread_id == parent.thread_id)
        .expect("parent");
    assert_eq!(card.thread.child_count, Some(3));
    assert_eq!(
        card.thread.run_count,
        Some(0),
        "runs of the children are theirs"
    );
    assert_eq!(
        card.thread.created_at, parent.created_at,
        "the create ack and the feed agree"
    );
    assert!(
        card.thread.last_activity_at > card.thread.created_at,
        "a child moved it"
    );
    let sub = backend
        .thread_feed(children(&parent.thread_id), None, 50)
        .expect("children");
    let want: Vec<String> = kids.iter().rev().map(|t| t.thread_id.clone()).collect();
    assert_eq!(thread_ids(&sub), want);
    let ran = sub
        .entries
        .iter()
        .find(|e| e.thread.thread_id == kids[0].thread_id)
        .expect("kid");
    assert_eq!(ran.thread.run_count, Some(1));
    assert!(ran.thread.last_run_state.is_some());
    assert_eq!(
        ran.thread.parent_id.as_deref(),
        Some(parent.thread_id.as_str())
    );
    // Pages of any size concatenate to the whole feed.
    for limit in 1..=5 {
        let mut seen = Vec::new();
        let mut before: Option<String> = None;
        for turn in 0..50 {
            let page = backend
                .thread_feed(roots(&group), before.as_deref(), limit)
                .expect("page");
            seen.extend(thread_ids(&page));
            before = page.entries.last().map(|e| e.next_before.clone());
            if !page.more {
                break;
            }
            assert!(turn < 49, "paging never ends");
        }
        assert_eq!(seen, thread_ids(&feed), "limit {limit}");
    }
}

#[test]
fn every_wrong_scope_is_the_same_sentence_and_every_bad_feed_cursor_another() {
    let db = TestDb::new();
    let backend = db.feed_backend();
    let g1 = make_group(&backend, "g1").expect("g1").group_id;
    let g2 = make_group(&backend, "g2").expect("g2").group_id;
    let a = backend.thread_create(&g1, None, "a").expect("a");
    let kid = backend
        .thread_create(&g1, Some(&a.thread_id), "kid")
        .expect("kid");
    let other = backend.thread_create(&g2, None, "other").expect("other");
    let scoped_elsewhere = ThreadFeedScope::Children {
        parent_id: &a.thread_id,
        group_id: Some(&g2),
    };
    let answers = [
        refused(backend.thread_feed(roots("g-nope"), None, 10)),
        refused(backend.thread_feed(roots("bad id!"), None, 10)),
        refused(backend.thread_feed(children("t-ghost"), None, 10)),
        refused(backend.thread_feed(children("bad id!"), None, 10)),
        refused(backend.thread_feed(children(&kid.thread_id), None, 10)),
        refused(backend.thread_feed(scoped_elsewhere, None, 10)),
    ];
    for a in &answers {
        assert_eq!(a, &answers[0]);
    }
    assert_eq!(
        answers[0],
        (
            "invalid_request".to_owned(),
            "invalid list request".to_owned(),
            false
        )
    );
    let page = backend.thread_feed(roots(&g1), None, 10).expect("page");
    let own = page.entries[0].next_before.clone();
    let flat = backend
        .thread_list(None, None, 10)
        .expect("flat")
        .entries
        .remove(0)
        .next_before;
    let cursors = [
        "garbage".to_owned(),
        format!("1:{}", other.thread_id), // another group's thread
        format!("1:{}", kid.thread_id),   // a child in the roots feed
        format!("1:{}", a.thread_id),     // right thread, wrong creation time
        flat,
    ];
    let bad: Vec<_> = cursors
        .iter()
        .map(|c| refused(backend.thread_feed(roots(&g1), Some(c), 10)))
        .collect();
    for (b, c) in bad.iter().zip(&cursors) {
        assert_eq!(b, &bad[0], "{c:?}");
    }
    assert_eq!(
        bad[0],
        (
            "invalid_request".to_owned(),
            "invalid cursor".to_owned(),
            false
        )
    );
    // A feed cursor is not a cursor of the flat list either.
    assert_eq!(
        refused(backend.thread_list(None, Some(&own), 10)),
        (
            "invalid_request".to_owned(),
            "invalid cursor".to_owned(),
            false
        )
    );
    backend
        .thread_feed(roots(&g1), Some(&own), 10)
        .expect("its own cursor still works");
}

#[test]
fn a_thread_title_is_stored_in_nfc_and_measured_after_it_like_a_group_title() {
    let db = TestDb::new();
    let backend = db.feed_backend();
    let nfd = "Vie\u{323}\u{302}t";
    let made = backend.thread_create("g-nfc", None, nfd).expect("thread");
    assert_eq!(made.title, "Vi\u{1ec7}t", "the ack echoes what was stored");
    let child = backend
        .thread_create("g-nfc", Some(&made.thread_id), nfd)
        .expect("child");
    assert_eq!(child.title, "Vi\u{1ec7}t");
    let listed = backend.thread_feed(roots("g-nfc"), None, 10).expect("feed");
    assert_eq!(listed.entries[0].thread.title, "Vi\u{1ec7}t");
    // 200 x "e" + combining acute: 600 bytes raw, 400 as NFC: accepted. 300 x: 600 as NFC: refused.
    backend
        .thread_create("g-nfc", None, &"e\u{301}".repeat(200))
        .expect("short enough once normalized");
    let refused = refused(backend.thread_create("g-nfc", None, &"e\u{301}".repeat(300)));
    assert_eq!(
        refused,
        (
            "invalid_request".to_owned(),
            "invalid thread title".to_owned(),
            false
        )
    );
}
