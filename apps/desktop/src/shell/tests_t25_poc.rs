//! M2-T25 POC (0.5 day, before any real view changes): can the Rune kit's `SplitView` carry
//! Emza's shell? One test per question, results in
//! `docs/delivery/runs/M2/evidence/T25-shell-sidebar/POC.md`.
//!
//! The POC view below composes the kit exactly as the real shell would, on a tiny state of its
//! own: `SplitView` + `PaneState` + `Toolbar` for the docked layout, a hand-drawn rail beside a
//! `SplitView` with no sidebar for the rail, `SplitView` with no sidebar and no in-panel toolbar
//! for the narrow (drawer) layout. Everything goes through `emza_design_system::kit`.

use std::cell::Cell;

use emza_design_system::kit::shell::{PaneState, SidebarPeek, SidebarToggle, SplitView, Toolbar};
use emza_design_system::{Appearance, Contrast, Theme, size};
use rune::{
    Chrome, ChromeInsets, Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime, TitlebarAction,
    col, el, row, text,
};

const FRAME: f64 = 1.0 / 60.0;
const EPS: f32 = 0.5;
const CLEAR: f32 = 4.0;
/// The kit's toolbar band (`rune_kit::shell::TOOLBAR_HEIGHT`).
const KIT_BAND: f32 = 48.0;
/// Where the kit puts the lights with `toolbar_in_panel`: frame inset + (band - 14) / 2.
const KIT_LIGHTS: (f32, f32) = (16.0, 8.0 + (KIT_BAND - 14.0) / 2.0);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    /// Sidebar docked (open), inspector docked.
    Docked,
    /// Sidebar closed to a rail drawn beside the split view.
    Rail,
    /// Narrow window: no sidebar, the toolbar band on the window background.
    Drawer,
}

struct Poc {
    mode: Mode,
    side: PaneState,
    insp: PaneState,
    dark: bool,
    contrast: Contrast,
    /// What `cx.titlebar_inset()` reported in the last view.
    inset_seen: Cell<f32>,
    peek: bool,
}

impl Poc {
    fn new(mode: Mode) -> Self {
        Self {
            mode,
            // Emza's prefs: sidebar 200..360 (default 260), inspector 320..480 (default 360).
            side: PaneState::new(260.0).range(200.0, 360.0),
            insp: PaneState::new(360.0).range(320.0, 480.0).collapsed(),
            dark: false,
            contrast: Contrast::Standard,
            inset_seen: Cell::new(-1.0),
            peek: false,
        }
    }
}

fn theme(s: &Poc) -> Theme {
    Theme::from_appearance(Appearance::new(s.dark).contrast(s.contrast))
}

fn pane_fill(key: &'static str, t: &Theme) -> El {
    col().key(key).w_full().h_full().fill(t.surface)
}

fn view(s: &Poc, cx: &mut Cx<Poc>) -> El {
    let t = theme(s);
    let inset = cx.titlebar_inset();
    s.inset_seen.set(inset);
    let mut k = t.kit();
    // The preset the real shell needs: window background and card colours from Emza's palette.
    k.c.bg_deep = t.sidebar;
    k.c.bg_base = t.window;
    k.c.border_muted = t.border;
    k.radius.lg = emza_design_system::radius::XL;
    let toolbar = Toolbar::new()
        .title("Thread")
        .trailing(el().key("poc-action").size(28.0, 28.0));
    let main = col()
        .key("poc-main")
        .w_full()
        .h_full()
        .child(text("main").key("poc-main-text"))
        .child(
            el().key("poc-insp-toggle")
                .size(28.0, 28.0)
                .focusable(true)
                .on_press(|s: &mut Poc| s.insp.toggle()),
        );
    match s.mode {
        Mode::Docked => {
            let mut split = SplitView::new(main)
                .sidebar(
                    &s.side,
                    |s: &mut Poc| &mut s.side,
                    pane_fill("poc-sidebar", &t),
                )
                .inspector(
                    &s.insp,
                    |s: &mut Poc| &mut s.insp,
                    pane_fill("poc-inspector", &t),
                )
                .toolbar(toolbar)
                .toolbar_in_panel()
                .titlebar_inset(inset)
                .sidebar_toggle(
                    SidebarToggle::new()
                        .in_header()
                        .shortcut("")
                        .labels("Mở thanh bên", "Thu gọn thanh bên"),
                )
                .grip_tab_stop(true)
                .grip_step(16.0, 64.0)
                .grip_labels("Chỉnh độ rộng thanh bên", "Chỉnh độ rộng inspector");
            if s.peek {
                split = split.sidebar_peek(SidebarPeek::new());
            }
            split.build(&k)
        }
        Mode::Rail => {
            let rail = col()
                .key("poc-rail")
                .w(inset.max(48.0))
                .h_full()
                .fill(t.sidebar)
                .child(
                    el().key("poc-rail-top")
                        .w_full()
                        .h(size::HEADER)
                        .window_drag(),
                );
            let split = SplitView::new(main)
                .toolbar(toolbar)
                .toolbar_in_panel()
                .hide_sidebar_toggle()
                .titlebar_inset(0.0)
                .build(&k);
            row().key("poc-root").w_full().h_full().child(rail).child(
                col()
                    .key("poc-split-slot")
                    .grow(1.0)
                    .min_w(0.0)
                    .h_full()
                    .child(split),
            )
        }
        Mode::Drawer => SplitView::new(main)
            .toolbar(toolbar)
            .hide_sidebar_toggle()
            .titlebar_inset(inset)
            .build(&k),
    }
}

