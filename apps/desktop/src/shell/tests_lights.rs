//! T20-fix: the macOS traffic lights sit on the window background in every shell state, and the
//! titlebar height still moves the window. Owner's report (2026-12-02): with the sidebar collapsed
//! to the rail, the content panel's edge and rounded corner ran under the zoom button.
//!
//! These are numeric checks on a headless runtime: the button rects come from Rune's own model of
//! the macOS buttons (`Chrome::traffic_light_rects`, macOS 26 metrics) and the insets are the ones
//! a real window reports (`leading` = where the zoom button ends). Whether AppKit draws them there,
//! and how the full-screen reveal looks, still needs the owner to look at a real window.

use emza_design_system::{radius, size};
use rune::{Chrome, ChromeInsets, ElementInfo, Env, Runtime, TitlebarAction};

use super::layout::{self, BP_RAIL, BP_SINGLE, RAIL};
use super::prefs::Prefs;
use super::state::{Connection, Phase, State};
use super::view::{TITLEBAR_H, TRAFFIC_LIGHTS, view};
use crate::workspace::state::Workspace;

const FRAME: f64 = 1.0 / 60.0;
const EPS: f32 = 0.5;
/// Clear space kept around the buttons: the margin Rune's `--chrome` overlap check uses.
const CLEAR: f32 = 4.0;
/// Rune's default minimum window width (`AppSpec::min_size` is unset in `shell::run`).
const MIN_W: f32 = 420.0;
/// Every layout around the breakpoints: drawer (< 560), rail (< 800), docked, inspector docking.
const WIDTHS: [f32; 12] = [
    MIN_W, 480.0, 559.0, 560.0, 640.0, 700.0, 799.0, 800.0, 900.0, 1100.0, 1280.0, 1440.0,
];

fn chrome() -> Chrome {
    Chrome {
        full_size_content: true,
        traffic_lights: Some(TRAFFIC_LIGHTS),
        drag_regions: true,
    }
}

/// Close, minimise, zoom: `[x, y, w, h]` in window points.
fn lights() -> [[f32; 4]; 3] {
    chrome()
        .traffic_light_rects()
        .expect("positioned traffic lights")
}

/// The three buttons plus `CLEAR` on every side.
fn zone() -> [f32; 4] {
    let l = lights();
    let x0 = l[0][0] - CLEAR;
    let y0 = l[0][1] - CLEAR;
    let x1 = l[2][0] + l[2][2] + CLEAR;
    let y1 = l[2][1] + l[2][3] + CLEAR;
    [x0, y0, x1 - x0, y1 - y0]
}

/// What a windowed macOS shell reports; `top` is the full-screen reveal (0 outside it).
fn insets(full_screen: bool, top: f32) -> ChromeInsets {
    let mut i = ChromeInsets::default();
    i.leading = if full_screen {
        0.0
    } else {
        chrome().titlebar_inset()
    };
    i.height = TITLEBAR_H;
    i.top = top;
    i
}

