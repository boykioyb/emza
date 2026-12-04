//! The workspace state without a screen: how pages become cards, how a thread made here lands, the
//! way back, and the tickets that tell an answer which dialog or composer it belongs to.

use emza_protocol::{GroupSummary, ProjectSummary, RunStatus, ThreadSummary};

use super::state::{Dialog, Page, Request, Route, Step, Workspace};

fn group(id: &str, at: &str) -> GroupSummary {
    GroupSummary {
        group_id: id.to_owned(),
        title: format!("Group {id}"),
        created_at: "2026-11-01T08:00:00Z".to_owned(),
        last_activity_at: at.to_owned(),
        thread_count: 0,
        latest_thread_title: None,
    }
}

fn thread(id: &str, group: &str, parent: Option<&str>, at: &str) -> ThreadSummary {
    ThreadSummary {
        thread_id: id.to_owned(),
        group_id: group.to_owned(),
        title: format!("Thread {id}"),
        parent_id: parent.map(str::to_owned),
        created_at: Some(at.to_owned()),
        last_activity_at: Some(at.to_owned()),
        run_count: Some(0),
        child_count: Some(0),
        last_run_state: None,
    }
}

fn ids(ws: &Workspace, group: &str) -> Vec<String> {
    ws.feed(group).map(|f| f.cards.clone()).unwrap_or_default()
}

fn ws() -> Workspace {
    let mut ws = Workspace::default();
    ws.now = || "2026-12-02T10:00:00Z".parse().expect("an instant");
    ws.today = || "02-12-2026".to_owned();
    ws.set_groups(&[
        group("g1", "2026-12-01T09:00:00Z"),
        group("g2", "2026-11-30T09:00:00Z"),
    ]);
    ws
}

// ── projects (Lô 14.2) ─────────────────────────────────────────────────────────────────────────

fn project(id: &str, groups: u64) -> ProjectSummary {
    ProjectSummary {
        project_id: id.to_owned(),
        title: format!("Project {id}"),
        created_at: "2026-11-01T08:00:00Z".to_owned(),
        last_activity_at: "2026-12-01T08:00:00Z".to_owned(),
        group_count: groups,
    }
}

#[test]
fn the_project_on_screen_is_the_saved_one_while_listed_else_the_first_and_a_relist_keeps_it() {
    let list = [project("a", 1), project("b", 0)];
    let mut ws = Workspace::default();
    ws.set_projects(&list, Some("b"));
    assert_eq!(ws.project.as_deref(), Some("b"), "the one the user had");
    assert!(
        ws.project_switched,
        "the groups of the chosen project are to be listed"
    );
    assert!(ws.has_projects());
    assert_eq!(ws.project_title(), Some("Project b"));

    let mut ws = Workspace::default();
    ws.set_projects(&list, Some("gone"));
    assert_eq!(
        ws.project.as_deref(),
        Some("a"),
        "not listed any more: the most recent"
    );

    // Listed again with the user on `b` and `a` first: `b` stays (nobody asked to move).
    let mut ws = Workspace::default();
    ws.set_projects(&list, None);
    assert!(ws.select_project("b"));
    ws.project_switched = false;
    ws.set_projects(&list, Some("a"));
    assert_eq!(ws.project.as_deref(), Some("b"));
    assert!(
        !ws.project_switched,
        "no relist of the groups: nothing changed"
    );
    // The project on screen was removed: another takes its place and its groups are listed.
    ws.set_projects(&[project("a", 1)], None);
    assert_eq!(ws.project.as_deref(), Some("a"));
    assert!(ws.project_switched);
}

/// A re-list that no longer has the project on screen (the daemon was reset) moves the user off it
/// like a pick would: its groups and its feed are not left on screen under the new project's name.
#[test]
fn a_relist_without_the_project_on_screen_clears_the_screen_like_a_switch() {
    let mut ws = Workspace::default();
    ws.set_projects(&[project("a", 1), project("b", 0)], None);
    ws.set_groups(&[group("g1", "2026-12-01T09:00:00Z")]);
    ws.open_group("g1");
    ws.project_switched = false;
    ws.set_projects(&[project("b", 0)], None);
    assert_eq!(ws.project.as_deref(), Some("b"));
    assert!(ws.groups.is_empty(), "a's groups are not b's");
    assert_eq!(ws.route, None, "a's feed is not on screen");
    assert!(ws.back.is_empty());
    assert!(ws.project_switched);
    // And a daemon without projects drops them all: the plain sidebar, its groups to be listed.
    assert!(ws.forget_projects());
    assert!(!ws.has_projects());
    assert_eq!(ws.project, None);
    assert!(ws.project_switched);
}

