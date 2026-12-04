//! Lô 14.2 over a mock daemon: the project switcher at the top of the sidebar (contract 11). The
//! daemon's side (`project.list`, `project.create`, `project_id` on `group.*`) is tested in
//! `emza-storage`, `emza-transport` and `emza-server`; `tests_live_daemon` ties the desktop to the
//! real one (`scripts/dev-desktop.sh --check`).
//!
//! Every test names what it would catch: groups of another project in the sidebar, an answer for a
//! project the user already left, a project made with no name, a switcher drawn for a daemon that
//! cannot make projects, a group made in the wrong project.

use emza_protocol::{AckResult, GroupSummary, ProjectSummary, ThreadCommand};
use rune::Key;

use super::tests_composer::Harness;
use crate::shell::prefs::Prefs;
use crate::shell::state::Phase;
use crate::workspace::projects::{NEW, RENAME, TRIGGER, item_key};
use crate::workspace::state::{Dialog, Load};

fn project(id: &str, title: &str, groups: u64) -> ProjectSummary {
    ProjectSummary {
        project_id: id.to_owned(),
        title: title.to_owned(),
        created_at: "2026-11-01T08:00:00Z".to_owned(),
        last_activity_at: "2026-12-01T08:00:00Z".to_owned(),
        group_count: groups,
    }
}

fn group_in(id: &str, title: &str) -> GroupSummary {
    GroupSummary {
        group_id: id.to_owned(),
        title: title.to_owned(),
        created_at: "2026-11-02T08:00:00Z".to_owned(),
        last_activity_at: "2026-12-01T09:00:00Z".to_owned(),
        thread_count: 0,
        latest_thread_title: None,
    }
}

/// The ack of `project.list`.
fn projects_ack(list: Vec<ProjectSummary>) -> AckResult {
    AckResult {
        projects: Some(list),
        ..AckResult::default()
    }
}

/// The ack of `group.list` for `project`: it echoes the project (without it the client takes the
/// daemon for one that predates projects).
fn groups_ack(project: &str, list: Vec<GroupSummary>) -> AckResult {
    AckResult {
        groups: Some(list),
        project_id: Some(project.to_owned()),
        ..AckResult::default()
    }
}

/// A live desktop whose daemon has the projects `alpha` (the most recent) and `beta`, and `alpha`'s
/// groups listed (`g-a1`); the first group's feed is on screen.
fn on_alpha() -> Harness {
    let mut h = Harness::loading_with_projects();
    answer_projects(&mut h);
    let list = h.thread_request();
    h.mock.ack(
        &list,
        groups_ack("p-alpha", vec![group_in("g-a1", "Chung của Alpha")]),
    );
    h.tick();
    assert_eq!(h.rt.state.phase, Phase::Ready);
    h
}

fn answer_projects(h: &mut Harness) {
    let rid = h.thread_request();
    assert!(
        matches!(
            h.mock.lock().threads.last(),
            Some(ThreadCommand::ProjectList { before: None, .. })
        ),
        "project.list is the first thing asked"
    );
    h.mock.ack(
        &rid,
        projects_ack(vec![
            project("p-alpha", "Alpha", 1),
            project("p-beta", "Beta", 0),
        ]),
    );
    h.tick();
}

fn last_group_list(h: &Harness) -> Option<String> {
    h.mock
        .lock()
        .threads
        .iter()
        .rev()
        .find_map(|command| match command {
            ThreadCommand::GroupList { project_id, .. } => {
                Some(project_id.clone().unwrap_or_else(|| "(none)".to_owned()))
            }
            _ => None,
        })
}

fn open_menu(h: &mut Harness) {
    h.click(TRIGGER);
    assert!(h.rt.state.project_menu_open, "the button opens the menu");
}

#[test]
fn the_sidebar_lists_the_groups_of_the_project_on_screen_and_names_it() {
    let h = on_alpha();
    assert_eq!(last_group_list(&h).as_deref(), Some("p-alpha"));
    assert_eq!(h.rt.state.ws.project.as_deref(), Some("p-alpha"));
    let switcher = h.element(TRIGGER).expect("the switcher");
    assert_eq!(switcher.role, "button");
    assert_eq!(switcher.label.as_deref(), Some("Project Alpha"));
    assert!(h.element("group-g-a1").is_some(), "its group is listed");
    // The breadcrumb starts with it.
    let header = h.element("thread-header").expect("the breadcrumb");
    assert!(
        header
            .label
            .as_deref()
            .is_some_and(|label| label.starts_with("Alpha › ")),
        "{:?}",
        header.label
    );
}

