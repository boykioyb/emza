//! Contract 11 at the daemon: projects, and the groups of a project, over real SQLite. Fixed
//! sentences are compared byte for byte.

use super::*;
use emza_protocol::{ErrorBody, is_rfc3339_utc};
use emza_transport::{Backend, ProjectDto, ProjectListPage, ThreadFeedScope};

impl TestDb {
    fn project_backend(&self) -> impl Backend {
        let config = ProviderConfig::new("test", "mock", mock_binary().to_owned(), Vec::new())
            .expect("allow the mock in the test channel");
        super::super::worker::test_backend(self.0.join("projects.sqlite"), config)
            .expect("open a daemon backend")
    }
}

fn make_project(backend: &impl Backend, title: &str) -> Result<ProjectDto, ErrorBody> {
    backend.project_create(title)
}

fn project_ids(page: &ProjectListPage) -> Vec<String> {
    page.entries
        .iter()
        .map(|e| e.project.project_id.clone())
        .collect()
}

fn refused<T: std::fmt::Debug>(result: Result<T, ErrorBody>) -> (String, String, bool) {
    let e = result.expect_err("expected a refusal");
    (e.code, e.message, e.retryable)
}

fn default_id() -> &'static str {
    emza_storage::DEFAULT_PROJECT_ID
}

#[test]
fn a_new_daemon_has_the_default_project_and_it_is_the_one_groups_go_to_without_a_name() {
    let db = TestDb::new();
    let backend = db.project_backend();
    let page = backend.project_list(None, 10).expect("projects");
    assert_eq!(project_ids(&page), [default_id()]);
    let default = &page.entries[0].project;
    assert_eq!(default.title, emza_storage::DEFAULT_PROJECT_TITLE);
    assert_eq!(default.group_count, 0);
    assert!(
        is_rfc3339_utc(&default.created_at),
        "{}",
        default.created_at
    );
    // `group.create` and `thread.create` (which makes a group on the way) both land in it.
    let made = backend.group_create(None, "một").expect("group");
    assert_eq!(made.project_id.as_deref(), Some(default_id()));
    backend
        .thread_create("g-implicit", None, "t")
        .expect("thread");
    let groups = backend.group_list(None, None, 10).expect("groups");
    assert_eq!(groups.project_id.as_deref(), Some(default_id()));
    assert_eq!(groups.entries.len(), 2);
    assert_eq!(
        backend.project_list(None, 10).expect("projects").entries[0]
            .project
            .group_count,
        2
    );
}

#[test]
fn a_project_is_made_with_a_valid_id_and_its_title_in_nfc() {
    let db = TestDb::new();
    let backend = db.project_backend();
    let nfd = "Vie\u{323}\u{302}t Nam";
    let nfc = "Vi\u{1ec7}t Nam";
    let project = make_project(&backend, nfd).expect("project");
    assert_eq!(project.title, nfc, "stored, measured and echoed in NFC");
    assert!(
        project.project_id.starts_with("p-") && project.project_id.len() == 34,
        "{}",
        project.project_id
    );
    assert_eq!(project.group_count, 0);
    assert_eq!(project.created_at, project.last_activity_at);
    // The id works for everything else the daemon does with projects.
    let made = backend
        .group_create(Some(&project.project_id), "nhóm")
        .expect("group in it");
    assert_eq!(
        made.project_id.as_deref(),
        Some(project.project_id.as_str())
    );
    // Titles are not unique.
    assert_ne!(
        make_project(&backend, nfd).expect("again").project_id,
        project.project_id
    );
}

#[test]
fn every_refused_project_title_is_one_sentence_and_the_limit_is_measured_after_nfc() {
    let db = TestDb::new();
    let backend = db.project_backend();
    let max = emza_storage::MAX_TITLE_BYTES;
    let refusals = [
        refused(make_project(&backend, "")),
        refused(make_project(&backend, "  \t\n ")),
        refused(make_project(&backend, &"x".repeat(max + 1))),
        refused(make_project(&backend, &"e\u{301}".repeat(300))),
    ];
    for r in &refusals {
        assert_eq!(r, &refusals[0]);
    }
    assert_eq!(
        refusals[0],
        (
            "invalid_request".to_owned(),
            "invalid project title".to_owned(),
            false
        )
    );
    make_project(&backend, &"x".repeat(max)).expect("exactly the limit");
    let composed = make_project(&backend, &"e\u{301}".repeat(200)).expect("short once normalized");
    assert_eq!(composed.title, "\u{e9}".repeat(200));
    // The refusals made nothing: the default project and these two.
    assert_eq!(
        backend.project_list(None, 10).expect("list").entries.len(),
        3
    );
}