#[test]
fn the_group_count_of_the_menu_is_what_was_listed() {
    let mut ws = Workspace::default();
    ws.set_projects(&[project("a", 9)], None);
    ws.set_groups(&[
        group("g1", "2026-12-01T09:00:00Z"),
        group("g2", "2026-12-01T08:00:00Z"),
    ]);
    assert_eq!(ws.projects[0].group_count, 2);
}

#[test]
fn a_rename_dialog_needs_a_project_on_screen_and_a_rename_changes_the_title_only() {
    let mut ws = Workspace::default();
    assert!(!ws.begin_rename_project(), "no project, no dialog");
    ws.set_projects(&[project("a", 3)], None);
    assert!(ws.begin_rename_project());
    assert_eq!(
        ws.dialog,
        Some(Dialog::RenameProject {
            project: "a".to_owned()
        })
    );
    assert_eq!(
        ws.title_edit.text, "Project a",
        "the current name, to be replaced"
    );
    let before = ws.projects[0].clone();
    ws.project_renamed(&ProjectSummary {
        title: "  Tên mới".to_owned(),
        last_activity_at: "2030-01-01T00:00:00Z".to_owned(),
        group_count: 99,
        ..project("a", 3)
    });
    assert_eq!(ws.projects[0].title, "Tên mới");
    assert_eq!(
        ws.projects[0].last_activity_at, before.last_activity_at,
        "not activity"
    );
    assert_eq!(ws.projects[0].group_count, before.group_count);
}

#[test]
fn no_projects_is_no_switcher() {
    let mut ws = Workspace::default();
    assert!(!ws.has_projects(), "nothing listed yet");
    ws.set_projects(&[], None);
    assert!(!ws.has_projects(), "none listed");
    assert_eq!(ws.project, None);
}

#[test]
fn leaving_a_project_keeps_its_groups_and_the_screen_is_the_new_ones() {
    let mut ws = Workspace::default();
    ws.set_projects(&[project("a", 2), project("b", 0)], None);
    ws.set_groups(&[
        group("g1", "2026-12-01T09:00:00Z"),
        group("g2", "2026-11-30T09:00:00Z"),
    ]);
    ws.open_group("g2");
    assert!(ws.select_project("b"));
    assert!(ws.groups.is_empty(), "b's sidebar has none of a's groups");
    assert_eq!(ws.route, None, "the screen is the empty one");
    assert!(ws.back.is_empty());
    assert!(ws.project_switched);
    assert_eq!(ws.groups_load, super::state::Load::Idle, "to be listed");
    // Picking the project on screen, or one that is not listed, moves nothing.
    ws.project_switched = false;
    assert!(!ws.select_project("b"));
    assert!(!ws.select_project("nope"));
    assert!(!ws.project_switched);
    // Back: a's groups are there at once, the first opens.
    assert!(ws.select_project("a"));
    assert_eq!(
        ws.groups.iter().map(|g| g.id.as_str()).collect::<Vec<_>>(),
        ["g1", "g2"]
    );
    assert_eq!(ws.open_group_id(), Some("g1"));
}

#[test]
fn a_group_made_counts_in_the_project_on_screen_only_once() {
    let mut ws = Workspace::default();
    ws.set_projects(&[project("a", 1), project("b", 0)], None);
    let made = group("g9", "2026-12-02T09:00:00Z");
    ws.add_group(&made);
    ws.add_group(&made);
    let count = |ws: &Workspace, id: &str| {
        ws.projects
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.group_count)
    };
    assert_eq!(count(&ws, "a"), Some(2), "once, not per answer");
    assert_eq!(count(&ws, "b"), Some(0));
}