#[test]
fn the_menu_lists_the_projects_with_a_tick_on_the_one_on_screen_and_a_way_to_make_one() {
    let mut h = on_alpha();
    open_menu(&mut h);
    for key in [item_key("p-alpha"), item_key("p-beta"), NEW.to_owned()] {
        assert!(h.element(&key).is_some(), "{key}");
    }
    // The kit draws the tick in the row's "indicator" and leaves it clear when not checked.
    let tick = |h: &Harness, id: &str| {
        let row = h.element(&item_key(id)).expect("the item");
        h.rt.elements().into_iter().any(|e| {
            e.path.starts_with(&format!("{}/", row.path))
                && e.role == "icon"
                && e.opacity * e.layer_opacity > 0.5
        })
    };
    assert!(tick(&h, "p-alpha"), "✓ on the project on screen");
    assert!(!tick(&h, "p-beta"));
    assert!(
        h.texts().contains("New project"),
        "the way to make a project: {}",
        h.texts()
    );
}

#[test]
fn picking_another_project_swaps_the_groups_and_an_answer_for_the_one_left_is_ignored() {
    let mut h = on_alpha();
    let stale = h.thread_request(); // not pending any more: the groups of alpha were answered
    open_menu(&mut h);
    h.click(&item_key("p-beta"));
    assert!(!h.rt.state.project_menu_open, "the menu closes");
    assert_eq!(h.rt.state.ws.project.as_deref(), Some("p-beta"));
    assert_eq!(h.rt.state.prefs.last_project.as_deref(), Some("p-beta"));
    assert_eq!(
        last_group_list(&h).as_deref(),
        Some("p-beta"),
        "beta's groups are asked"
    );
    assert!(
        h.element("group-g-a1").is_none(),
        "alpha's groups are not in beta's sidebar"
    );
    // An answer for alpha that comes late (a request id nobody waits on) changes nothing.
    h.mock.ack(
        &stale,
        groups_ack("p-alpha", vec![group_in("g-a2", "Muộn")]),
    );
    h.tick();
    assert!(
        h.element("group-g-a2").is_none(),
        "a late answer is not shown"
    );
    // Beta has none: the empty screen says so and offers the way to make one.
    let list = h.thread_request();
    h.mock.ack(&list, groups_ack("p-beta", Vec::new()));
    h.tick();
    assert!(h.texts().contains("No groups yet"), "{}", h.texts());
    assert!(h.element("empty-new-group").is_some());
    // "New group" makes it in beta.
    h.click("new-group");
    h.type_text("Gamma");
    h.key(Key::Enter, false);
    assert!(
        h.mock.lock().threads.iter().any(|command| matches!(
            command,
            ThreadCommand::GroupCreate { project_id: Some(p), title, .. }
                if p == "p-beta" && title == "Gamma"
        )),
        "group.create names the project on screen"
    );
    // The daemon answers (its ack echoes the project), and the dialog closes.
    let create = h.thread_request();
    h.mock.ack(
        &create,
        AckResult {
            group: Some(group_in("g-b1", "Gamma")),
            project_id: Some("p-beta".to_owned()),
            ..AckResult::default()
        },
    );
    h.tick();
    assert_eq!(h.rt.state.ws.dialog, None);
    assert!(
        h.element("group-g-b1").is_some(),
        "the new group is in beta's sidebar"
    );
    // Back to alpha: its groups show at once (kept), and are asked again.
    open_menu(&mut h);
    h.click(&item_key("p-alpha"));
    assert!(
        h.element("group-g-a1").is_some(),
        "kept groups show at once"
    );
    assert_eq!(last_group_list(&h).as_deref(), Some("p-alpha"));
}

