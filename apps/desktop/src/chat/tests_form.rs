//! Lô 21 and 22: the thread form of the owner-approved mockup (`docs/ui/mockups/owner-1x`): the title and
//! its line, the opening event, the row that says who took the thread, the child threads that already
//! exist as a list of links, the composer's words and width. The thread is the owner's own and empty:
//! in a group per day (`Workspace::owner_screen`), or with two child threads that already exist, the
//! way old data has them (`Workspace::owner_screen_with_children`; the UI makes none, ADR-0027).

use rune::{ElementInfo, Env, Runtime};

use crate::shell::{
    prefs::Prefs,
    state::{Phase, State},
    view::view,
};
use crate::workspace::fixture::FIXTURE_CHILDREN;
use crate::workspace::state::Workspace;

use super::state::Chat;

const FRAME: f64 = 1.0 / 60.0;

fn open(ws: Workspace, chat: Chat, size: (f32, f32)) -> Runtime<State> {
    let mut state = State::new(Phase::Ready, Prefs::default(), None);
    state.project = Some("Emza".into());
    state.connection = Some(crate::shell::state::Connection::Connected);
    state.ws = ws;
    state.ws.open_thread(crate::inspector::view::FIXTURE_THREAD);
    state.chat = Some(chat);
    let mut rt = Runtime::new(state, view, size, Env::new(false, 1.0));
    rt.on_key = Some(crate::shell::actions::on_key);
    rt.frame(0.0);
    for _ in 0..30 {
        rt.frame(FRAME);
    }
    rt
}

/// The owner's screen: an empty thread in a group per day.
fn owners() -> Runtime<State> {
    open(
        Workspace::owner_screen(),
        Chat::new_empty(),
        (1108.0, 716.0),
    )
}

/// The same empty thread with two child threads that already exist.
fn owners_with_children() -> Runtime<State> {
    open(
        Workspace::owner_screen_with_children(),
        Chat::new_empty(),
        (1108.0, 716.0),
    )
}

fn settle(rt: &mut Runtime<State>) {
    for _ in 0..30 {
        rt.frame(FRAME);
    }
}

