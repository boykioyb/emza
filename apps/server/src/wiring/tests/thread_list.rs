//! Contract 9 at the daemon: `thread.list` over real SQLite pages instead of failing past 256
//! threads, keeps a parent before its child, and refuses every bad cursor with one answer.

use super::*;
use emza_protocol::ErrorBody;
use emza_transport::{Backend, ThreadListPage};
use std::collections::BTreeMap;

impl TestDb {
    fn list_backend(&self) -> impl Backend {
        let config = ProviderConfig::new("test", "mock", mock_binary().to_owned(), Vec::new())
            .expect("allow the mock in the test channel");
        super::super::worker::test_backend(self.0.join("list.sqlite"), config)
            .expect("open a daemon backend")
    }
}

fn pages(backend: &impl Backend, group: Option<&str>, limit: usize) -> Vec<ThreadListPage> {
    let mut out = Vec::new();
    let mut before: Option<String> = None;
    loop {
        let page = backend
            .thread_list(group, before.as_deref(), limit)
            .expect("a page, never an error");
        assert!(!page.entries.is_empty(), "a page always makes progress");
        before = page.entries.last().map(|e| e.next_before.clone());
        let more = page.more;
        out.push(page);
        if !more {
            return out;
        }
        assert!(out.len() <= 5_000, "paging never ends");
    }
}

fn ids(page: &ThreadListPage) -> Vec<String> {
    page.entries
        .iter()
        .map(|e| e.thread.thread_id.clone())
        .collect()
}

#[test]
fn more_than_256_threads_page_instead_of_failing() {
    let db = TestDb::new();
    let backend = db.list_backend();
    let mut created = Vec::new();
    for i in 0..300 {
        created.push(
            backend
                .thread_create("g-many", None, &format!("thread {i}"))
                .expect("create")
                .thread_id,
        );
    }
    // What used to be `invalid_request` ("select a group with fewer threads") is a first page of
    // 256 with a cursor, for the default limit and for no group at all.
    for group in [None, Some("g-many")] {
        let first = backend.thread_list(group, None, 256).expect("first page");
        assert_eq!(first.entries.len(), 256);
        assert!(first.more);
        let all: Vec<String> = pages(&backend, group, 256).iter().flat_map(ids).collect();
        assert_eq!(all.len(), 300);
        let mut sorted = all.clone();
        sorted.sort();
        sorted.dedup();
        let mut want = created.clone();
        want.sort();
        assert_eq!(sorted, want, "every thread exactly once");
    }
}

#[test]
fn pages_of_any_size_concatenate_to_the_same_order_with_parents_first() {
    let db = TestDb::new();
    let backend = db.list_backend();
    let mut roots = Vec::new();
    for i in 0..6 {
        roots.push(
            backend
                .thread_create("g-tree", None, &format!("day {i}"))
                .expect("root")
                .thread_id,
        );
    }
    for (i, root) in roots.iter().enumerate() {
        for k in 0..=(i % 3) {
            backend
                .thread_create("g-tree", Some(root), &format!("work {i}.{k}"))
                .expect("child");
        }
    }
    let whole: Vec<String> = pages(&backend, None, 256).iter().flat_map(ids).collect();
    assert_eq!(whole.len(), 6 + (1 + 2 + 3) * 2, "6 roots and 12 children");
    for limit in [1, 2, 3, 5, 7] {
        let paged = pages(&backend, None, limit);
        assert!(paged.iter().all(|p| p.entries.len() <= limit));
        let got: Vec<String> = paged.iter().flat_map(ids).collect();
        assert_eq!(got, whole, "limit {limit}");
        // A parent is always on the same page as its child or an earlier one, and listed first.
        let page_of: BTreeMap<String, usize> = paged
            .iter()
            .enumerate()
            .flat_map(|(n, p)| ids(p).into_iter().map(move |id| (id, n)))
            .collect();
        let at: BTreeMap<&String, usize> =
            whole.iter().enumerate().map(|(n, id)| (id, n)).collect();
        for entry in paged.iter().flat_map(|p| &p.entries) {
            if let Some(parent) = &entry.thread.parent_id {
                assert!(
                    page_of[parent] <= page_of[&entry.thread.thread_id],
                    "limit {limit}"
                );
                assert!(at[parent] < at[&entry.thread.thread_id], "limit {limit}");
            }
        }
    }
}

