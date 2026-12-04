//! T19 (design system in the app shell): headless checks for every control the task changed.
//! Titlebar icon buttons, sidebar kit rows, thread header breadcrumb, theme from Appearance and the OS
//! reduced-motion flag, minimal Settings, ⌘K palette with thread switching, shortcuts.

use rune::{ElementInfo, Env, Key, KeyEvent, Mods, Runtime};

use super::prefs::Prefs;
use super::state::{Connection, Phase, State};
use super::view::view;
use crate::workspace::state::{Dialog, Workspace};

const FRAME: f64 = 1.0 / 60.0;

fn ready(size: (f32, f32), prefs: Prefs) -> Runtime<State> {
    let mut s = State::new(Phase::Ready, prefs, None);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    let mut r = Runtime::new(s, view, size, Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.frame(0.0);
    r.frame(FRAME);
    r
}

/// The fixture thread open with its chat (the thread screen: breadcrumb, transcript, composer).
fn ready_thread(size: (f32, f32), prefs: Prefs) -> Runtime<State> {
    let mut s = State::new(Phase::Ready, prefs, None);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    s.ws.open_thread(crate::inspector::view::FIXTURE_THREAD);
    s.chat = Some(
        crate::chat::Chat::from_fixture(crate::dev_source::Scenario::Normal).expect("fixture"),
    );
    let mut r = Runtime::new(s, view, size, Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.frame(0.0);
    r.frame(FRAME);
    r
}

fn info(r: &Runtime<State>, key: &str) -> ElementInfo {
    r.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element {key}"))
}

fn has(r: &Runtime<State>, key: &str) -> bool {
    r.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn click(r: &mut Runtime<State>, key: &str) {
    let (x, y) = r
        .find(key)
        .unwrap_or_else(|| panic!("no hit point for {key}"));
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    r.frame(FRAME);
}

fn shortcut(r: &mut Runtime<State>, c: char, shift: bool) {
    r.key(KeyEvent {
        key: Key::Command(c),
        mods: Mods {
            cmd: true,
            shift,
            ..Mods::default()
        },
    });
    r.frame(FRAME);
}

fn tab(r: &mut Runtime<State>) {
    r.key(KeyEvent {
        key: Key::Tab,
        mods: Mods::default(),
    });
    r.frame(FRAME);
}

/// Item 1: titlebar actions are icon buttons with an accessible name (tooltip text comes from
/// the same `IconButton`), not text; the old "appearance" text button is gone. T20: they live in
/// the content panel header (no titlebar band), so the bounds check uses `content-header`.
/// Lô 17: the header's only action is Inspector; ⌘K and Settings are the sidebar's rows (named, in
/// the Tab order) and the rail's icons, not header buttons.
#[test]
fn t19_titlebar_actions_are_named_icon_buttons() {
    let r = ready((1440.0, 800.0), Prefs::default());
    let e = info(&r, "inspector-toggle");
    assert_eq!(e.role, "button");
    assert_eq!(e.label.as_deref(), Some("Inspector"));
    assert!(e.focusable, "reachable by keyboard");
    assert!(e.text.is_none(), "an icon, not text");
    assert!(e.rect[2] >= 28.0 && e.rect[3] >= 28.0, "{:?}", e.rect);
    let bar = info(&r, "toolbar");
    assert!(e.rect[1] >= bar.rect[1] && e.rect[1] + e.rect[3] <= bar.rect[1] + bar.rect[3]);
    assert!(!has(&r, "appearance"));
    // The header does not repeat the sidebar's "Tìm ⌘K" and "Cài đặt ⌘,".
    for gone in ["palette-open", "settings-open"] {
        assert!(!has(&r, gone), "{gone} is not in the header any more");
    }
    let header = info(&r, "header-actions");
    assert_eq!(
        r.elements()
            .iter()
            .filter(|e| e.path.starts_with(&format!("{}/", header.path)) && e.role == "button")
            .count(),
        1,
        "one button in the header's actions"
    );
    for (key, name) in [("sidebar-find", "Find"), ("sidebar-settings", "Settings")] {
        let e = info(&r, key);
        assert!(e.focusable, "{key} is reachable by keyboard");
        assert!(
            e.label.as_deref().is_some_and(|l| l.contains(name)),
            "{key} is named {name}: {:?}",
            e.label
        );
    }
}

/// Item 1 + 7: the titlebar inspector button and ⌘⇧I open and close the same inspector.
#[test]
fn t19_inspector_toggle_button_and_shortcut_agree() {
    let mut r = ready((1440.0, 800.0), Prefs::default());
    assert!(!has(&r, "inspector"), "closed by default");
    click(&mut r, "inspector-toggle");
    assert!(r.state.inspector_open());
    assert!(has(&r, "inspector"));
    assert_eq!(info(&r, "inspector").rect[2], 360.0, "default width");
    shortcut(&mut r, 'i', true);
    assert!(!r.state.inspector_open());
    shortcut(&mut r, 'i', true);
    assert!(r.state.inspector_open());
    click(&mut r, "inspector-close");
    assert!(!r.state.inspector_open());
}

/// Item 2: the project shows as a heading. (Inbox / My Work / Calendar were disabled kit rows here
/// until Lô 13 took them out.) T20 replaced the "Cá nhân" / "Groups" headers and the
/// header icon actions with icon + label rows, as Point 4 asks. Lô 12: the sidebar's one action is
/// "New group"; "New thread" (⌘N) is the feed's button and the rail's.
#[test]
fn t19_sidebar_uses_kit_rows_and_icon_actions() {
    let r = ready((1440.0, 800.0), Prefs::default());
    let project = info(&r, "sidebar-project");
    assert_eq!(project.role, "button", "the project switcher (Lô 14.2)");
    assert_eq!(project.label.as_deref(), Some("Project Emza"));
    for key in ["inbox", "my-work", "calendar"] {
        assert!(!has(&r, key), "{key} is gone");
    }
    {
        let (key, name) = ("new-group", "New group");
        let e = info(&r, key);
        assert_eq!(e.label.as_deref(), Some(name));
        // T25: a kit `SidebarRow` is a `listitem` (the role is the kit's, not set by hand); it is
        // still a Tab stop that Return presses.
        assert_eq!(e.role, "listitem");
        assert!(e.focusable, "{key} is a Tab stop");
        assert!(
            r.find(&format!("{key}/icon")).is_some(),
            "{key} has an icon"
        );
    }
    assert!(!has(&r, "groups-header"));
    assert!(!has(&r, "personal-header"));
}

/// Item 3 (Lô 15): the header is one breadcrumb, project first with its badge, then the group and
/// the thread; no tab list. Every step but the last is a button.
#[test]
fn t19_thread_header_is_one_breadcrumb_with_the_project_first_and_no_tabs() {
    let mut r = ready((1440.0, 800.0), Prefs::default());
    assert!(!has(&r, "thread-tabs"), "the feed has no thread tabs");
    // The thread's chat, so the screen is the transcript with its title.
    r.update(|s, _| {
        s.chat = Some(
            crate::chat::Chat::from_fixture(crate::dev_source::Scenario::Normal).expect("fixture"),
        );
    });
    click(&mut r, "card-t-fixture");
    for _ in 0..30 {
        r.frame(FRAME);
    }
    let header = info(&r, "thread-header");
    assert_eq!(header.role, "heading");
    assert_eq!(
        header.label.as_deref(),
        Some("Emza › Shell design › Workspace shell scaffolding")
    );
    assert!(!has(&r, "thread-tabs"), "no tab list on a thread either");
    assert!(!has(&r, "segment0"));
    let project = info(&r, "crumb-project");
    // The project's badge: a tinted tile of 16 pt with its initial in the text colour.
    let under = |e: &ElementInfo| e.path.starts_with(&format!("{}/", project.path));
    let tile = r
        .elements()
        .into_iter()
        .find(|e| under(e) && e.fill.a > 0.0 && (e.rect[2] - 16.0).abs() < 0.5)
        .expect("the badge's tinted tile");
    let initial = r
        .elements()
        .into_iter()
        .find(|e| under(e) && e.text.as_deref() == Some("E"))
        .expect("the project's initial");
    assert!(
        initial.rect[0] >= tile.rect[0]
            && initial.rect[0] + initial.rect[2] <= tile.rect[0] + tile.rect[2],
        "the letter is on the tile"
    );
    let group = info(&r, "crumb-0");
    assert_eq!(group.role, "button", "a step is a button");
    assert!(
        group.rect[0] > project.rect[0] + project.rect[2],
        "after the project"
    );
    // Lô 21: the group's step has its badge (a tinted 16 pt tile with its initial), and the path
    // stops at it: the thread's own title is the heading of the page under the bar.
    let group_tile = r
        .elements()
        .into_iter()
        .find(|e| {
            e.path.starts_with(&format!("{}/", group.path))
                && e.fill.a > 0.0
                && (e.rect[2] - 16.0).abs() < 0.5
        })
        .expect("the group's badge");
    assert!(
        group_tile.rect[0] >= group.rect[0],
        "the badge is in the step"
    );
    assert!(!has(&r, "crumb-here"), "no step for the thread itself");
    assert!(!has(&r, "crumb-1"), "the path stops at the group");
    assert!(!has(&r, "nav-back"), "no back button on the bar");
    let title = info(&r, "thread-title");
    assert_eq!(title.text.as_deref(), Some("Workspace shell scaffolding"));
    assert_eq!(title.role, "heading");
    assert_eq!(title.text_style.expect("style").size, 22.0);
}

/// Item 5: contrast and density come from Settings, change the rendered UI at once and are
/// kept in the device prefs.
#[test]
fn t19_settings_switch_contrast_and_density_and_save_them() {
    let mut r = ready((1440.0, 800.0), Prefs::default());
    let row_before = info(&r, "sidebar-settings").rect[3];
    let colors = |r: &Runtime<State>| {
        (
            // T20: no titlebar title any more; the content panel paints the same theme.
            info(r, "main-pane").fill,
            info(r, "sidebar").fill,
            info(r, "main").fill,
        )
    };
    let standard = colors(&r);
    click(&mut r, "sidebar-settings");
    assert!(has(&r, "settings"));
    click(&mut r, "settings-contrast");
    assert!(r.state.prefs.high_contrast);
    click(&mut r, "settings-density/segment1");
    assert!(r.state.prefs.compact);
    // T22: Settings is a screen now (was a popover closed by `close_overlays`, removed); Esc
    // goes back to the thread, whose shell colours are compared.
    r.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    r.frame(FRAME);
    assert!(!r.state.settings_open);
    assert_ne!(colors(&r), standard, "high contrast repaints the shell");
    let row_after = info(&r, "sidebar-settings").rect[3];
    assert!(
        row_after < row_before,
        "compact rows {row_after} < {row_before}"
    );
    let saved = Prefs::decode(&r.state.prefs.encode());
    assert!(saved.high_contrast && saved.compact);
}

/// Item 5: the OS reduced-motion flag reaches the theme (Settings states it).
#[test]
fn t19_reduced_motion_follows_the_system() {
    let mut r = ready((1440.0, 800.0), Prefs::default());
    click(&mut r, "sidebar-settings");
    assert!(
        !info(&r, "settings-motion")
            .text
            .expect("text")
            .contains("· on")
    );
    r.set_system_reduced_motion(true);
    r.frame(FRAME);
    assert!(
        info(&r, "settings-motion")
            .text
            .expect("text")
            .contains("· on")
    );
}

/// Item 7: ⌘K lists commands and groups; picking a group opens its feed; ⌘N opens the dialog of
/// a new thread in the group on screen (Lô 12).
#[test]
fn t19_palette_switches_group_and_cmd_n_opens_the_thread_dialog() {
    let mut r = ready((1440.0, 800.0), Prefs::default());
    shortcut(&mut r, 'k', false);
    assert!(has(&r, "palette"));
    // T28: the rows are the kit PopupList's `palette-list-option-{id}` (they were `cmd-{id}`).
    for key in [
        "palette-list-option-new-thread",
        "palette-list-option-settings",
        "palette-list-option-group-g-jp",
    ] {
        assert!(has(&r, key), "{key}");
    }
    click(&mut r, "palette-list-option-group-g-jp");
    assert_eq!(r.state.ws.open_group_id(), Some("g-jp"));
    assert!(!has(&r, "palette"), "picking closes the palette");
    shortcut(&mut r, 'n', false);
    assert_eq!(
        r.state.ws.dialog,
        Some(Dialog::NewThread {
            group: "g-jp".into()
        }),
        "⌘N: a new thread in the group on screen"
    );
}

/// Item 7: Tab still walks sidebar → header → message list → composer slot → inspector.
#[test]
fn t19_tab_order_reaches_header_tabs_between_sidebar_and_messages() {
    let mut r = ready_thread((1440.0, 800.0), Prefs::default());
    click(&mut r, "inspector-toggle");
    let mut seen = Vec::new();
    for _ in 0..40 {
        tab(&mut r);
        if let Some(k) = r.presented_focus_key() {
            // The search and the composer are both a kit field whose editor is keyed `input`.
            let composer = r
                .elements()
                .into_iter()
                .any(|e| e.focused && e.path.split('/').any(|seg| seg == "composer-input"));
            seen.push(if composer {
                "composer-input".to_owned()
            } else {
                k.to_owned()
            });
        }
    }
    // The first Tab from the inspector button wraps through the inspector's own stops; the order
    // under test starts at the sidebar.
    let start = seen.iter().position(|k| k == "new-group").expect("sidebar");
    seen.drain(..start);
    let at = |k: &str| {
        seen.iter()
            .position(|s| s == k)
            .unwrap_or_else(|| panic!("{k} not in Tab order: {seen:?}"))
    };
    assert!(
        at("sidebar-settings") < at("crumb-0"),
        "sidebar before the header: {seen:?}"
    );
    assert!(at("crumb-0") < at("message-list"));
    assert!(at("message-list") < at("composer-input"));
    assert!(at("composer-input") < at("inspector-slot"));
}
