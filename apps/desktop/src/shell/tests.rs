//! Headless acceptance tests for S1 (`slice-1-screens.md` §2): S1-1…S1-6 plus shortcuts and states.

use emza_design_system::palette;
use rune::{ElementInfo, Env, Key, KeyEvent, Mods, Runtime};

use super::actions::{self, Shortcut, map_key};
use super::layout::{self, SIDEBAR_MAX};
use super::prefs::Prefs;
use super::state::{Appearance, Command, Phase, State};
use super::view::view;
use crate::workspace::state::Dialog;

/// The shortcuts that only change state (the others need focus: they run in `actions::on_key`).
fn apply(s: &mut State, sc: Shortcut) {
    match sc {
        Shortcut::Palette => actions::open_palette(s),
        Shortcut::Settings => actions::open_settings(s),
        Shortcut::ToggleInspector => {
            s.set_inspector_open(!s.inspector_open());
            s.save_prefs();
        }
        Shortcut::NewThread | Shortcut::Back => unreachable!("{sc:?} needs `on_key`"),
    }
}

fn rt(phase: Phase, size: (f32, f32)) -> Runtime<State> {
    rt_with(phase, size, Prefs::default())
}

fn rt_with(phase: Phase, size: (f32, f32), prefs: Prefs) -> Runtime<State> {
    let mut s = State::new(phase, prefs, None);
    if phase == Phase::Ready {
        s.project = Some("test".into());
        // The thread screen with its chat: breadcrumb, transcript, composer (Lô 12).
        s.ws = crate::workspace::state::Workspace::fixture();
        s.ws.open_thread(crate::inspector::view::FIXTURE_THREAD);
        s.chat = Some(
            crate::chat::Chat::from_fixture(crate::dev_source::Scenario::Normal).expect("fixture"),
        );
    }
    let mut r = Runtime::new(s, view, size, Env::new(true, 1.0));
    r.frame(0.0);
    r.frame(1.0 / 60.0);
    r
}