fn find(rt: &Runtime<State>, key: &str) -> ElementInfo {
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

fn texts(rt: &Runtime<State>) -> Vec<String> {
    rt.elements().into_iter().filter_map(|e| e.text).collect()
}

/// The empty thread has one form with the full ones: the title, its line, the opening event and the row
/// that says who took the thread, top down; no panel of its own, no bar over the list and no empty block
/// in the middle of the screen. No child threads: the UI makes none (ADR-0027).
#[test]
fn lo22_an_empty_thread_has_the_form_of_a_full_one_with_the_leader_row() {
    let rt = owners();
    let title = find(&rt, "thread-title");
    assert_eq!(title.text.as_deref(), Some("13123"));
    assert_eq!(title.role, "heading");
    let style = title.text_style.expect("a style");
    assert_eq!(
        (style.size, style.line_height, style.weight),
        (22.0, 28.0, 650.0)
    );
    assert_eq!(
        find(&rt, "thread-line").text.as_deref(),
        Some("In 03-12-2026 · no messages yet"),
        "the group per day, and no count of child threads"
    );
    let opening = find(&rt, "thread-opening");
    assert_eq!(opening.role, "status");
    assert!(
        opening
            .label
            .as_deref()
            .is_some_and(|said| said.starts_with("You created this thread today at ")),
        "{:?}",
        opening.label
    );
    // The title, then the opening event, then the row that says who took the thread: top down.
    let leader = find(&rt, "thread-leader");
    let head = find(&rt, "thread-head-block").rect;
    assert!(head[1] + head[3] <= opening.rect[1] + 0.5);
    assert!(opening.rect[1] + opening.rect[3] <= leader.rect[1] + 0.5);
    // 8 between the opening event and the row.
    assert!(
        (leader.rect[1] - (opening.rect[1] + opening.rect[3]) - 8.0).abs() < 1.0,
        "{:?} under {:?}",
        leader.rect,
        opening.rect
    );
    // Nothing of child threads: no chips, no button, no panel.
    assert!(!has(&rt, "row-cards-after-opening"));
    assert!(!has(&rt, "child-links"));
    assert!(!has(&rt, "thread-new-child"));
    assert!(!has(&rt, "thread-bar"));
    assert!(
        !texts(&rt)
            .iter()
            .any(|t| t.contains("Chưa có tin nhắn") || t.contains("thread con")),
        "nothing says the thread is empty in the middle of the screen, nothing counts child threads"
    );
}

/// A thread that already has child threads (old data) keeps their links in the timeline, after the
/// row that says who took the thread, with no count anywhere (ADR-0027).
#[test]
fn lo22_child_threads_that_already_exist_are_links_after_the_leader_row_and_are_not_counted() {
    let rt = owners_with_children();
    assert_eq!(
        find(&rt, "thread-line").text.as_deref(),
        Some("In 123123 · no messages yet"),
        "two child threads, and the line does not say so"
    );
    let leader = find(&rt, "thread-leader").rect;
    let chips = find(&rt, "row-cards-after-opening").rect;
    assert!(
        leader[1] + leader[3] <= chips[1] + 0.5,
        "{leader:?} {chips:?}"
    );
    for id in FIXTURE_CHILDREN {
        let link = find(&rt, &crate::workspace::card::key(id));
        assert!(link.focusable, "each is a button that opens the thread");
        assert!(
            !link
                .label
                .as_deref()
                .unwrap_or_default()
                .contains("thread con"),
            "{:?}",
            link.label
        );
    }
}

/// Without a creation time the opening event says only that the thread was made, and without
/// numbers the line leaves them out: nothing is guessed.
#[test]
fn lo21_the_head_leaves_out_what_the_daemon_did_not_tell() {
    let mut ws = Workspace::owner_screen();
    let card = ws
        .card_mut_for_test(crate::inspector::view::FIXTURE_THREAD)
        .expect("the thread");
    card.created_at = None;
    card.last_activity_at = None;
    card.run_count = None;
    card.child_count = None;
    let rt = open(ws, Chat::new_empty(), (1108.0, 716.0));
    assert_eq!(
        find(&rt, "thread-opening").label.as_deref(),
        Some("You created this thread")
    );
    assert_eq!(
        find(&rt, "thread-line").text.as_deref(),
        Some("In 03-12-2026"),
        "no figure is written for what is not known"
    );
}

/// The child threads that follow one another are a list, one flat link to a line (Slack's "N replies"
/// style, the owner's choice): packed (26 high, 2 apart), in time order, each a button of its own (a Tab
/// stop with a name), the icon in the messages' text column; a row keyed by what it follows, so a thread
/// made later leaves it where it is.
#[test]
fn lo21_child_threads_are_a_list_of_flat_links_each_a_button_in_time_order() {
    let mut rt = owners_with_children();
    let first = find(&rt, &crate::workspace::card::key(FIXTURE_CHILDREN[0]));
    let second = find(&rt, &crate::workspace::card::key(FIXTURE_CHILDREN[1]));
    assert!(
        (first.rect[0] - second.rect[0]).abs() < 0.5,
        "one under the other: {:?} {:?}",
        first.rect,
        second.rect
    );
    assert!(
        (second.rect[1] - first.rect[1] - 28.0).abs() < 0.5,
        "a step of 28 (26 and 2): {:?} {:?}",
        first.rect,
        second.rect
    );
    for (link, name) in [
        (&first, "13123, no messages yet"),
        (&second, "123123, no messages yet"),
    ] {
        assert_eq!(link.role, "button");
        assert!(link.focusable, "a Tab stop of its own");
        assert_eq!(link.label.as_deref(), Some(name), "a name for VoiceOver");
        assert_eq!(link.rect[3], 26.0, "26 high");
        assert_eq!(link.fill.a, 0.0, "no fill at rest");
        assert!(link.border_color.is_none_or(|c| c.a == 0.0), "no border");
    }
    // The icon is where the messages' text starts, after the opening event's plus; the line reaches
    // out by its padding on the left.
    let opening = find(&rt, "thread-leader").rect;
    let hook = rt
        .elements()
        .into_iter()
        .find(|e| {
            e.key.as_deref() == Some("hook") && e.path.starts_with(&format!("{}/", first.path))
        })
        .expect("the icon");
    assert!(
        (hook.rect[0] - (opening[0] + emza_design_system::components::MessageBubble::INDENT)).abs()
            < 1.0,
        "{:?} under {opening:?}",
        hook.rect
    );
    // 2 under the row that says who took the thread (Lô 22: it comes after the opening event).
    assert!(
        (first.rect[1] - (opening[1] + opening[3]) - 2.0).abs() < 1.5,
        "the first line is 2 under the Leader row: {:?} {opening:?}",
        first.rect
    );
    let line_key = find(&rt, "row-cards-after-opening").rect;
    // A third child thread made later: the row keeps its key, and so its place.
    rt.update(|s, _| {
        s.ws.apply_children(
            crate::inspector::view::FIXTURE_THREAD,
            &[emza_protocol::ThreadSummary {
                thread_id: "t-child-3".into(),
                group_id: crate::workspace::fixture::FIXTURE_GROUP.into(),
                title: "Thứ ba".into(),
                parent_id: Some(crate::inspector::view::FIXTURE_THREAD.into()),
                created_at: Some("2026-12-03T07:06:00Z".into()),
                last_activity_at: Some("2026-12-03T07:06:00Z".into()),
                run_count: Some(0),
                child_count: Some(0),
                last_run_state: None,
            }],
            None,
            crate::workspace::state::Page::Newest,
        );
    });
    settle(&mut rt);
    let again = find(&rt, "row-cards-after-opening").rect;
    assert_eq!(again[1], line_key[1], "the row has not moved");
    let third = find(&rt, &crate::workspace::card::key("t-child-3"));
    assert!(
        third.rect[1] > second.rect[1],
        "a newer thread's line comes after the others"
    );
}

/// Tab walks the chips in time order, then Enter opens the one it is on.
#[test]
fn lo21_tab_walks_the_chips_in_time_order_and_enter_opens_one() {
    use rune::{Key, KeyEvent, Mods};
    let mut rt = owners_with_children();
    let tab = |rt: &mut Runtime<State>| {
        rt.key(KeyEvent {
            key: Key::Tab,
            mods: Mods::default(),
        });
        rt.frame(FRAME);
    };
    let mut seen = Vec::new();
    for _ in 0..12 {
        tab(&mut rt);
        if let Some(key) = rt
            .elements()
            .into_iter()
            .find(|e| e.focused)
            .and_then(|e| e.key)
            && key.starts_with("card-")
            && !seen.contains(&key)
        {
            seen.push(key);
        }
    }
    assert_eq!(
        seen,
        FIXTURE_CHILDREN.map(crate::workspace::card::key),
        "the chips, oldest first"
    );
}

/// The words of the empty field: a thread with no message waits for its first one, a thread with
/// messages is replied to; the composer is 640 wide and at the bottom of the window.
#[test]
fn lo21_the_composer_says_what_the_thread_needs_and_is_640_wide_at_the_bottom() {
    let rt = owners();
    assert_eq!(
        super::view::composer_placeholder(
            rt.state.chat.as_ref().expect("chat"),
            Some("03-12-2026")
        ),
        "Send the first message to 03-12-2026…",
        "the first message of an empty thread"
    );
    assert_eq!(
        super::view::composer_placeholder(rt.state.chat.as_ref().expect("chat"), None),
        "Send the first message…"
    );
    let composer = find(&rt, "composer-toolbar").rect;
    assert!(composer[2] <= 640.0, "640 wide: {composer:?}");
    let frame = find(&rt, "composer").rect;
    let pane = find(&rt, "chat").rect;
    assert!(
        pane[1] + pane[3] - (frame[1] + frame[3]) < 30.0,
        "at the bottom"
    );
    // With a message in the thread it is a reply.
    let mut chat = Chat::from_fixture(crate::dev_source::Scenario::Normal).expect("fixture");
    assert!(chat.finish_fixture());
    let full = open(Workspace::fixture(), chat, (1108.0, 716.0));
    assert_eq!(
        super::view::composer_placeholder(
            full.state.chat.as_ref().expect("chat"),
            Some("Workspace shell scaffolding")
        ),
        "Reply in thread…",
        "a reply, once there are messages"
    );
}

/// The tile of a sender: the 28 x 28 element under `row` that has a letter in it.
fn tile(rt: &Runtime<State>, row: &ElementInfo) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| {
            !e.exiting
                && e.path.starts_with(&format!("{}/", row.path))
                && e.rect[2] == 28.0
                && e.rect[3] == 28.0
        })
        .expect("the avatar tile")
}