#[test]
fn every_bad_cursor_is_byte_identical() {
    let db = TestDb::new();
    let backend = db.list_backend();
    let a = backend.thread_create("g-a", None, "a").expect("a");
    let child = backend
        .thread_create("g-a", Some(&a.thread_id), "child")
        .expect("child");
    let other = backend.thread_create("g-b", None, "other").expect("other");
    let good = backend.thread_list(None, None, 256).expect("page");
    let cursor_of = |id: &str| {
        good.entries
            .iter()
            .find(|e| e.thread.thread_id == id)
            .expect("listed")
            .next_before
            .clone()
    };
    let (ms, _, _) = {
        let c = cursor_of(&a.thread_id);
        let mut parts = c.splitn(3, ':');
        (
            parts.next().expect("ms").to_owned(),
            parts.next().expect("kind").to_owned(),
            parts.next().expect("id").to_owned(),
        )
    };
    let attempts: Vec<(Option<&str>, String)> = vec![
        // not a cursor at all, and every near miss of the real shape
        (None, "garbage".to_owned()),
        (None, String::new()),
        (None, format!("{ms}:0")),
        (None, format!("{ms}:2:{}", a.thread_id)),
        (None, format!("x:0:{}", a.thread_id)),
        (None, format!("+{ms}:0:{}", a.thread_id)),
        (None, format!("{ms}:0:bad id!")),
        // well formed, but no such thread
        (None, format!("{ms}:0:t-ghost")),
        // a real thread of another group than the one listed
        (Some("g-a"), cursor_of(&other.thread_id)),
        // a real thread with the wrong kind (root claimed to be a child, child claimed a root)
        (None, format!("{ms}:1:{}", a.thread_id)),
        (None, format!("{ms}:0:{}", child.thread_id)),
    ];
    let errors: Vec<ErrorBody> = attempts
        .iter()
        .map(|(group, before)| {
            backend
                .thread_list(*group, Some(before), 256)
                .expect_err(&format!("{before:?} must be refused"))
        })
        .collect();
    for error in &errors {
        assert_eq!(error, &errors[0], "the answer must not say what was wrong");
    }
    assert_eq!(
        (
            errors[0].code.as_str(),
            errors[0].message.as_str(),
            errors[0].retryable
        ),
        ("invalid_request", "invalid cursor", false)
    );
    // And the right cursors still work: any group's cursor in the unscoped listing, the same
    // group's cursor in the scoped one.
    backend
        .thread_list(None, Some(&cursor_of(&other.thread_id)), 256)
        .expect("valid cursor");
    backend
        .thread_list(Some("g-a"), Some(&cursor_of(&a.thread_id)), 256)
        .expect("valid cursor in its own group");
}

#[test]
fn the_limit_is_honoured_and_floored_at_one() {
    let db = TestDb::new();
    let backend = db.list_backend();
    for i in 0..5 {
        backend
            .thread_create("g-limit", None, &format!("t{i}"))
            .expect("create");
    }
    assert_eq!(
        backend
            .thread_list(None, None, 2)
            .expect("page")
            .entries
            .len(),
        2
    );
    // Transport floors a request's limit at 1; the backend never returns an empty page that
    // claims more.
    let one = backend.thread_list(None, None, 0).expect("page");
    assert_eq!((one.entries.len(), one.more), (1, true));
    assert_eq!(
        backend
            .thread_list(None, None, 100_000)
            .expect("page")
            .entries
            .len(),
        5,
        "a huge limit is the whole list, capped by the daemon"
    );
}