fn chrome() -> Chrome {
    Chrome {
        full_size_content: true,
        traffic_lights: Some(KIT_LIGHTS),
        drag_regions: true,
    }
}

fn insets(full_screen: bool) -> ChromeInsets {
    let mut i = ChromeInsets::default();
    i.leading = if full_screen {
        0.0
    } else {
        chrome().titlebar_inset()
    };
    i.height = 8.0 + KIT_BAND;
    i
}

fn poc(mode: Mode, size: (f32, f32), full_screen: bool) -> Runtime<Poc> {
    let mut r = Runtime::new(Poc::new(mode), view, size, Env::new(true, 1.0));
    r.set_chrome_insets(insets(full_screen));
    r.set_titlebar_inset(insets(full_screen).leading);
    r.frame(0.0);
    for _ in 0..40 {
        r.frame(FRAME);
    }
    r
}

fn info(r: &Runtime<Poc>, key: &str) -> ElementInfo {
    r.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element {key}"))
}

fn has(r: &Runtime<Poc>, key: &str) -> bool {
    r.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn zone() -> [f32; 4] {
    let l = chrome().traffic_light_rects().expect("positioned lights");
    let x0 = l[0][0] - CLEAR;
    let y0 = l[0][1] - CLEAR;
    let x1 = l[2][0] + l[2][2] + CLEAR;
    let y1 = l[2][1] + l[2][3] + CLEAR;
    [x0, y0, x1 - x0, y1 - y0]
}

fn intersects(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] - EPS
        && b[0] < a[0] + a[2] - EPS
        && a[1] < b[1] + b[3] - EPS
        && b[1] < a[1] + a[3] - EPS
}

/// Drawn things the buttons could cover or be covered by: text, icons, buttons, fields.
fn drawn(e: &ElementInfo) -> bool {
    !e.exiting
        && e.opacity > 0.01
        && (e.text.is_some() || matches!(e.role, "icon" | "button" | "textbox"))
}

fn press(r: &mut Runtime<Poc>, x: f32, y: f32) -> Option<TitlebarAction> {
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.take_titlebar_action().or_else(|| {
        r.pointer_move(x + 8.0, y);
        r.take_titlebar_action()
    })
}

/// Row 1: `Cx::titlebar_inset()` headless follows `set_chrome_insets(..).leading`, and is 0 in
/// full screen, so the lights tests exercise the kit path.
#[test]
fn poc_titlebar_inset_tracks_the_chrome_insets() {
    let r = poc(Mode::Docked, (1440.0, 900.0), false);
    assert!((r.state.inset_seen.get() - chrome().titlebar_inset()).abs() < EPS);
    assert!(
        r.state.inset_seen.get() > 60.0,
        "macOS lights end past 60 pt"
    );
    let r = poc(Mode::Docked, (1440.0, 900.0), true);
    assert_eq!(r.state.inset_seen.get(), 0.0, "full screen: no lights");
}