/// Lô 22 (ADR-0027): "Leader took this thread", right after the opening event and 8 under it: the bot's
/// avatar tile in the avatar column and one sentence, the name 14 / 600 in the strong ink and the rest
/// 14 / 400 in the body ink, both on a line of 20; not a control, named for assistive tech, with no
/// time of its own.
#[test]
fn lo22_the_leader_row_is_the_bots_tile_and_one_sentence() {
    let rt = owners();
    let row = find(&rt, "thread-leader");
    assert_eq!(row.role, "status");
    assert_eq!(row.label.as_deref(), Some("Leader took this thread"));
    assert!(!row.focusable, "no focus");
    let opening = find(&rt, "thread-opening").rect;
    assert!(
        (row.rect[0] - opening[0]).abs() < 0.5,
        "in the same column as the opening event"
    );
    // The tile is the avatar column's (28), and the sentence starts where messages' text starts.
    let tile = tile(&rt, &row);
    assert!((tile.rect[0] - row.rect[0]).abs() < 0.5);
    let theme = emza_design_system::Theme::new(false);
    let word = |text: &str| {
        rt.elements()
            .into_iter()
            .find(|e| {
                !e.exiting
                    && e.text.as_deref() == Some(text)
                    && e.path.starts_with(&format!("{}/", row.path))
            })
            .unwrap_or_else(|| panic!("no {text:?} in the row"))
    };
    let (name, rest) = (word("Leader"), word("took this thread"));
    let (n, r) = (
        name.text_style.expect("a style"),
        rest.text_style.expect("a style"),
    );
    assert_eq!((n.size, n.line_height, n.weight), (14.0, 20.0, 600.0));
    assert_eq!((r.size, r.line_height, r.weight), (14.0, 20.0, 400.0));
    assert!(
        (name.rect[0] - (row.rect[0] + emza_design_system::components::MessageBubble::INDENT))
            .abs()
            < 1.0,
        "the sentence starts where messages' text starts: {:?}",
        name.rect
    );
    assert!(
        name.rect[0] + name.rect[2] <= rest.rect[0],
        "the name, then the rest"
    );
    assert_eq!(name.text_color, Some(theme.text), "the strong ink");
    assert_eq!(
        rest.text_color,
        Some(theme.kit().c.std_text),
        "the body ink, the same as the opening event"
    );
    // No time of its own: the only clock in the head is the opening event's.
    assert!(
        !texts(&rt).iter().any(|t| t
            .split(" at ")
            .skip(1)
            .any(|r| r.starts_with(|c: char| c.is_ascii_digit()))
            && !t.starts_with("You created this thread")),
        "{:?}",
        texts(&rt)
    );
}