#[test]
fn a_new_project_needs_a_name_opens_empty_and_is_the_one_remembered() {
    let mut h = on_alpha();
    open_menu(&mut h);
    h.click(NEW);
    assert!(!h.rt.state.project_menu_open);
    assert_eq!(h.rt.state.ws.dialog, Some(Dialog::NewProject));
    assert!(h.element("create-dialog").is_some(), "the kit dialog");
    // No name: nothing is asked for.
    let before = h.mock.lock().threads.len();
    h.key(Key::Enter, false);
    assert_eq!(
        h.mock.lock().threads.len(),
        before,
        "no request without a name"
    );
    assert!(h.rt.state.ws.title_error, "the field says so");
    // A name: project.create, and the answer opens the project, empty.
    h.type_text("Project của tôi");
    h.key(Key::Enter, false);
    let create = h.thread_request();
    assert!(matches!(
        h.mock.lock().threads.last(),
        Some(ThreadCommand::ProjectCreate { title, .. }) if title == "Project của tôi"
    ));
    h.mock.ack(
        &create,
        AckResult {
            project: Some(project("p-new", "Project của tôi", 0)),
            ..AckResult::default()
        },
    );
    h.tick();
    assert_eq!(h.rt.state.ws.dialog, None, "the dialog closes");
    assert_eq!(h.rt.state.ws.project.as_deref(), Some("p-new"));
    assert!(h.rt.state.ws.groups.is_empty(), "the new project is empty");
    assert_eq!(
        h.element(TRIGGER).and_then(|e| e.label).as_deref(),
        Some("Project Project của tôi")
    );
    assert_eq!(last_group_list(&h).as_deref(), Some("p-new"));
    let list = h.thread_request();
    h.mock.ack(&list, groups_ack("p-new", Vec::new()));
    h.tick();
    assert!(h.texts().contains("No groups yet"), "{}", h.texts());
    // It is what the next start opens.
    assert_eq!(
        h.rt.state.current_prefs().last_project.as_deref(),
        Some("p-new")
    );
    assert!(
        h.rt.state
            .current_prefs()
            .encode()
            .contains("last_project=p-new")
    );
}

#[test]
fn a_refused_project_name_is_said_in_the_dialog_and_keeps_what_was_typed() {
    let mut h = on_alpha();
    open_menu(&mut h);
    h.click(NEW);
    h.type_text("Tên bị từ chối");
    h.key(Key::Enter, false);
    let create = h.thread_request();
    h.mock.error(
        &create,
        "invalid_request",
        emza_protocol::INVALID_PROJECT_TITLE,
    );
    h.tick();
    assert_eq!(h.rt.state.ws.dialog, Some(Dialog::NewProject), "still open");
    assert!(
        h.texts().contains("Invalid project name"),
        "its own sentence: {}",
        h.texts()
    );
    assert_eq!(h.rt.state.ws.title_edit.text, "Tên bị từ chối");
    assert_eq!(
        h.rt.state.ws.project.as_deref(),
        Some("p-alpha"),
        "nothing moved"
    );
}

#[test]
fn a_daemon_that_predates_projects_has_no_switcher_and_lists_and_makes_groups_as_before() {
    let mut h = Harness::loading_with_projects();
    let rid = h.thread_request();
    h.mock
        .error(&rid, "invalid_request", emza_protocol::UNKNOWN_COMMAND_TYPE);
    h.tick();
    assert_eq!(
        last_group_list(&h).as_deref(),
        Some("(none)"),
        "no project named"
    );
    let list = h.thread_request();
    h.mock.ack(
        &list,
        AckResult {
            groups: Some(vec![group_in("g-1", "Chung")]),
            ..AckResult::default()
        },
    );
    h.tick();
    assert_eq!(h.rt.state.phase, Phase::Ready);
    assert_eq!(
        h.element(TRIGGER).expect("the row").role,
        "heading",
        "a heading, not a menu"
    );
    assert!(!h.rt.state.ws.has_projects());
    assert!(matches!(h.rt.state.ws.projects_load, Load::Failed(_)));
    h.click("new-group");
    h.type_text("Mới");
    h.key(Key::Enter, false);
    assert!(
        h.mock.lock().threads.iter().any(|command| matches!(
            command,
            ThreadCommand::GroupCreate { project_id: None, title, .. } if title == "Mới"
        )),
        "no project is named when there are none"
    );
}

#[test]
fn the_project_of_last_time_is_chosen_while_it_is_listed_else_the_most_recent() {
    for (saved, expected) in [
        (Some("p-beta"), "p-beta"),
        (Some("p-gone"), "p-alpha"),
        (None, "p-alpha"),
    ] {
        let mut h = Harness::loading_with_projects_and(Prefs {
            last_project: saved.map(str::to_owned),
            ..Prefs::default()
        });
        answer_projects(&mut h);
        assert_eq!(
            h.rt.state.ws.project.as_deref(),
            Some(expected),
            "{saved:?}"
        );
        assert_eq!(last_group_list(&h).as_deref(), Some(expected), "{saved:?}");
    }
}

#[test]
fn the_menu_opens_from_the_keyboard_and_gives_focus_back_to_its_button() {
    let mut h = on_alpha();
    h.rt.update(|_, tx| tx.focus(TRIGGER, true));
    h.rt.frame(super::tests_composer::FRAME);
    h.key(Key::Enter, false);
    assert!(
        h.rt.state.project_menu_open,
        "Enter on the button opens the menu"
    );
    h.key(Key::Escape, false);
    assert!(!h.rt.state.project_menu_open, "Esc closes it");
    for _ in 0..10 {
        h.rt.frame(super::tests_composer::FRAME);
    }
    assert_eq!(
        h.rt.presented_focus_key(),
        Some(TRIGGER),
        "focus is back on the button"
    );
}