#[test]
fn a_project_dialog_asks_for_a_project_and_a_blank_name_asks_for_nothing() {
    let mut ws = Workspace::default();
    assert!(ws.begin_project());
    assert_eq!(ws.dialog, Some(Dialog::NewProject));
    assert!(!ws.submit_dialog(), "no name, no request");
    assert!(ws.title_error);
    ws.title_edit = rune::TextEdit::new("  Dự án mới  ");
    assert!(ws.submit_dialog());
    match ws.take_request() {
        Some(Request::Project { title, .. }) => assert_eq!(title, "Dự án mới", "trimmed, NFC"),
        other => panic!("{other:?}"),
    }
}

// ── pages become cards ─────────────────────────────────────────────────────────────────────────

#[test]
fn a_page_listed_newest_first_becomes_cards_oldest_first() {
    let mut ws = ws();
    let page = [
        thread("c", "g1", None, "2026-12-01T10:00:00Z"),
        thread("b", "g1", None, "2026-12-01T09:00:00Z"),
        thread("a", "g1", None, "2026-12-01T08:00:00Z"),
    ];
    ws.apply_roots("g1", &page, Some("cur".into()), Page::Newest);
    assert_eq!(ids(&ws, "g1"), ["a", "b", "c"]);
    assert_eq!(
        ws.feed("g1").and_then(|f| f.next_before.clone()).as_deref(),
        Some("cur")
    );
}

#[test]
fn an_older_page_goes_in_front_and_moves_the_cursor_on_not_at_all() {
    let mut ws = ws();
    ws.apply_roots(
        "g1",
        &[
            thread("d", "g1", None, "2026-12-01T12:00:00Z"),
            thread("c", "g1", None, "2026-12-01T11:00:00Z"),
        ],
        Some("c1".into()),
        Page::Newest,
    );
    let cursor = ws.feed("g1").and_then(|f| f.cursor.clone());
    let epoch = ws.feed("g1").map_or(0, |f| f.rows_epoch);
    ws.apply_roots(
        "g1",
        &[
            thread("b", "g1", None, "2026-12-01T10:00:00Z"),
            thread("a", "g1", None, "2026-12-01T09:00:00Z"),
        ],
        None,
        Page::Older,
    );
    assert_eq!(ids(&ws, "g1"), ["a", "b", "c", "d"]);
    assert_eq!(
        ws.feed("g1").and_then(|f| f.cursor.clone()),
        cursor,
        "the cursor stays on its card"
    );
    assert!(
        ws.feed("g1").map_or(0, |f| f.rows_epoch) > epoch,
        "rows were inserted in front"
    );
    assert_eq!(
        ws.feed("g1").map(|f| f.next_before.clone()),
        Some(None),
        "no page older than this"
    );
    assert!(
        ws.feed("g1")
            .is_some_and(|f| !f.loading_older && !f.older_wanted)
    );
}

#[test]
fn listing_again_updates_the_cards_it_knows_and_appends_only_new_ones_at_the_end() {
    let mut ws = ws();
    ws.apply_roots(
        "g1",
        &[
            thread("b", "g1", None, "2026-12-01T10:00:00Z"),
            thread("a", "g1", None, "2026-12-01T09:00:00Z"),
        ],
        Some("older".into()),
        Page::Newest,
    );
    let mut changed = thread("a", "g1", None, "2026-12-01T09:00:00Z");
    changed.run_count = Some(3);
    changed.last_run_state = Some(RunStatus::Streaming);
    ws.apply_roots(
        "g1",
        &[
            thread("z", "g1", None, "2026-12-02T09:00:00Z"),
            thread("b", "g1", None, "2026-12-01T10:00:00Z"),
            changed,
        ],
        None,
        Page::Newest,
    );
    assert_eq!(
        ids(&ws, "g1"),
        ["a", "b", "z"],
        "known ones keep their place; the new one is last"
    );
    assert_eq!(ws.card("a").and_then(|c| c.run_count), Some(3));
    assert!(ws.card("a").is_some_and(|c| c.answering()));
    assert_eq!(
        ws.feed("g1").and_then(|f| f.next_before.clone()).as_deref(),
        Some("older"),
        "a refresh does not forget the way to older pages"
    );
}

