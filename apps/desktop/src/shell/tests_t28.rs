//! T28 (the ⌘K palette on the Rune kit, ADR-0017): a kit `Dialog` with a `TextInput` that filters
//! and a `PopupList` of the commands and the groups. Headless checks of what the kit does not do
//! for the app: the filter (NFC, every word), ↑/↓/Home/End/Enter read from the field, an IME
//! composition left alone, disabled rows skipped, the shortcut keycaps tied to the real keymap,
//! one panel height while the list narrows, state reset on open, focus on the field and back to
//! where it opened. The old palette's behaviour (geometry, surface, Settings from ⌘K) is in
//! `tests_t21`, `tests_t22`, `tests_t23`, which were updated for the new row keys.
//!
//! Everything runs on the headless `Runtime` (offscreen): no real window, VoiceOver or system IME;
//! the composition is the `Ime::Preedit`/`Ime::Commit` the window would send.

use rune::{ElementInfo, Env, Ime, Key, KeyEvent, Mods, Runtime};

use super::actions::{self, Shortcut};
use super::palette::SHORTCUTS;
use super::prefs::Prefs;
use super::state::{Connection, Phase, State};
use super::view::view;
use crate::workspace::state::Workspace;

const FRAME: f64 = 1.0 / 60.0;
const WIDE: (f32, f32) = (1440.0, 900.0);
const ROW: &str = "palette-list-option-";

fn runtime_in(phase: Phase, size: (f32, f32)) -> Runtime<State> {
    let mut s = State::new(phase, Prefs::default(), None);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    let mut r = Runtime::new(s, view, size, Env::new(true, 1.0));
    r.on_key = Some(actions::on_key);
    r.frame(0.0);
    settle(&mut r);
    r
}

fn ready() -> Runtime<State> {
    runtime_in(Phase::Ready, WIDE)
}

