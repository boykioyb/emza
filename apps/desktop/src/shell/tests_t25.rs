//! T25 (shell, sidebar and header on the Rune kit, ADR-0017): headless checks of what the kit
//! frame and list added or changed. The traffic lights stay in `tests_lights.rs`, the kit
//! keyboard model of the list in `slice_tests::s2_3`, the old T19-T23 behaviours in their own files.
//!
//! Everything runs on the headless `Runtime` (offscreen): no real window, VoiceOver, trackpad or
//! system IME. The thread-menu tests (Menu key, Shift+F10, `ShowContextMenu`) went with the thread
//! rows in Lô 12: the group rows have no context menu.

use rune::{ElementInfo, Env, Key, KeyEvent, Mods, Runtime};

use super::layout::{SIDEBAR_DEFAULT, SIDEBAR_MAX};
use super::prefs::Prefs;
use super::state::{Connection, Phase, State};
use super::view::view;
use crate::workspace::state::Workspace;

const FRAME: f64 = 1.0 / 60.0;
const EPS: f32 = 0.5;
const WIDE: (f32, f32) = (1440.0, 900.0);

fn runtime_with(
    prefs: Prefs,
    path: Option<std::path::PathBuf>,
    size: (f32, f32),
) -> Runtime<State> {
    let mut s = State::new(Phase::Ready, prefs, path);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    let mut r = Runtime::new(s, view, size, Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.poll = Some(super::poll);
    r.frame(0.0);
    settle(&mut r);
    r
}

fn runtime(size: (f32, f32)) -> Runtime<State> {
    runtime_with(Prefs::default(), None, size)
}

fn settle(r: &mut Runtime<State>) {
    for _ in 0..30 {
        r.frame(FRAME);
    }
}

fn live(r: &Runtime<State>) -> Vec<ElementInfo> {
    r.elements().into_iter().filter(|e| !e.exiting).collect()
}

fn info(r: &Runtime<State>, key: &str) -> ElementInfo {
    live(r)
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"))
}

fn has(r: &Runtime<State>, key: &str) -> bool {
    live(r).iter().any(|e| e.key.as_deref() == Some(key))
}

fn click(r: &mut Runtime<State>, key: &str) {
    let (x, y) = r.find(key).unwrap_or_else(|| panic!("no hit point {key}"));
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    r.frame(FRAME);
}

fn key(r: &mut Runtime<State>, k: Key, mods: Mods) {
    r.key(KeyEvent { key: k, mods });
    settle(r);
}

fn plain(r: &mut Runtime<State>, k: Key) {
    key(r, k, Mods::default());
}

fn focused(r: &Runtime<State>) -> Option<String> {
    r.presented_focus_key().map(str::to_owned)
}

fn drag_grip(r: &mut Runtime<State>, grip: &str, dx: f32) {
    let (x, y) = r.find(grip).unwrap_or_else(|| panic!("no {grip}"));
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.frame(FRAME);
    r.pointer_move(x + dx, y);
    r.frame(FRAME);
    r.pointer_up(x + dx, y);
    settle(r);
}

/// The frame is the kit's `SplitView`: its panes and card, the sidebar toggle and the grips with
/// Vietnamese names, no shortcut hint on the toggle (⇧⌘B is not wired), and the grips are Tab stops.
#[test]
fn t25_frame_is_the_kit_split_view_with_vietnamese_names() {
    let r = runtime(WIDE);
    for k in [
        "shell",
        "split",
        "sidebar-pane",
        "main-pane",
        "toolbar",
        "sidebar",
    ] {
        assert!(has(&r, k), "{k}");
    }
    let toggle = info(&r, "sidebar-toggle");
    assert_eq!(toggle.label.as_deref(), Some("Thu gọn thanh bên"));
    assert!(
        !toggle.help.as_deref().unwrap_or("").contains('⌘'),
        "no unwired shortcut shown: {:?}",
        toggle.help
    );
    let grip = info(&r, "sidebar-grip");
    assert_eq!(grip.label.as_deref(), Some("Chỉnh độ rộng thanh bên"));
    assert_eq!(grip.role, "separator");
    assert!(grip.focusable);
    // The band is the kit's 48 pt: the header is 4 pt taller than T20's 44.
    assert!((info(&r, "toolbar").rect[3] - 48.0).abs() < EPS);
    // Inspector: the pane exists only while open, with the same kind of grip.
    assert!(!has(&r, "inspector-grip"));
    let mut r = runtime_with(
        Prefs {
            inspector_open: true,
            ..Prefs::default()
        },
        None,
        WIDE,
    );
    let grip = info(&r, "inspector-grip");
    assert_eq!(grip.label.as_deref(), Some("Chỉnh độ rộng inspector"));
    // ⌘⇧I closes it through the same PaneState.
    r.key(KeyEvent {
        key: Key::Command('i'),
        mods: Mods {
            cmd: true,
            shift: true,
            ..Mods::default()
        },
    });
    settle(&mut r);
    assert!(!r.state.inspector_open());
    assert!(!has(&r, "inspector-grip"));
}

/// The kit has no "drag ended" callback: after a drag, or the toggle, `sync_prefs` (called by the
/// frame poll) copies the panes into the prefs and writes them, once, when nothing is held.
#[test]
fn t25_widths_and_open_states_are_saved_after_a_drag_and_a_toggle() {
    let dir = std::env::temp_dir().join(format!("emza-t25-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("shell-prefs.txt");
    let mut r = runtime_with(Prefs::default(), Some(path.clone()), WIDE);
    assert_eq!(r.state.prefs.sidebar_w, SIDEBAR_DEFAULT);
    drag_grip(&mut r, "sidebar-grip", 40.0);
    assert_eq!(r.state.sidebar_pane.width(), SIDEBAR_DEFAULT + 40.0);
    assert_eq!(
        r.state.prefs.sidebar_w,
        SIDEBAR_DEFAULT + 40.0,
        "the poll saved the finished drag"
    );
    // Not while a drag is held.
    let (x, y) = r.find("sidebar-grip").expect("grip");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.frame(FRAME);
    r.pointer_move(x + 20.0, y);
    r.frame(FRAME);
    assert!(r.state.sidebar_pane.is_resizing());
    assert_ne!(
        r.state.prefs.sidebar_w,
        r.state.sidebar_pane.width(),
        "mid-drag nothing is written"
    );
    r.pointer_up(x + 20.0, y);
    settle(&mut r);
    assert_eq!(r.state.prefs.sidebar_w, r.state.sidebar_pane.width());
    // The inspector's open state goes through its pane and is saved too.
    r.key(KeyEvent {
        key: Key::Command('i'),
        mods: Mods {
            cmd: true,
            shift: true,
            ..Mods::default()
        },
    });
    settle(&mut r);
    assert!(r.state.prefs.inspector_open);
    // The file holds it (the write is on a worker thread).
    let mut saved = Prefs::default();
    for _ in 0..200 {
        saved = Prefs::load(&path);
        if saved.inspector_open && saved.sidebar_w == r.state.sidebar_pane.width() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(saved, r.state.current_prefs());
    let _ = std::fs::remove_dir_all(&dir);
}

/// New with the kit: dragging the sidebar's edge below half its minimum (100 pt) closes the pane,
/// as AppKit's split views do. Here that folds it to the rail (the saved "collapsed"), and the rail
/// button opens it again at the width it had.
#[test]
fn t25_dragging_the_sidebar_shut_folds_it_to_the_rail_and_back() {
    let mut r = runtime(WIDE);
    let width = r.state.sidebar_pane.width();
    drag_grip(&mut r, "sidebar-grip", -(width - 20.0));
    assert!(!r.state.sidebar_pane.is_open(), "closed by the drag");
    assert!(r.state.sidebar_collapsed());
    assert!(r.state.prefs.sidebar_collapsed, "saved as collapsed");
    assert!(has(&r, "rail-sidebar"), "the rail takes its place");
    assert!(!has(&r, "sidebar-grip"));
    click(&mut r, "rail-sidebar");
    settle(&mut r);
    assert!(r.state.sidebar_pane.is_open());
    assert_eq!(r.state.sidebar_pane.width(), width, "the width it had");
    assert!(!r.state.prefs.sidebar_collapsed);
}

/// The drawer (< 560, `GAP-09`) still closes with Esc and gives focus back to the button that
/// opened it; the sidebar's rows are the same kit list inside it.
#[test]
fn t25_drawer_closes_with_esc_and_returns_focus_to_its_button() {
    let mut r = runtime((480.0, 800.0));
    assert!(!has(&r, "sidebar-drawer"));
    click(&mut r, "drawer-toggle");
    settle(&mut r);
    assert!(r.state.drawer_open);
    assert!(has(&r, "sidebar-drawer"));
    assert!(has(&r, "group-g-shell"), "the kit list is in the drawer");
    assert!(
        (info(&r, "sidebar-drawer").rect[2] - SIDEBAR_DEFAULT).abs() < EPS,
        "drawer is the default sidebar width"
    );
    plain(&mut r, Key::Escape);
    assert!(!r.state.drawer_open, "Esc closes the drawer");
    assert!(!has(&r, "sidebar-drawer"));
    // A group picked in the drawer closes it and opens its feed.
    click(&mut r, "drawer-toggle");
    settle(&mut r);
    click(&mut r, "group-g-jp");
    settle(&mut r);
    assert!(!r.state.drawer_open);
    assert_eq!(r.state.ws.open_group_id(), Some("g-jp"));
}

/// ↑/↓ in the list move focus as they go, but they must not "open" the group (that would load its
/// feed for every row walked over): in the drawer the first ↓ used to close it. Arrows only move
/// the focus; Enter or Space (and a click) are the full open, which also closes the drawer.
#[test]
fn t25_arrows_in_the_drawer_move_focus_without_opening_and_enter_closes_it() {
    let mut r = runtime((480.0, 800.0));
    click(&mut r, "drawer-toggle");
    settle(&mut r);
    assert!(r.state.drawer_open);
    r.update(|_, tx| tx.focus("group-g-shell", true));
    settle(&mut r);
    plain(&mut r, Key::Down);
    assert_eq!(
        r.state.ws.open_group_id(),
        Some("g-shell"),
        "↓ does not open the next group"
    );
    assert!(
        r.state.drawer_open,
        "the drawer stays open while the user walks the list"
    );
    assert_eq!(focused(&r).as_deref(), Some("group-g-jp"));
    plain(&mut r, Key::Enter);
    assert!(
        !r.state.drawer_open,
        "Enter opens the group and closes the drawer"
    );
    assert_eq!(r.state.ws.open_group_id(), Some("g-jp"));
    // Settings: arrows do not leave the Settings screen, Enter does.
    let mut r = runtime(WIDE);
    r.update(|s, _| s.settings_open = true);
    settle(&mut r);
    r.update(|_, tx| tx.focus("sidebar-settings", true));
    settle(&mut r);
    r.update(|_, tx| tx.focus("group-g-shell", true));
    settle(&mut r);
    plain(&mut r, Key::Down);
    assert!(r.state.settings_open, "arrows leave Settings alone");
    plain(&mut r, Key::Enter);
    assert!(!r.state.settings_open, "Enter opens the group");
}

/// The sidebar's SIDEBAR_MAX is the pane's maximum, not just a layout clamp.
#[test]
fn t25_pane_ranges_are_the_layout_ranges() {
    let r = runtime(WIDE);
    assert_eq!(r.state.sidebar_pane.min_width(), super::layout::SIDEBAR_MIN);
    assert_eq!(r.state.sidebar_pane.max_width(), SIDEBAR_MAX);
    assert_eq!(
        r.state.inspector_pane.min_width(),
        super::layout::INSPECTOR_MIN
    );
    assert_eq!(
        r.state.inspector_pane.max_width(),
        super::layout::INSPECTOR_MAX
    );
}
