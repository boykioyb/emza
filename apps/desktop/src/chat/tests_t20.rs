//! T20 (UI polish): chat-level checks. Centred reading column (max `CHAT_COLUMN`), the user's
//! message left-aligned in it like the bot's (Lô 20; it was a capped bubble on the right), composer
//! inside the column with the key hint in a tooltip, no visible "Hoàn tất", collapsed tool line that
//! expands, the accent Send.

use std::time::Duration;

use emza_design_system::size;
use rune::{ElementInfo, Env, Runtime};

use crate::dev_source::Scenario;
use crate::shell::{
    prefs::Prefs,
    state::{Phase, State},
    view::view,
};

use super::state::Chat;

const FRAME: f64 = 1.0 / 60.0;
const EPS: f32 = 0.5;

fn answered(size: (f32, f32)) -> Runtime<State> {
    let mut state = State::new(Phase::Ready, Prefs::default(), None);
    // The fixture thread is the screen (breadcrumb "Thiết kế shell › Dựng khung cho workspace").
    state.ws = crate::workspace::state::Workspace::fixture();
    state.ws.open_thread(crate::inspector::view::FIXTURE_THREAD);
    state.chat = Some(Chat::new(Scenario::Normal, 1.0).expect("valid fixture"));
    let mut rt = Runtime::new(state, view, size, Env::new(false, 1.0));
    rt.frame(0.0);
    rt.update(|s, _| {
        s.chat
            .as_mut()
            .expect("mounted chat")
            .advance(Duration::from_millis(10_000));
    });
    for _ in 0..30 {
        rt.frame(FRAME);
    }
    rt
}

fn element(rt: &Runtime<State>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element {key}"))
}

fn has(rt: &Runtime<State>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn center(r: [f32; 4]) -> f32 {
    r[0] + r[2] / 2.0
}

/// Point 2: on a wide window the messages and the composer share one centred column of at most
/// `THREAD_COLUMN` (640 since Lô 21; it was `CHAT_COLUMN`, 760); Lô 20: the user's message is a left-aligned Slack-style row like the bot's, at the
/// column's left edge (it was a right-aligned bubble).
#[test]
fn t20_messages_and_composer_share_a_centred_reading_column() {
    let rt = answered((1440.0, 900.0));
    assert!(rt.state.chat.as_ref().unwrap().runs[0].state.terminal());
    let pane = element(&rt, "chat").rect;
    let bot = element(&rt, "bot-bubble-0").rect;
    // `user-bubble-0` is the full-width line; the bubble is its "Bạn, …" group.
    let user = rt
        .elements()
        .into_iter()
        .find(|e| {
            e.path.contains("user-bubble-0")
                && e.role == "group"
                && e.label.as_deref().is_some_and(|l| l.starts_with("Bạn,"))
        })
        .expect("user bubble group")
        .rect;
    let toolbar = element(&rt, "composer-toolbar").rect;
    assert!(bot[2] <= size::THREAD_COLUMN + EPS, "bot width {}", bot[2]);
    assert!(
        user[2] <= size::THREAD_COLUMN + EPS,
        "user width {}",
        user[2]
    );
    assert!(
        toolbar[2] <= size::THREAD_COLUMN + EPS,
        "composer {}",
        toolbar[2]
    );
    let mid = center(pane);
    // The bot reply starts at the column's left edge; the column is centred in the pane.
    let column_left = mid - size::THREAD_COLUMN / 2.0;
    assert!(
        (bot[0] - column_left).abs() < 2.0,
        "bot at {} vs {column_left}",
        bot[0]
    );
    assert!(
        (center(toolbar) - mid).abs() < 2.0,
        "composer centred: {} vs {mid}",
        center(toolbar)
    );
    // The user's message starts at the column's left edge too, with its avatar tile ("B" for "Bạn")
    // before the text.
    assert!(
        (user[0] - column_left).abs() < 2.0,
        "user at {} vs {column_left}",
        user[0]
    );
    assert!(
        rt.elements()
            .iter()
            .any(|e| { e.path.contains("user-bubble-0") && e.text.as_deref() == Some("B") }),
        "the avatar tile with the user's initial"
    );
}

/// Point 3: the composer is two lines tall at rest, the placeholder is short and the
/// Enter/Shift+Enter hint is the field's tooltip; Send is filled with the accent.
#[test]
fn t20_composer_is_taller_with_short_placeholder_and_accent_send() {
    let rt = answered((1440.0, 900.0));
    // The field sits in `auto_grow`'s viewport, which holds `MIN_LINES` lines at rest.
    // T26: the editor (the kit's `input` inside `composer-input`) is as tall as its lines.
    let line = rt
        .elements()
        .into_iter()
        .find(|e| {
            e.key.as_deref() == Some("input")
                && !e.exiting
                && e.path.split('/').any(|seg| seg == "composer-input")
        })
        .expect("editor")
        .rect[3];
    let viewport = rt
        .elements()
        .into_iter()
        .find(|e| e.path.ends_with("/composer-input/scroll") && !e.exiting)
        .expect("composer viewport")
        .rect[3];
    assert!(
        viewport >= super::composer::MIN_LINES as f32 * line - EPS
            && super::composer::MIN_LINES >= 2,
        "two lines at rest: viewport {viewport}, line {line}"
    );
    assert!(
        !rt.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some(crate::i18n::t(super::composer::KEY_HINT))),
        "key hint not drawn inline"
    );
    // T21 (c) changed this assert to "emerald only while Gửi works" (a grey step otherwise); Lô 13
    // changed it again; Lô 16 changed the off state once more (the owner, with the demo's
    // `session-bottom.png`): with an empty draft (or no runtime) Send is a faint tile with a faint
    // arrow; with text on a connected runtime it is the accent.
    let theme = rt.state.theme(false, false);
    let send = element(&rt, "composer-send");
    assert_eq!(
        send.fill,
        theme.kit().alpha(
            theme.text_secondary,
            emza_design_system::kit::SEND_OFF_TILE_ALPHA
        ),
        "disabled Send is a faint neutral tile (Lô 16), not the accent"
    );
    let mut rt = rt;
    rt.update(|s, _| {
        s.connection = Some(crate::shell::state::Connection::Connected);
        s.chat.as_mut().expect("mounted chat").draft = rune::TextEdit::new("Xin chào");
    });
    // The fill eases between states; let the transition finish.
    for _ in 0..30 {
        rt.frame(FRAME);
    }
    let send = element(&rt, "composer-send");
    assert!(
        send.focusable,
        "Send is enabled with text on a connected runtime"
    );
    assert_eq!(
        send.fill, theme.accent,
        "enabled Send is the accent (emerald)"
    );
}

