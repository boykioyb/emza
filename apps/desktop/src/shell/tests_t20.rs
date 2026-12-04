//! T20 (UI polish toward Rune's opencode demo): headless checks for the shell-level points.
//! Inset rounded content panel with no titlebar band, actions in the panel header, quiet
//! sidebar (no section labels; the thread-row meta test went with the thread rows, Lô 12), flat tabs, status inside the
//! panel, sidebar collapse to the rail and back.

use rune::{ElementInfo, Env, Key, KeyEvent, Mods, Runtime};

use emza_design_system::{radius, size};

use super::prefs::Prefs;
use super::state::{Connection, Phase, State};
use super::view::view;
use crate::workspace::state::Workspace;

const FRAME: f64 = 1.0 / 60.0;
const EPS: f32 = 0.5;

fn ready(size: (f32, f32)) -> Runtime<State> {
    let mut s = State::new(Phase::Ready, Prefs::default(), None);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    let mut r = Runtime::new(s, view, size, Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.frame(0.0);
    r.frame(FRAME);
    r
}

/// The fixture thread open with its chat: the thread screen (breadcrumb, tabs, transcript, composer).
fn ready_thread(size: (f32, f32)) -> Runtime<State> {
    let mut s = State::new(Phase::Ready, Prefs::default(), None);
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

/// Lô 17: the header says the tokens the thread used, in the secondary ink and with no cost, only when
/// they were measured; a run with no usage report (`MissingUsage`) leaves the header without a number,
/// as does the Settings screen. Nothing in the header is a "$".
#[test]
fn lo17_the_header_says_the_threads_tokens_only_when_they_were_measured() {
    let play = |r: &mut Runtime<State>| {
        r.update(|s, _| {
            let chat = s.chat.as_mut().expect("a chat");
            assert!(chat.finish_fixture(), "the run is over");
        });
        settle(r);
    };
    let mut r = ready_thread((1440.0, 900.0));
    play(&mut r);
    let tokens = info(&r, "header-tokens");
    assert_eq!(tokens.text.as_deref(), Some("165 tokens"));
    assert_eq!(
        tokens.text_color,
        Some(r.state.theme(true, false).text_secondary)
    );
    assert!(
        tokens
            .label
            .as_deref()
            .is_some_and(|l| l.contains("165") && l.contains("observed")),
        "named: {:?}",
        tokens.label
    );
    let header = info(&r, "toolbar").path;
    assert!(
        !r.elements()
            .iter()
            .any(|e| e.path.starts_with(&header)
                && e.text.as_deref().is_some_and(|t| t.contains('$'))),
        "no cost in the header"
    );
    assert!(
        info(&r, "inspector-toggle").rect[0] > tokens.rect[0] + tokens.rect[2],
        "the number is before the Inspector button"
    );
    // No usage report: no number.
    let mut s = State::new(Phase::Ready, Prefs::default(), None);
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    s.ws.open_thread(crate::inspector::view::FIXTURE_THREAD);
    s.chat = Some(
        crate::chat::Chat::from_fixture(crate::dev_source::Scenario::MissingUsage)
            .expect("fixture"),
    );
    let mut r = Runtime::new(s, view, (1440.0, 900.0), Env::new(true, 1.0));
    r.frame(0.0);
    r.frame(FRAME);
    play(&mut r);
    assert!(
        !has(&r, "header-tokens"),
        "an unknown is not drawn as a number"
    );
    // And not on the Settings screen, where the thread's number would have shown.
    let mut r = ready_thread((1440.0, 900.0));
    play(&mut r);
    assert!(has(&r, "header-tokens"), "it shows on the thread");
    r.update(|s, _| s.settings_open = true);
    settle(&mut r);
    assert!(
        !has(&r, "header-tokens"),
        "Settings shows no thread numbers"
    );
}

/// Lô 21: the toolbar has no back button (the mockup has none), so Esc has to be safe to press by
/// habit. A composer that has focus keeps Esc for itself (the kit's field takes it: it never reaches the
/// window), so the user is not taken out of the thread, and what was typed stays; the thread's chat
/// keeps its draft when the thread is left (`chat::live` parks it). With the focus elsewhere Esc is
/// back, as before.
#[test]
fn lo21_esc_does_not_leave_a_thread_while_a_draft_is_being_typed() {
    use crate::workspace::state::Route;
    let open_thread = || {
        let mut s = State::new(Phase::Ready, Prefs::default(), None);
        s.project = Some("Emza".into());
        s.connection = Some(Connection::Connected);
        s.ws = Workspace::fixture();
        s.chat = Some(
            crate::chat::Chat::from_fixture(crate::dev_source::Scenario::Normal).expect("fixture"),
        );
        let mut r = Runtime::new(s, view, (1108.0, 716.0), Env::new(true, 1.0));
        r.on_key = Some(super::actions::on_key);
        r.frame(0.0);
        r.frame(FRAME);
        click(&mut r, "card-t-fixture");
        settle(&mut r);
        assert!(matches!(r.state.ws.route, Some(Route::Thread(_))));
        r
    };
    let esc = |r: &mut Runtime<State>| {
        r.key(KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        });
        settle(r);
    };
    let on_thread = |r: &Runtime<State>| matches!(r.state.ws.route, Some(Route::Thread(_)));
    // A draft being typed in the focused composer: Esc stays, the draft is kept.
    let mut r = open_thread();
    r.update(|_, tx| tx.focus("composer-input", true));
    r.frame(FRAME);
    r.paste("dòng đang gõ dở".to_owned());
    r.frame(FRAME);
    assert_eq!(
        r.state.chat.as_ref().expect("chat").draft.text,
        "dòng đang gõ dở"
    );
    esc(&mut r);
    assert!(on_thread(&r), "Esc did not take the user out of the thread");
    assert_eq!(
        r.state.chat.as_ref().expect("chat").draft.text,
        "dòng đang gõ dở",
        "and the draft is still there"
    );
    // The focus elsewhere (here the first step of the path), a draft still in the composer: Esc is
    // back, and the draft stays with the thread's chat.
    let mut r = open_thread();
    r.update(|s, _| {
        s.chat.as_mut().expect("chat").draft = rune::TextEdit::new("để đó");
    });
    r.update(|_, tx| tx.focus("crumb-0", true));
    r.frame(FRAME);
    esc(&mut r);
    assert!(!on_thread(&r), "focus elsewhere: Esc goes back");
    assert_eq!(r.state.chat.as_ref().expect("chat").draft.text, "để đó");
}

/// Lô 21 (the mockup's frame): the sidebar's default width puts the panel where the mockup has it
/// (256: the sidebar's 248 and the panel's 8 pt inset), its groups stand under the label "GROUP", and
/// the fixtures' note is at the left of the status line, the link's health at the right.
#[test]
fn lo21_the_frame_has_the_mockups_sidebar_label_and_status_line() {
    let r = ready_thread((1108.0, 716.0));
    assert_eq!(super::layout::SIDEBAR_DEFAULT, 256.0);
    let panel = info(&r, "main-pane").rect;
    assert!(
        (panel[0] - 256.0).abs() < 1.5,
        "the panel starts at 256: {panel:?}"
    );
    let label = info(&r, "sidebar-section");
    assert_eq!(label.role, "heading");
    assert!(
        r.elements()
            .iter()
            .any(|e| e.path.starts_with(&format!("{}/", label.path))
                && e.text.as_deref() == Some("GROUPS")),
        "the label says GROUPS"
    );
    let first_group = info(&r, "group-g-shell").rect;
    assert!(
        label.rect[1] + label.rect[3] <= first_group[1] + 0.5,
        "GROUP is over its groups"
    );
    let note = info(&r, "fixture-note").rect;
    let health = info(&r, "status-health").rect;
    assert!(
        note[0] < health[0],
        "the note is at the left, the health at the right"
    );
    assert!(
        note[0] - panel[0] < 40.0,
        "at the panel's left padding: {note:?} in {panel:?}"
    );
}

/// Lô 21: the way back without a back button: the last step of the path is a button with a name, and
/// ⌘[ goes back too. The bar has no "Thread con" (Lô 22, ADR-0027): the UI makes no child threads.
#[test]
fn lo21_the_last_step_of_the_path_and_cmd_bracket_are_the_way_back() {
    let r = ready_thread((1108.0, 716.0));
    assert!(!has(&r, "nav-back"), "no back button");
    let step = info(&r, "crumb-0");
    assert_eq!(step.role, "button");
    assert!(step.focusable, "reachable by keyboard");
    assert_eq!(step.label.as_deref(), Some("Go to Thiết kế shell"));
    assert!(!has(&r, "thread-new-child"), "no Thread con on the bar");
    assert!(
        !r.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some("Thread con")
                || e.label.as_deref() == Some("Thread con")),
        "nothing on the screen offers a child thread"
    );
    // ⌘[ from a thread opened from the feed goes back to the feed.
    let mut s = State::new(Phase::Ready, Prefs::default(), None);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    s.chat = Some(
        crate::chat::Chat::from_fixture(crate::dev_source::Scenario::Normal).expect("fixture"),
    );
    let mut r = Runtime::new(s, view, (1108.0, 716.0), Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.frame(0.0);
    r.frame(FRAME);
    click(&mut r, "card-t-fixture");
    settle(&mut r);
    assert!(matches!(
        r.state.ws.route,
        Some(crate::workspace::state::Route::Thread(_))
    ));
    shortcut(&mut r, '[', false);
    settle(&mut r);
    assert!(matches!(
        r.state.ws.route,
        Some(crate::workspace::state::Route::Feed(_))
    ));
    // A child thread has no "Thread con" button.
    click(&mut r, "card-t-fixture");
    settle(&mut r);
    click(&mut r, "card-t-child-1");
    settle(&mut r);
    assert!(
        !has(&r, "thread-new-child"),
        "a child has no child threads of its own"
    );
}

fn settle(r: &mut Runtime<State>) {
    for _ in 0..30 {
        r.frame(FRAME);
    }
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

/// ⌘ and `c`, as the window's shortcuts hear it.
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

fn click(r: &mut Runtime<State>, key: &str) {
    let (x, y) = r
        .find(key)
        .unwrap_or_else(|| panic!("no hit point for {key}"));
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    r.frame(FRAME);
}

fn inside(inner: [f32; 4], outer: [f32; 4]) -> bool {
    inner[0] >= outer[0] - EPS
        && inner[1] >= outer[1] - EPS
        && inner[0] + inner[2] <= outer[0] + outer[2] + EPS
        && inner[1] + inner[3] <= outer[1] + outer[3] + EPS
}

/// Point 1: no titlebar band and no duplicated window title; the content is one rounded panel
/// inset by `PANEL_INSET` on top, right and bottom, with a hairline border.
#[test]
fn t20_content_is_an_inset_rounded_panel_without_titlebar_band() {
    let (w, h) = (1440.0, 900.0);
    let r = ready((w, h));
    assert!(!has(&r, "titlebar"), "no full-width titlebar band");
    assert!(!has(&r, "titlebar-title"), "no duplicated window title");
    let panel = info(&r, "main-pane");
    let [x, y, pw, ph] = panel.rect;
    assert!((y - size::PANEL_INSET).abs() < EPS, "top inset {y}");
    assert!(
        (w - (x + pw) - size::PANEL_INSET).abs() < EPS,
        "right inset {}",
        w - (x + pw)
    );
    assert!(
        (h - (y + ph) - size::PANEL_INSET).abs() < EPS,
        "bottom inset {}",
        h - (y + ph)
    );
    assert!(
        (panel.radius - radius::XL).abs() < EPS,
        "radius {}",
        panel.radius
    );
    assert!(panel.border_color.is_some(), "hairline border");
    // Filled panes sit inside the hairline instead of painting over it (found in the T20 HC
    // snap: the main pane's fill hid the panel's left and right border).
    let main = info(&r, "main").rect;
    assert!(
        main[0] > x + EPS,
        "main inside the left border: {} vs {x}",
        main[0]
    );
    assert!(
        main[0] + main[2] < x + pw - EPS,
        "main inside the right border: {} vs {}",
        main[0] + main[2],
        x + pw
    );
    // The sidebar shares the window background: T25, the kit's `shell` root (behind the sidebar
    // pane) has the same fill as the window root.
    assert_eq!(info(&r, "shell").fill, info(&r, "shell-root").fill);
    assert_ne!(panel.fill, info(&r, "shell-root").fill, "panel stands out");
}

/// Points 1 and 5: Inspector sits in the content panel header, on the same row as the breadcrumb
/// (Lô 15: there are no view tabs any more; Lô 17: ⌘K and Settings are not header buttons any more).
#[test]
fn t20_actions_and_breadcrumb_share_the_panel_header() {
    let r = ready_thread((1440.0, 900.0));
    let header = info(&r, "toolbar").rect;
    assert!(inside(header, info(&r, "main-pane").rect));
    for key in ["inspector-toggle", "thread-header", "crumb-project"] {
        assert!(
            inside(info(&r, key).rect, header),
            "{key} in content-header"
        );
    }
}

/// Lô 15: the thread screen has no view tabs (Chat was the only one that worked; the others were
/// disabled stand-ins) and no row of its own for them on a narrow panel.
#[test]
fn t20_the_thread_screen_has_no_view_tabs() {
    for size in [(1440.0, 900.0), (900.0, 700.0)] {
        let r = ready_thread(size);
        for key in ["thread-tabs", "thread-tabs-row", "segment0", "segment1"] {
            assert!(!has(&r, key), "{key} at {size:?}");
        }
        assert!(
            !r.elements()
                .iter()
                .any(|e| e.role == "tablist" && e.path.contains("thread-header")),
            "no tablist in the header"
        );
    }
}

/// Lô 15: the breadcrumb (project, group, thread) never pushes into the header's actions, however
/// narrow the window and however long the names: the names are cut, the buttons stay in view.
#[test]
fn t20_a_long_breadcrumb_is_cut_before_it_reaches_the_header_actions() {
    let long = "Một tên rất dài của một thread dùng để thử xem breadcrumb có bị cắt hay không";
    for size in [(420.0, 800.0), (560.0, 800.0), (900.0, 700.0)] {
        let mut r = ready_thread(size);
        r.update(|s, _| {
            for group in &mut s.ws.groups {
                group.title = long.to_owned();
            }
            s.project = Some(long.to_owned());
            s.ws.add_created(&emza_protocol::ThreadSummary {
                thread_id: "t-long".into(),
                group_id: crate::workspace::fixture::FIXTURE_GROUP.into(),
                title: long.into(),
                parent_id: None,
                created_at: Some("2026-12-01T09:00:00Z".into()),
                last_activity_at: Some("2026-12-01T09:00:00Z".into()),
                run_count: Some(0),
                child_count: Some(0),
                last_run_state: None,
            });
            s.ws.open_thread("t-long");
        });
        settle(&mut r);
        let header = info(&r, "thread-header").rect;
        let actions = info(&r, "inspector-toggle").rect;
        assert!(
            header[0] + header[2] <= actions[0] + 0.5,
            "{size:?}: the breadcrumb {header:?} ends before the actions at {:?}",
            actions
        );
        // Lô 21: the thread's own title is the page's heading, so the last step is the group's.
        let here = info(&r, "crumb-0").rect;
        assert!(
            here[2] > 40.0,
            "{size:?}: the last step keeps some width: {here:?}"
        );
        let last = r
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("crumb-0"))
            .expect("the group step")
            .rect;
        assert!(
            last[0] + last[2] <= header[0] + header[2] + 0.5,
            "{size:?}: inside the header"
        );
    }
}

/// Point 4: no section labels or "Sắp có" in the sidebar; actions are icon+label rows.
#[test]
fn t20_sidebar_has_no_section_labels_or_soon_tags() {
    let r = ready((1440.0, 900.0));
    let sidebar = info(&r, "sidebar").rect;
    for e in r.elements() {
        let Some(t) = e.text.as_deref() else { continue };
        if !inside(e.rect, sidebar) {
            continue;
        }
        for banned in ["Sắp có", "Cá nhân", "Groups", "Ghim"] {
            assert!(!t.contains(banned), "sidebar shows {banned:?} in {t:?}");
        }
    }
    // Lô 12: the sidebar's one action is "New group"; "New thread" is the feed's button.
    {
        let key = "new-group";
        let e = info(&r, key);
        // T25: kit `SidebarRow` (role `listitem`, not hand-set), still a Tab stop.
        assert_eq!(e.role, "listitem");
        assert!(e.focusable);
    }
    // Lô 15: no search field; "Find" is a kit row with a search glyph that opens the palette.
    assert!(!has(&r, "group-search"));
    assert!(has(&r, "sidebar-find"));
    assert!(r.find("sidebar-find/icon").is_some(), "with its glyph");
}

/// Point 7: the status line is the panel's footer, not a window-wide bar.
#[test]
fn t20_status_bar_is_inside_the_content_panel() {
    let r = ready((1440.0, 900.0));
    let panel = info(&r, "main-pane").rect;
    let bar = info(&r, "status-bar").rect;
    assert!(inside(bar, panel));
    assert!(
        (panel[1] + panel[3]) - (bar[1] + bar[3]) < 2.0,
        "status at the panel's bottom"
    );
    assert!(bar[0] > 0.0, "not window-wide");
}

/// Point 1: the collapse button at the top of the sidebar folds it to the rail (and remembers
/// it); the rail's sidebar button opens it again. T25: the button is the kit's `sidebar-toggle`
/// (at the end of the sidebar's title row, `sidebar-titlebar`), the closed pane is the rail.
#[test]
fn t20_sidebar_collapses_to_the_rail_and_expands_back() {
    let mut r = ready((1440.0, 900.0));
    let top = info(&r, "sidebar-titlebar").rect;
    assert!(inside(info(&r, "sidebar-toggle").rect, top));
    click(&mut r, "sidebar-toggle");
    settle(&mut r);
    assert!(r.state.sidebar_collapsed());
    assert!(!has(&r, "sidebar-titlebar"), "docked sidebar gone");
    assert!(has(&r, "rail-sidebar"));
    let collapsed_x = info(&r, "main-pane").rect[0];
    click(&mut r, "rail-sidebar");
    settle(&mut r);
    assert!(!r.state.sidebar_collapsed());
    assert!(has(&r, "sidebar-titlebar"));
    assert!(
        info(&r, "main-pane").rect[0] > collapsed_x,
        "panel moves back"
    );
}

/// Behaviour kept: Tab still walks sidebar → header actions/tabs → main, and ⌘K still opens
/// the palette from the new header location.
#[test]
fn t20_tab_order_and_shortcuts_survive_the_new_header() {
    let mut r = ready_thread((1440.0, 900.0));
    let mut seen = Vec::new();
    for _ in 0..40 {
        r.key(KeyEvent {
            key: Key::Tab,
            mods: Mods::default(),
        });
        r.frame(FRAME);
        if let Some(focused) = r.elements().into_iter().find(|e| e.focused) {
            // The composer is a kit field whose editor is keyed `input`.
            let k = if focused.path.split('/').any(|seg| seg == "composer-input") {
                Some("composer-input".to_owned())
            } else {
                focused.key
            };
            if let Some(k) = k
                && !seen.contains(&k)
            {
                seen.push(k);
            }
        }
    }
    let at = |k: &str| {
        seen.iter()
            .position(|s| s == k)
            .unwrap_or_else(|| panic!("{k} not in Tab order: {seen:?}"))
    };
    // T25: the kit builds the sidebar toggle as the last overlay of the frame, so Tab reaches it
    // after everything else instead of before the sidebar's rows (T25-F01, review.md).
    // T25-F01 (open for Design): the exact place, not just "is a Tab stop". The kit builds the toggle
    // inside `SplitView` as its last overlay and has no `tab_index` for it, and its title row
    // (`sidebar-titlebar`) takes no children, so it cannot be put in the normal flow (tried
    // `hide_sidebar_toggle()` + a kit `IconButton` in the project row: that moves the button off the
    // title row and loses its focus on collapse). It is the last stop of the window, after the
    // composer (and, from 1100 pt, after the docked inspector). If the kit gains `tab_index` for
    // `SidebarToggle`, this becomes `< new-thread`.
    assert_eq!(
        seen.last().map(String::as_str),
        Some("sidebar-toggle"),
        "the toggle is the last Tab stop: {seen:?}"
    );
    assert!(at("composer-input") < at("sidebar-toggle"));
    assert!(at("new-group") < at("crumb-0"));
    assert!(
        at("sidebar-find") < at("new-group")
            && at("new-group") < at("crumb-0")
            && at("crumb-0") < at("message-list")
    );
    assert!(at("message-list") < at("composer-input"));
    // Lô 17: the header holds Inspector only, after the breadcrumb; ⌘K and Settings are the sidebar's.
    assert!(at("crumb-0") < at("inspector-toggle"));
    r.key(KeyEvent {
        key: Key::Command('k'),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    });
    r.frame(FRAME);
    assert!(r.state.palette_open, "⌘K opens the palette");
}