/// Row 2 (docked): the sidebar's title bar row clears the lights, the kit toggle sits at the end
/// of that row (not past the lights), the main card starts past the sidebar, nothing drawn
/// touches the lights, and the band is the kit's 48 pt (`size::HEADER` is 48 since T25).
#[test]
fn poc_docked_split_view_keeps_the_lights_clear() {
    let r = poc(Mode::Docked, (1440.0, 900.0), false);
    let zone = zone();
    let side = info(&r, "sidebar-pane").rect;
    assert!((side[2] - 260.0).abs() < EPS, "sidebar width {}", side[2]);
    let main = info(&r, "main-pane").rect;
    assert!(!intersects(main, zone), "main card {main:?} vs {zone:?}");
    assert!(
        (main[0] - side[2]).abs() < EPS,
        "card starts at the sidebar"
    );
    let toolbar = info(&r, "toolbar").rect;
    assert!(
        (toolbar[3] - KIT_BAND).abs() < EPS,
        "kit band is {} pt, Emza's HEADER is {}",
        toolbar[3],
        size::HEADER
    );
    for e in r.elements() {
        if drawn(&e) && intersects(e.visible, zone) {
            panic!("{:?} {:?} overlaps the lights {zone:?}", e.role, e.key);
        }
    }
    let toggle = info(&r, "sidebar-toggle").rect;
    assert!(
        toggle[0] + toggle[2] <= side[2] + EPS && toggle[0] > zone[0] + zone[2],
        "toggle at the end of the sidebar's title row: {toggle:?}"
    );
    // The lights centre on the toolbar row.
    let centre = chrome().traffic_light_rects().expect("rects")[0][1] + 7.0;
    assert!((centre - (toolbar[1] + toolbar[3] / 2.0)).abs() < EPS);
    // Full screen: no lights, nothing to clear, the toggle moves to the sidebar's end anyway.
    // Full screen: macOS shows no lights (inset 0), the card still starts at the sidebar's edge and
    // the toggle still ends the sidebar's row.
    let fs = poc(Mode::Docked, (1440.0, 900.0), true);
    let side = info(&fs, "sidebar-pane").rect;
    assert!((info(&fs, "main-pane").rect[0] - side[2]).abs() < EPS);
    let toggle = info(&fs, "sidebar-toggle").rect;
    assert!(toggle[0] + toggle[2] <= side[2] + EPS);
}

/// Row 3 (rail): kit has no rail. Composition: a hand-drawn rail as wide as the lights, beside a
/// `SplitView` with no sidebar, `titlebar_inset(0)` and no kit toggle. The card starts a frame
/// inset past the rail, the lights are over the rail, nothing drawn touches them.
#[test]
fn poc_rail_beside_a_sidebarless_split_view_keeps_the_lights_clear() {
    let r = poc(Mode::Rail, (1000.0, 900.0), false);
    let zone = zone();
    let rail = info(&r, "poc-rail").rect;
    let end = zone[0] + zone[2] - CLEAR;
    assert!(rail[0] <= EPS && rail[2] >= end - EPS, "rail {rail:?}");
    let main = info(&r, "main-pane").rect;
    assert!(
        (main[0] - (rail[2] + 8.0)).abs() < EPS,
        "card x {} vs rail end + frame inset {}",
        main[0],
        rail[2] + 8.0
    );
    assert!(!has(&r, "sidebar-toggle"), "no kit toggle beside the rail");
    for e in r.elements() {
        if drawn(&e) && intersects(e.visible, zone) {
            panic!("{:?} {:?} overlaps the lights {zone:?}", e.role, e.key);
        }
    }
}

/// Row 4 (drawer, < 560): no sidebar in the split view and no in-panel toolbar: the band is on
/// the window background (as T20-fix's lifted header), the lights centre in it, the card is
/// below. The drawer itself stays hand-drawn (GAP-09).
#[test]
fn poc_narrow_window_puts_the_band_on_the_window_background() {
    for width in [420.0, 540.0] {
        let r = poc(Mode::Drawer, (width, 900.0), false);
        let zone = zone();
        let toolbar = info(&r, "toolbar").rect;
        let main = info(&r, "main-pane").rect;
        assert!(
            main[1] >= toolbar[1] + toolbar[3] - EPS,
            "card below the band"
        );
        assert!(!intersects(main, zone));
        assert!(
            zone[1] >= toolbar[1] - EPS && zone[1] + zone[3] <= toolbar[1] + toolbar[3] + EPS,
            "{width}: lights {zone:?} inside the band {toolbar:?}"
        );
        for e in r.elements() {
            if drawn(&e) && intersects(e.visible, zone) {
                panic!("{width}: {:?} {:?} overlaps the lights", e.role, e.key);
            }
        }
    }
}