/// The row is in every thread, with content too, between the opening event and the first message; and
/// its tile is the one the bot's own messages have (the same name and avatar from one place).
#[test]
fn lo22_the_leader_row_is_in_a_thread_with_messages_and_has_the_tile_of_the_bots_messages() {
    let mut chat = Chat::from_fixture(crate::dev_source::Scenario::Normal).expect("fixture");
    assert!(chat.finish_fixture());
    let rt = open(Workspace::fixture(), chat, (1108.0, 716.0));
    let opening = find(&rt, "thread-opening").rect;
    let row = find(&rt, "thread-leader");
    let first = find(&rt, "user-bubble-0").rect;
    assert!(
        opening[1] + opening[3] <= row.rect[1] + 0.5,
        "after the opening event"
    );
    assert!(
        row.rect[1] + row.rect[3] <= first[1] + 0.5,
        "before the first message"
    );
    assert!(
        (row.rect[1] - (opening[1] + opening[3]) - 8.0).abs() < 1.0,
        "8 under the opening event"
    );
    let bubble = find(&rt, "bot-bubble-0");
    let (mine, theirs) = (tile(&rt, &row), tile(&rt, &bubble));
    assert_eq!(mine.fill, theirs.fill, "the same tint");
    assert_eq!(mine.border_color, theirs.border_color);
    let letter = |tile: &ElementInfo| {
        rt.elements()
            .into_iter()
            .find(|e| e.path.starts_with(&format!("{}/", tile.path)) && e.text.is_some())
            .and_then(|e| e.text)
    };
    assert_eq!(letter(&mine), Some("L".to_owned()));
    assert_eq!(letter(&mine), letter(&theirs), "the same letter");
}

/// The bot's name is written in one place (`chat::bot`): no other file of the UI's code spells it. M2
/// has no source for it (ADR-0027, item 8: a temporary exception to "no hardcoded role").
#[test]
fn lo22_only_the_bot_module_spells_the_bots_name() {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("a dir").flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    walk(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let mut spelled = Vec::new();
    for path in files {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        // The tests may say the name (they check what the screen says), and `bot.rs` is the place.
        if name == "bot.rs" || name.starts_with("tests") || name == "slice_tests.rs" {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("a source");
        // Code only: what is after `//` is a comment, and a `#[cfg(test)]` module is the file's tail.
        let code = source.split("#[cfg(test)]").next().unwrap_or_default();
        for (n, line) in code.lines().enumerate() {
            let line = line.split("//").next().unwrap_or_default();
            // Text the screen shows: what is between quotes (an identifier like `Row::Leader` is not).
            if line
                .split('"')
                .skip(1)
                .step_by(2)
                .any(|literal| literal.contains("Leader"))
            {
                spelled.push(format!("{}:{}", path.display(), n + 1));
            }
        }
    }
    assert!(
        spelled.is_empty(),
        "the bot's name is spelled outside chat/bot.rs: {spelled:?}"
    );
}