/// ↓ and Enter pick a project from the keyboard alone, and the pick is the same as a click's.
#[test]
fn a_project_is_picked_from_the_keyboard_with_the_arrows_and_enter() {
    let mut h = on_alpha();
    h.rt.update(|_, tx| tx.focus(TRIGGER, true));
    h.rt.frame(super::tests_composer::FRAME);
    h.key(Key::Enter, false);
    assert!(h.rt.state.project_menu_open);
    for _ in 0..10 {
        h.rt.frame(super::tests_composer::FRAME);
    }
    // Opening puts the focus on the project on screen; ↓ goes to the next.
    assert_eq!(h.rt.presented_focus_key(), Some("project-p-alpha"));
    h.key(Key::Down, false);
    assert_eq!(h.rt.presented_focus_key(), Some("project-p-beta"));
    h.key(Key::Enter, false);
    assert!(!h.rt.state.project_menu_open, "the pick closes the menu");
    assert_eq!(h.rt.state.ws.project.as_deref(), Some("p-beta"));
    assert_eq!(last_group_list(&h).as_deref(), Some("p-beta"));
    // The menu opens on the project on screen (now beta); "New project" is one ↓ away, and Enter
    // opens its dialog.
    h.rt.update(|_, tx| tx.focus(TRIGGER, true));
    h.rt.frame(super::tests_composer::FRAME);
    h.key(Key::Enter, false);
    assert_eq!(h.rt.presented_focus_key(), Some("project-p-beta"));
    h.key(Key::Down, false);
    assert_eq!(h.rt.presented_focus_key(), Some(NEW));
    h.key(Key::Enter, false);
    assert_eq!(h.rt.state.ws.dialog, Some(Dialog::NewProject));
}

/// A page of projects or groups refused as "invalid cursor" (a stale cursor) starts the listing again
/// from the first page, once.
#[test]
fn a_stale_cursor_lists_the_projects_and_the_groups_again_from_the_first_page() {
    let mut h = Harness::loading_with_projects();
    let rid = h.thread_request();
    let mut page = projects_ack(vec![project("p-alpha", "Alpha", 1)]);
    page.next_before = Some("cursor-1".to_owned());
    h.mock.ack(&rid, page);
    h.tick();
    let second = h.thread_request();
    assert!(matches!(
        h.mock.lock().threads.last(),
        Some(ThreadCommand::ProjectList {
            before: Some(_),
            ..
        })
    ));
    h.mock
        .error(&second, "invalid_request", emza_protocol::INVALID_CURSOR);
    h.tick();
    h.tick();
    assert!(
        matches!(
            h.mock.lock().threads.last(),
            Some(ThreadCommand::ProjectList { before: None, .. })
        ),
        "the projects are listed again from the first page"
    );
    let rid = h.thread_request();
    h.mock
        .ack(&rid, projects_ack(vec![project("p-alpha", "Alpha", 1)]));
    h.tick();
    // The same for the groups of the project.
    let list = h.thread_request();
    let mut first = groups_ack("p-alpha", vec![group_in("g-1", "Một")]);
    first.next_before = Some("cursor-g".to_owned());
    h.mock.ack(&list, first);
    h.tick();
    let second = h.thread_request();
    h.mock
        .error(&second, "invalid_request", emza_protocol::INVALID_CURSOR);
    h.tick();
    h.tick();
    assert!(
        matches!(
            h.mock.lock().threads.last(),
            Some(ThreadCommand::GroupList { before: None, project_id: Some(p), .. }) if p == "p-alpha"
        ),
        "the groups too, still of the project on screen"
    );
    // Once: a daemon that refuses the cursor again must not be asked again for ever.
    let again = h.thread_request();
    let mut first = groups_ack("p-alpha", vec![group_in("g-1", "Một")]);
    first.next_before = Some("cursor-g2".to_owned());
    h.mock.ack(&again, first);
    h.tick();
    let refused = h.thread_request();
    let asked = h.mock.lock().threads.len();
    h.mock
        .error(&refused, "invalid_request", emza_protocol::INVALID_CURSOR);
    h.tick();
    h.tick();
    assert_eq!(
        h.mock.lock().threads.len(),
        asked,
        "no third listing: the second refusal is shown, not retried"
    );
}