/// Row 5: `PaneState` takes Emza's prefs: range 200..360 and 320..480, a saved width clamps, a
/// double-click on the grip resets to the default, dragging below half the minimum collapses
/// the pane (new behaviour, AppKit's), and `is_resizing()` ends on release so an app can save.
#[test]
fn poc_pane_state_maps_the_prefs_ranges_and_collapses_on_a_deep_drag() {
    let saved = PaneState::new(260.0).range(200.0, 360.0).with_width(999.0);
    assert_eq!(saved.width(), 360.0, "saved width clamps into the range");
    let saved = PaneState::new(360.0).range(320.0, 480.0).with_width(100.0);
    assert_eq!(saved.width(), 320.0);

    let mut r = poc(Mode::Docked, (1440.0, 900.0), false);
    let grip = info(&r, "sidebar-grip");
    assert_eq!(grip.role, "separator");
    assert_eq!(grip.label.as_deref(), Some("Chỉnh độ rộng thanh bên"));
    let (x, y) = r.find("sidebar-grip").expect("grip hit point");
    // Drag 40 pt wider: 300.
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    println!(
        "grip at ({x}, {y}) rect {:?}; under the pointer: {:?}",
        grip.rect,
        r.elements_at(x, y)
            .iter()
            .map(|p| p.key().map(str::to_owned))
            .collect::<Vec<_>>()
    );
    r.frame(FRAME);
    assert!(r.state.side.is_resizing());
    r.pointer_move(x + 40.0, y);
    r.frame(FRAME);
    r.pointer_up(x + 40.0, y);
    r.frame(FRAME);
    assert!(!r.state.side.is_resizing(), "release ends the resize");
    assert_eq!(r.state.side.width(), 300.0);
    // Drag far left (below half the minimum): collapses, keeps the width.
    let (x, y) = r.find("sidebar-grip").expect("grip");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_move(x - 250.0, y);
    r.frame(FRAME);
    r.pointer_up(x - 250.0, y);
    for _ in 0..40 {
        r.frame(FRAME);
    }
    assert!(!r.state.side.is_open(), "a deep drag collapses the pane");
    assert_eq!(r.state.side.width(), 300.0, "and keeps its width");
}

fn focused_key(r: &Runtime<Poc>) -> Option<String> {
    r.elements()
        .into_iter()
        .find(|e| e.focused)
        .and_then(|e| e.key)
}

fn focus_grip(r: &mut Runtime<Poc>, key: &str) {
    for _ in 0..30 {
        if focused_key(r).as_deref() == Some(key) {
            return;
        }
        r.key(KeyEvent {
            key: Key::Tab,
            mods: Mods::default(),
        });
        r.frame(FRAME);
    }
    panic!("Tab never reached {key}, focus {:?}", focused_key(r));
}

/// Row 6: with `grip_tab_stop`, the grip is a Tab stop keyed `sidebar-grip` / `inspector-grip`,
/// role `separator` (was `button`, keys `sidebar-resize` / `inspector-resize`), ←/→ step by the
/// fine amount (16, as Emza's `KEY_STEP`), Shift by the coarse one, Home resets.
#[test]
fn poc_grip_is_a_tab_stop_with_arrow_steps() {
    let mut r = poc(Mode::Docked, (1440.0, 900.0), false);
    focus_grip(&mut r, "sidebar-grip");
    let key = |r: &mut Runtime<Poc>, k: Key, shift: bool| {
        r.key(KeyEvent {
            key: k,
            mods: Mods {
                shift,
                ..Mods::default()
            },
        });
        r.frame(FRAME);
    };
    key(&mut r, Key::Right, false);
    assert_eq!(r.state.side.width(), 276.0);
    key(&mut r, Key::Left, false);
    key(&mut r, Key::Left, false);
    assert_eq!(r.state.side.width(), 244.0);
    key(&mut r, Key::Right, true);
    assert_eq!(r.state.side.width(), 308.0, "coarse step 64");
    key(&mut r, Key::Home, false);
    assert_eq!(r.state.side.width(), 260.0, "Home resets to the default");
}