#[test]
fn a_card_with_a_field_the_daemon_did_not_tell_keeps_what_it_knew() {
    let mut ws = ws();
    ws.apply_roots(
        "g1",
        &[thread("a", "g1", None, "2026-12-01T09:00:00Z")],
        None,
        Page::Newest,
    );
    let mut bare = thread("a", "g1", None, "2026-12-01T09:00:00Z");
    bare.run_count = None;
    bare.child_count = None;
    bare.created_at = None;
    ws.apply_roots("g1", &[bare], None, Page::Newest);
    let card = ws.card("a").expect("card");
    assert_eq!(
        card.run_count,
        Some(0),
        "not told is not zero, and not forgotten"
    );
    assert_eq!(card.created_at.as_deref(), Some("2026-12-01T09:00:00Z"));
}

#[test]
fn child_pages_go_older_and_older_in_front_and_finish_when_there_is_no_cursor() {
    let mut ws = ws();
    ws.apply_children(
        "p",
        &[
            thread("c3", "g1", Some("p"), "2026-12-01T12:00:00Z"),
            thread("c2", "g1", Some("p"), "2026-12-01T11:00:00Z"),
        ],
        Some("k".into()),
        Page::Newest,
    );
    ws.apply_children(
        "p",
        &[thread("c1", "g1", Some("p"), "2026-12-01T10:00:00Z")],
        None,
        Page::Older,
    );
    let list = ws.children_of("p").expect("children");
    assert_eq!(list.ids, ["c1", "c2", "c3"]);
    assert!(list.epoch >= 1, "the older page went in front");
    assert!(list.next_before.is_none());
}

#[test]
fn a_refreshed_newest_page_of_children_puts_the_new_ones_last_and_keeps_the_rest() {
    let mut ws = ws();
    let c = |id: &str, at: &str| thread(id, "g1", Some("p"), at);
    ws.apply_children(
        "p",
        &[
            c("c2", "2026-12-01T11:00:00Z"),
            c("c1", "2026-12-01T10:00:00Z"),
        ],
        None,
        Page::Newest,
    );
    // The link was down; another client made c3 meanwhile. The newest page is asked again.
    let mut renamed = c("c1", "2026-12-01T10:00:00Z");
    renamed.run_count = Some(2);
    ws.apply_children(
        "p",
        &[
            c("c3", "2026-12-02T09:00:00Z"),
            c("c2", "2026-12-01T11:00:00Z"),
            renamed,
        ],
        None,
        Page::Newest,
    );
    let list = ws.children_of("p").expect("children");
    assert_eq!(
        list.ids,
        ["c1", "c2", "c3"],
        "the newest child is last, as the rows expect"
    );
    assert_eq!(
        ws.card("c1").and_then(|c| c.run_count),
        Some(2),
        "known ones are updated"
    );
}

// ── a thread made here ─────────────────────────────────────────────────────────────────────────

#[test]
fn a_root_thread_made_here_is_the_newest_card_and_moves_its_group_up() {
    let mut ws = ws();
    ws.apply_roots(
        "g2",
        &[thread("old", "g2", None, "2026-11-30T08:00:00Z")],
        None,
        Page::Newest,
    );
    ws.add_created(&thread("new", "g2", None, "2026-12-02T09:00:00Z"));
    assert_eq!(ids(&ws, "g2"), ["old", "new"]);
    assert_eq!(
        ws.groups.first().map(|g| g.id.as_str()),
        Some("g2"),
        "its group goes first"
    );
    assert_eq!(ws.group("g2").map(|g| g.thread_count), Some(1));
    assert_eq!(
        ws.group("g2").and_then(|g| g.preview.clone()).as_deref(),
        Some("Thread new")
    );
    // Told twice (a late answer after a refresh): once.
    ws.add_created(&thread("new", "g2", None, "2026-12-02T09:00:00Z"));
    assert_eq!(ids(&ws, "g2"), ["old", "new"]);
    assert_eq!(ws.group("g2").map(|g| g.thread_count), Some(1));
}