/// The user leaves a project while its groups are still being listed: the answer that comes later
/// must not fill the new project's sidebar (the case a wrong `project` on the pending request, or a
/// forgotten pending request, would let through).
#[test]
fn groups_still_being_listed_for_a_project_left_are_not_shown_in_the_next_one() {
    let mut h = Harness::loading_with_projects();
    answer_projects(&mut h);
    let alpha_list = h.thread_request();
    assert_eq!(last_group_list(&h).as_deref(), Some("p-alpha"));
    // Nothing answered yet: the user picks beta, and alpha's answer is already waiting when the
    // next poll runs (the answers are read before the pick is seen: the worst order).
    h.rt.update(|s, tx| crate::workspace::nav::pick_project(s, tx, "p-beta"));
    h.mock.ack(
        &alpha_list,
        groups_ack("p-alpha", vec![group_in("g-a1", "Của Alpha")]),
    );
    h.tick();
    h.tick();
    assert_eq!(
        last_group_list(&h).as_deref(),
        Some("p-beta"),
        "beta's groups are asked"
    );
    assert!(
        h.rt.state.ws.groups.is_empty(),
        "alpha's groups are not beta's"
    );
    assert!(h.element("group-g-a1").is_none());
    // Beta's own answer is the one that counts.
    let beta_list = h.thread_request();
    h.mock.ack(
        &beta_list,
        groups_ack("p-beta", vec![group_in("g-b1", "Của Beta")]),
    );
    h.tick();
    assert_eq!(
        h.rt.state
            .ws
            .groups
            .iter()
            .map(|g| g.id.as_str())
            .collect::<Vec<_>>(),
        ["g-b1"]
    );
}

/// A project made by a dialog that was closed before the daemon answered is in the list, and the
/// user stays where they are.
#[test]
fn a_late_project_answer_adds_the_project_without_moving_the_user() {
    let mut h = on_alpha();
    open_menu(&mut h);
    h.click(NEW);
    h.type_text("Project muộn");
    h.key(Key::Enter, false);
    let create = h.thread_request();
    // The dialog is closed while the daemon has not answered.
    h.rt.update(|s, _| s.ws.cancel_dialog());
    h.tick();
    h.mock.ack(
        &create,
        AckResult {
            project: Some(project("p-late", "Project muộn", 0)),
            ..AckResult::default()
        },
    );
    h.tick();
    assert!(
        h.rt.state.ws.projects.iter().any(|p| p.id == "p-late"),
        "it is in the switcher"
    );
    assert_eq!(
        h.rt.state.ws.project.as_deref(),
        Some("p-alpha"),
        "the user did not move"
    );
}

/// A group made in a project the user has since left goes to that project, not to the one on screen.
#[test]
fn a_late_group_answer_goes_to_its_own_project() {
    let mut h = on_alpha();
    h.click("new-group");
    h.type_text("Muộn");
    h.key(Key::Enter, false);
    let create = h.thread_request();
    assert!(matches!(
        h.mock.lock().threads.last(),
        Some(ThreadCommand::GroupCreate { project_id: Some(p), .. }) if p == "p-alpha"
    ));
    // The dialog is closed (nobody waits), and the user goes to beta before the answer.
    h.rt.update(|s, _| s.ws.cancel_dialog());
    h.rt.update(|s, tx| crate::workspace::nav::pick_project(s, tx, "p-beta"));
    h.tick();
    h.tick();
    h.mock.ack(
        &create,
        AckResult {
            group: Some(group_in("g-late", "Muộn")),
            project_id: Some("p-alpha".to_owned()),
            ..AckResult::default()
        },
    );
    h.tick();
    assert!(
        h.rt.state.ws.groups.iter().all(|g| g.id != "g-late"),
        "beta's sidebar does not get alpha's group"
    );
    assert_eq!(h.rt.state.ws.project.as_deref(), Some("p-beta"));
    assert_eq!(
        h.rt.state.ws.route, None,
        "and the user is not pulled to it"
    );
    // Back in alpha it is there.
    h.rt.update(|s, tx| crate::workspace::nav::pick_project(s, tx, "p-alpha"));
    h.tick();
    assert!(
        h.rt.state.ws.groups.iter().any(|g| g.id == "g-late"),
        "alpha has it"
    );
}

/// What takes the screen closes the menu: ⌘K, Settings and ⌘N leave no menu behind them.
#[test]
fn the_palette_settings_and_a_new_thread_close_the_project_menu() {
    for what in ["palette", "settings", "new-thread"] {
        let mut h = on_alpha();
        open_menu(&mut h);
        h.rt.update(|s, tx| match what {
            "palette" => crate::shell::actions::open_palette(s),
            "settings" => crate::shell::actions::open_settings_tx(s, tx),
            _ => crate::shell::actions::new_thread(s, tx),
        });
        h.tick();
        assert!(!h.rt.state.project_menu_open, "{what}");
    }
}