/// Row 7: ⌘⇧I maps onto `PaneState::set_open`; the inspector starts `.collapsed()`, opens at
/// its saved width, and the main card gives way.
#[test]
fn poc_inspector_opens_through_pane_state() {
    let mut r = poc(Mode::Docked, (1440.0, 900.0), false);
    let before = info(&r, "main-pane").rect[2];
    assert!(!r.state.insp.is_open());
    let (x, y) = r.find("poc-insp-toggle").expect("toggle");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    r.frame(FRAME);
    assert!(
        r.state.insp.is_open(),
        "the handler runs PaneState::set_open"
    );
    for _ in 0..40 {
        r.frame(FRAME);
    }
    let w = info(&r, "inspector-pane").rect[2];
    assert!((w - 360.0).abs() < EPS, "inspector {w}");
    let after = info(&r, "main-pane").rect[2];
    assert!(after < before - 300.0, "{before} -> {after}");
    assert_eq!(info(&r, "inspector-grip").role, "separator");
}

/// Row 8: visuals. The kit draws the main pane as a card with a hard-coded 1 pt border (colour
/// `border_muted`) and `radius.lg`; a preset kit maps the shell's tokens onto it: `bg_deep` =
/// sidebar, `bg_base` = window, `radius.lg` = `radius::XL` (12), `border_muted` = Emza's border.
/// What no preset reaches: the border width. Emza's is 2 pt in high contrast, the card keeps 1 pt.
#[test]
fn poc_visuals_match_emza_except_the_hc_edge_width() {
    for (dark, contrast) in [
        (true, Contrast::Standard),
        (false, Contrast::Standard),
        (true, Contrast::High),
    ] {
        let mut s = Poc::new(Mode::Docked);
        s.dark = dark;
        s.contrast = contrast;
        let t = theme(&s);
        let mut r = Runtime::new(s, view, (1440.0, 900.0), Env::new(dark, 1.0));
        r.set_chrome_insets(insets(false));
        r.set_titlebar_inset(insets(false).leading);
        r.frame(0.0);
        for _ in 0..40 {
            r.frame(FRAME);
        }
        let card = info(&r, "main-pane");
        let shell = info(&r, "shell");
        assert_eq!(
            shell.fill, t.sidebar,
            "window background is Emza's sidebar tone"
        );
        assert_eq!(card.fill, t.window, "card is Emza's window tone");
        assert_eq!(card.radius, emza_design_system::radius::XL, "preset radius");
        assert_eq!(card.border_color, Some(t.border), "preset border colour");
        println!(
            "POC row 8 dark={dark} {contrast:?}: card radius {}, border colour {:?}; Emza border width {} (kit card: 1)",
            card.radius,
            card.border_color,
            t.border_width(),
        );
    }
}

/// Row 9: the band moves the window and double-click zooms; a control in it keeps its press.
#[test]
fn poc_band_drags_and_double_clicks() {
    let mut r = poc(Mode::Docked, (1440.0, 900.0), false);
    let toolbar = info(&r, "toolbar").rect;
    let (x, y) = (toolbar[0] + toolbar[2] / 2.0 + 120.0, toolbar[1] + 6.0);
    assert_eq!(press(&mut r, x, y), Some(TitlebarAction::Drag));
    r.pointer_up(x, y);
    r.frame(FRAME);
    r.pointer_down(x, y);
    assert_eq!(r.take_titlebar_action(), Some(TitlebarAction::DoubleClick));
    r.pointer_up(x, y);
    // The sidebar's own title row drags too.
    let mut r = poc(Mode::Docked, (1440.0, 900.0), false);
    let (x, y) = (130.0, 6.0);
    assert_eq!(
        press(&mut r, x, y),
        Some(TitlebarAction::Drag),
        "sidebar title row"
    );
}

/// Row 10: `sidebar_peek` slides a closed sidebar in over the content while the pointer rests at
/// the window's leading edge. It is hover only: nothing to click or tap, so it does not replace
/// the drawer (`GAP-09`).
#[test]
fn poc_peek_is_hover_only() {
    let mut s = Poc::new(Mode::Docked);
    s.peek = true;
    s.side = s.side.collapsed();
    let mut r = Runtime::new(s, view, (1440.0, 900.0), Env::new(true, 1.0));
    r.set_chrome_insets(insets(false));
    r.set_titlebar_inset(insets(false).leading);
    r.frame(0.0);
    for _ in 0..30 {
        r.frame(FRAME);
    }
    assert!(!r.state.side.is_peeking());
    r.pointer_move(4.0, 400.0);
    for _ in 0..30 {
        r.pointer_move(4.0, 400.0);
        r.frame(FRAME * 4.0);
    }
    assert!(r.state.side.is_peeking(), "resting at the edge peeks");
}
