//! T23 (dialog polish), moved to the group feed in Lô 12: the creation dialogs ("New group",
//! "New thread", "New child thread", `workspace::dialogs`) are the Rune kit's `Dialog` (scrim over
//! the window, centred, fitted, ✕ named "Close"). Headless checks per dialog: open and every way out
//! (Esc, ✕, a press outside, "Cancel"), the primary disabled while the title is empty, focus into the
//! field and back to what opened it, scrim, accessible name; then IME / paste and the limits, the
//! high-contrast edge, the ⌘K palette's token geometry (T21-F01) and focus after Settings from ⌘K
//! (T22-F01). The rename, pin, archive and context-menu tests went with the thread rows of the
//! sidebar (the group sidebar has none of them).
//!
//! Everything here runs on the headless `Runtime` (offscreen) with the fixture workspace
//! (`workspace::fixture`, no daemon): no real window, VoiceOver or system IME candidate window. The
//! daemon side of the same dialogs (late ack, duplicate submit, old daemon) is in
//! `workspace::tests_live`.

use emza_design_system::{Theme, kit, size, space};
use rune::{ElementInfo, Env, Ime, Key, KeyEvent, Mods, Runtime};

use super::prefs::Prefs;
use super::state::{Connection, Phase, State};
use super::view::view;
use crate::inspector::view::FIXTURE_THREAD;
use crate::workspace::state::Workspace;

const FRAME: f64 = 1.0 / 60.0;
const EPS: f32 = 0.5;
const WIDE: (f32, f32) = (1440.0, 900.0);
/// Composer field key (`chat::COMPOSER_INPUT`).
const INPUT: &str = "composer-input";
/// The title field of the dialogs (the kit `TextInput`'s outer key).
const TITLE: &str = "create-title";