fn info(rt: &Runtime<State>, key: &str) -> Option<ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn click(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("no hit point for {key}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

fn press(rt: &mut Runtime<State>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
}

fn cmd(c: char, shift: bool) -> KeyEvent {
    KeyEvent {
        key: Key::Command(c),
        mods: Mods {
            cmd: true,
            shift,
            ..Mods::default()
        },
    }
}

// S1-1: frame is up on the first frame; skeleton + loading text, never a blank window.
#[test]
fn s1_1_loading_shows_frame_skeleton_and_status_text() {
    let r = rt(Phase::Loading, (1100.0, 720.0));
    // T20: the frame is the content panel and its header; there is no titlebar band any more.
    for k in ["toolbar", "sidebar", "main", "skeleton", "loading-text"] {
        assert!(info(&r, k).is_some(), "{k} missing in loading phase");
    }
    let t = info(&r, "loading-text")
        .and_then(|e| e.text)
        .unwrap_or_default();
    assert_eq!(t, "Đang kết nối runtime…");
}

// S1-2: at 560 and below nothing is clipped horizontally and the composer stays visible.
#[test]
fn s1_2_narrow_window_does_not_clip_composer_or_scroll_horizontally() {
    for w in [560.0_f32, 480.0, 400.0] {
        let r = rt(Phase::Ready, (w, 720.0));
        let c = info(&r, "composer").expect("composer");
        assert!(
            c.rect[0] >= -0.5 && c.rect[0] + c.rect[2] <= w + 0.5,
            "composer clipped at {w}: {:?}",
            c.rect
        );
        assert!(c.rect[3] >= 56.0, "composer shrank at {w}: {:?}", c.rect);
        for e in r.elements() {
            if e.exiting {
                continue;
            }
            assert!(
                e.rect[0] + e.rect[2] <= w + 0.5,
                "{:?} overflows {w}: {:?}",
                e.key,
                e.rect
            );
        }
    }
}

// S1-3: inspector closed on first launch; width/open persisted values are honoured.
#[test]
fn s1_3_inspector_closed_first_launch_and_prefs_applied() {
    let r = rt(Phase::Ready, (1440.0, 800.0));
    assert!(info(&r, "inspector").is_none());
    let r = rt_with(
        Phase::Ready,
        (1440.0, 800.0),
        Prefs {
            sidebar_w: 320.0,
            inspector_open: true,
            inspector_w: 400.0,
            ..Prefs::default()
        },
    );
    assert_eq!(info(&r, "sidebar").expect("sidebar").rect[2], 320.0);
    assert_eq!(info(&r, "inspector").expect("inspector").rect[2], 400.0);
}

/// S1-3 (T25): the sidebar's resize edge is the kit's grip (`sidebar-grip`, role `separator`, a Tab
/// stop): a drag widens it, the width is clamped to 200..360 and saved once the drag is over,
/// ←/→ step it by 16. Changed from the T11 handle: the key (was `sidebar-resize`) and the state
/// that is read (the kit's `PaneState`; `prefs` is updated by `sync_prefs` after the drag).
#[test]
fn s1_3_sidebar_resize_by_drag_and_keyboard_is_clamped_and_state_updates() {
    let mut r = rt(Phase::Ready, (1440.0, 800.0));
    let grip = info(&r, "sidebar-grip").expect("grip");
    assert_eq!(grip.role, "separator");
    assert!(grip.focusable, "the grip is a Tab stop");
    let (x, y) = r.find("sidebar-grip").expect("handle");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.frame(1.0 / 60.0);
    r.pointer_move(x + 60.0, y);
    r.frame(1.0 / 60.0);
    r.pointer_up(x + 60.0, y);
    r.frame(1.0 / 60.0);
    assert!(r.state.sidebar_pane.width() > layout::SIDEBAR_DEFAULT);
    assert!(r.state.sync_prefs(), "the finished drag is saved");
    assert_eq!(r.state.prefs.sidebar_w, r.state.sidebar_pane.width());
    let (x, y) = r.find("sidebar-grip").expect("handle");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.frame(1.0 / 60.0);
    r.pointer_move(x + 2000.0, y);
    r.frame(1.0 / 60.0);
    r.pointer_up(x + 2000.0, y);
    r.frame(1.0 / 60.0);
    assert_eq!(r.state.sidebar_pane.width(), SIDEBAR_MAX, "clamped");
    // keyboard
    click(&mut r, "sidebar-grip");
    let before = r.state.sidebar_pane.width();
    press(&mut r, Key::Left);
    assert_eq!(r.state.sidebar_pane.width(), before - 16.0);
}

#[test]
fn s1_3_inspector_toggle_shortcut_opens_and_closes() {
    let mut r = rt(Phase::Ready, (1440.0, 800.0));
    assert_eq!(map_key(&cmd('i', true)), Some(Shortcut::ToggleInspector));
    r.update(|s, _| apply(s, Shortcut::ToggleInspector));
    r.frame(1.0 / 60.0);
    assert!(info(&r, "inspector").is_some());
    r.update(|s, _| apply(s, Shortcut::ToggleInspector));
    r.frame(1.0);
    assert!(info(&r, "inspector").is_none());
}

// S1-4: contrast of primary and secondary text on every surface it sits on, both themes;
// appearance switch applies on the next frame.
#[test]
fn s1_4_text_contrast_meets_aa_in_both_themes() {
    for (n, p) in [("dark", palette(true)), ("light", palette(false))] {
        for (bg_name, bg) in [
            ("window", p.window),
            ("sidebar", p.sidebar),
            ("surface", p.surface),
        ] {
            for (fg_name, fg) in [("text", p.text), ("secondary", p.text_secondary)] {
                let c = fg.contrast(bg);
                assert!(c >= 4.5, "{n}: {fg_name} on {bg_name} = {c:.2}");
            }
        }
    }
}

// T19: the titlebar "appearance" text button is gone; the scheme is picked in Settings.
#[test]
fn s1_4_appearance_switch_is_immediate() {
    let mut r = rt(Phase::Ready, (1100.0, 720.0));
    assert!(r.state.dark(true));
    click(&mut r, "sidebar-settings");
    // T22: segments follow the Rune demo order (Tự động / Sáng / Tối, was Tự động / Tối / Sáng)
    // and the choice lives in the saved prefs (was `State::appearance`, session only).
    click(&mut r, "settings-scheme/segment2");
    assert_eq!(r.state.prefs.appearance, Appearance::Dark);
    click(&mut r, "settings-scheme/segment1");
    assert_eq!(r.state.prefs.appearance, Appearance::Light);
    assert!(!r.state.dark(true));
    r.frame(1.0 / 60.0);
    assert!(info(&r, "shell-root").is_some());
}

// S1-5: Tab walks sidebar → message list → composer → inspector, with the focus ring visible.
// Titlebar controls are window chrome and come first (the spec lists regions, not chrome).
#[test]
fn s1_5_tab_order_follows_regions_and_focus_is_visible() {
    let mut r = rt_with(
        Phase::Ready,
        (1440.0, 800.0),
        Prefs {
            inspector_open: true,
            ..Prefs::default()
        },
    );
    let mut order: Vec<String> = Vec::new();
    for _ in 0..24 {
        press(&mut r, Key::Tab);
        if let Some(k) = r.presented_focus_key() {
            // The search and the composer are both a kit field whose editor is keyed `input`.
            let in_composer = r
                .elements()
                .into_iter()
                .any(|e| e.focused && e.path.split('/').any(|seg| seg == "composer-input"));
            let name = if in_composer { "composer-input" } else { k };
            if order.first().map(String::as_str) == Some(name) && order.len() > 1 {
                break;
            }
            order.push(name.to_string());
            if !in_composer {
                let e = info(&r, k).expect("focused element");
                assert!(e.focus_visible, "no visible focus ring on {k}");
            }
        }
    }
    let pos = |k: &str| {
        order
            .iter()
            .position(|o| o == k)
            .unwrap_or_else(|| panic!("{k} not reachable: {order:?}"))
    };
    assert!(pos("sidebar-settings") < pos("message-list"));
    assert!(pos("message-list") < pos("composer-input"));
    assert!(pos("composer-input") < pos("inspector-slot"));
}

// S1-6: with nothing animating, frames far apart render identical geometry (no shimmer/spinner).
#[test]
fn s1_6_loading_skeleton_is_static() {
    let mut r = rt(Phase::Loading, (1100.0, 720.0));
    let snap = |r: &Runtime<State>| -> Vec<(Option<String>, [f32; 4], f32)> {
        r.elements()
            .into_iter()
            .map(|e| (e.key, e.rect, e.opacity))
            .collect()
    };
    let a = snap(&r);
    r.frame(0.5);
    r.frame(2.0);
    assert_eq!(a, snap(&r));
}

#[test]
fn empty_state_offers_create_project_and_sidebar_only_has_settings() {
    let mut r = rt(Phase::Empty, (1100.0, 720.0));
    let t = info(&r, "empty-state").expect("empty state");
    assert!(t.rect[2] > 0.0);
    assert!(info(&r, "create-project").is_some());
    assert!(info(&r, "sidebar-settings").is_some());
    assert!(info(&r, "sidebar-slot").is_none());
    assert!(info(&r, "composer-slot").is_none());
    click(&mut r, "create-project");
    assert_eq!(r.state.outbox, vec![Command::CreateProject]);
}

#[test]
fn runtime_down_banner_offers_restart_and_does_not_fake_data() {
    let mut r = rt(Phase::RuntimeDown, (1100.0, 720.0));
    assert!(info(&r, "banner-runtime-down").is_some());
    assert!(info(&r, "composer-slot").is_none());
    click(&mut r, "restart-runtime");
    assert_eq!(r.state.outbox, vec![Command::RestartRuntime]);
}

#[test]
fn unknown_connection_says_unknown_never_connected() {
    let r = rt(Phase::Ready, (1100.0, 720.0));
    assert!(info(&r, "connection-badge").is_none());
    let b = info(&r, "status-bar").expect("status bar");
    assert_eq!(b.label.as_deref(), Some("Chưa rõ"));
}

#[test]
fn shortcuts_map_and_apply() {
    assert_eq!(map_key(&cmd('k', false)), Some(Shortcut::Palette));
    assert_eq!(map_key(&cmd('n', false)), Some(Shortcut::NewThread));
    assert_eq!(map_key(&cmd('[', false)), Some(Shortcut::Back));
    assert_eq!(map_key(&cmd(',', false)), Some(Shortcut::Settings));
    assert_eq!(map_key(&cmd('x', false)), None);
    // ⌘N opens the dialog of a new thread in the group on screen; with no group, or no project,
    // nothing opens.
    let mut ready = State::new(Phase::Ready, Prefs::default(), None);
    ready.ws = crate::workspace::state::Workspace::fixture();
    let mut tx = rune::Tx::default();
    actions::new_thread(&mut ready, &mut tx);
    assert_eq!(
        ready.ws.dialog,
        Some(Dialog::NewThread {
            group: "g-shell".into()
        })
    );
    let mut no_group = State::new(Phase::Ready, Prefs::default(), None);
    actions::new_thread(&mut no_group, &mut tx);
    assert_eq!(no_group.ws.dialog, None, "no group on screen, no thread");
    let mut empty = State::new(Phase::Empty, Prefs::default(), None);
    empty.ws = crate::workspace::state::Workspace::fixture();
    actions::new_thread(&mut empty, &mut tx);
    assert_eq!(empty.ws.dialog, None, "no thread without a project");
}

#[test]
fn palette_and_settings_open_and_escape_closes() {
    let mut r = rt(Phase::Ready, (1100.0, 720.0));
    r.update(|s, _| apply(s, Shortcut::Palette));
    r.frame(1.0 / 60.0);
    assert!(info(&r, "palette").is_some());
    // T28: the rows are the kit PopupList's `{list}-option-{id}` (they were `cmd-{id}`).
    assert!(info(&r, "palette-list-option-new-thread").is_some());
    press(&mut r, Key::Escape);
    r.frame(0.5);
    assert!(!r.state.palette_open, "Esc closes the palette");
    r.update(|s, _| apply(s, Shortcut::Settings));
    r.frame(1.0 / 60.0);
    assert!(info(&r, "settings").is_some());
}

#[test]
fn drawer_mode_opens_sidebar_over_main_at_single_pane() {
    let mut r = rt(Phase::Ready, (500.0, 720.0));
    assert!(info(&r, "sidebar").is_none());
    click(&mut r, "drawer-toggle");
    assert!(r.state.drawer_open);
    assert!(info(&r, "sidebar").is_some());
}

#[test]
fn connection_status_lives_only_in_the_status_bar() {
    use super::state::Connection::{Connected, Disconnected, Reconnecting};
    for (c, want) in [
        (Connected, "Đã kết nối"),
        (Reconnecting, "Đang kết nối lại"),
        (Disconnected, "Mất kết nối"),
    ] {
        let mut r = rt(Phase::Ready, (1100.0, 720.0));
        r.update(|s, _| s.connection = Some(c));
        r.frame(1.0 / 60.0);
        assert!(info(&r, "connection-badge").is_none());
        assert_eq!(
            info(&r, "status-bar").and_then(|e| e.label).as_deref(),
            Some(want)
        );
    }
}

/// Native screenshot (T16c): the macOS traffic lights sat on "Emza · …". T20 has no titlebar
/// band: the lights sit over the sidebar's top row, whose controls start after them, and the
/// content panel header keeps clear of whatever part of them reaches it (rail) and of Windows'
/// caption buttons on the right (`Cx::chrome_insets`; none headless).
#[test]
fn window_controls_stay_clear_of_sidebar_top_and_panel_header() {
    // What macOS reports for the traffic lights over the 52 pt titlebar area, and room on the
    // right as Windows' caption buttons would take.
    let mut insets = rune::ChromeInsets::default();
    insets.leading = 76.0;
    insets.trailing = 138.0;
    insets.height = super::view::TITLEBAR_H;
    let mut r = rt(Phase::Ready, (1100.0, 720.0));
    r.set_chrome_insets(insets);
    r.frame(1.0 / 60.0);
    r.frame(1.0 / 60.0);
    // `target`: where layout settles; `rect` is still animating towards it.
    let collapse = info(&r, "sidebar-toggle").expect("collapse button");
    assert!(
        collapse.target[0] >= insets.leading,
        "sidebar control after the traffic lights: {:?}",
        collapse.target
    );
    let settings = info(&r, "sidebar-settings").expect("settings button");
    assert!(
        settings.target[0] + settings.target[2] <= 1100.0 - insets.trailing,
        "trailing button clear of caption buttons: {:?}",
        settings.target
    );
    // Rail: its header content starts after the traffic lights. Before T20-fix the panel itself
    // started inside their span (owner's screenshot, 2026-12-02); `tests_lights` now checks the
    // panel, the rail and every other window state against them.
    let mut r = rt(Phase::Ready, (700.0, 720.0));
    r.set_chrome_insets(insets);
    r.frame(1.0 / 60.0);
    r.frame(1.0 / 60.0);
    let crumb = info(&r, "thread-header").expect("breadcrumb");
    assert!(
        crumb.target[0] >= insets.leading,
        "breadcrumb after the traffic lights: {:?}",
        crumb.target
    );
}

/// Lô 19: the app loads the OpenCode theme's fonts (Inter variable and IBM Plex Mono), so the type the
/// theme sets (13 / 440 Inter) is drawn in its own face and not in Rune's built-in Inter.
#[test]
fn lo19_the_app_loads_the_themes_fonts() {
    let spec = super::app_spec();
    assert_eq!(spec.families, ("Inter", "IBM Plex Mono"));
    assert_eq!(
        spec.fonts.len(),
        3,
        "Inter variable and two Plex Mono weights"
    );
    assert!(
        spec.fonts.iter().all(|font| font.len() > 100_000),
        "real font files, not stubs"
    );
}
