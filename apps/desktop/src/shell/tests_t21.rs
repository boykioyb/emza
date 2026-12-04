//! T21 (control polish, round 3): headless checks for the ⌘K palette surface and the single
//! inspector edge. Composer, context chip, Send and status bar (a-e) are covered in
//! `chat/tests_t20.rs` and the design-system component tests. The Settings popover checks (f-j)
//! moved to `tests_t22.rs` when T22 made Settings its own screen: segmented 28 pt / 13 pt / clear
//! selection, the flat switch row and the read-only motion row are asserted there on the screen;
//! the popover-only geometry (anchored under the button, `POPOVER` wide, 16 pt padding) is gone
//! with the popover.

use emza_design_system::Theme;
use rune::{ElementInfo, Env, Key, KeyEvent, Mods, Runtime};

use super::prefs::Prefs;
use super::state::{Connection, Phase, State};
use super::view::view;
use crate::workspace::state::Workspace;

const FRAME: f64 = 1.0 / 60.0;

fn ready(prefs: Prefs) -> Runtime<State> {
    let mut s = State::new(Phase::Ready, prefs, None);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    let mut r = Runtime::new(s, view, (1440.0, 900.0), Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.frame(0.0);
    r.frame(FRAME);
    r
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

fn theme(r: &Runtime<State>) -> Theme {
    r.state.theme(true, false)
}

/// Extra (review of other controls): ⌘K draws the kit's own dialog surface (T28: it was the raised
/// popover surface with a caption title "Chuyển thread"; the kit `PopupList` has no section
/// titles). The surface comes from the kit (the overlay kit's `layer_01` fill and dialog radius),
/// and the commands' shortcuts are kit keycaps.
#[test]
fn t21_palette_uses_the_kit_dialog_surface() {
    let mut r = ready(Prefs::default());
    r.key(KeyEvent {
        key: Key::Command('k'),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    });
    settle(&mut r);
    let t = theme(&r);
    let kit = emza_design_system::kit::overlay(&t);
    let pal = info(&r, "palette-dialog");
    assert_eq!(pal.role, "dialog");
    assert_eq!(pal.fill, kit.c.layer_01, "the kit's dialog surface");
    // The kit sizes the dialog's corners by `metrics.dialog`, else `DialogMetrics::kit` (a step of
    // its radius scale): read the same value the creation dialogs have (T23, Lô 12), not a literal.
    let dialog_radius = {
        let mut r = ready(Prefs::default());
        r.update(|s, _| {
            s.ws.begin_group();
        });
        settle(&mut r);
        info(&r, "create-dialog").radius
    };
    assert_eq!(
        pal.radius, dialog_radius,
        "same dialog radius as the creation dialogs"
    );
    let group = info(&r, "palette-list-option-group-g-shell");
    assert_eq!(group.role, "option");
    let note = r
        .elements()
        .into_iter()
        .find(|e| {
            e.text.as_deref() == Some("Open now") && !e.exiting && e.path.contains("palette-list")
        })
        .expect("the open group says so");
    assert_eq!(note.text_color, Some(kit.c.text_weak));
}

/// Extra: the docked inspector has one edge. T25: the inspector is the kit pane beside the card
/// (it was inside the panel), so the card's own hairline is the edge: the grip draws no divider and
/// the inspector content has no border of its own.
#[test]
fn t21_docked_inspector_has_a_single_edge() {
    let prefs = Prefs {
        inspector_open: true,
        ..Prefs::default()
    };
    let r = ready(prefs);
    let handle = info(&r, "inspector-grip");
    assert_eq!(handle.role, "separator");
    assert!(
        !r.elements()
            .iter()
            .any(|e| e.path.starts_with(&format!("{}/", handle.path)) && !e.exiting),
        "handle has no drawn divider"
    );
    let inspector = info(&r, "inspector");
    assert!(
        inspector.border_color.is_none(),
        "no second line beside the card's edge"
    );
    assert!(
        info(&r, "main-pane").border_color.is_some(),
        "the card's edge"
    );
}