/// A project.create the daemon never answers gives up like a group's does: the dialog says so and
/// can be submitted again (the request stays: a late answer still adds the project).
#[test]
fn a_project_that_is_never_answered_times_out_like_a_group() {
    let mut h = on_alpha();
    open_menu(&mut h);
    h.click(NEW);
    h.type_text("Không ai trả lời");
    h.key(Key::Enter, false);
    assert!(h.rt.state.ws.creating());
    h.advance(11.0);
    assert!(!h.rt.state.ws.creating(), "the wait is over");
    assert!(
        h.texts().contains("The runtime has not answered"),
        "the dialog says so: {}",
        h.texts()
    );
    assert_eq!(
        h.rt.state.ws.dialog,
        Some(Dialog::NewProject),
        "still open, name kept"
    );
}

/// What takes the key belongs to the menu while it is open: the window's key handler (the app calls it
/// before the focused element, `on_key_capture`; the headless runtime cannot install one, so it is
/// called here with the same state) leaves Esc alone, and the kit closes the menu with it. Without
/// this the window would close the inspector, Settings or the thread behind the menu instead.
#[test]
fn escape_belongs_to_the_open_menu_not_to_the_screens_behind_it() {
    let esc = rune::KeyEvent {
        key: Key::Escape,
        mods: rune::Mods::default(),
    };
    let window_takes_escape = |h: &mut Harness| {
        let mut tx = rune::Tx::default();
        crate::shell::actions::on_key(&mut h.rt.state, &esc, &mut tx)
    };
    // Inspector open.
    let mut h = on_alpha();
    h.rt.update(crate::inspector::view::open_latest);
    h.tick();
    assert!(h.rt.state.inspector_open(), "the inspector is open");
    open_menu(&mut h);
    assert!(
        !window_takes_escape(&mut h),
        "the window leaves Esc to the menu"
    );
    assert!(h.rt.state.inspector_open(), "the inspector is left alone");
    h.key(Key::Escape, false);
    assert!(!h.rt.state.project_menu_open, "and Esc closes the menu");
    // Settings open.
    let mut h = on_alpha();
    h.rt.update(crate::shell::actions::open_settings_tx);
    h.tick();
    open_menu(&mut h);
    assert!(!window_takes_escape(&mut h));
    assert!(h.rt.state.settings_open, "Settings stays");
    // A thread open: Esc with the menu open does not go back to the feed.
    let mut h = on_alpha();
    h.rt.update(|s, tx| crate::workspace::nav::open_thread(s, tx, "g-a1-t"));
    h.tick();
    assert!(h.rt.state.ws.open_thread_id().is_some(), "a thread is open");
    open_menu(&mut h);
    assert!(!window_takes_escape(&mut h));
    assert!(
        h.rt.state.ws.open_thread_id().is_some(),
        "the window did not go back"
    );
    // Without the menu the same Esc is the window's (control: it closes the inspector).
    let mut h = on_alpha();
    h.rt.update(crate::inspector::view::open_latest);
    h.tick();
    assert!(window_takes_escape(&mut h));
    assert!(!h.rt.state.inspector_open());
}

/// A daemon that is replaced by one that predates projects (the link comes back to a contract 10
/// daemon) refuses `project.list` on the next listing: the switcher goes, and no `*_in` call is
/// ever made again (it would make a group in no project).
#[test]
fn a_daemon_downgraded_under_the_user_loses_the_switcher_and_the_in_calls() {
    let mut h = on_alpha();
    assert!(h.rt.state.ws.has_projects());
    // "Retry": the projects are listed again.
    h.rt.update(|s, _| s.outbox.push(crate::shell::state::Command::RetryConnection));
    h.tick();
    h.tick();
    let rid = h.thread_request();
    assert!(matches!(
        h.mock.lock().threads.last(),
        Some(ThreadCommand::ProjectList { .. })
    ));
    h.mock
        .error(&rid, "invalid_request", emza_protocol::UNKNOWN_COMMAND_TYPE);
    h.tick();
    h.tick();
    assert!(!h.rt.state.ws.has_projects(), "no switcher");
    assert_eq!(h.rt.state.ws.project, None);
    assert_eq!(
        last_group_list(&h).as_deref(),
        Some("(none)"),
        "groups as before"
    );
    assert_eq!(h.element(TRIGGER).expect("the row").role, "heading");
    h.rt.update(|s, tx| {
        if s.ws.begin_group() {
            tx.focus_when_shown(crate::workspace::dialogs::TITLE_INPUT, false);
        }
    });
    h.rt.frame(super::tests_composer::FRAME);
    h.type_text("Sau khi hạ cấp");
    h.key(Key::Enter, false);
    assert!(
        matches!(
            h.mock.lock().threads.last(),
            Some(ThreadCommand::GroupCreate {
                project_id: None,
                ..
            })
        ),
        "no project named after the downgrade"
    );
}

