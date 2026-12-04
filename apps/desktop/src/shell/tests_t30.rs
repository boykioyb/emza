//! T30 (banner, status bar and toast on the Rune kit, ADR-0017): the connection banner is a kit
//! `Card` whose accent rule carries the state colour, with the kit's `Button` actions on its line;
//! the status bar's connection word is a kit `Badge`; a copy shows a kit `Toast` that goes away on
//! its own, by its ✕ or when replaced. Headless `Runtime` only (offscreen): no real window or
//! screen reader.

use rune::{ElementInfo, Env, Key, KeyEvent, Mods, Runtime};

use super::prefs::Prefs;
use super::state::{Connection, Phase, State};
use super::toast;
use super::view::view;
use crate::workspace::state::Workspace;

const FRAME: f64 = 1.0 / 60.0;
const WIDE: (f32, f32) = (1440.0, 900.0);

fn runtime_at(connection: Option<Connection>, phase: Phase, size: (f32, f32)) -> Runtime<State> {
    let mut s = State::new(phase, Prefs::default(), None);
    s.project = Some("Emza".into());
    s.connection = connection;
    s.ws = Workspace::fixture();
    let mut r = Runtime::new(s, view, size, Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.poll = Some(super::poll);
    r.frame(0.0);
    settle(&mut r);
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

fn within(r: &Runtime<State>, parent: &str, child: &str) -> ElementInfo {
    let parent = info(r, parent);
    live(r)
        .into_iter()
        .find(|e| {
            e.key.as_deref() == Some(child) && e.path.starts_with(&format!("{}/", parent.path))
        })
        .unwrap_or_else(|| panic!("no {child} in {}", parent.path))
}

fn theme(r: &Runtime<State>) -> emza_design_system::Theme {
    r.state.theme(true, false)
}

fn inside(outer: [f32; 4], inner: [f32; 4]) -> bool {
    inner[0] >= outer[0] - 0.5
        && inner[1] >= outer[1] - 0.5
        && inner[0] + inner[2] <= outer[0] + outer[2] + 0.5
        && inner[1] + inner[3] <= outer[1] + outer[3] + 0.5
}

#[test]
fn t30_the_banner_is_a_card_with_the_state_colour_and_its_buttons_on_its_line() {
    for (connection, phase, tint, action) in [
        (
            Some(Connection::Disconnected),
            Phase::Ready,
            "danger",
            "banner-action",
        ),
        (
            Some(Connection::Reconnecting),
            Phase::Ready,
            "warning",
            "banner-action",
        ),
        (
            Some(Connection::Connected),
            Phase::RuntimeDown,
            "danger",
            "restart-runtime",
        ),
    ] {
        let r = runtime_at(connection, phase, WIDE);
        let t = theme(&r);
        let banner_key = if phase == Phase::RuntimeDown {
            "banner-runtime-down"
        } else {
            "banner"
        };
        let banner = info(&r, banner_key);
        assert_eq!(banner.role, "status", "{connection:?}");
        let rule = within(&r, banner_key, "rule");
        let expect = if tint == "danger" {
            t.danger
        } else {
            t.warning
        };
        assert_eq!(
            rule.fill, expect,
            "{connection:?}: the accent rule is the state colour"
        );
        let button = info(&r, action);
        assert_eq!(button.role, "button", "{action} is the kit's button");
        assert!(button.focusable);
        assert!(
            inside(banner.rect, button.rect),
            "{action} {:?} sits on the banner's line {:?}",
            button.rect,
            banner.rect
        );
    }
    // Restored: the success colour, no action.
    let mut r = runtime_at(Some(Connection::Connected), Phase::Ready, WIDE);
    r.update(|s, _| s.notice.restored_at = Some(0.0));
    settle(&mut r);
    let t = theme(&r);
    assert_eq!(
        within(&r, "banner", "rule").fill,
        t.success,
        "restored is the success colour"
    );
    assert!(!has(&r, "banner-action"), "nothing to press once restored");
    // A lost connection has "Chi tiết" beside "Thử lại", on the same line and inside the banner.
    let r = runtime_at(Some(Connection::Disconnected), Phase::Ready, WIDE);
    let banner = info(&r, "banner").rect;
    let retry = info(&r, "banner-action").rect;
    let details = info(&r, "connection-details").rect;
    assert!(
        inside(banner, details),
        "details {details:?} inside {banner:?}"
    );
    assert!(
        (retry[1] + retry[3] / 2.0 - (details[1] + details[3] / 2.0)).abs() < 1.0,
        "same line"
    );
    assert!(details[0] > retry[0], "after the main action");
}

#[test]
fn t30_the_banner_wraps_at_the_minimum_width_without_leaving_the_panel() {
    let r = runtime_at(Some(Connection::Disconnected), Phase::Ready, (420.0, 800.0));
    let banner = info(&r, "banner").rect;
    let panel = info(&r, "main-pane").rect;
    assert!(inside(panel, banner), "banner {banner:?} within {panel:?}");
    for key in ["banner-action", "connection-details"] {
        assert!(
            inside(banner, info(&r, key).rect),
            "{key} stays inside the banner"
        );
    }
    // The sentence wraps (it is taller than one line) and stays inside the banner too.
    let sentence = live(&r)
        .into_iter()
        .find(|e| {
            e.text
                .as_deref()
                .is_some_and(|t| t.starts_with("Không kết nối được runtime"))
        })
        .expect("the message is drawn");
    assert!(
        inside(banner, sentence.rect),
        "text {:?} in {banner:?}",
        sentence.rect
    );
    assert!(
        sentence.rect[3] > 24.0,
        "wrapped onto two lines: {:?}",
        sentence.rect
    );
}

#[test]
fn t30_the_status_bar_says_the_connection_as_a_dot_and_a_word_without_a_chip() {
    let r = runtime_at(Some(Connection::Connected), Phase::Ready, WIDE);
    let bar = info(&r, "status-bar");
    assert_eq!(bar.role, "status");
    // Lô 13: the footer no longer names the project (it is in the sidebar), and the word has no chip.
    assert_eq!(bar.label.as_deref(), Some("Đã kết nối"));
    let health = within(&r, "status-bar", "status-health");
    let word = live(&r)
        .into_iter()
        .find(|e| {
            e.text.as_deref() == Some("Đã kết nối")
                && e.path.starts_with(&format!("{}/", health.path))
        })
        .expect("the word is drawn inside the health group");
    assert!(word.rect[2] > 0.0);
    // Never connected for a state we do not know.
    let r = runtime_at(None, Phase::Ready, WIDE);
    let health = info(&r, "status-health").path;
    let words: Vec<String> = live(&r)
        .into_iter()
        .filter(|e| e.path.starts_with(&format!("{health}/")))
        .filter_map(|e| e.text)
        .collect();
    assert!(
        words.iter().any(|w| w == "Chưa rõ"),
        "no link state is its own word: {words:?}"
    );
    assert!(
        !words.iter().any(|w| w == "Đã kết nối"),
        "and never the word for connected: {words:?}"
    );
}

#[test]
fn t30_a_copy_shows_a_toast_that_names_itself_and_goes_away() {
    let mut r = runtime_at(Some(Connection::Connected), Phase::Ready, WIDE);
    assert!(!has(&r, "toast-region"));
    r.update(|s, _| toast::show(s, toast::COPIED));
    settle(&mut r);
    let region = info(&r, "toast-region");
    assert_eq!(
        region.label.as_deref(),
        Some("Thông báo"),
        "named in Vietnamese"
    );
    let shown = info(&r, "toast");
    assert_eq!(shown.role, "status");
    assert_eq!(shown.label.as_deref(), Some("Đã sao chép"));
    // It goes away by itself, a little after `LIFETIME` (the clock starts at the first poll).
    for _ in 0..((toast::LIFETIME * 60.0) as usize / 2) {
        r.frame(FRAME);
    }
    assert!(has(&r, "toast"), "still there at half its time");
    for _ in 0..((toast::LIFETIME * 60.0) as usize) {
        r.frame(FRAME);
    }
    assert!(r.state.toast.is_none(), "the toast is taken down");
    settle(&mut r);
    assert!(!has(&r, "toast"), "and gone from the screen");
    // It has no ✕ and no action: a status that goes away by itself, nothing to press.
    r.update(|s, _| toast::show(s, toast::COPIED));
    settle(&mut r);
    let shown = info(&r, "toast").path;
    assert!(
        !live(&r).iter().any(
            |e| e.path.starts_with(&format!("{shown}/")) && (e.focusable || e.role == "button")
        ),
        "nothing inside the toast can be pressed or focused"
    );
}

/// A second copy replaces the toast and restarts its time, so it never disappears under the
/// user's second click.
#[test]
fn t30_a_second_copy_restarts_the_time() {
    let mut r = runtime_at(Some(Connection::Connected), Phase::Ready, WIDE);
    r.update(|s, _| toast::show(s, toast::COPIED));
    for _ in 0..((toast::LIFETIME * 60.0) as usize * 3 / 4) {
        r.frame(FRAME);
    }
    r.update(|s, _| toast::show(s, toast::COPIED));
    for _ in 0..((toast::LIFETIME * 60.0) as usize * 3 / 4) {
        r.frame(FRAME);
    }
    assert!(
        r.state.toast.is_some(),
        "1.5 × 0.75 of its time after the first show, the second one is still up"
    );
}

/// Reduced motion is Rune's: the kit toast's slide is a presence transition the runtime turns into a
/// fade under the system setting, and this app adds no motion of its own. What is checked here is
/// that the toast shows (fully opaque once settled), stays its whole time and is taken down with
/// the setting on and off; the slide itself is not observable headless (`rect` is the settled one).
#[test]
fn t30_a_toast_shows_and_goes_away_with_reduced_motion_on_and_off() {
    for reduced in [false, true] {
        let mut r = runtime_at(Some(Connection::Connected), Phase::Ready, WIDE);
        r.set_system_reduced_motion(reduced);
        r.frame(FRAME);
        r.update(|s, _| toast::show(s, toast::COPIED));
        settle(&mut r);
        let shown = info(&r, "toast");
        assert!(
            shown.opacity > 0.99,
            "reduced={reduced}: opaque once settled"
        );
        assert_eq!(shown.rect, shown.target, "reduced={reduced}: at its place");
        for _ in 0..((toast::LIFETIME * 60.0) as usize + 30) {
            r.frame(FRAME);
        }
        settle(&mut r);
        assert!(!has(&r, "toast"), "reduced={reduced}: gone");
    }
}

#[test]
fn t30_a_toast_takes_no_focus_and_traps_no_key() {
    // The toast is a status, not a modal: it takes no focus and traps no key.
    let mut r = runtime_at(Some(Connection::Connected), Phase::Ready, WIDE);
    r.update(|_, tx| tx.focus("sidebar-find", true));
    settle(&mut r);
    let before = r.presented_focus_key().map(str::to_owned);
    assert_eq!(before.as_deref(), Some("sidebar-find"));
    r.update(|s, _| toast::show(s, toast::COPIED));
    settle(&mut r);
    assert_eq!(
        r.presented_focus_key().map(str::to_owned),
        before,
        "focus stays where it was"
    );
    let region = info(&r, "toast-region").path;
    assert!(
        !live(&r)
            .iter()
            .any(|e| e.focused && e.path.starts_with(&format!("{region}/"))),
        "nothing in the toast is focused"
    );
    r.key(KeyEvent {
        key: Key::Command('k'),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    });
    settle(&mut r);
    assert!(
        r.state.palette_open,
        "⌘K still opens the palette over a toast"
    );
}

/// A copy says "Đã sao chép" once the clipboard has taken the text, and says it could not when the
/// system refused: it never reports a success it does not know.
#[test]
fn t30_a_copy_reports_what_the_clipboard_said() {
    let board = rune::clipboard::memory();
    let mut r = runtime_at(Some(Connection::Connected), Phase::Ready, WIDE);
    r.use_clipboard(&board);
    r.update(|_, tx| toast::copy(tx, "xin chào".into()));
    settle(&mut r);
    assert_eq!(
        board.text().as_deref().map(String::as_str),
        Some("xin chào")
    );
    assert_eq!(info(&r, "toast").label.as_deref(), Some("Đã sao chép"));
    board.fail_writes(Some("denied"));
    r.update(|_, tx| toast::copy(tx, "lần hai".into()));
    settle(&mut r);
    assert_eq!(
        info(&r, "toast").label.as_deref(),
        Some("Không sao chép được"),
        "a refused copy does not say copied"
    );
    assert_eq!(
        board.text().as_deref().map(String::as_str),
        Some("xin chào"),
        "nothing was written"
    );
}

/// Where the toast goes: the top right under the toolbar, clear of the composer and its Send button
/// (the kit's own place is the bottom right, over them).
#[test]
fn t30_the_toast_sits_top_right_clear_of_the_composer() {
    let mut r = runtime_at(Some(Connection::Connected), Phase::Ready, WIDE);
    r.update(|s, _| toast::show(s, toast::COPIED));
    settle(&mut r);
    let t = info(&r, "toast").rect;
    assert!(
        (t[0] + t[2] - (WIDE.0 - emza_design_system::space::LG)).abs() < 1.0,
        "right edge: {t:?}"
    );
    assert!(t[1] >= super::view::TITLEBAR_H, "under the toolbar: {t:?}");
    assert!(t[1] + t[3] < WIDE.1 / 2.0, "in the top half: {t:?}");
}

/// The toast says "Đã sao chép" and nothing else: what was copied (a reply, an event's JSON) can be
/// private and never appears in it.
#[test]
fn t30_the_toast_never_shows_what_was_copied() {
    let board = rune::clipboard::memory();
    let mut r = runtime_at(Some(Connection::Connected), Phase::Ready, WIDE);
    r.use_clipboard(&board);
    r.update(|_, tx| toast::copy(tx, "bí-mật-12345 Bearer abc".into()));
    settle(&mut r);
    let region = info(&r, "toast-region").path;
    let texts: Vec<String> = live(&r)
        .into_iter()
        .filter(|e| e.path.starts_with(&region))
        .flat_map(|e| e.text.into_iter().chain(e.label))
        .collect();
    assert!(texts.iter().any(|t| t == "Đã sao chép"), "{texts:?}");
    assert!(
        !texts
            .iter()
            .any(|t| t.contains("12345") || t.contains("Bearer")),
        "the copied text is not echoed: {texts:?}"
    );
}

/// The region is only as big as its toast: a press just outside it still reaches what is under it
/// (the header button, the composer), and with no toast there is no region at all.
#[test]
fn t30_the_region_does_not_block_what_is_around_the_toast() {
    let mut r = runtime_at(Some(Connection::Connected), Phase::Ready, WIDE);
    assert!(!has(&r, "toast-region"), "no toast, no region");
    r.update(|s, _| toast::show(s, toast::COPIED));
    settle(&mut r);
    let toast_rect = info(&r, "toast").rect;
    let region = info(&r, "toast-region").rect;
    assert!(
        inside(
            [
                region[0] - 1.0,
                region[1] - 1.0,
                region[2] + 2.0,
                region[3] + 2.0
            ],
            toast_rect
        ) && region[2] <= toast_rect[2] + 1.0,
        "the region hugs the toast: {region:?} vs {toast_rect:?}"
    );
    let (x, y) = r.find("sidebar-find").expect("header button");
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    settle(&mut r);
    assert!(
        r.state.palette_open,
        "the header button under the strip still works"
    );
}