#[test]
fn groups_are_per_project_and_a_projects_activity_follows_its_threads() {
    let db = TestDb::new();
    let backend = db.project_backend();
    let a = make_project(&backend, "A").expect("a").project_id;
    std::thread::sleep(Duration::from_millis(3));
    let b = make_project(&backend, "B").expect("b").project_id;
    let ga = backend
        .group_create(Some(&a), "của A")
        .expect("ga")
        .group
        .group_id;
    // The order below is by activity in whole milliseconds, then by a random id: B must be a
    // millisecond later than A for "B leads" to be a fact and not a coin toss (it was one).
    std::thread::sleep(Duration::from_millis(3));
    let gb = backend
        .group_create(Some(&b), "của B")
        .expect("gb")
        .group
        .group_id;
    let in_a = backend.group_list(Some(&a), None, 10).expect("a groups");
    assert_eq!(in_a.project_id.as_deref(), Some(a.as_str()));
    assert_eq!(in_a.entries.len(), 1);
    assert_eq!(in_a.entries[0].group.group_id, ga);
    assert_eq!(
        backend.group_list(Some(&b), None, 10).expect("b").entries[0]
            .group
            .group_id,
        gb
    );
    assert!(
        backend
            .group_list(None, None, 10)
            .expect("default")
            .entries
            .is_empty()
    );
    // gb was made last, so B leads; a thread in A's group lifts A above it.
    let order =
        |backend: &dyn Backend| project_ids(&backend.project_list(None, 10).expect("projects"));
    assert_eq!(order(&backend)[..2], [b.clone(), a.clone()]);
    std::thread::sleep(Duration::from_millis(3));
    backend
        .thread_create(&ga, None, "gốc")
        .expect("thread in A");
    assert_eq!(
        order(&backend)[..2],
        [a.clone(), b.clone()],
        "A moved above B"
    );
    let listed = backend.project_list(None, 10).expect("projects");
    assert_eq!(listed.entries[0].project.group_count, 1);
    assert!(listed.entries[0].project.last_activity_at > listed.entries[0].project.created_at);
    // The feed of A's group works as ever.
    let feed = backend
        .thread_feed(ThreadFeedScope::Roots { group_id: &ga }, None, 10)
        .expect("feed");
    assert_eq!(feed.entries.len(), 1);
}

#[test]
fn project_pages_of_any_size_concatenate_to_the_whole_list() {
    let db = TestDb::new();
    let backend = db.project_backend();
    for i in 0..8 {
        make_project(&backend, &format!("Dự án {i}")).expect("project");
        std::thread::sleep(Duration::from_millis(2));
    }
    let whole = project_ids(&backend.project_list(None, 100).expect("whole"));
    assert_eq!(whole.len(), 9);
    for limit in [1, 2, 3, 4, 8, 9, 10] {
        let mut seen = Vec::new();
        let mut before: Option<String> = None;
        for turn in 0..50 {
            let page = backend
                .project_list(before.as_deref(), limit)
                .expect("page");
            assert!(page.entries.len() <= limit && !page.entries.is_empty());
            seen.extend(project_ids(&page));
            before = page.entries.last().map(|e| e.next_before.clone());
            if !page.more {
                break;
            }
            assert!(turn < 49, "paging never ends");
        }
        assert_eq!(seen, whole, "limit {limit}");
    }
}

#[test]
fn a_project_that_is_not_one_is_one_sentence_per_call_and_every_bad_cursor_is_one_sentence() {
    let db = TestDb::new();
    let backend = db.project_backend();
    let a = make_project(&backend, "A").expect("a").project_id;
    let other = make_project(&backend, "B").expect("b").project_id;
    backend.group_create(Some(&a), "ga").expect("ga");
    backend.group_create(Some(&other), "gb").expect("gb");
    let list = [
        refused(backend.group_list(Some("p-ghost"), None, 10)),
        refused(backend.group_list(Some("bad id!"), None, 10)),
        refused(backend.group_list(Some(""), None, 10)),
    ];
    for l in &list {
        assert_eq!(l, &list[0]);
    }
    assert_eq!(
        list[0],
        (
            "invalid_request".to_owned(),
            "invalid list request".to_owned(),
            false
        )
    );
    let create = [
        refused(backend.group_create(Some("p-ghost"), "x")),
        refused(backend.group_create(Some("bad id!"), "x")),
    ];
    for c in &create {
        assert_eq!(c, &create[0]);
    }
    assert_eq!(
        create[0],
        (
            "invalid_request".to_owned(),
            "invalid project".to_owned(),
            false
        )
    );
    // Nothing was made by the refused creates.
    assert_eq!(
        backend
            .group_list(Some(&a), None, 10)
            .expect("a")
            .entries
            .len(),
        1
    );
    // Bad cursors: of every shape, for the project list and for a project's group list.
    let group_cursor = backend.group_list(Some(&a), None, 10).expect("a").entries[0]
        .next_before
        .clone();
    let project_cursor = backend.project_list(None, 10).expect("p").entries[0]
        .next_before
        .clone();
    let bad_project: Vec<_> = [
        "garbage",
        "",
        "5:",
        "5:p-ghost",
        "+5:p-x",
        group_cursor.as_str(),
    ]
    .into_iter()
    .map(|c| refused(backend.project_list(Some(c), 10)))
    .collect();
    for b in &bad_project {
        assert_eq!(b, &bad_project[0]);
    }
    assert_eq!(
        bad_project[0],
        (
            "invalid_request".to_owned(),
            "invalid cursor".to_owned(),
            false
        )
    );
    // A group cursor taken in A is no cursor in B, nor is a project's.
    let bad_group = [
        refused(backend.group_list(Some(&other), Some(&group_cursor), 10)),
        refused(backend.group_list(Some(&a), Some(&project_cursor), 10)),
        refused(backend.group_list(Some(&a), Some("garbage"), 10)),
    ];
    for b in &bad_group {
        assert_eq!(b, &bad_project[0]);
    }
    backend
        .group_list(Some(&a), Some(&group_cursor), 10)
        .expect("its own cursor works");
}