/// A listing refused for another reason after one succeeded keeps the switcher (nothing says the
/// daemon lost its projects).
#[test]
fn a_transient_refusal_of_project_list_keeps_the_switcher() {
    let mut h = on_alpha();
    h.rt.update(|s, _| s.outbox.push(crate::shell::state::Command::RetryConnection));
    h.tick();
    h.tick();
    let rid = h.thread_request();
    h.mock.error(&rid, "internal", "boom");
    h.tick();
    assert!(h.rt.state.ws.has_projects(), "the switcher stays");
    assert_eq!(h.rt.state.ws.project.as_deref(), Some("p-alpha"));
}

/// A debug run without a daemon (fixture mode) does not overwrite the saved project with its
/// made-up one.
#[test]
fn a_run_without_a_daemon_does_not_overwrite_the_saved_project() {
    let mut s = crate::shell::state::State::new(
        Phase::Ready,
        Prefs {
            last_project: Some("p-real".to_owned()),
            ..Prefs::default()
        },
        None,
    );
    s.ws = crate::workspace::state::Workspace::fixture();
    assert!(s.ws.project.is_some());
    assert_eq!(s.current_prefs().last_project.as_deref(), Some("p-real"));
}

/// The listing of the project left is forgotten at the switch: the new project's groups are asked
/// for at once, not after the answer the user no longer wants (a pending request that stayed would
/// hold the next listing back).
#[test]
fn the_next_projects_groups_are_asked_for_without_waiting_for_the_one_left() {
    let mut h = Harness::loading_with_projects();
    answer_projects(&mut h);
    assert_eq!(last_group_list(&h).as_deref(), Some("p-alpha"));
    // Alpha's list is unanswered; the user picks beta.
    h.rt.update(|s, tx| crate::workspace::nav::pick_project(s, tx, "p-beta"));
    h.tick();
    h.tick();
    assert_eq!(
        last_group_list(&h).as_deref(),
        Some("p-beta"),
        "asked at once, with alpha's list still out"
    );
}

/// `*_in` calls are only made for a project the daemon listed: with projects not listed (or none),
/// the live source names none, whatever the workspace holds.
#[test]
fn a_project_is_named_to_the_daemon_only_while_the_daemon_has_listed_projects() {
    let h = on_alpha();
    let live = h.rt.state.live.as_ref().expect("live");
    assert_eq!(
        live.listed_project(&h.rt.state).as_deref(),
        Some("p-alpha"),
        "listed: named"
    );
    let mut state = crate::shell::state::State::new(Phase::Ready, Prefs::default(), None);
    state.ws.project = Some("p-alpha".to_owned());
    assert!(!state.ws.has_projects());
    assert_eq!(
        live.listed_project(&state),
        None,
        "a project the daemon did not list (any more) is not named"
    );
}

/// The rename dialog for the project on screen: its name selected, typing replaces it, Enter asks the
/// daemon (`project.rename` with the project's id), and the answer renames it everywhere it shows.
#[test]
fn renaming_the_project_on_screen_asks_the_daemon_and_shows_the_new_name_everywhere() {
    let mut h = on_alpha();
    let activity = h.rt.state.ws.projects[0].last_activity_at.clone();
    open_menu(&mut h);
    h.click(RENAME);
    assert!(!h.rt.state.project_menu_open);
    assert_eq!(
        h.rt.state.ws.dialog,
        Some(Dialog::RenameProject {
            project: "p-alpha".to_owned()
        })
    );
    assert_eq!(
        h.rt.state.ws.title_edit.text, "Alpha",
        "the current name is there"
    );
    assert!(h.texts().contains("Rename project"), "{}", h.texts());
    h.type_text("Alpha mới");
    h.key(Key::Enter, false);
    let rid = h.thread_request();
    assert!(matches!(
        h.mock.lock().threads.last(),
        Some(ThreadCommand::ProjectRename { project_id, title, .. })
            if project_id == "p-alpha" && title == "Alpha mới"
    ));
    h.mock.ack(
        &rid,
        AckResult {
            project: Some(project("p-alpha", "Alpha mới", 1)),
            ..AckResult::default()
        },
    );
    h.tick();
    assert_eq!(h.rt.state.ws.dialog, None, "the dialog closes");
    assert_eq!(
        h.element(TRIGGER).and_then(|e| e.label).as_deref(),
        Some("Project Alpha mới")
    );
    let crumb = h.element("thread-header").and_then(|e| e.label);
    assert!(
        crumb
            .as_deref()
            .is_some_and(|l| l.starts_with("Alpha mới › ")),
        "{crumb:?}"
    );
    assert_eq!(
        h.rt.state.ws.projects[0].last_activity_at, activity,
        "a rename is not activity"
    );
    assert_eq!(
        h.rt.state.ws.project.as_deref(),
        Some("p-alpha"),
        "still on it"
    );
}

