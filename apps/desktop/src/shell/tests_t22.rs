//! T22: Settings is its own screen (a route of the content panel), laid out as the Rune settings
//! demo (`examples/settings`, `demo/settings-light.png`). Headless checks for the five points of
//! the task: (1) a route, not a popover, with every way in and out, the thread and its draft kept;
//! (2) only real settings (including the M3 account reference controls), unknown shown as
//! "Unknown"; (3) theme saved across restarts; (4) Tab
//! order, focus ring, names, Esc; (5) nothing else regresses (sidebar, inspector, minimum width).
//! The T21 popover control checks (segmented 28 pt / 13 pt, flat switch row, read-only motion)
//! moved here, asserted on the screen.
//!
//! These run on the headless `Runtime`, whose `on_key` is the window fallback; the app installs
//! the same `actions::on_key` with `App::on_key_capture` (before the focused control).

use std::path::PathBuf;
use std::time::Duration;

use emza_design_system::{Theme, radius, size, space};
use rune::{ElementInfo, Env, Ime, Key, KeyEvent, Mods, Runtime};

use super::prefs::{Appearance, Prefs};
use super::state::{Connection, Phase, State};
use super::view::view;
use crate::chat::Chat;
use crate::dev_source::Scenario;
use crate::inspector::view::FIXTURE_THREAD;
use crate::workspace::state::Workspace;

const FRAME: f64 = 1.0 / 60.0;
const EPS: f32 = 0.5;
const WIDE: (f32, f32) = (1440.0, 900.0);
/// Smallest window the shell is checked at (`tests_lights::MIN_W`).
const MIN_W: f32 = 420.0;
/// Composer field key (`chat::composer::INPUT`, private to `chat`).
const INPUT: &str = "composer-input";
/// The fixture thread whose chat and composer the debug build shows.
const THREAD: &str = FIXTURE_THREAD;
/// Another fixture group (`Workspace::fixture`).
const OTHER_GROUP: &str = "g-jp";

fn base(prefs: Prefs, path: Option<PathBuf>) -> State {
    let mut s = State::new(Phase::Ready, prefs, path);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    s
}