#[test]
fn renaming_the_default_project_stores_nfc_and_moves_nothing() {
    let db = TestDb::new();
    let backend = db.project_backend();
    backend.group_create(None, "một").expect("group");
    std::thread::sleep(Duration::from_millis(3));
    let other = make_project(&backend, "B").expect("b").project_id;
    let before = backend.project_list(None, 10).expect("before");
    assert_eq!(project_ids(&before), [other.as_str(), default_id()]);
    let nfd = "Vie\u{323}\u{302}t Nam";
    let renamed = backend.project_rename(default_id(), nfd).expect("rename");
    assert_eq!(renamed.project_id, default_id());
    assert_eq!(renamed.title, "Vi\u{1ec7}t Nam", "stored and echoed in NFC");
    let was = &before.entries[1].project;
    assert_eq!(
        (
            &renamed.created_at,
            &renamed.last_activity_at,
            renamed.group_count
        ),
        (&was.created_at, &was.last_activity_at, was.group_count),
        "a rename is not activity"
    );
    let after = backend.project_list(None, 10).expect("after");
    assert_eq!(project_ids(&after), project_ids(&before), "same order");
    assert_eq!(after.entries[1].project, renamed);
    // Its groups did not move.
    assert_eq!(
        backend
            .group_list(None, None, 10)
            .expect("groups")
            .entries
            .len(),
        1
    );
    // Another project, then back to the default title: a rename is plain data.
    let b = backend.project_rename(&other, "B2").expect("rename b");
    assert_eq!(b.title, "B2");
    let back = backend
        .project_rename(default_id(), emza_storage::DEFAULT_PROJECT_TITLE)
        .expect("back");
    assert_eq!(back.title, emza_storage::DEFAULT_PROJECT_TITLE);
}

#[test]
fn every_refused_rename_is_one_of_two_sentences_project_first_and_changes_nothing() {
    let db = TestDb::new();
    let backend = db.project_backend();
    let max = emza_storage::MAX_TITLE_BYTES;
    let target = make_project(&backend, "đích").expect("target").project_id;
    let title = |r| ("invalid_request".to_owned(), r, false);
    // Unknown, malformed or empty ids: "invalid project", with a good title and with a bad one.
    let long = "x".repeat(max + 1);
    let project_refusals = [
        refused(backend.project_rename("p-ghost", "ok")),
        refused(backend.project_rename("p-ghost", "  ")),
        refused(backend.project_rename("p-ghost", &long)),
        refused(backend.project_rename("bad id!", "ok")),
        refused(backend.project_rename("", "ok")),
        refused(backend.project_rename("g-not-a-project", "ok")),
    ];
    for r in &project_refusals {
        assert_eq!(r, &title("invalid project".to_owned()));
    }
    // A project that exists with a title that is wrong: one title sentence for every reason,
    // measured after NFC like project.create.
    let title_refusals = [
        refused(backend.project_rename(&target, "")),
        refused(backend.project_rename(&target, "  \t\n ")),
        refused(backend.project_rename(&target, &long)),
        refused(backend.project_rename(&target, &"e\u{301}".repeat(300))),
    ];
    for r in &title_refusals {
        assert_eq!(r, &title("invalid project title".to_owned()));
    }
    // Nothing changed: the same two projects with their old titles.
    let page = backend.project_list(None, 10).expect("list");
    let titles: Vec<&str> = page
        .entries
        .iter()
        .map(|e| e.project.title.as_str())
        .collect();
    assert_eq!(titles, ["đích", emza_storage::DEFAULT_PROJECT_TITLE]);
    // Exactly the limit, and short once normalized, are accepted.
    backend
        .project_rename(&target, &"x".repeat(max))
        .expect("exactly the limit");
    let composed = backend
        .project_rename(&target, &"e\u{301}".repeat(200))
        .expect("short once normalized");
    assert_eq!(composed.title, "\u{e9}".repeat(200));
}