/// A daemon that has projects but cannot rename them (the first with contract 11) says so in the
/// dialog, in words, and the name stays what it was.
#[test]
fn a_daemon_that_cannot_rename_says_so_and_nothing_changes() {
    let mut h = on_alpha();
    open_menu(&mut h);
    h.click(RENAME);
    h.type_text("Tên mới");
    h.key(Key::Enter, false);
    let rid = h.thread_request();
    h.mock
        .error(&rid, "invalid_request", emza_protocol::UNKNOWN_COMMAND_TYPE);
    h.tick();
    assert!(
        h.texts()
            .contains("The runtime does not support renaming projects"),
        "{}",
        h.texts()
    );
    assert_eq!(
        h.rt.state.ws.dialog,
        Some(Dialog::RenameProject {
            project: "p-alpha".to_owned()
        }),
        "the dialog stays, with what was typed"
    );
    assert_eq!(h.rt.state.ws.title_edit.text, "Tên mới");
    assert_eq!(
        h.rt.state.ws.project_title(),
        Some("Alpha"),
        "the name is unchanged"
    );
    assert!(!h.rt.state.ws.creating(), "and it can be submitted again");
}

#[test]
fn a_refused_new_name_and_a_project_that_is_gone_each_get_their_own_sentence() {
    // A bad title.
    let mut h = on_alpha();
    open_menu(&mut h);
    h.click(RENAME);
    h.type_text("Tên xấu");
    h.key(Key::Enter, false);
    let rid = h.thread_request();
    h.mock.error(
        &rid,
        "invalid_request",
        emza_protocol::INVALID_PROJECT_TITLE,
    );
    h.tick();
    assert!(h.texts().contains("Invalid project name"), "{}", h.texts());
    // A project that is not one any more: its own sentence, and the projects are listed again.
    let mut h = on_alpha();
    open_menu(&mut h);
    h.click(RENAME);
    h.type_text("Tên khác");
    h.key(Key::Enter, false);
    let rid = h.thread_request();
    h.mock
        .error(&rid, "invalid_request", emza_protocol::INVALID_PROJECT);
    h.tick();
    h.tick();
    assert!(
        h.texts().contains("This project no longer exists"),
        "{}",
        h.texts()
    );
    assert!(
        matches!(
            h.mock.lock().threads.last(),
            Some(ThreadCommand::ProjectList { before: None, .. })
        ),
        "the list is out of date: the projects are listed again"
    );
}

/// No name, or the name it already has, asks for nothing.
#[test]
fn a_blank_name_or_the_same_name_asks_the_daemon_for_nothing() {
    let mut h = on_alpha();
    let before = h.mock.lock().threads.len();
    open_menu(&mut h);
    h.click(RENAME);
    // The name is selected: one Backspace clears it.
    h.key(Key::Backspace, false);
    assert_eq!(h.rt.state.ws.title_edit.text, "");
    h.key(Key::Enter, false);
    assert!(h.rt.state.ws.title_error, "a blank name is flagged");
    assert_eq!(h.mock.lock().threads.len(), before, "nothing asked");
    h.type_text("Alpha");
    h.key(Key::Enter, false);
    assert_eq!(
        h.mock.lock().threads.len(),
        before,
        "the same name asks for nothing either"
    );
    assert_eq!(h.rt.state.ws.dialog, None, "and the dialog closes");
}

/// A rename the daemon never answers gives up like the other creations do.
#[test]
fn a_rename_that_is_never_answered_times_out() {
    let mut h = on_alpha();
    open_menu(&mut h);
    h.click(RENAME);
    h.type_text("Không ai trả lời");
    h.key(Key::Enter, false);
    assert!(h.rt.state.ws.creating());
    h.advance(11.0);
    assert!(!h.rt.state.ws.creating());
    assert!(
        h.texts().contains("The runtime has not answered"),
        "{}",
        h.texts()
    );
}