fn shell(size: (f32, f32), collapsed: bool, chrome: ChromeInsets) -> Runtime<State> {
    let prefs = Prefs {
        sidebar_collapsed: collapsed,
        ..Prefs::default()
    };
    let mut s = State::new(Phase::Ready, prefs, None);
    // The breadcrumb from the owner's screenshot.
    s.project = Some("Runtime cục bộ".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    let mut r = Runtime::new(s, view, size, Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.set_chrome_insets(chrome);
    r.frame(0.0);
    for _ in 0..30 {
        r.frame(FRAME);
    }
    r
}

fn info(r: &Runtime<State>, key: &str) -> ElementInfo {
    r.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element {key}"))
}

fn intersects(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] - EPS
        && b[0] < a[0] + a[2] - EPS
        && a[1] < b[1] + b[3] - EPS
        && b[1] < a[1] + a[3] - EPS
}

fn inside(inner: [f32; 4], outer: [f32; 4]) -> bool {
    inner[0] >= outer[0] - EPS
        && inner[1] >= outer[1] - EPS
        && inner[0] + inner[2] <= outer[0] + outer[2] + EPS
        && inner[1] + inner[3] <= outer[1] + outer[3] + EPS
}

/// Drawn things the buttons could cover or be covered by: text, icons, buttons, fields.
fn drawn(e: &ElementInfo) -> bool {
    !e.exiting
        && e.opacity > 0.01
        && (e.text.is_some() || matches!(e.role, "icon" | "button" | "textbox"))
}

fn label(e: &ElementInfo) -> String {
    format!(
        "{} {:?} {:?} {:?}",
        e.role,
        e.key,
        e.text.as_deref().or(e.label.as_deref()),
        e.visible
    )
}

/// Point 1 + 3: sidebar open, collapsed, narrow (rail and drawer, down to the minimum width):
/// neither the content panel nor its header reaches the buttons, which sit on the window
/// background (the sidebar's, the rail's or the lifted header's), and nothing drawn touches them.
#[test]
fn lights_sit_on_the_window_background_in_every_layout() {
    let zone = zone();
    let lights = lights();
    let bg_w = lights[2][0] + lights[2][2];
    for width in WIDTHS {
        for collapsed in [false, true] {
            let r = shell((width, 900.0), collapsed, insets(false, 0.0));
            let at = format!("{width}x900 collapsed={collapsed}");
            let panel = info(&r, "main-pane").rect;
            let header = info(&r, "toolbar").rect;
            assert!(
                !intersects(panel, zone),
                "{at}: panel {panel:?} reaches the traffic lights {zone:?}"
            );
            assert!(
                !intersects(info(&r, "toolbar").visible, zone) || width < BP_SINGLE,
                "{at}: panel header {header:?} under the traffic lights"
            );
            if width >= BP_SINGLE {
                // Sidebar or rail under the buttons, the panel starting past them.
                let sidebar = info(&r, "sidebar").rect;
                assert!(
                    sidebar[0] <= EPS && sidebar[0] + sidebar[2] >= bg_w - EPS,
                    "{at}: the buttons [0, {bg_w}] sit on the sidebar/rail {sidebar:?}"
                );
                assert!(
                    panel[0] >= zone[0] + zone[2] - EPS,
                    "{at}: panel x {} past the lights' clear space {}",
                    panel[0],
                    zone[0] + zone[2]
                );
            } else {
                // Drawer: the header row is on the window background above the panel, the
                // buttons centred on it, its own controls past them.
                assert!(
                    !inside(header, panel),
                    "{at}: header lifted out of the panel"
                );
                assert!(
                    inside(zone, header),
                    "{at}: buttons {zone:?} on the header row {header:?}"
                );
                assert!(
                    panel[1] >= header[1] + header[3] - EPS,
                    "{at}: panel below the header"
                );
                let centre = lights[0][1] + lights[0][3] / 2.0;
                assert!(
                    (centre - (header[1] + header[3] / 2.0)).abs() < EPS,
                    "{at}: buttons centred on the header row"
                );
            }
            assert!(panel[1] >= size::PANEL_INSET - EPS, "{at}: panel top inset");
            for e in r.elements() {
                if drawn(&e) && intersects(e.visible, zone) {
                    panic!("{at}: {} overlaps the traffic lights {zone:?}", label(&e));
                }
            }
        }
    }
}

/// The owner's case: sidebar collapsed on a wide window. The rail is as wide as the buttons and
/// the panel keeps its `PANEL_INSET` gap and full `radius::XL` corner past them.
#[test]
fn collapsed_rail_clears_the_traffic_lights() {
    let lights = lights();
    let end = lights[2][0] + lights[2][2];
    for width in [700.0, 1440.0] {
        let r = shell((width, 900.0), true, insets(false, 0.0));
        let rail = info(&r, "sidebar").rect;
        assert!(
            (rail[2] - end).abs() < EPS,
            "{width}: rail {} wide",
            rail[2]
        );
        assert_eq!(layout::rail_width(end), rail[2]);
        let panel = info(&r, "main-pane");
        assert!(
            (panel.rect[0] - (end + size::PANEL_INSET)).abs() < EPS,
            "{width}: panel x {}",
            panel.rect[0]
        );
        assert!((panel.radius - radius::XL).abs() < EPS);
        // Its rail buttons stay centred under the buttons' row, below the titlebar.
        for key in ["rail-sidebar", "rail-new"] {
            let b = info(&r, key).rect;
            assert!(
                b[1] >= TITLEBAR_H - EPS,
                "{width}: {key} below the titlebar {b:?}"
            );
            assert!(
                ((b[0] + b[2] / 2.0) - rail[2] / 2.0).abs() < 1.0,
                "{width}: {key} centred on the rail"
            );
        }
    }
}

/// Point 1, full screen: macOS hides the buttons (leading 0), so the rail is back to 48 pt, and
/// the menu bar + titlebar it reveals over the top (`top`) pushes the shell down instead of
/// covering the panel header.
#[test]
fn full_screen_keeps_the_rail_narrow_and_moves_below_the_reveal() {
    let top = 40.0;
    for (width, collapsed) in [
        (1440.0, true),
        (1440.0, false),
        (700.0, false),
        (MIN_W, false),
    ] {
        let at = format!("{width} collapsed={collapsed}");
        let r = shell((width, 900.0), collapsed, insets(true, top));
        let panel = info(&r, "main-pane").rect;
        let header = info(&r, "toolbar").rect;
        assert!(
            panel[1] >= top + size::PANEL_INSET - EPS,
            "{at}: panel y {} below the reveal",
            panel[1]
        );
        assert!(header[1] >= top - EPS, "{at}: header y {}", header[1]);
        if width >= BP_SINGLE && (collapsed || width < BP_RAIL) {
            let rail = info(&r, "sidebar").rect;
            assert!((rail[2] - RAIL).abs() < EPS, "{at}: rail {} wide", rail[2]);
        }
    }
    // Revealed bar hidden again (top 0): back at the top edge.
    let r = shell((1440.0, 900.0), false, insets(true, 0.0));
    assert!((info(&r, "main-pane").rect[1] - size::PANEL_INSET).abs() < EPS);
}

fn press(r: &mut Runtime<State>, x: f32, y: f32) -> Option<TitlebarAction> {
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    // Linux defers a bare-region drag until the pointer moves; macOS asks at once.
    r.take_titlebar_action().or_else(|| {
        r.pointer_move(x + 8.0, y);
        r.take_titlebar_action()
    })
}

/// Point 2: the titlebar height moves the window and double-clicks there take the system's
/// titlebar action (zoom by default): beside the buttons, above the panel, in the gap beside it,
/// on the header rows. Controls on that row keep their own presses.
#[test]
fn titlebar_height_drags_and_double_clicks_in_every_layout() {
    let [lx, ly, ..] = lights()[0];
    let end = lights()[2][0] + lights()[2][2];
    for (width, collapsed) in [
        (1440.0, false),
        (1440.0, true),
        (700.0, false),
        (MIN_W, false),
    ] {
        let at = format!("{width} collapsed={collapsed}");
        let r0 = shell((width, 900.0), collapsed, insets(false, 0.0));
        let panel = info(&r0, "main-pane").rect;
        let header = info(&r0, "toolbar").rect;
        let band = info(&r0, "titlebar-drag");
        assert_eq!(band.fill.a, 0.0, "{at}: drag region draws nothing");
        assert!((band.rect[3] - TITLEBAR_H).abs() < EPS && (band.rect[2] - width).abs() < EPS);
        drop(r0);
        let points = [
            ("left of the lights", (lx / 2.0, ly + 7.0)),
            ("above the lights", (lx + 30.0, ly / 2.0)),
            ("above the panel", (width - 120.0, size::PANEL_INSET / 2.0)),
            (
                "right of the panel",
                (width - size::PANEL_INSET / 2.0, 30.0),
            ),
            (
                "panel header gap",
                (header[0] + header[2] / 2.0, header[1] + 4.0),
            ),
            (
                "past the lights",
                ((end + panel[0].max(end + size::PANEL_INSET)) / 2.0, 30.0),
            ),
        ];
        for (name, (x, y)) in points {
            let mut r = shell((width, 900.0), collapsed, insets(false, 0.0));
            assert_eq!(
                press(&mut r, x, y),
                Some(TitlebarAction::Drag),
                "{at}: drag {name} ({x}, {y})"
            );
            r.pointer_up(x, y);
            r.frame(FRAME);
            r.pointer_down(x, y);
            assert_eq!(
                r.take_titlebar_action(),
                Some(TitlebarAction::DoubleClick),
                "{at}: double-click {name} ({x}, {y})"
            );
            r.pointer_up(x, y);
        }
        // A control on that row keeps its press: no drag, and it acts. (Lô 17: the header's only
        // control is Inspector; Settings and ⌘K are the sidebar's rows, below the titlebar row.)
        let mut r = shell((width, 900.0), collapsed, insets(false, 0.0));
        let inspector = info(&r, "inspector-toggle").rect;
        let (x, y) = (
            inspector[0] + inspector[2] / 2.0,
            inspector[1] + inspector[3] / 2.0,
        );
        assert!(
            y < TITLEBAR_H,
            "{at}: the inspector button on the titlebar row"
        );
        assert_eq!(
            press(&mut r, x, y),
            None,
            "{at}: the inspector button is not a drag region"
        );
        r.pointer_up(x, y);
        r.frame(FRAME);
        assert!(r.state.inspector_open(), "{at}: the inspector opened");
    }
}