/// Point 6: a finished reply has no visible "Hoàn tất"; the tool line is one collapsed caption
/// "Đã dùng N công cụ" that expands to the tool detail.
#[test]
fn t20_finished_reply_has_quiet_status_and_collapsible_tools() {
    let mut rt = answered((1440.0, 900.0));
    assert!(
        !rt.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some("Hoàn tất")),
        "no visible Hoàn tất"
    );
    // T26: the line is the kit's ghost `Collapsible`: the keyed root is a group and its trigger, the
    // button inside, carries the name and the expanded state (the row was the button before).
    let root = element(&rt, "run-tools-0");
    assert_eq!(root.role, "group");
    let trigger = rt
        .elements()
        .into_iter()
        .find(|e| {
            !e.exiting && e.role == "button" && e.path.starts_with(&format!("{}/", root.path))
        })
        .expect("the trigger button");
    assert!(
        trigger
            .label
            .as_deref()
            .is_some_and(|l| l.starts_with("Đã dùng") && l.ends_with("công cụ")),
        "{:?}",
        trigger.label
    );
    assert!(!has(&rt, "run-tools-detail-0"), "collapsed by default");
    let (x, y) = (
        trigger.rect[0] + trigger.rect[2] / 2.0,
        trigger.rect[1] + trigger.rect[3] / 2.0,
    );
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(FRAME);
    assert!(has(&rt, "run-tools-detail-0"), "expands on press");
}

/// Point 8: the type scale on screen is reading 14/22 (reply), UI 13/20 (thread title in the
/// header) and caption 11/16 (tool line), read back from the laid-out text.
#[test]
fn t20_type_scale_reading_ui_caption() {
    let rt = answered((1440.0, 900.0));
    let style = |needle: &str| {
        rt.elements()
            .into_iter()
            .find(|e| e.text.as_deref().is_some_and(|t| t.starts_with(needle)))
            .and_then(|e| e.text_style)
            .unwrap_or_else(|| panic!("no text {needle:?}"))
    };
    for (needle, size, line) in [
        // T26: the kit's Markdown sets the reply at 14 pt with its own 1.6 line height (22.4), not
        // Emza's 22.
        ("Xin chào", 14.0, 22.4),
        // Lô 21: the thread's title is 22/28 and the line under it 13/20.
        ("Dựng khung", 22.0, 28.0),
        ("Trong Thiết kế shell", 13.0, 20.0),
        // T26: the tool line is the kit `Collapsible`'s trigger text, 13/19.5 (the kit sets it;
        // it was an 11/16 caption).
        ("Đã dùng", 13.0, 19.5),
    ] {
        let s = style(needle);
        assert!(
            (s.size - size).abs() < 0.01 && (s.line_height - line).abs() < 0.01,
            "{needle}: {}/{} want {size}/{line}",
            s.size,
            s.line_height
        );
    }
}

/// Lô 21 (the owner's choice: content anchored to the top, the composer pinned to the bottom): a
/// transcript shorter than its window starts at the top of it, with `stick_bottom` on: the title,
/// then the timeline right under it; what is left over is between its last row and the composer.
#[test]
fn lo21_short_content_starts_at_the_top_of_the_list_with_stick_bottom_on() {
    let rt = answered((1108.0, 716.0));
    let list = element(&rt, "message-list").rect;
    let head = element(&rt, "thread-head-block").rect;
    assert!(
        head[1] - list[1] < 30.0,
        "the title is at the top of the list: {head:?} in {list:?}"
    );
    let first_row = rt
        .elements()
        .into_iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k == "row-opening"))
        .map(|e| e.rect[1])
        .fold(f32::MAX, f32::min);
    assert!(
        (0.0..30.0).contains(&(first_row - (head[1] + head[3]))),
        "the timeline follows the title: {first_row} after {head:?}"
    );
    let footer = element(&rt, "chat-run-footer-0").rect;
    let composer = element(&rt, "composer").rect;
    // (Lô 22: the Leader row takes room at the top, so the free space is smaller than it was.)
    assert!(
        composer[1] - (footer[1] + footer[3]) > 60.0,
        "the free space is between the last row and the composer: {}",
        composer[1] - (footer[1] + footer[3])
    );
    let pane = element(&rt, "chat").rect;
    assert!(
        pane[1] + pane[3] - (composer[1] + composer[3]) < 30.0,
        "the composer is at the bottom of the window: {composer:?} in {pane:?}"
    );
    assert!(
        rt.state.chat.as_ref().expect("chat").at_bottom,
        "stick_bottom is on: the list reads as at its end"
    );
}