fn runtime(prefs: Prefs, size: (f32, f32)) -> Runtime<State> {
    let mut s = State::new(Phase::Ready, prefs, None);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    s.ws.today = || "02-12-2026".to_owned();
    let mut r = Runtime::new(s, view, size, Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.frame(0.0);
    settle(&mut r);
    r
}

fn ready() -> Runtime<State> {
    runtime(Prefs::default(), WIDE)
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

/// The first element keyed `child` inside the one keyed `parent`.
fn within(r: &Runtime<State>, parent: &str, child: &str) -> ElementInfo {
    let root = format!("{}/", info(r, parent).path);
    live(r)
        .into_iter()
        .find(|e| e.path.starts_with(&root) && e.key.as_deref() == Some(child))
        .unwrap_or_else(|| panic!("no {child} in {parent}"))
}

fn focused(r: &Runtime<State>) -> ElementInfo {
    live(r)
        .into_iter()
        .find(|e| e.focused)
        .expect("something focused")
}

/// Focus is in the dialog's title field (the kit puts it on the editor inside, keyed "input").
fn assert_focus_in_title(r: &Runtime<State>) {
    let f = focused(r);
    assert_eq!(f.key.as_deref(), Some("input"));
    assert!(
        f.path.split('/').any(|seg| seg == TITLE),
        "focus inside {TITLE}: {}",
        f.path
    );
}

fn center(e: &ElementInfo) -> (f32, f32) {
    (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0)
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

fn press(r: &mut Runtime<State>, key: Key) {
    r.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    r.frame(FRAME);
}

fn cmd(r: &mut Runtime<State>, c: char) {
    r.key(KeyEvent {
        key: Key::Command(c),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    });
    r.frame(FRAME);
}

fn theme(r: &Runtime<State>) -> Theme {
    r.state.theme(true, false)
}

/// Opens "New group" from the sidebar row by keyboard (Tab focus, Return).
fn open_group(r: &mut Runtime<State>) {
    r.update(|_, tx| tx.focus("new-group", true));
    r.frame(FRAME);
    press(r, Key::Enter);
    settle(r);
    assert!(has(r, "create-dialog"), "Group mới opens");
}

/// Opens "New thread" from the feed's button by keyboard.
fn open_thread(r: &mut Runtime<State>) {
    r.update(|_, tx| tx.focus("feed-new-thread", true));
    r.frame(FRAME);
    press(r, Key::Enter);
    settle(r);
    assert!(has(r, "create-dialog"), "Thread mới opens");
}

/// Kit dialog: role "dialog" named by its title, centred over a scrim that covers the window,
/// at most `size::DIALOG` wide, the ✕ named "Close".
fn assert_kit_dialog(r: &Runtime<State>, key: &str, title: &str) {
    let panel = info(r, &format!("{key}-dialog"));
    assert_eq!(panel.role, "dialog");
    assert_eq!(panel.label.as_deref(), Some(title));
    assert!(
        panel.rect[2] <= size::DIALOG + EPS,
        "fits {}",
        panel.rect[2]
    );
    let (cx, cy) = center(&panel);
    let (w, h) = WIDE;
    assert!((cx - w / 2.0).abs() < 1.0, "centred x {cx}");
    assert!((cy - h / 2.0).abs() < 1.0, "centred y {cy}");
    let scrim = info(r, &format!("{key}-scrim"));
    assert_eq!(scrim.rect, [0.0, 0.0, w, h], "scrim covers the window");
    assert_eq!(scrim.fill, kit::overlay(&theme(r)).c.scrim);
    let close = within(r, &format!("{key}-dialog"), "close");
    assert_eq!(close.label.as_deref(), Some("Close"));
}

/// "New group" is the kit dialog: scrim, centred, fitted, title + description, the kit field
/// focused with today's date selected (a group per day, ADR-0027), "Cancel" then "Create group"
/// right-aligned, primary disabled while the name is empty.
#[test]
fn t23_group_dialog_is_the_kit_dialog_with_a_disabled_primary() {
    let mut r = ready();
    open_group(&mut r);
    assert_kit_dialog(&r, "create", "New group");
    let t = theme(&r);
    let description = live(&r)
        .into_iter()
        .find(|e| {
            e.text
                .as_deref()
                .is_some_and(|t| t.starts_with("Gather threads on one topic"))
        })
        .expect("the description");
    assert_eq!(description.text_color, Some(t.text_secondary));
    assert_focus_in_title(&r);

    let cancel = within(&r, "create-dialog", "create-cancel");
    let save = within(&r, "create-dialog", "create-save");
    assert!(cancel.rect[0] < save.rect[0], "Hủy before Tạo group");
    let panel = info(&r, "create-dialog");
    let panel_right = panel.rect[0] + panel.rect[2];
    assert!(
        (panel_right - (save.rect[0] + save.rect[2]) - space::LG).abs() < 1.0,
        "actions right-aligned with a 16 pt inset"
    );
    assert_eq!(
        r.state.ws.title_edit.text, "02-12-2026",
        "a group per day: today's date, selected so that typing replaces it"
    );
    assert!(save.focusable, "prefilled: primary enabled");
    r.update(|s, _| s.ws.title_edit.replace_text(""));
    settle(&mut r);
    let save = within(&r, "create-dialog", "create-save");
    assert!(!save.focusable, "empty name: primary disabled");
    // T23 said "muted, not a dimmed accent"; Lô 13 reversed it: the primary stays the accent, faded,
    // so it is never weaker than "Cancel" beside it.
    assert_eq!(
        save.fill,
        t.kit().alpha(t.accent, kit::PRIMARY_DISABLED_ALPHA),
        "the accent, faded"
    );
    let groups = r.state.ws.groups.len();
    click(&mut r, "create-save");
    settle(&mut r);
    assert_eq!(r.state.ws.groups.len(), groups, "disabled press is ignored");
    assert!(has(&r, "create-dialog"));

    // Spaces only still count as empty.
    r.ime(Ime::Commit("   ".into()));
    settle(&mut r);
    assert!(!info(&r, "create-save").focusable);
}

/// Typing a name (IME commit, Vietnamese + Japanese) enables "Create group"; Enter creates the group
/// (here, with no daemon), opens its feed, closes the dialog and returns focus to the row that
/// opened it.
#[test]
fn t23_group_dialog_submits_with_enter_and_opens_the_new_group() {
    let mut r = ready();
    open_group(&mut r);
    r.ime(Ime::Commit("Thiết kế 日本語".into()));
    settle(&mut r);
    let save = info(&r, "create-save");
    assert!(save.focusable, "name typed: primary enabled");
    assert_eq!(save.fill, theme(&r).accent);
    let before = r.state.ws.groups.len();
    press(&mut r, Key::Enter);
    settle(&mut r);
    assert_eq!(r.state.ws.groups.len(), before + 1);
    assert!(!has(&r, "create-dialog") && !has(&r, "create-scrim"));
    let opened = r
        .state
        .ws
        .open_group_id()
        .expect("the new group is open")
        .to_owned();
    let row = info(&r, &format!("group-{opened}"));
    assert!(
        row.label
            .as_deref()
            .is_some_and(|l| l.contains("Thiết kế 日本語")),
        "new group shown in the list: {:?}",
        row.label
    );
    assert_eq!(
        r.presented_focus_key(),
        Some("new-group"),
        "focus back on the opener"
    );
}

/// Every way out of "New group" closes it, creates nothing and hands focus back to the "Group
/// mới" row: Esc, the ✕, a press outside (which does not reach the row under it), "Hủy".
#[test]
fn t23_every_way_out_closes_the_group_dialog_and_returns_focus() {
    let groups = ready().state.ws.groups.len();
    for way in ["esc", "close", "outside", "cancel"] {
        let mut r = ready();
        let open = r.state.ws.open_group_id().map(str::to_owned);
        open_group(&mut r);
        r.ime(Ime::Commit("Nháp".into()));
        settle(&mut r);
        match way {
            "esc" => press(&mut r, Key::Escape),
            "close" => {
                let (x, y) = center(&within(&r, "create-dialog", "close"));
                click_at(&mut r, x, y);
            }
            "outside" => {
                // A group row lies under the scrim here: the press closes the dialog only.
                let (x, y) = center(&info(&r, "group-g-jp"));
                click_at(&mut r, x, y);
            }
            _ => click(&mut r, "create-cancel"),
        }
        settle(&mut r);
        assert!(!has(&r, "create-dialog"), "{way} closes");
        assert!(!has(&r, "create-scrim"), "{way} removes the scrim");
        assert_eq!(r.state.ws.dialog, None, "{way}");
        assert_eq!(r.state.ws.groups.len(), groups, "{way} creates nothing");
        assert_eq!(
            r.state.ws.open_group_id().map(str::to_owned),
            open,
            "{way} opens nothing"
        );
        assert_eq!(
            r.presented_focus_key(),
            Some("new-group"),
            "{way} focus back"
        );
    }
}

/// "New thread" opens with an empty title (the date is the group's now, ADR-0027) and its primary
/// disabled; typing a title and Enter make the thread, which is the newest card at the end of the
/// feed, and nothing is opened.
#[test]
fn t23_thread_dialog_starts_with_today_selected_and_adds_a_card_at_the_end() {
    let mut r = ready();
    open_thread(&mut r);
    assert_kit_dialog(&r, "create", "New thread");
    assert_eq!(r.state.ws.title_edit.text, "", "no default title");
    assert!(
        !info(&r, "create-save").focusable,
        "empty: primary disabled"
    );
    let cards = r.state.ws.feed("g-shell").expect("feed").cards.len();
    r.ime(Ime::Commit("Việc riêng".into()));
    settle(&mut r);
    assert_eq!(r.state.ws.title_edit.text, "Việc riêng");
    assert!(
        info(&r, "create-save").focusable,
        "a title: primary enabled"
    );
    press(&mut r, Key::Enter);
    settle(&mut r);
    let feed = r.state.ws.feed("g-shell").expect("feed");
    assert_eq!(feed.cards.len(), cards + 1);
    let last = feed.cards.last().expect("a card").clone();
    assert_eq!(r.state.ws.card(&last).expect("card").title, "Việc riêng");
    assert_eq!(
        r.state.ws.open_thread_id(),
        None,
        "the new thread is not opened"
    );
    assert!(
        has(&r, &crate::workspace::card::key(&last)),
        "its card is in the feed"
    );
    assert_eq!(r.presented_focus_key(), Some("feed-new-thread"));
}

/// The UI makes no child thread (ADR-0027): the thread's screen has no "Thread con" button, and there
/// is no dialog for one.
#[test]
fn lo22_there_is_no_child_thread_button_and_no_child_dialog() {
    let mut r = ready();
    r.update(|s, _| {
        s.ws.open_thread(FIXTURE_THREAD);
        s.chat = Some(
            crate::chat::Chat::from_fixture(crate::dev_source::Scenario::Normal).expect("fixture"),
        );
    });
    settle(&mut r);
    assert!(!has(&r, "thread-new-child"));
    assert!(
        !live(&r)
            .iter()
            .any(|e| e.text.as_deref() == Some("Thread con")
                || e.label.as_deref() == Some("Thread con")),
        "nothing on the thread's screen offers a child thread"
    );
    assert!(r.state.ws.dialog.is_none());
}

/// The field keeps the 200-grapheme and 512-byte limits (the kit `TextInput` has no `max_len`),
/// and a title rejected shows the error under the field, caption in the danger ink.
#[test]
fn t23_title_field_limits_graphemes_and_bytes_and_shows_the_error_as_a_caption() {
    let mut r = ready();
    open_group(&mut r);
    r.paste("Việt語".repeat(150));
    settle(&mut r);
    use unicode_segmentation::UnicodeSegmentation;
    let text = &r.state.ws.title_edit.text;
    assert!(text.graphemes(true).count() <= crate::workspace::title::LIMIT);
    assert!(
        text.len() <= crate::workspace::title::MAX_BYTES,
        "the daemon's byte limit: {}",
        text.len()
    );

    // Force the model's error (as when the daemon refuses the title).
    r.update(|s, _| s.ws.title_error = true);
    settle(&mut r);
    let t = theme(&r);
    let error = info(&r, "title-error");
    assert_eq!(error.role, "alert");
    assert_eq!(error.text_color, Some(t.danger));
    assert_eq!(
        error.text_style.expect("style").size,
        t.fonts().caption.size,
        "caption size"
    );
    let field = info(&r, TITLE);
    assert!(
        error.rect[1] >= field.rect[1] + field.rect[3] - EPS,
        "under the field"
    );
    // Typing again clears the message about the old value.
    r.ime(Ime::Commit("x".into()));
    settle(&mut r);
    assert!(!has(&r, "title-error"));
}

/// IME composition (T13): a Vietnamese / Japanese preedit is not cut or committed by the limit,
/// and its commit lands in the field.
#[test]
fn t23_title_field_keeps_ime_composition() {
    let mut r = ready();
    open_group(&mut r);
    r.ime(Ime::Preedit("にほん".into(), Some((9, 9)), Vec::new()));
    settle(&mut r);
    assert!(has(&r, "create-dialog"), "composing keeps the dialog");
    r.ime(Ime::Commit("日本".into()));
    settle(&mut r);
    assert_eq!(r.state.ws.title_edit.text, "日本");
    assert!(info(&r, "create-save").focusable);
}

/// (2) High contrast: the overlay kit adds a solid 2 pt inner ring in the strong border to the
/// dialog and menu surfaces (the kit draws them with shadows only); standard adds a hairline (1 pt,
/// the border token, Lô 13) instead.
#[test]
fn t23_high_contrast_overlays_keep_an_edge() {
    let prefs = Prefs {
        high_contrast: true,
        ..Prefs::default()
    };
    let r = runtime(prefs.clone(), WIDE);
    let hc = theme(&r);
    let k = kit::overlay(&hc);
    for stack in [&k.elevation.overlay, &k.elevation.floating] {
        let ring = stack.last().expect("ring");
        assert!(ring.inset && ring.blur == 0.0);
        assert_eq!(ring.spread, hc.border_width());
        assert_eq!(ring.color, hc.border);
    }
    let std = theme(&ready());
    // Standard: one hairline ring more than the kit's shadows, 1 pt wide, in the border token.
    assert_eq!(
        kit::overlay(&std).elevation.overlay.len(),
        std.kit().elevation.overlay.len() + 1
    );
    let hairline = kit::overlay(&std)
        .elevation
        .overlay
        .last()
        .copied()
        .expect("edge");
    assert!(hairline.inset && hairline.blur == 0.0);
    assert_eq!(hairline.spread, 1.0);
    assert_eq!(hairline.color, std.border);
    // And the dialog still opens there.
    let mut r = runtime(prefs, WIDE);
    open_group(&mut r);
    assert_focus_in_title(&r);
}

/// T21-F01 (closed by T23): the ⌘K palette's geometry is tokens: `size::PALETTE` wide, centred; on a
/// narrow window a `space::LG` margin each side. T28: the palette is a kit `Dialog`, which the kit
/// centres in the window (it sat `space::MD` under the titlebar before; the vertical position is
/// the kit's now), and its body is `size::PALETTE_H` tall, so the panel keeps one height.
#[test]
fn t23_palette_geometry_is_tokens() {
    for (w, expect) in [(WIDE.0, size::PALETTE), (420.0, 420.0 - 2.0 * space::LG)] {
        let mut r = runtime(Prefs::default(), (w, WIDE.1));
        cmd(&mut r, 'k');
        settle(&mut r);
        let pal = info(&r, "palette-dialog");
        assert!(
            (pal.rect[2] - expect).abs() < EPS,
            "{w}: width {}",
            pal.rect[2]
        );
        assert!((center(&pal).0 - w / 2.0).abs() < 1.0, "{w}: centred");
        assert!(
            (center(&pal).1 - WIDE.1 / 2.0).abs() < 1.0,
            "{w}: vertically centred by the kit: {:?}",
            pal.rect
        );
        let body = info(&r, "palette");
        assert!(
            (body.rect[3] - size::PALETTE_H).abs() < EPS,
            "{w}: body {} tall",
            body.rect[3]
        );
    }
}

/// T22-F01 (closed by T23): Settings opened from a ⌘K row hands focus back to the composer
/// when left (the palette row it was on is gone).
#[cfg(debug_assertions)] // fixture chat is debug-only
#[test]
fn t23_leaving_settings_opened_from_the_palette_returns_to_the_composer() {
    use crate::chat::Chat;
    use crate::dev_source::Scenario;
    let mut s = State::new(Phase::Ready, Prefs::default(), None);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    s.ws.open_thread(FIXTURE_THREAD);
    s.chat = Some(Chat::from_fixture(Scenario::Normal).expect("valid fixture"));
    let mut r = Runtime::new(s, view, WIDE, Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.frame(0.0);
    settle(&mut r);
    r.update(|_, tx| tx.focus(INPUT, true));
    settle(&mut r);
    assert!(composer_focused(&r));

    cmd(&mut r, 'k');
    settle(&mut r);
    // T28: the row key is the kit PopupList's (it was `cmd-settings`).
    click(&mut r, "palette-list-option-settings");
    settle(&mut r);
    assert!(r.state.settings_open);
    press(&mut r, Key::Escape);
    settle(&mut r);
    assert!(!r.state.settings_open);
    assert!(composer_focused(&r));
}