#[test]
fn a_child_made_here_goes_to_the_end_of_its_parents_children_and_counts() {
    let mut ws = ws();
    ws.apply_roots(
        "g1",
        &[thread("p", "g1", None, "2026-12-01T09:00:00Z")],
        None,
        Page::Newest,
    );
    ws.add_created(&thread("k1", "g1", Some("p"), "2026-12-02T09:00:00Z"));
    ws.add_created(&thread("k2", "g1", Some("p"), "2026-12-02T09:30:00Z"));
    assert_eq!(
        ws.children_of("p").map(|c| c.ids.clone()),
        Some(vec!["k1".into(), "k2".into()])
    );
    assert_eq!(ws.card("p").and_then(|c| c.child_count), Some(2));
    assert_eq!(ids(&ws, "g1"), ["p"], "a child is not a card of the feed");
    assert_eq!(
        ws.group("g1").map(|g| g.thread_count),
        Some(0),
        "nor counted as a thread of the group"
    );
}

#[test]
fn a_run_started_counts_a_reply_and_shows_answering_until_its_state_says_otherwise() {
    let mut ws = ws();
    ws.apply_roots(
        "g1",
        &[thread("t", "g1", None, "2026-12-01T09:00:00Z")],
        None,
        Page::Newest,
    );
    ws.note_run_started("t", "2026-12-02T09:00:00Z");
    assert_eq!(ws.card("t").and_then(|c| c.run_count), Some(1));
    assert!(ws.card("t").is_some_and(|c| c.answering()));
    ws.note_run_state("t", RunStatus::Completed);
    assert!(ws.card("t").is_some_and(|c| !c.answering()));
}

// ── groups, news, seen ─────────────────────────────────────────────────────────────────────────

#[test]
fn news_in_a_group_not_open_is_unread_until_it_is_opened() {
    let mut ws = ws();
    ws.open_group("g1");
    assert!(ws.group("g2").is_some_and(|g| !g.unread()));
    ws.touch_group("g2", "2026-12-02T09:00:00Z", Some("Mới"));
    assert!(
        ws.group("g2").is_some_and(|g| g.unread()),
        "something happened where the user is not"
    );
    assert_eq!(
        ws.groups.first().map(|g| g.id.as_str()),
        Some("g2"),
        "and it goes first"
    );
    ws.open_group("g2");
    assert!(
        ws.group("g2").is_some_and(|g| !g.unread()),
        "seen once opened"
    );
    ws.touch_group("g2", "2026-12-02T10:00:00Z", Some("Nữa"));
    assert!(
        ws.group("g2").is_some_and(|g| !g.unread()),
        "what happens where the user looks is seen"
    );
}

#[test]
fn a_new_list_keeps_what_the_user_has_seen() {
    let mut ws = ws();
    ws.touch_group("g2", "2026-12-02T09:00:00Z", None);
    assert!(ws.group("g2").is_some_and(|g| g.unread()));
    ws.set_groups(&[
        group("g2", "2026-12-02T09:00:00Z"),
        group("g1", "2026-12-01T09:00:00Z"),
    ]);
    assert!(
        ws.group("g2").is_some_and(|g| g.unread()),
        "a re-list does not forget it"
    );
    assert!(
        ws.group("g1").is_some_and(|g| !g.unread()),
        "and does not light every group"
    );
}

// ── the keyboard on the feed ───────────────────────────────────────────────────────────────────

#[test]
fn the_cursor_steps_stay_within_the_cards() {
    let mut ws = ws();
    let page: Vec<_> = (1..=30)
        .rev()
        .map(|n| {
            thread(
                &format!("t{n:02}"),
                "g1",
                None,
                &format!("2026-12-01T10:{n:02}:00Z"),
            )
        })
        .collect();
    ws.apply_roots("g1", &page, None, Page::Newest);
    assert_eq!(
        ws.feed("g1").and_then(|f| f.cursor.clone()).as_deref(),
        Some("t30"),
        "starts on the newest"
    );
    assert_eq!(
        ws.step_cursor("g1", Step::Down).as_deref(),
        Some("t30"),
        "stops at the end"
    );
    assert_eq!(ws.step_cursor("g1", Step::Up).as_deref(), Some("t29"));
    assert_eq!(ws.step_cursor("g1", Step::First).as_deref(), Some("t01"));
    assert_eq!(
        ws.step_cursor("g1", Step::Up).as_deref(),
        Some("t01"),
        "stops at the top"
    );
    assert!(
        ws.step_cursor("g1", Step::PageDown)
            .is_some_and(|id| id.as_str() > "t01")
    );
    assert_eq!(ws.step_cursor("g1", Step::Last).as_deref(), Some("t30"));
    assert_eq!(ws.step_cursor("nope", Step::Down), None);
}