fn ready_with_vietnamese_group() -> Runtime<State> {
    let mut r = ready();
    r.state
        .ws
        .groups
        .iter_mut()
        .find(|row| row.id == "g-shell")
        .expect("fixture group")
        .title = "Thiết kế shell".into();
    r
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

fn press(r: &mut Runtime<State>, key: Key) {
    r.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(r);
}

fn open(r: &mut Runtime<State>) {
    r.key(KeyEvent {
        key: Key::Command('k'),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    });
    settle(r);
    assert!(r.state.palette_open, "⌘K opens the palette");
}

fn type_text(r: &mut Runtime<State>, text: &str) {
    r.ime(Ime::Commit(text.into()));
    settle(r);
}

/// The ids of the rows on screen, top to bottom (`new-thread`, `settings`, `group-g-jp`, …).
fn rows(r: &Runtime<State>) -> Vec<String> {
    let mut found: Vec<(f32, String)> = live(r)
        .into_iter()
        .filter_map(|e| {
            let id = e.key.as_deref()?.strip_prefix(ROW)?.to_owned();
            Some((e.rect[1], id))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, id)| id).collect()
}

/// The highlighted row: the kit marks it selected.
fn active(r: &Runtime<State>) -> Option<String> {
    live(r).into_iter().find_map(|e| {
        let id = e.key.as_deref()?.strip_prefix(ROW)?;
        e.item_selected.then(|| id.to_owned())
    })
}

fn field_focused(r: &Runtime<State>) -> bool {
    live(r)
        .iter()
        .any(|e| e.focused && e.path.contains("palette-input"))
}

#[test]
fn t28_opens_on_the_field_lists_commands_then_groups_and_resets_each_time() {
    let mut r = ready();
    open(&mut r);
    assert!(field_focused(&r), "focus is in the filter field");
    let all = rows(&r);
    assert_eq!(
        &all[..2],
        ["new-thread", "settings"],
        "commands first: {all:?}"
    );
    assert!(
        all[2..].iter().all(|id| id.starts_with("group-")) && all.len() > 2,
        "then the groups: {all:?}"
    );
    assert_eq!(active(&r).as_deref(), Some("new-thread"), "first row lit");
    // Filter and highlight are left behind: text typed, the highlight moved down, then closed.
    press(&mut r, Key::Down);
    assert_eq!(active(&r).as_deref(), Some("settings"));
    type_text(&mut r, "sett");
    assert_eq!(rows(&r), ["settings"]);
    press(&mut r, Key::Escape);
    assert!(!r.state.palette_open);
    open(&mut r);
    assert_eq!(
        r.state.palette.query.text, "",
        "the filter is reset on open"
    );
    assert_eq!(r.state.palette.active, None, "so is the highlight");
    assert_eq!(active(&r).as_deref(), Some("new-thread"));
    assert_eq!(rows(&r), all);
    // The highlight alone is reset too (filter empty this time).
    press(&mut r, Key::Down);
    assert_eq!(active(&r).as_deref(), Some("settings"));
    press(&mut r, Key::Escape);
    open(&mut r);
    assert_eq!(active(&r).as_deref(), Some("new-thread"));
}

#[test]
fn t28_filter_matches_commands_and_groups_across_nfc_and_nfd() {
    let mut r = ready();
    open(&mut r);
    type_text(&mut r, "sett");
    assert_eq!(rows(&r), ["settings"], "a command by its words");
    let mut r = ready_with_vietnamese_group();
    open(&mut r);
    // The NFC/NFD coverage uses a Vietnamese group title only inside this test.
    type_text(&mut r, "thiết kế");
    assert_eq!(
        rows(&r),
        ["group-g-shell"],
        "a group by its title, any case"
    );
    // ...and decomposed (e + combining circumflex + combining acute).
    let mut r = ready_with_vietnamese_group();
    open(&mut r);
    type_text(&mut r, "thie\u{302}\u{301}t ke\u{302}\u{301}");
    assert_eq!(rows(&r), ["group-g-shell"], "NFD input matches NFC text");
    // Every word must occur, in any order.
    let mut r = ready_with_vietnamese_group();
    open(&mut r);
    type_text(&mut r, "shell thiết");
    assert_eq!(rows(&r), ["group-g-shell"]);
    // Nothing matches: the list says so and Enter does nothing.
    let mut r = ready();
    open(&mut r);
    type_text(&mut r, "zzzz");
    assert!(rows(&r).is_empty());
    assert!(
        live(&r)
            .iter()
            .any(|e| e.text.as_deref() == Some("No matching command or group")),
        "the empty list is said, not blank"
    );
    press(&mut r, Key::Enter);
    assert!(r.state.palette_open, "Enter on an empty list runs nothing");
}

#[test]
fn t28_arrows_move_wrap_and_enter_runs_the_lit_row() {
    let mut r = ready();
    open(&mut r);
    press(&mut r, Key::Down);
    assert_eq!(active(&r).as_deref(), Some("settings"));
    press(&mut r, Key::Up);
    press(&mut r, Key::Up);
    let last = rows(&r).last().cloned().expect("rows");
    assert_eq!(
        active(&r),
        Some(last),
        "↑ from the first row wraps to the last"
    );
    press(&mut r, Key::Down);
    assert_eq!(active(&r).as_deref(), Some("new-thread"), "↓ wraps back");
    // Home/End walk the list while the field is empty.
    press(&mut r, Key::End);
    assert_eq!(active(&r), rows(&r).last().cloned());
    press(&mut r, Key::Home);
    assert_eq!(active(&r).as_deref(), Some("new-thread"));
    // Enter runs the lit row: Settings.
    press(&mut r, Key::Down);
    press(&mut r, Key::Enter);
    assert!(
        !r.state.palette_open,
        "running a command closes the palette"
    );
    assert!(
        r.state.settings_open,
        "Enter on 'Mở cài đặt' opened Settings"
    );
}

#[test]
fn t28_enter_on_a_group_opens_it_and_a_click_does_the_same() {
    let mut r = ready();
    open(&mut r);
    type_text(&mut r, "日本");
    assert_eq!(rows(&r), ["group-g-jp"]);
    press(&mut r, Key::Enter);
    assert_eq!(r.state.ws.open_group_id(), Some("g-jp"));
    assert!(!r.state.palette_open);
    let mut r = ready();
    r.state.ws.open_group("g-jp");
    open(&mut r);
    let (x, y) = r.find("palette-list-option-group-g-shell").expect("row");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    settle(&mut r);
    assert_eq!(r.state.ws.open_group_id(), Some("g-shell"));
    assert!(!r.state.palette_open);
}

/// With text in the field Home/End move the caret (the kit combobox's rule); only an empty field
/// lets them walk the list.
#[test]
fn t28_home_and_end_belong_to_the_field_once_it_has_text() {
    let mut r = ready();
    open(&mut r);
    type_text(&mut r, "t");
    let before = active(&r);
    press(&mut r, Key::End);
    assert_eq!(active(&r), before, "End moved the caret, not the list");
}

/// IME: a composition in the field is the IME's. Enter commits it and ↑/↓ choose a candidate, so
/// none of them may reach the list until the text is committed.
#[test]
fn t28_keys_during_an_ime_composition_do_not_reach_the_list() {
    let mut r = ready();
    open(&mut r);
    r.ime(Ime::Preedit("にほん".into(), Some((9, 9)), Vec::new()));
    settle(&mut r);
    let lit = active(&r);
    press(&mut r, Key::Down);
    assert_eq!(active(&r), lit, "↓ during the composition: no row change");
    press(&mut r, Key::Enter);
    assert!(
        r.state.palette_open && !r.state.settings_open,
        "Enter during the composition runs no command"
    );
    // Committed, the text filters (nothing here says 'にほん') and the keys are ours again.
    r.ime(Ime::Commit("にほん".into()));
    settle(&mut r);
    assert!(rows(&r).is_empty(), "the committed text filters");
    let mut r = ready();
    open(&mut r);
    type_text(&mut r, "sett");
    press(&mut r, Key::Enter);
    assert!(r.state.settings_open, "after a commit Enter runs the row");
}

#[test]
fn t28_rows_that_cannot_run_are_skipped_and_cannot_be_chosen() {
    // No project yet: "New thread" needs one, groups are not offered.
    let mut r = runtime_in(Phase::Empty, WIDE);
    open(&mut r);
    assert_eq!(rows(&r), ["new-thread", "settings"]);
    assert_eq!(
        active(&r).as_deref(),
        Some("settings"),
        "the first row that can run is lit"
    );
    press(&mut r, Key::Down);
    assert_eq!(
        active(&r).as_deref(),
        Some("settings"),
        "the others are skipped"
    );
    let (x, y) = r.find("palette-list-option-new-thread").expect("row");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    settle(&mut r);
    assert!(r.state.palette_open, "a disabled row does nothing");
    assert!(r.state.outbox.is_empty(), "no thread was asked for");
}

#[test]
fn t28_the_panel_keeps_one_height_while_the_list_narrows() {
    let mut r = ready();
    open(&mut r);
    let full = info(&r, "palette-dialog").rect;
    type_text(&mut r, "sett");
    assert_eq!(rows(&r).len(), 1);
    let narrowed = info(&r, "palette-dialog").rect;
    assert_eq!(full, narrowed, "no jump as the filter narrows");
}

/// Lô 15: the sidebar's "Find" row is the way into the palette (there is no search field in the
/// sidebar any more): it opens the palette on its filter field, also from the drawer of a narrow
/// window (which it replaces).
#[test]
fn t28_the_sidebar_find_row_opens_the_palette_on_its_field() {
    let mut r = ready();
    assert!(!has(&r, "group-search"), "no search field in the sidebar");
    let find = info(&r, "sidebar-find");
    assert_eq!(find.label.as_deref(), Some("Find group (⌘K)"));
    assert!(find.focusable, "a Tab stop");
    let (x, y) = r.find("sidebar-find").expect("hit point");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    settle(&mut r);
    assert!(r.state.palette_open);
    assert!(field_focused(&r), "focus is in the palette's filter");
    // A narrow window: the sidebar is the drawer, and the palette takes its place.
    let mut r = runtime_in(Phase::Ready, (420.0, 800.0));
    r.update(|s, _| s.drawer_open = true);
    settle(&mut r);
    let (x, y) = r.find("sidebar-find").expect("in the drawer");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    settle(&mut r);
    assert!(r.state.palette_open && !r.state.drawer_open);
    assert!(field_focused(&r));
}

/// A sidebar folded to the rail has no "Find" row: the rail's palette button (and ⌘K) is the way.
#[test]
fn t28_a_sidebar_folded_to_the_rail_has_no_find_row() {
    let mut r = ready();
    r.update(|s, _| s.set_sidebar_collapsed(true));
    settle(&mut r);
    assert!(!has(&r, "sidebar-find"));
    assert!(has(&r, "rail-find"), "the rail's palette button");
    let (x, y) = r.find("rail-find").expect("the rail's palette button");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    settle(&mut r);
    assert!(r.state.palette_open, "it opens the palette");
}

/// The filter reaches every group the daemon lists (the palette is where groups are searched).
#[test]
fn t28_filter_finds_a_group_by_its_title() {
    let mut r = ready();
    open(&mut r);
    type_text(&mut r, "shell");
    assert_eq!(rows(&r), ["group-g-shell"], "the palette finds it");
}

/// The filter is bounded like the title fields (200 graphemes; the kit field has no `max_len`): the
/// palette took over the sidebar search's job, and its limit with it.
#[test]
fn t28_the_filter_is_limited_to_the_title_limit() {
    let mut r = ready();
    open(&mut r);
    r.paste("a".repeat(260));
    settle(&mut r);
    assert_eq!(
        r.state.palette.query.text.chars().count(),
        crate::workspace::title::LIMIT
    );
}

/// The highlight is kept by the row's id, not its place: a group that appears above it while the
/// palette is open must not make Enter open another one.
#[test]
fn t28_the_highlight_stays_on_its_row_when_the_list_changes_under_it() {
    let mut r = ready();
    open(&mut r);
    // Two commands, then the fixture's groups: three steps land on the second group.
    for _ in 0..3 {
        press(&mut r, Key::Down);
    }
    let lit = active(&r).expect("a lit row");
    assert!(lit.starts_with("group-"), "on a group: {lit}");
    let before = rows(&r);
    r.update(|s, _| {
        s.ws.add_group(&emza_protocol::GroupSummary {
            group_id: "g-new".into(),
            title: "Mới".into(),
            created_at: "2026-12-01T10:00:00Z".into(),
            last_activity_at: "2026-12-01T10:00:00Z".into(),
            ..emza_protocol::GroupSummary::default()
        });
    });
    settle(&mut r);
    let after = rows(&r);
    assert_ne!(before, after, "a group was added: {after:?}");
    assert_eq!(after[2], "group-g-new", "above the others");
    assert_eq!(
        active(&r).as_deref(),
        Some(lit.as_str()),
        "still on the same row"
    );
    press(&mut r, Key::Enter);
    assert_eq!(
        format!("group-{}", r.state.ws.open_group_id().expect("a group")),
        lit,
        "Enter opened the row that was lit"
    );
}

/// The 8 rows offered while the field is empty (2 commands, 6 groups) fit without scrolling, and
/// the dialog stays inside a short window.
#[test]
fn t28_a_full_list_fits_the_body_and_a_short_window_keeps_the_dialog_inside() {
    let mut s = State::new(Phase::Ready, Prefs::default(), None);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    let many: Vec<_> = (0..80)
        .map(|i| emza_protocol::GroupSummary {
            group_id: format!("g-{i}"),
            title: format!("Group {i}"),
            created_at: "2026-11-01T10:00:00Z".into(),
            last_activity_at: "2026-11-01T10:00:00Z".into(),
            ..emza_protocol::GroupSummary::default()
        })
        .collect();
    s.ws.set_groups(&many);
    let mut r = Runtime::new(s, view, WIDE, Env::new(true, 1.0));
    r.on_key = Some(actions::on_key);
    r.frame(0.0);
    settle(&mut r);
    open(&mut r);
    let all = rows(&r);
    assert_eq!(all.len(), 8, "2 commands and 6 groups: {all:?}");
    let body = info(&r, "palette").rect;
    let last = info(&r, &format!("{ROW}{}", all[7])).rect;
    assert!(
        last[1] + last[3] <= body[1] + body[3] + 0.5,
        "the last row {last:?} ends inside the body {body:?}"
    );
    // A short window: the panel shrinks to it (its list scrolls) rather than spilling out.
    let mut r = runtime_in(Phase::Ready, (WIDE.0, 360.0));
    open(&mut r);
    let panel = info(&r, "palette-dialog").rect;
    assert!(
        panel[1] >= -0.5 && panel[1] + panel[3] <= 360.0 + 0.5,
        "the dialog {panel:?} stays inside a 360 pt window"
    );
}

#[test]
fn t28_esc_closes_and_focus_goes_back_to_the_button_that_opened_it() {
    let mut r = ready();
    let (x, y) = r.find("sidebar-find").expect("header button");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    settle(&mut r);
    assert!(r.state.palette_open, "the header button opens it");
    assert!(field_focused(&r));
    press(&mut r, Key::Escape);
    assert!(!r.state.palette_open);
    assert_eq!(r.presented_focus_key(), Some("sidebar-find"));
    // The ✕ and a press outside close it too, and run nothing.
    open(&mut r);
    let (x, y) = r.find("palette-dialog/header/close").expect("close button");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    settle(&mut r);
    assert!(!r.state.palette_open && !r.state.settings_open);
    open(&mut r);
    r.pointer_move(5.0, 5.0);
    r.pointer_down(5.0, 5.0);
    r.pointer_up(5.0, 5.0);
    settle(&mut r);
    assert!(!r.state.palette_open, "a press on the scrim closes it");
}

/// The hint on a row is the real key: every keycap pair maps back to the command it is shown on
/// (`actions::map_key`), and the row draws those keycaps.
#[test]
fn t28_the_shown_shortcuts_are_the_real_ones() {
    let mut r = ready();
    open(&mut r);
    for (id, keys, shortcut) in SHORTCUTS.iter() {
        let [modifier, key] = keys;
        assert_eq!(*modifier, "⌘");
        let c = key.chars().next().expect("a key").to_ascii_lowercase();
        let ev = KeyEvent {
            key: Key::Command(c),
            mods: Mods {
                cmd: true,
                ..Mods::default()
            },
        };
        assert_eq!(
            actions::map_key(&ev),
            Some(*shortcut),
            "{id}: ⌘{key} is bound to it"
        );
        let row = info(&r, &format!("{ROW}{id}"));
        let caps: Vec<String> = live(&r)
            .into_iter()
            .filter(|e| e.path.starts_with(&format!("{}/", row.path)))
            .filter_map(|e| e.text)
            .collect();
        for cap in keys {
            assert!(
                caps.iter().any(|t| t.eq_ignore_ascii_case(cap)),
                "{id}: the row shows {cap}: {caps:?}"
            );
        }
    }
    // The table covers every row that shows a shortcut, and every shortcut that is a command
    // of the palette. ⌘K opens the palette itself and ⌘⇧I is the inspector's: neither is a row.
    for row in super::palette::items(&r.state) {
        assert_eq!(
            !row.keys.is_empty(),
            SHORTCUTS.iter().any(|(id, _, _)| *id == row.id),
            "{}: its keycaps and the table agree",
            row.id
        );
    }
    let is_a_row = |sc: Shortcut| match sc {
        Shortcut::Palette | Shortcut::ToggleInspector | Shortcut::Back => false,
        Shortcut::NewThread | Shortcut::Settings => true,
    };
    for sc in [
        Shortcut::Palette,
        Shortcut::NewThread,
        Shortcut::Back,
        Shortcut::Settings,
        Shortcut::ToggleInspector,
    ] {
        assert_eq!(
            is_a_row(sc),
            SHORTCUTS.iter().any(|(_, _, s)| *s == sc),
            "{sc:?}: a command shortcut has a keycap row, and only those do"
        );
    }
}