fn runtime(state: State, size: (f32, f32)) -> Runtime<State> {
    let mut r = Runtime::new(state, view, size, Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.frame(0.0);
    settle(&mut r);
    r
}

fn ready(prefs: Prefs) -> Runtime<State> {
    runtime(base(prefs, None), WIDE)
}

/// The fixture thread selected with its chat, the composer focused.
fn in_thread() -> Runtime<State> {
    let mut s = base(Prefs::default(), None);
    s.ws.open_thread(THREAD);
    s.chat = Some(Chat::from_fixture(Scenario::Normal).expect("valid fixture"));
    let mut r = runtime(s, WIDE);
    r.update(|_, tx| tx.focus(INPUT, true));
    settle(&mut r);
    assert!(composer_focused(&r), "composer focused");
    r
}

/// Focus is on the composer's editor (T26: the kit `TextArea`'s `input` inside `composer-input`).
fn composer_focused(r: &Runtime<State>) -> bool {
    r.elements()
        .into_iter()
        .any(|e| e.focused && !e.exiting && e.path.split('/').any(|seg| seg == INPUT))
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

/// Elements inside the one keyed `key` (not itself).
fn inside(r: &Runtime<State>, key: &str) -> Vec<ElementInfo> {
    let root = format!("{}/", info(r, key).path);
    live(r)
        .into_iter()
        .filter(|e| e.path.starts_with(&root))
        .collect()
}

/// The first element keyed `child` inside the one keyed `parent`.
fn within(r: &Runtime<State>, parent: &str, child: &str) -> ElementInfo {
    inside(r, parent)
        .into_iter()
        .find(|e| e.key.as_deref() == Some(child))
        .unwrap_or_else(|| panic!("no {child} in {parent}"))
}

fn click(r: &mut Runtime<State>, key: &str) {
    let (x, y) = r
        .find(key)
        .unwrap_or_else(|| panic!("no hit point for {key}"));
    click_at(r, x, y);
}

fn click_at(r: &mut Runtime<State>, x: f32, y: f32) {
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    r.frame(FRAME);
}

fn click_rect(r: &mut Runtime<State>, e: &ElementInfo) {
    click_at(r, e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0);
}

fn press(r: &mut Runtime<State>, key: Key, mods: Mods) {
    r.key(KeyEvent { key, mods });
    r.frame(FRAME);
}

fn shortcut(r: &mut Runtime<State>, c: char, shift: bool) {
    press(
        r,
        Key::Command(c),
        Mods {
            cmd: true,
            shift,
            ..Mods::default()
        },
    );
}

fn escape(r: &mut Runtime<State>) {
    press(r, Key::Escape, Mods::default());
}

fn tab(r: &mut Runtime<State>) {
    press(r, Key::Tab, Mods::default());
}

fn open_with_shortcut(r: &mut Runtime<State>) {
    shortcut(r, ',', false);
    settle(r);
    assert!(r.state.settings_open, "⌘, opens Settings");
}

fn theme(r: &Runtime<State>) -> Theme {
    r.state.theme(true, false)
}

fn right(e: &ElementInfo) -> f32 {
    e.rect[0] + e.rect[2]
}

fn bottom(e: &ElementInfo) -> f32 {
    e.rect[1] + e.rect[3]
}

fn center_x(e: &ElementInfo) -> f32 {
    e.rect[0] + e.rect[2] / 2.0
}

fn draft(r: &Runtime<State>) -> String {
    r.state.chat.as_ref().expect("chat").draft.text.clone()
}

/// Row of the sidebar group `id` (a kit `SidebarRow`, a `listitem` keyed `group-{id}`).
fn group_row(r: &Runtime<State>, id: &str) -> ElementInfo {
    info(r, &format!("group-{id}"))
}

/// (1) Settings replaces the main pane inside the content panel: a `main` landmark named
/// "Settings", no dialog, no inspector even when it is open, the sidebar where it was; the header
/// turns into back + centred title. Leaving brings the inspector back as it was.
#[test]
fn t22_settings_is_a_screen_in_the_content_panel_not_a_dialog() {
    let mut r = ready(Prefs {
        inspector_open: true,
        ..Prefs::default()
    });
    let sidebar = info(&r, "sidebar").rect;
    assert!(has(&r, "main") && has(&r, "inspector"));
    click(&mut r, "sidebar-settings");
    settle(&mut r);
    let screen = info(&r, "settings");
    assert_eq!(screen.role, "main");
    assert_eq!(screen.label.as_deref(), Some("Settings"));
    let panel = info(&r, "main-pane");
    assert!(
        screen.path.starts_with(&format!("{}/", panel.path)),
        "inside the content panel: {}",
        screen.path
    );
    assert!(
        screen.rect[0] >= panel.rect[0] - EPS && right(&screen) <= right(&panel) + EPS,
        "within the panel: {:?} in {:?}",
        screen.rect,
        panel.rect
    );
    assert!(
        !live(&r).iter().any(|e| e.role == "dialog"),
        "no popover or dialog"
    );
    assert!(!has(&r, "main"), "thread pane replaced");
    assert!(!has(&r, "inspector"), "no inspector on the Settings screen");
    assert!(r.state.inspector_open(), "inspector pref untouched");
    assert_eq!(info(&r, "sidebar").rect, sidebar, "sidebar unchanged");
    // T25: the title is the kit toolbar's centred `title` text (no heading role of its own); the
    // band is named by it.
    let header = info(&r, "toolbar");
    let title = within(&r, "toolbar", "title");
    assert_eq!(title.text.as_deref(), Some("Settings"));
    assert_eq!(header.label.as_deref(), Some("Settings"));
    assert!(
        (center_x(&title) - center_x(&header)).abs() < 1.0,
        "title centred: {} vs {}",
        center_x(&title),
        center_x(&header)
    );
    let back = info(&r, "settings-back");
    assert_eq!(back.label.as_deref(), Some("Back"));
    assert!(back.rect[0] < title.rect[0], "back button leads");
    escape(&mut r);
    settle(&mut r);
    assert!(!r.state.settings_open);
    assert!(
        has(&r, "main") && has(&r, "inspector"),
        "thread and inspector back"
    );
}

/// (1) Every entry point opens the same screen: ⌘, , the sidebar row, the ⌘K item and the rail
/// button; none leaves the palette open. (Lô 17: the header has no Settings button any more.)
#[test]
fn t22_every_entry_point_opens_the_same_screen() {
    let check = |r: &Runtime<State>, how: &str| {
        assert!(r.state.settings_open, "{how} opens Settings");
        assert!(!r.state.palette_open, "{how}: palette closed");
        assert_eq!(info(r, "settings").role, "main", "{how}");
    };
    let mut r = ready(Prefs::default());
    open_with_shortcut(&mut r);
    check(&r, "⌘,");

    let mut r = ready(Prefs::default());
    click(&mut r, "sidebar-settings");
    settle(&mut r);
    check(&r, "sidebar row");

    let mut r = ready(Prefs::default());
    shortcut(&mut r, 'k', false);
    settle(&mut r);
    assert!(r.state.palette_open);
    // T28: the row key is the kit PopupList's (it was `cmd-settings`).
    click(&mut r, "palette-list-option-settings");
    settle(&mut r);
    check(&r, "⌘K item");

    let mut r = runtime(base(Prefs::default(), None), (700.0, 700.0));
    click(&mut r, "rail-settings");
    settle(&mut r);
    check(&r, "rail button");
}

/// (1) Esc and the back button return to the same thread with the composer draft as typed, and
/// focus goes back to the composer; while on Settings the composer is not shown.
#[test]
fn t22_escape_and_back_return_to_the_thread_with_the_draft_and_focus() {
    let mut r = in_thread();
    r.ime(Ime::Commit("Bản nháp T22".into()));
    r.frame(FRAME);
    assert_eq!(draft(&r), "Bản nháp T22");

    open_with_shortcut(&mut r);
    assert!(!has(&r, INPUT), "composer hidden on Settings");
    assert_eq!(
        r.presented_focus_key(),
        Some("settings-back"),
        "focus moves to the back button"
    );
    assert!(
        info(&r, "settings-back").focus_visible,
        "opened by keys: ring"
    );
    escape(&mut r);
    settle(&mut r);
    assert!(!r.state.settings_open, "Esc goes back");
    assert_eq!(r.state.ws.open_thread_id(), Some(THREAD), "same thread");
    assert!(has(&r, INPUT));
    assert_eq!(draft(&r), "Bản nháp T22", "draft kept");
    assert!(composer_focused(&r), "focus back on composer");

    // Typing still lands in the draft (IME path, T13).
    r.ime(Ime::Commit(" tiếp".into()));
    r.frame(FRAME);
    assert_eq!(draft(&r), "Bản nháp T22 tiếp");

    click(&mut r, "sidebar-settings");
    settle(&mut r);
    assert!(r.state.settings_open);
    click(&mut r, "settings-back");
    settle(&mut r);
    assert!(!r.state.settings_open, "back button goes back");
    assert_eq!(r.state.ws.open_thread_id(), Some(THREAD));
    assert_eq!(draft(&r), "Bản nháp T22 tiếp", "draft kept");
}

/// (1) Picking a group, ⌘N and ⌘⇧I (or the inspector button) leave Settings for the screen under.
#[test]
fn t22_group_new_thread_and_inspector_leave_settings() {
    let mut r = ready(Prefs::default());
    open_with_shortcut(&mut r);
    let row = group_row(&r, OTHER_GROUP);
    click_rect(&mut r, &row);
    settle(&mut r);
    assert!(!r.state.settings_open, "picking a group leaves Settings");
    assert_eq!(r.state.ws.open_group_id(), Some(OTHER_GROUP));

    open_with_shortcut(&mut r);
    shortcut(&mut r, 'n', false);
    settle(&mut r);
    assert!(!r.state.settings_open, "⌘N leaves Settings");
    assert!(r.state.ws.dialog.is_some(), "and opens the thread dialog");
    r.state.ws.cancel_dialog();

    open_with_shortcut(&mut r);
    shortcut(&mut r, 'i', true);
    settle(&mut r);
    assert!(!r.state.settings_open, "⌘⇧I leaves Settings");
    assert!(
        r.state.inspector_open() && has(&r, "inspector"),
        "and shows the inspector"
    );

    shortcut(&mut r, 'i', true);
    settle(&mut r);
    assert!(!r.state.inspector_open());
    open_with_shortcut(&mut r);
    click(&mut r, "inspector-toggle");
    settle(&mut r);
    assert!(!r.state.settings_open && r.state.inspector_open());
    assert!(
        has(&r, "inspector"),
        "button leaves Settings and keeps the inspector"
    );
}

/// (1) On the Settings screen the sidebar's "Settings" row is the selected one; the open group
/// loses its selection pill and gets it back on return.
#[test]
fn t22_sidebar_marks_settings_as_the_current_place() {
    let mut r = ready(Prefs::default());
    settle(&mut r);
    let open = group_row(&r, "g-shell").fill;
    let plain = group_row(&r, OTHER_GROUP).fill;
    assert_ne!(open, plain, "the open group has its pill");
    assert!(!settings_row_selected(&r));

    open_with_shortcut(&mut r);
    assert!(settings_row_selected(&r), "Cài đặt row selected");
    assert_eq!(
        group_row(&r, "g-shell").fill,
        plain,
        "group row not selected"
    );
    assert_eq!(
        r.state.ws.open_group_id(),
        Some("g-shell"),
        "selection kept"
    );

    escape(&mut r);
    settle(&mut r);
    assert!(!settings_row_selected(&r));
    assert_eq!(group_row(&r, "g-shell").fill, open, "group selected again");
}

fn settings_row_selected(r: &Runtime<State>) -> bool {
    let row = info(r, "sidebar-settings");
    row.item_selected
        || inside(r, "sidebar-settings")
            .iter()
            .any(|e| e.item_selected)
}

/// (2) Only settings the app has: theme, density, high contrast, the account reference controls of
/// M3, reduced motion (read-only) and the runtime link (read-only). No invented rows (launch at
/// login, accent), no paths or secrets;
/// a link state the app does not know reads "Unknown".
#[test]
fn t22_only_real_settings_and_unknown_is_shown() {
    let mut r = ready(Prefs::default());
    r.update(|s, _| s.connection = None);
    open_with_shortcut(&mut r);
    // Rows are the cards' children other than the hairlines; each is named by its label.
    let cards: Vec<String> = inside(&r, "settings")
        .into_iter()
        .filter(|e| e.key.as_deref() == Some("card"))
        .map(|e| format!("{}/", e.path))
        .collect();
    let labels: Vec<String> = inside(&r, "settings")
        .into_iter()
        .filter(|e| {
            cards.iter().any(|c| {
                e.path
                    .strip_prefix(c.as_str())
                    .is_some_and(|rest| !rest.contains('/'))
            }) && !e.key.as_deref().is_some_and(|k| k.starts_with("sep"))
        })
        .filter_map(|e| e.label)
        .collect();
    assert_eq!(
        labels,
        [
            "Theme",
            "Density",
            "High contrast",
            "Language",
            "Accounts",
            "Providers",
            "Current assistant",
            "Providers",
            "Reduce motion",
            "Runtime",
            "Status"
        ]
    );
    let captions: Vec<String> = inside(&r, "settings")
        .into_iter()
        .filter(|e| e.key.as_deref() == Some("title"))
        .filter_map(|e| e.text)
        .collect();
    assert_eq!(
        captions,
        [
            "Appearance",
            "Language",
            "Accounts",
            "Assistant",
            "Motion",
            "Connection",
        ]
    );
    let texts: Vec<String> = inside(&r, "settings")
        .into_iter()
        .filter_map(|e| e.text.or(e.label))
        .collect();
    for banned in [
        "Launch",
        "login",
        "Start",
        "Accent",
        "Màu nhấn",
        "/",
        ".sock",
        "token",
        "Token",
    ] {
        assert!(
            !texts.iter().any(|t| t.contains(banned)),
            "no {banned:?} on Settings: {texts:?}"
        );
    }
    assert_eq!(
        within(&r, "settings-link", "value").text.as_deref(),
        Some("Unknown"),
        "no link state yet"
    );
    assert_eq!(
        within(&r, "settings-runtime", "value").text.as_deref(),
        Some("Simulated data"),
        "debug build without a daemon shows the fixtures"
    );
    r.update(|s, _| s.connection = Some(Connection::Reconnecting));
    settle(&mut r);
    assert_eq!(
        within(&r, "settings-link", "value").text.as_deref(),
        Some("Reconnecting")
    );
    for key in ["settings-runtime", "settings-link", "settings-motion-row"] {
        assert!(!info(&r, key).focusable, "{key} is read-only");
    }
}

/// (3) Theme picked on the screen is saved to the prefs file and read back on the next start:
/// the new window comes up in that scheme with the same segment selected.
#[test]
fn t22_theme_is_saved_and_read_back_after_a_restart() {
    let dir = std::env::temp_dir().join(format!("emza-t22-theme-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("shell-prefs.txt");

    let mut r = runtime(base(Prefs::default(), Some(path.clone())), WIDE);
    assert_eq!(r.state.prefs.appearance, Appearance::System);
    open_with_shortcut(&mut r);
    let dark = segment(&r, "settings-scheme", "Dark");
    click_rect(&mut r, &dark);
    settle(&mut r);
    assert_eq!(r.state.prefs.appearance, Appearance::Dark);
    assert!(r.state.dark(false), "dark even on a light system");
    let saved = wait_for(&path, |p| p.appearance == Appearance::Dark);
    assert_eq!(saved.appearance, Appearance::Dark);

    // "Restart": a new window from what is on disk, on a light system.
    let mut s = base(saved, Some(path.clone()));
    s.settings_open = true;
    let mut r = Runtime::new(s, view, WIDE, Env::new(false, 1.0));
    r.frame(0.0);
    settle(&mut r);
    assert!(r.state.dark(false));
    assert_eq!(
        info(&r, "settings").fill,
        r.state.theme(false, false).grouped().0,
        "drawn dark"
    );
    assert!(selected_segment(&r, "settings-scheme").contains("Dark"));

    let light = segment(&r, "settings-scheme", "Light");
    click_rect(&mut r, &light);
    settle(&mut r);
    let saved = wait_for(&path, |p| p.appearance == Appearance::Light);
    assert_eq!(saved.appearance, Appearance::Light);
    let auto = segment(&r, "settings-scheme", "Auto");
    click_rect(&mut r, &auto);
    settle(&mut r);
    let saved = wait_for(&path, |p| p.appearance == Appearance::System);
    assert_eq!(saved.appearance, Appearance::System);
    let _ = std::fs::remove_dir_all(&dir);
}

/// `save_async` writes on a thread: read the file until `done` holds (at most about a second).
fn wait_for(path: &std::path::Path, done: impl Fn(&Prefs) -> bool) -> Prefs {
    for _ in 0..200 {
        let p = Prefs::load(path);
        if done(&p) {
            return p;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    Prefs::load(path)
}

fn segment(r: &Runtime<State>, control: &str, name: &str) -> ElementInfo {
    inside(r, control)
        .into_iter()
        .find(|e| {
            e.key.as_deref().is_some_and(|k| k.starts_with("segment"))
                && !e.key.as_deref().is_some_and(|k| k.contains('/'))
                && e.label.as_deref().or(e.text.as_deref()) == Some(name)
        })
        .or_else(|| {
            // Segments may carry their name only on the inner label text.
            let label = inside(r, control)
                .into_iter()
                .find(|e| e.key.as_deref() == Some("label") && e.text.as_deref() == Some(name))?;
            let parent = label.path.rsplit_once('/')?.0.to_owned();
            live(r).into_iter().find(|e| e.path == parent)
        })
        .unwrap_or_else(|| panic!("no segment {name} in {control}"))
}

/// Text of the segment under the selection pill.
fn selected_segment(r: &Runtime<State>, control: &str) -> String {
    let pill = within(r, control, "indicator");
    inside(r, control)
        .into_iter()
        .filter(|e| e.key.as_deref() == Some("label"))
        .find(|e| center_x(e) > pill.rect[0] && center_x(e) < right(&pill))
        .and_then(|e| e.text)
        .unwrap_or_default()
}

/// (4) Keyboard: opened by keys, focus lands on the back button with its ring; Tab then walks
/// the header actions and the controls in reading order (theme, density, high contrast), each
/// with a visible ring; every focusable thing on the screen and in its header has a name; Esc
/// closes from any of them.
#[test]
fn t22_tab_order_focus_ring_names_and_escape() {
    let mut r = in_thread();
    open_with_shortcut(&mut r);
    assert_eq!(r.presented_focus_key(), Some("settings-back"));
    // A segmented control's Tab stop is its selected segment (`segment0`, arrows move inside), so
    // a stop is named by the control around it.
    let controls = [
        "settings-back",
        "sidebar-find",
        "inspector-toggle",
        "sidebar-settings",
        "settings-scheme",
        "settings-density",
        "settings-contrast",
    ];
    let mut seen: Vec<String> = Vec::new();
    let mut paths: Vec<String> = Vec::new();
    for _ in 0..40 {
        tab(&mut r);
        let Some(focused) = live(&r).into_iter().find(|e| e.focused) else {
            continue;
        };
        if paths.contains(&focused.path) {
            break;
        }
        let name = controls
            .iter()
            .find(|c| focused.path.split('/').any(|part| part == **c))
            .map_or_else(
                || focused.key.clone().unwrap_or_default(),
                |c| (*c).to_owned(),
            );
        assert!(focused.focus_visible, "{name} shows its ring");
        paths.push(focused.path);
        seen.push(name);
    }
    eprintln!("T22 Tab order from the back button: {seen:?}");
    let at = |key: &str| {
        seen.iter()
            .position(|k| k == key)
            .unwrap_or_else(|| panic!("{key} not reached by Tab: {seen:?}"))
    };
    // Lô 17: the header's only action is Inspector (⌘K and Settings are the sidebar's rows, which Tab
    // reaches after the screen's own controls); the sidebar's two rows are still Tab stops.
    let order = [
        at("inspector-toggle"),
        at("settings-scheme"),
        at("settings-density"),
        at("settings-contrast"),
    ];
    let _ = (at("sidebar-find"), at("sidebar-settings"));
    assert!(
        order.windows(2).all(|w| w[0] < w[1]),
        "reading order: {seen:?}"
    );
    for e in inside(&r, "settings")
        .into_iter()
        .chain(inside(&r, "toolbar"))
        .filter(|e| e.focusable)
    {
        assert!(
            e.label.as_deref().is_some_and(|l| !l.trim().is_empty()),
            "{:?} at {} has an accessible name",
            e.key,
            e.path
        );
    }
    // Esc from a control on the screen still goes back.
    r.update(|_, tx| tx.focus("settings-density", true));
    settle(&mut r);
    escape(&mut r);
    settle(&mut r);
    assert!(!r.state.settings_open, "Esc from a control goes back");
}

/// (1)(5) Rune demo layout at 1440: one centred column at most `SETTINGS_COLUMN` wide; each section
/// a secondary caption `SM` over a radius-12 card with a hairline, sections `XL` apart; rows
/// `SETTING_ROW` tall (compact: `SETTING_ROW_COMPACT`) with the label left and the control right,
/// inset hairlines between them; grouped page/card fills in dark, light and high contrast.
#[test]
fn t22_layout_follows_the_rune_settings_demo() {
    for (dark, hc) in [(true, false), (false, false), (true, true)] {
        let mut r = runtime(
            base(
                Prefs {
                    appearance: if dark {
                        Appearance::Dark
                    } else {
                        Appearance::Light
                    },
                    high_contrast: hc,
                    ..Prefs::default()
                },
                None,
            ),
            WIDE,
        );
        open_with_shortcut(&mut r);
        let t = r.state.theme(true, false);
        let mode = format!("dark={dark} hc={hc}");
        let (page, card_fill) = t.grouped();
        let screen = info(&r, "settings");
        assert_eq!(screen.fill, page, "{mode} page");
        // T25: the card is the kit's (window tone); the grouped page fills the screen under the
        // toolbar, the toolbar and the status bar stay on the card (they were on the page in T22).
        assert_eq!(
            info(&r, "main-pane").fill,
            t.window,
            "{mode} the card is the window tone"
        );
        let column = info(&r, "settings-column");
        assert!(
            column.rect[2] <= size::SETTINGS_COLUMN + EPS,
            "{mode} column"
        );
        assert!(
            (center_x(&column) - center_x(&screen)).abs() < 1.0,
            "{mode} column centred"
        );
        assert!(
            (column.rect[1] - screen.rect[1] - space::XL).abs() < EPS,
            "{mode} top padding XL"
        );
        let sections = [
            "settings-appearance",
            "settings-language-section",
            "settings-accounts-section",
            "settings-bot-section",
            "settings-motion-section",
            "settings-connection",
        ];
        for pair in sections.windows(2) {
            let (a, b) = (info(&r, pair[0]), info(&r, pair[1]));
            assert!(
                (b.rect[1] - bottom(&a) - space::XL).abs() < EPS,
                "{mode} sections XL apart"
            );
        }
        for key in sections {
            let section = info(&r, key);
            assert_eq!(section.role, "group", "{mode} {key}");
            let caption = within(&r, key, "title");
            assert_eq!(caption.role, "heading");
            assert_eq!(caption.text_color, Some(t.text_secondary), "{mode} caption");
            assert!(
                caption.text_style.as_ref().expect("style").size <= 12.0,
                "caption size"
            );
            let card = within(&r, key, "card");
            assert!(
                (card.rect[1] - bottom(&caption) - space::SM).abs() < EPS,
                "{mode} caption SM over card"
            );
            assert!(
                (caption.rect[0] - card.rect[0] - space::MD).abs() < EPS,
                "{mode} caption inset as the rows"
            );
            assert_eq!(card.fill, card_fill, "{mode} card fill");
            assert_eq!(card.radius, radius::XL, "{mode} card radius 12");
            assert!(card.border_color.is_some(), "{mode} card edge");
            assert!(
                (card.rect[2] - column.rect[2]).abs() < EPS,
                "{mode} card spans the column"
            );
        }
        if !dark && !hc {
            assert_ne!(page, card_fill, "light: white card on a grey page");
        }
        let rows = [
            "settings-theme",
            "settings-density-row",
            "settings-contrast",
            "settings-motion-row",
            "settings-runtime",
            "settings-link",
        ];
        for key in rows {
            let row = info(&r, key);
            assert!(
                (row.rect[3] - size::SETTING_ROW).abs() < EPS,
                "{mode} {key} height {}",
                row.rect[3]
            );
            let label = within(&r, key, "label");
            assert_eq!(label.text_color, Some(t.text), "{mode} {key} primary label");
            assert_eq!(label.text_style.as_ref().expect("style").size, 13.0);
            assert!(
                (label.rect[0] - row.rect[0] - space::MD).abs() < EPS,
                "{mode} {key} label left"
            );
            let last = inside(&r, key)
                .into_iter()
                .filter(|e| e.path.matches('/').count() == row.path.matches('/').count() + 1)
                .max_by(|a, b| right(a).total_cmp(&right(b)))
                .expect("control");
            assert!(
                (right(&last) - (right(&row) - space::MD)).abs() < 1.0,
                "{mode} {key} control right: {} vs {}",
                right(&last),
                right(&row)
            );
        }
        let (edge_w, _) = t.hairline();
        for sep in ["sep0", "sep1"] {
            let line = within(&r, "settings-appearance", sep);
            assert!((line.rect[3] - edge_w).abs() < EPS, "{mode} {sep} hairline");
            let card = within(&r, "settings-appearance", "card");
            assert!(
                (line.rect[0] - card.rect[0] - space::XS - space::MD).abs() < EPS,
                "{mode} {sep} inset"
            );
        }
        assert!(
            !inside(&r, "settings-motion-section")
                .iter()
                .any(|e| e.key.as_deref() == Some("sep0")),
            "{mode} no divider under a single row"
        );
    }
    let mut r = ready(Prefs {
        compact: true,
        ..Prefs::default()
    });
    open_with_shortcut(&mut r);
    assert!(
        (info(&r, "settings-theme").rect[3] - size::SETTING_ROW_COMPACT).abs() < EPS,
        "compact rows"
    );
}

/// (2)(5) T21 control checks, now on the screen: segmented controls 28 pt tall with 13 pt labels
/// and a clear selection pill; the high-contrast row is one switch (white knob, outlined off
/// track) toggled from the switch or the row; motion is read-only and follows the OS.
#[test]
fn t22_controls_segmented_switch_and_motion() {
    let mut r = ready(Prefs::default());
    open_with_shortcut(&mut r);
    let t = theme(&r);
    for key in ["settings-scheme", "settings-density"] {
        let seg = info(&r, key);
        assert!(
            (seg.rect[3] - 28.0).abs() < EPS,
            "{key} height {}",
            seg.rect[3]
        );
        let labels: Vec<ElementInfo> = inside(&r, key)
            .into_iter()
            .filter(|e| e.key.as_deref() == Some("label"))
            .collect();
        assert!(labels.len() >= 2, "{key} segments");
        for l in &labels {
            assert_eq!(
                l.text_style.as_ref().expect("style").size,
                13.0,
                "{key} 13 pt"
            );
            assert!(!l.text_cut, "{key} {:?} not cut", l.text);
        }
        let pill = within(&r, key, "indicator");
        assert_ne!(pill.fill, seg.fill, "{key} pill differs from the track");
    }
    assert!(selected_segment(&r, "settings-scheme").contains("Auto"));
    assert!(selected_segment(&r, "settings-density").contains("Comfortable"));
    let theme_help = info(&r, "settings-scheme");
    assert!(
        theme_help.label.as_deref() == Some("Theme"),
        "theme control named"
    );

    let row = info(&r, "settings-contrast");
    assert_eq!(row.role, "switch");
    assert_eq!(row.label.as_deref(), Some("High contrast"));
    assert!(row.focusable);
    // T29: the row is the kit's `Switch` (it was a hand-built row around a knob keyed
    // `settings-contrast-switch`): the drawn track is its `control` and is not a Tab stop itself.
    let control = within(&r, "settings-contrast", "control");
    assert!(
        inside(&r, "settings-contrast").iter().all(|e| !e.focusable),
        "one Tab stop: the row, nothing inside it"
    );
    let thumb = within(&r, "settings-contrast", "thumb");
    assert_eq!(thumb.fill, t.kit().c.white, "white knob");
    assert!(control.border_color.is_some(), "off track outlined");
    click_rect(&mut r, &control);
    settle(&mut r);
    assert!(r.state.prefs.high_contrast, "switch press turns it on");
    let label = within(&r, "settings-contrast", "label");
    click_at(
        &mut r,
        label.rect[0] + 4.0,
        label.rect[1] + label.rect[3] / 2.0,
    );
    settle(&mut r);
    assert!(!r.state.prefs.high_contrast, "row press turns it off");
    // Space on the focused row toggles too.
    r.update(|_, tx| tx.focus("settings-contrast", true));
    settle(&mut r);
    press(&mut r, Key::Text(" ".into()), Mods::default());
    settle(&mut r);
    assert!(r.state.prefs.high_contrast, "Space toggles");

    let value = info(&r, "settings-motion");
    assert_eq!(value.text.as_deref(), Some("Follows the system"));
    assert!(!info(&r, "settings-motion-row").focusable, "read-only");
    r.set_system_reduced_motion(true);
    settle(&mut r);
    assert_eq!(
        info(&r, "settings-motion").text.as_deref(),
        Some("Follows the system · on"),
        "follows the OS flag"
    );
}

/// (5) At the minimum window width (420) the screen and its header fit: nothing cut, nothing past
/// the window edge, the column fills the panel; the drawer toggle stays reachable.
#[test]
fn t22_minimum_width_fits_without_cut_text() {
    let mut r = runtime(base(Prefs::default(), None), (MIN_W, 700.0));
    // The sidebar is not on screen at this width (Lô 17: and the header has no Settings button).
    open_with_shortcut(&mut r);
    settle(&mut r);
    assert!(r.state.settings_open);
    for e in inside(&r, "settings")
        .into_iter()
        .chain(inside(&r, "toolbar"))
    {
        assert!(!e.text_cut, "{:?} cut at {MIN_W}: {:?}", e.key, e.text);
        if e.rect[2] > 0.0 {
            assert!(
                right(&e) <= MIN_W + EPS,
                "{:?} past the edge: {:?}",
                e.key,
                e.rect
            );
        }
    }
    let title = within(&r, "toolbar", "title");
    assert!(!title.text_cut, "title whole");
    assert!(has(&r, "drawer-toggle") || has(&r, "settings-back"));
}

/// T29: the high-contrast row is the kit's `Switch` as a whole row. Return flips it as Space does,
/// its label reads as the other rows' (13 pt, the primary ink, left), and the drawn track sits at
/// the right edge like the other rows' controls.
#[test]
fn t29_the_high_contrast_row_is_a_kit_switch_that_reads_like_the_other_rows() {
    let mut r = ready(Prefs::default());
    click(&mut r, "sidebar-settings");
    settle(&mut r);
    r.update(|_, tx| tx.focus("settings-contrast", true));
    settle(&mut r);
    assert!(!r.state.prefs.high_contrast);
    press(&mut r, Key::Enter, Mods::default());
    settle(&mut r);
    assert!(r.state.prefs.high_contrast, "Return turns it on");
    press(&mut r, Key::Enter, Mods::default());
    settle(&mut r);
    assert!(!r.state.prefs.high_contrast, "and off again");
    let t = r.state.theme(true, false);
    let row = info(&r, "settings-contrast");
    assert_eq!(row.rect[3], t.setting_row_height(), "a settings row tall");
    let label = within(&r, "settings-contrast", "label");
    let other = within(&r, "settings-theme", "label");
    assert_eq!(
        label.text_style.expect("style").size,
        other.text_style.expect("style").size,
        "same size as the other labels"
    );
    assert_eq!(label.text_color, other.text_color, "same ink");
    assert!(
        (label.rect[0] - other.rect[0]).abs() < 0.5,
        "label at the row's left edge like the others"
    );
    let control = within(&r, "settings-contrast", "control");
    let segmented = info(&r, "settings-scheme");
    assert!(
        ((control.rect[0] + control.rect[2]) - (segmented.rect[0] + segmented.rect[2])).abs() < 0.5,
        "the track ends where the other controls do: {:?} vs {:?}",
        control.rect,
        segmented.rect
    );
}