// ── the way back ───────────────────────────────────────────────────────────────────────────────

#[test]
fn opening_pushes_where_the_user_was_and_back_pops_it() {
    let mut ws = ws();
    ws.apply_roots(
        "g1",
        &[thread("p", "g1", None, "2026-12-01T09:00:00Z")],
        None,
        Page::Newest,
    );
    ws.apply_children(
        "p",
        &[thread("k", "g1", Some("p"), "2026-12-01T10:00:00Z")],
        None,
        Page::Newest,
    );
    ws.open_group("g1");
    assert!(ws.back.is_empty());
    ws.open_thread("p");
    ws.open_thread("k");
    assert_eq!(ws.back.len(), 2);
    assert_eq!(
        ws.open_group_id(),
        Some("g1"),
        "a thread's group is its card's"
    );
    let frame = ws.go_back().expect("a frame");
    assert_eq!(frame.route, Route::Thread("p".into()));
    assert_eq!(ws.route, Some(Route::Thread("p".into())));
    assert_eq!(
        ws.go_back().map(|f| f.route),
        Some(Route::Feed("g1".into()))
    );
    assert!(ws.go_back().is_none(), "nothing before the feed");
    // Opening what is already open changes nothing.
    ws.open_thread("p");
    ws.open_thread("p");
    assert_eq!(ws.back.len(), 1);
}

#[test]
fn the_breadcrumb_names_the_group_thread_and_child_and_each_step_trims_the_way_back() {
    let mut ws = ws();
    ws.apply_roots(
        "g1",
        &[thread("p", "g1", None, "2026-12-01T09:00:00Z")],
        None,
        Page::Newest,
    );
    ws.apply_children(
        "p",
        &[thread("k", "g1", Some("p"), "2026-12-01T10:00:00Z")],
        None,
        Page::Newest,
    );
    ws.open_group("g1");
    ws.open_thread("p");
    ws.open_thread("k");
    let labels: Vec<_> = ws.crumbs().into_iter().map(|c| c.label).collect();
    assert_eq!(labels, ["Group g1", "Thread p", "Thread k"]);
    ws.go_to(&Route::Thread("p".into()));
    assert_eq!(ws.route, Some(Route::Thread("p".into())));
    assert_eq!(
        ws.back.len(),
        1,
        "the child is not left behind as a place to go back to"
    );
    ws.go_to(&Route::Feed("g1".into()));
    assert_eq!(ws.route, Some(Route::Feed("g1".into())));
    assert!(ws.back.is_empty());
}

#[test]
fn a_sidebar_pick_starts_over() {
    let mut ws = ws();
    ws.apply_roots(
        "g1",
        &[thread("p", "g1", None, "2026-12-01T09:00:00Z")],
        None,
        Page::Newest,
    );
    ws.open_group("g1");
    ws.open_thread("p");
    ws.open_group("g2");
    assert!(ws.back.is_empty());
    assert_eq!(ws.route, Some(Route::Feed("g2".into())));
}

// ── dialogs ────────────────────────────────────────────────────────────────────────────────────

#[test]
fn a_group_dialog_starts_with_today_selected_and_a_thread_dialog_with_nothing() {
    // ADR-0027: a group per day stands in for a thread per day, so the group's name starts as the
    // day, selected so that typing replaces it; a thread's title is left to be typed.
    let mut ws = ws();
    assert!(ws.begin_group());
    assert_eq!(ws.title_edit.text, "02-12-2026");
    assert_eq!(
        (ws.title_edit.anchor, ws.title_edit.focus),
        (0, "02-12-2026".len()),
        "selected"
    );
    ws.cancel_dialog();
    assert!(ws.begin_thread("g1"));
    assert_eq!(ws.title_edit.text, "");
    assert_eq!(
        (ws.title_edit.anchor, ws.title_edit.focus),
        (0, 0),
        "nothing to replace"
    );
}

#[test]
fn a_thread_dialog_asks_for_a_root_thread_of_its_group_and_never_for_a_child() {
    let mut ws = ws();
    assert!(ws.begin_thread("g1"));
    ws.title_edit.replace_text("Việc mới");
    assert!(ws.submit_dialog());
    match ws.take_request() {
        Some(Request::Thread { group, title, .. }) => {
            assert_eq!(group, "g1");
            assert_eq!(title, "Việc mới");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_bad_title_only_flags_the_field_and_a_good_one_is_cleaned_and_asked_once() {
    let mut ws = ws();
    assert!(ws.begin_group());
    ws.title_edit.replace_text("   ");
    assert!(!ws.submit_dialog());
    assert!(ws.title_error && !ws.creating() && ws.take_request().is_none());
    let decomposed: String = "Thiết kế"
        .chars()
        .flat_map(|c| unicode_normalization::UnicodeNormalization::nfd(std::iter::once(c)))
        .collect();
    ws.title_edit.replace_text(format!("  {decomposed}  "));
    assert!(ws.submit_dialog());
    assert!(ws.creating());
    assert!(!ws.submit_dialog(), "a second Enter asks nothing");
    match ws.take_request() {
        Some(Request::Group { title, .. }) => assert_eq!(title, "Thiết kế", "trimmed, NFC"),
        other => panic!("{other:?}"),
    }
    assert!(ws.take_request().is_none(), "taken once");
    assert!(!ws.begin_thread("g1"), "no other dialog while one waits");
}

// ── tickets ────────────────────────────────────────────────────────────────────────────────────

fn submit(ws: &mut Workspace, title: &str) -> u64 {
    ws.title_edit.replace_text(title);
    assert!(ws.submit_dialog());
    ws.take_request().expect("a request").ticket()
}

#[test]
fn an_answer_closes_the_dialog_that_asked_and_only_that_one() {
    let mut ws = ws();
    assert!(ws.begin_thread("g1"));
    let first = submit(&mut ws, "Một");
    ws.dialog_failed(first, "Hết giờ");
    assert!(!ws.creating() && ws.create_error == Some("Hết giờ"));
    // The user closes it and opens another.
    ws.cancel_dialog();
    assert!(ws.begin_thread("g1"));
    ws.title_edit.replace_text("Hai đang gõ");
    // The first one is answered late: it is not this dialog's.
    assert!(!ws.dialog_answered(first), "the newer dialog stays");
    assert_eq!(ws.dialog, Some(Dialog::NewThread { group: "g1".into() }));
    assert_eq!(ws.title_edit.text, "Hai đang gõ");
    // A late failure does not put its error in the newer dialog either.
    ws.dialog_failed(first, "Muộn");
    assert_eq!(ws.create_error, None);
    // The newer one's own answer closes it.
    let second = submit(&mut ws, "Hai đang gõ");
    assert_ne!(first, second);
    assert!(ws.dialog_answered(second));
    assert_eq!(ws.dialog, None);
    assert!(!ws.creating());
}

#[test]
fn a_late_answer_does_not_end_the_wait_of_a_newer_submit() {
    let mut ws = ws();
    assert!(ws.begin_thread("g1"));
    let first = submit(&mut ws, "Một");
    ws.dialog_failed(first, "Hết giờ");
    let second = submit(&mut ws, "Một lần nữa");
    assert!(ws.creating());
    assert!(
        !ws.dialog_answered(first),
        "the first one's answer is not the dialog's"
    );
    assert!(ws.creating(), "the newer submit is still waited on");
    assert!(ws.dialog_answered(second));
}

#[test]
fn a_closed_dialog_still_blocks_a_new_one_until_its_request_ends() {
    let mut ws = ws();
    assert!(ws.begin_group());
    let ticket = submit(&mut ws, "Nhóm");
    ws.cancel_dialog();
    assert!(!ws.begin_group(), "the request is still with the daemon");
    assert!(!ws.dialog_answered(ticket), "no dialog to close");
    assert!(ws.begin_group(), "answered: free again");
}

#[test]
fn the_composer_keeps_a_newer_draft_and_ignores_a_stale_ticket() {
    let mut ws = ws();
    ws.apply_roots("g1", &[], None, Page::Newest);
    ws.feed_mut("g1").draft.replace_text("Gốc");
    assert!(ws.submit_composer("g1"));
    let Some(Request::Compose { ticket, text, .. }) = ws.take_request() else {
        panic!("a compose request")
    };
    assert_eq!(text, "Gốc");
    assert!(!ws.submit_composer("g1"), "one at a time");
    ws.composer_failed("g1", ticket, "Hết giờ");
    assert!(
        ws.feed("g1")
            .is_some_and(|f| !f.composing && f.composer_error.is_some())
    );
    ws.composer_failed("g1", ticket + 99, "Của cái khác");
    assert_eq!(
        ws.feed("g1").and_then(|f| f.composer_error),
        Some("Hết giờ"),
        "a stale ticket is ignored"
    );
    ws.feed_mut("g1").draft.replace_text("Gốc thêm");
    ws.composer_done("g1", ticket, "Gốc");
    assert_eq!(
        ws.feed("g1").map(|f| f.draft.text.clone()).as_deref(),
        Some("Gốc thêm")
    );
    ws.composer_done("g1", ticket, "Gốc thêm");
    assert_eq!(
        ws.feed("g1").map(|f| f.draft.text.clone()).as_deref(),
        Some(""),
        "spent when still the same"
    );
}

#[test]
fn a_message_with_nothing_visible_is_not_sent() {
    let mut ws = ws();
    ws.apply_roots("g1", &[], None, Page::Newest);
    ws.feed_mut("g1").draft.replace_text("  \n\u{200B}\n ");
    assert!(!ws.submit_composer("g1"));
    assert!(ws.take_request().is_none());
}

#[test]
fn fixture_mode_makes_what_a_dialog_asked_for_here() {
    let mut ws = ws();
    assert!(ws.begin_group());
    let ticket = submit(&mut ws, "Local");
    let request = Request::Group {
        title: "Local".into(),
        ticket,
    };
    ws.make_locally(&request);
    assert!(ws.dialog_answered(ticket));
    assert_eq!(ws.groups.first().map(|g| g.title.as_str()), Some("Local"));
    assert_eq!(ws.open_group_id(), ws.groups.first().map(|g| g.id.as_str()));
}

#[test]
fn a_dialog_and_the_composer_asking_in_one_poll_both_get_sent_and_neither_wipes_the_other() {
    let mut ws = ws();
    ws.apply_roots("g1", &[], None, Page::Newest);
    ws.feed_mut("g1").draft.replace_text("Tin");
    assert!(ws.begin_thread("g1"));
    let dialog = submit_keep(&mut ws, "Một");
    assert!(ws.submit_composer("g1"));
    // A failure of an earlier dialog request arrives in the same poll.
    ws.dialog_failed(dialog + 99, "Cũ");
    let first = ws.take_request().expect("the dialog's request");
    let second = ws.take_request().expect("the composer's request");
    assert!(matches!(first, Request::Thread { .. }));
    assert!(matches!(second, Request::Compose { .. }));
    assert!(ws.take_request().is_none());
}

/// Like `submit`, but leaves the request queued and returns the ticket.
fn submit_keep(ws: &mut Workspace, title: &str) -> u64 {
    ws.title_edit.replace_text(title);
    assert!(ws.submit_dialog());
    ws.waiting.expect("a ticket")
}

#[test]
fn a_breadcrumb_step_that_is_a_way_back_restores_the_scroll_the_screen_was_left_with() {
    use super::state::Scroll;
    let mut ws = ws();
    ws.apply_roots(
        "g1",
        &[thread("p", "g1", None, "2026-12-01T09:00:00Z")],
        None,
        Page::Newest,
    );
    ws.open_group("g1");
    ws.feed("g1").expect("feed").scroll.set(Scroll {
        offset: 120.0,
        max: 900.0,
    });
    ws.open_thread("p");
    let scroll = ws.go_to(&Route::Feed("g1".into()));
    assert_eq!(
        scroll,
        Scroll {
            offset: 120.0,
            max: 900.0
        },
        "where the feed was left"
    );
    // A screen that was not seen before starts at its newest end.
    assert_eq!(ws.go_to(&Route::Feed("g2".into())), Scroll::default());
}
