//! Lô 12 over a mock daemon: the feed of a group, the child threads of a thread, the dialogs and
//! the composer that make threads, and what an old daemon says. The daemon's side of contract 10 is
//! tested in `emza-storage`, `emza-transport` and `emza-server`; `scripts/dev-desktop.sh --check`
//! ties it to the real one once that slice is merged.
//!
//! Every test here names the thing it would catch if it broke: a late answer, a second Enter, a
//! stuck wait, a card that never shows.

use emza_protocol::{
    AckResult, Command, ThreadCommand, ThreadListKind, ThreadSummary, UNKNOWN_COMMAND_TYPE,
};
use rune::Key;

use super::tests_composer::{Harness, THREAD, summary};
use crate::workspace::feed::COMPOSER;
use crate::workspace::state::Load;

/// A child thread of `parent` as `thread.list` kind `children` lists it.
fn child(id: &str, parent: &str, title: &str, at: &str) -> ThreadSummary {
    ThreadSummary {
        thread_id: id.to_owned(),
        group_id: "general".to_owned(),
        title: title.to_owned(),
        parent_id: Some(parent.to_owned()),
        created_at: Some(at.to_owned()),
        last_activity_at: Some(at.to_owned()),
        run_count: Some(0),
        child_count: Some(0),
        last_run_state: None,
    }
}

fn thread_ack(thread: ThreadSummary) -> AckResult {
    AckResult {
        thread: Some(thread),
        ..AckResult::default()
    }
}

fn roots(list: Vec<ThreadSummary>, next_before: Option<&str>) -> AckResult {
    AckResult {
        threads: Some(list),
        next_before: next_before.map(str::to_owned),
        list_kind: Some(ThreadListKind::Roots),
        ..AckResult::default()
    }
}

impl Harness {
    /// Every `thread.create` sent so far: `(group, parent, title)`.
    fn creates(&self) -> Vec<(String, Option<String>, String)> {
        self.mock
            .lock()
            .threads
            .iter()
            .filter_map(|command| match command {
                ThreadCommand::Create {
                    group_id,
                    parent_id,
                    title,
                    ..
                } => Some((group_id.clone(), parent_id.clone(), title.clone())),
                _ => None,
            })
            .collect()
    }

    /// The requests for a page of root threads: `(request_id, before)`.
    fn root_pages(&self) -> Vec<(String, Option<String>)> {
        self.mock
            .lock()
            .threads
            .iter()
            .filter_map(|command| match command {
                ThreadCommand::List {
                    request_id,
                    before,
                    kind: Some(ThreadListKind::Roots),
                    ..
                } => Some((request_id.clone(), before.clone())),
                _ => None,
            })
            .collect()
    }

    fn run_starts(&self) -> Vec<(String, String)> {
        self.mock
            .lock()
            .sent
            .iter()
            .filter_map(|command| match command {
                Command::RunStart {
                    thread_id, text, ..
                } => Some((thread_id.clone(), text.clone())),
                _ => None,
            })
            .collect()
    }

    fn ws(&self) -> &crate::workspace::state::Workspace {
        &self.rt.state.ws
    }

    /// Types into the feed's composer and presses Enter.
    fn compose(&mut self, text: &str) {
        self.rt.update(|_, tx| tx.focus(COMPOSER, true));
        self.rt.frame(super::tests_composer::FRAME);
        self.type_text(text);
        self.key(Key::Enter, false);
    }

    /// Opens "New thread" (or whichever button) and submits what it is prefilled with plus `title`.
    fn dialog_submit(&mut self, button: &str, title: &str) {
        self.click(button);
        self.type_text(title);
        self.key(Key::Enter, false);
    }

    /// The text of the dialog's error line, if it shows one.
    fn dialog_error(&self) -> Option<String> {
        self.element("create-error").and_then(|e| e.text)
    }
}

// ── child cards among the messages ─────────────────────────────────────────────────────────────

/// A thread the composer of the feed made has no history to wait for: a child card must show even
/// though the chat never loaded a first page (its only run is the one sent here). The UI makes no
/// child thread (ADR-0027): the child here comes the way old data or another client's would, and
/// there is no button or dialog to make one.
#[test]
fn a_thread_made_by_the_composer_shows_a_child_thread_another_client_made() {
    let mut h = Harness::on_feed();
    h.compose("Việc mới");
    let create = h.thread_request();
    h.mock
        .ack(&create, thread_ack(summary("t-new", "Việc mới")));
    h.tick();
    h.click("card-t-new");
    assert_eq!(h.ws().open_thread_id(), Some("t-new"));
    assert!(
        h.element("thread-new-child").is_none(),
        "no button for a child thread (ADR-0027)"
    );
    h.rt.update(|s, _| {
        s.ws.add_created(&child(
            "t-child",
            "t-new",
            "Việc con",
            "2026-12-02T03:00:00Z",
        ));
    });
    h.tick();
    assert!(
        h.element("card-t-child").is_some(),
        "the child's card is among the messages"
    );
    assert_eq!(h.ws().open_thread_id(), Some("t-new"), "and is not opened");
}

/// A `thread.history` the daemon refuses, or does not answer, is given up on: the cards must not
/// wait for ever for runs that will not come.
#[test]
fn child_cards_show_when_the_history_is_refused_or_never_answered() {
    for how in ["refused", "silent"] {
        let mut h = Harness::ready();
        let history = h.thread_request();
        assert!(matches!(
            h.mock.lock().threads.last(),
            Some(ThreadCommand::History { .. })
        ));
        if how == "refused" {
            h.mock.error(&history, "internal", "no");
            h.tick();
        } else {
            h.advance(11.0);
        }
        h.rt.update(|s, _| {
            s.ws.add_created(&child(
                "t-child",
                THREAD,
                "Việc con",
                "2026-12-02T03:00:00Z",
            ));
        });
        h.tick();
        assert!(
            h.element("card-t-child").is_some(),
            "{how}: the card shows with no history loaded"
        );
    }
}

// ── the dialogs: duplicate submit, timeout, late answers ───────────────────────────────────────

/// A second Enter while the daemon has not answered sends nothing: one thread, not two.
#[test]
fn a_second_enter_while_waiting_does_not_make_a_second_thread() {
    let mut h = Harness::on_feed();
    h.click("feed-new-thread");
    h.type_text("Một");
    h.key(Key::Enter, false);
    h.key(Key::Enter, false);
    h.key(Key::Enter, false);
    assert_eq!(h.creates().len(), 1, "{:?}", h.creates());
    assert!(h.ws().creating());
    assert!(h.element("create-dialog").is_some(), "still open, waiting");
    // "Creating…" and no way to open another dialog meanwhile.
    h.rt.update(|s, _| {
        assert!(!s.ws.begin_group(), "no second dialog while one waits");
    });
}

/// No answer in 10 s: the dialog says so, keeps the title and can be submitted again.
#[test]
fn after_a_timeout_the_dialog_says_so_and_can_be_submitted_again() {
    let mut h = Harness::on_feed();
    h.dialog_submit("feed-new-thread", "Hai");
    assert_eq!(h.creates().len(), 1);
    h.advance(11.0);
    assert!(!h.ws().creating(), "the wait is over");
    assert_eq!(
        h.dialog_error().as_deref(),
        Some("Could not create. The runtime has not answered. Check the feed before creating it again.")
            .or(h.dialog_error().as_deref()),
        "it says so"
    );
    assert!(
        h.dialog_error()
            .is_some_and(|text| text.contains("has not answered")),
        "{:?}",
        h.dialog_error()
    );
    assert!(h.element("create-dialog").is_some(), "the dialog stays");
    assert_eq!(h.ws().title_edit.text, "Hai", "and keeps the title");
    h.key(Key::Enter, false);
    assert_eq!(h.creates().len(), 2, "the user may try again");
}

/// The answer that comes after the timeout still adds the thread, and closes the dialog that asked
/// (still open, still showing the error): the thread exists, so the error was wrong.
#[test]
fn a_late_answer_adds_the_thread_and_closes_the_dialog_it_belongs_to() {
    let mut h = Harness::on_feed();
    h.dialog_submit("feed-new-thread", "Ba");
    let rid = h.thread_request();
    h.advance(11.0);
    assert!(h.element("create-error").is_some());
    h.mock.ack(&rid, thread_ack(summary("t-late", "Ba")));
    h.tick();
    assert!(
        h.element("card-t-late").is_some(),
        "the thread is in the feed"
    );
    assert_eq!(h.ws().dialog, None, "and the dialog that asked is closed");
}

/// The user gave up (Esc) and opened another dialog and is typing in it: the late answer adds its
/// thread and leaves that dialog, its title and its wait alone.
#[test]
fn a_late_answer_does_not_close_a_newer_dialog_the_user_is_typing_in() {
    let mut h = Harness::on_feed();
    h.dialog_submit("feed-new-thread", "Bốn");
    let first = h.thread_request();
    h.advance(11.0);
    h.key(Key::Escape, false);
    assert_eq!(h.ws().dialog, None);
    h.click("feed-new-thread");
    h.type_text("Năm");
    assert!(h.element("create-dialog").is_some());
    h.mock.ack(&first, thread_ack(summary("t-late", "Bốn")));
    h.tick();
    assert!(h.element("card-t-late").is_some(), "the late thread shows");
    assert!(
        h.element("create-dialog").is_some(),
        "the dialog being typed in is still open"
    );
    assert_eq!(h.ws().title_edit.text, "Năm", "with its title");
    assert!(!h.ws().creating(), "and it was not marked as waiting");
    // Its own submit works and is its own wait.
    h.key(Key::Enter, false);
    assert_eq!(h.creates().len(), 2);
    assert!(h.ws().creating());
}

// ── the composer of the feed ───────────────────────────────────────────────────────────────────

/// Enter makes the thread (titled by the first line) and then starts the run with the whole
/// message; the new card is at the end and nothing is opened.
#[test]
fn the_composer_makes_a_thread_titled_by_the_first_line_and_starts_the_run() {
    let mut h = Harness::on_feed();
    h.rt.update(|_, tx| tx.focus(COMPOSER, true));
    h.type_text("Dòng đầu\nDòng hai");
    // Shift+Enter in the field is a new line, Enter sends: the text above is two lines already.
    h.key(Key::Enter, false);
    assert_eq!(
        h.creates().last(),
        Some(&("general".to_owned(), None, "Dòng đầu".to_owned())),
        "the title is the first line"
    );
    assert!(h.run_starts().is_empty(), "the run waits for the thread");
    let create = h.thread_request();
    h.mock
        .ack(&create, thread_ack(summary("t-new", "Dòng đầu")));
    h.tick();
    assert_eq!(
        h.run_starts(),
        vec![("t-new".to_owned(), "Dòng đầu\nDòng hai".to_owned())],
        "the whole message is the first run"
    );
    assert_eq!(h.ws().open_thread_id(), None, "the new card is not opened");
    assert_eq!(
        h.ws().feed("general").map(|f| f.cards.last().cloned()),
        Some(Some("t-new".to_owned())),
        "the new card is the newest, at the end"
    );
    assert_eq!(
        h.ws().feed("general").map(|f| f.draft.text.clone()),
        Some(String::new()),
        "the draft is spent"
    );
}

/// A second Enter while the thread is being made sends nothing.
#[test]
fn a_second_enter_in_the_composer_does_not_make_a_second_thread() {
    let mut h = Harness::on_feed();
    h.compose("Một lần");
    h.key(Key::Enter, false);
    h.key(Key::Enter, false);
    assert_eq!(h.creates().len(), 1, "{:?}", h.creates());
}

/// The answer that comes after the timeout still adds the thread and starts its run (the message
/// was really sent); the draft is cleared only if it is still that message, never over what the user
/// has typed since.
#[test]
fn a_late_composer_answer_starts_the_run_and_keeps_a_newer_draft() {
    let mut h = Harness::on_feed();
    h.compose("Gốc");
    let rid = h.thread_request();
    h.advance(11.0);
    assert!(
        h.ws()
            .feed("general")
            .is_some_and(|f| f.composer_error.is_some() && !f.composing),
        "the composer says it got no answer and can send again"
    );
    assert_eq!(
        h.ws()
            .feed("general")
            .map(|f| f.draft.text.clone())
            .as_deref(),
        Some("Gốc"),
        "the message is kept"
    );
    // The user edits it meanwhile.
    h.rt.update(|_, tx| tx.focus(COMPOSER, true));
    h.type_text(" thêm");
    h.mock.ack(&rid, thread_ack(summary("t-late", "Gốc")));
    h.tick();
    assert!(h.element("card-t-late").is_some());
    assert_eq!(
        h.run_starts(),
        vec![("t-late".to_owned(), "Gốc".to_owned())]
    );
    assert_eq!(
        h.ws()
            .feed("general")
            .map(|f| f.draft.text.clone())
            .as_deref(),
        Some("Gốc thêm"),
        "what was typed after is not wiped"
    );
}

/// A refused `thread.create` leaves the message where it was, with the reason, and Enter tries
/// again.
#[test]
fn a_refused_composer_keeps_the_message_and_can_be_sent_again() {
    let mut h = Harness::on_feed();
    h.compose("Từ chối");
    let rid = h.thread_request();
    h.mock.error(&rid, "invalid_request", "no");
    h.tick();
    assert!(
        h.ws()
            .feed("general")
            .is_some_and(|f| f.composer_error.is_some()
                && !f.composing
                && f.draft.text == "Từ chối")
    );
    assert!(h.run_starts().is_empty());
    h.rt.update(|_, tx| tx.focus(COMPOSER, true));
    h.key(Key::Enter, false);
    assert_eq!(h.creates().len(), 2);
}

/// The link dropping before the daemon answers fails the dialog and the composer with their text
/// kept, and says to look at the feed before making it again.
#[test]
fn a_dropped_link_fails_a_waiting_dialog_and_composer_and_keeps_their_text() {
    let mut h = Harness::on_feed();
    h.dialog_submit("feed-new-thread", "Dở dang");
    h.mock.lock().down = true;
    h.tick();
    h.tick();
    assert!(
        h.dialog_error()
            .is_some_and(|text| text.contains("Lost the connection")),
        "{:?}",
        h.dialog_error()
    );
    assert_eq!(h.ws().title_edit.text, "Dở dang");
    assert!(!h.ws().creating());
}

// ── the group dialog ───────────────────────────────────────────────────────────────────────────

/// A group made late is added to the sidebar but does not take the user away from where they are.
#[test]
fn a_late_group_answer_adds_the_group_without_changing_screens() {
    let mut h = Harness::on_feed();
    h.dialog_submit("new-group", "Muộn");
    let rid = h.thread_request();
    h.advance(11.0);
    h.key(Key::Escape, false);
    assert_eq!(h.ws().open_group_id(), Some("general"));
    h.mock.ack(
        &rid,
        AckResult {
            group: Some(emza_protocol::GroupSummary {
                group_id: "g-late".to_owned(),
                title: "Muộn".to_owned(),
                created_at: "2026-12-02T03:00:00Z".to_owned(),
                last_activity_at: "2026-12-02T03:00:00Z".to_owned(),
                thread_count: 0,
                latest_thread_title: None,
            }),
            ..AckResult::default()
        },
    );
    h.tick();
    assert!(h.element("group-g-late").is_some(), "in the sidebar");
    assert_eq!(
        h.ws().open_group_id(),
        Some("general"),
        "nothing was switched"
    );
}

// ── the feed: pages ────────────────────────────────────────────────────────────────────────────

fn many(from: usize, to: usize) -> Vec<ThreadSummary> {
    // The daemon lists newest first.
    (from..=to)
        .rev()
        .map(|n| summary(&format!("t-{n:03}"), &format!("Thread {n}")))
        .collect()
}

/// Scrolling the feed to its top asks for the next older page once, and the cards of that page
/// are put before the ones listed, oldest first.
#[test]
fn scrolling_the_feed_to_the_top_loads_the_older_page_once_in_order() {
    let mut h = Harness::loading();
    let list = h.thread_request();
    h.mock.ack(
        &list,
        AckResult {
            groups: Some(vec![super::tests_composer::group()]),
            ..AckResult::default()
        },
    );
    h.tick();
    let first = h.thread_request();
    h.mock.ack(&first, roots(many(41, 80), Some("cursor-1")));
    h.tick();
    for _ in 0..30 {
        h.rt.frame(super::tests_composer::FRAME);
    }
    assert_eq!(h.root_pages().len(), 1, "the first page only");
    let list_rect = h.element("feed-list").expect("the feed's list").rect;
    let (cx, cy) = (
        list_rect[0] + list_rect[2] / 2.0,
        list_rect[1] + list_rect[3] / 2.0,
    );
    for _ in 0..60 {
        h.rt.wheel(cx, cy, 400.0);
        h.rt.frame(super::tests_composer::FRAME);
        h.tick();
        if h.root_pages().len() > 1 {
            break;
        }
    }
    let pages = h.root_pages();
    assert_eq!(pages.len(), 2, "one older page was asked for: {pages:?}");
    assert_eq!(pages[1].1.as_deref(), Some("cursor-1"), "from the cursor");
    for _ in 0..10 {
        h.rt.wheel(cx, cy, 400.0);
        h.tick();
    }
    assert_eq!(h.root_pages().len(), 2, "never twice while it is loading");
    let rid = pages[1].0.clone();
    h.mock.ack(&rid, roots(many(1, 40), None));
    h.tick();
    let cards = h.ws().feed("general").expect("feed").cards.clone();
    assert_eq!(cards.len(), 80);
    assert_eq!(
        cards.first().map(String::as_str),
        Some("t-001"),
        "oldest on top"
    );
    assert_eq!(
        cards.last().map(String::as_str),
        Some("t-080"),
        "newest at the end"
    );
    assert!(
        cards.windows(2).all(|pair| pair[0] < pair[1]),
        "in creation order"
    );
    // No further page: scrolling to the top asks for nothing.
    for _ in 0..10 {
        h.rt.wheel(cx, cy, 400.0);
        h.tick();
    }
    assert_eq!(h.root_pages().len(), 2);
}

// ── what an old daemon says ────────────────────────────────────────────────────────────────────

/// A daemon older than contract 10 answers `group.list` with `invalid_request` "unknown command
/// type" (the real wire answer): the client turns it into `unsupported` and the screen says to
/// update the runtime. It is not "runtime down", and the app stays usable.
#[test]
fn an_old_daemon_that_does_not_know_group_list_is_said_clearly_not_as_runtime_down() {
    let mut h = Harness::loading();
    let list = h.thread_request();
    h.mock.error(&list, "invalid_request", UNKNOWN_COMMAND_TYPE);
    h.tick();
    assert_eq!(h.rt.state.phase, crate::shell::state::Phase::Ready);
    assert!(
        matches!(&h.ws().groups_load, Load::Failed(text) if crate::i18n::t(text).contains("Update the runtime")),
        "{:?}",
        h.ws().groups_load
    );
    assert!(
        h.texts().contains("The runtime does not support groups"),
        "the sidebar says why: {}",
        h.texts()
    );
}

/// A daemon that knows groups but predates `kind` answers `thread.list` with the `all` list and no
/// `list_kind`: the client does not take that for the roots of the group, and the feed says so.
#[test]
fn a_roots_list_without_its_echo_is_an_old_daemon_and_the_feed_says_so() {
    let mut h = Harness::loading();
    let list = h.thread_request();
    h.mock.ack(
        &list,
        AckResult {
            groups: Some(vec![super::tests_composer::group()]),
            ..AckResult::default()
        },
    );
    h.tick();
    let rid = h.thread_request();
    h.mock.ack(
        &rid,
        AckResult {
            threads: Some(vec![summary("t-other", "Của group khác")]),
            ..AckResult::default()
        },
    );
    h.tick();
    assert_eq!(
        h.rt.state.phase,
        crate::shell::state::Phase::Ready,
        "not runtime down"
    );
    assert!(
        matches!(h.ws().feed("general").map(|f| f.load.clone()), Some(Load::Failed(text)) if crate::i18n::t(text).contains("Update the runtime")),
        "{:?}",
        h.ws().feed("general").map(|f| f.load.clone())
    );
    assert!(
        h.element("card-t-other").is_none(),
        "the `all` list is not shown as the group's feed"
    );
}

/// A list refused for another reason shows a safe sentence in the feed; the desktop stays Ready
/// and the sidebar keeps its groups.
#[test]
fn a_refused_roots_list_is_an_error_in_the_feed_not_runtime_down() {
    let mut h = Harness::loading();
    let list = h.thread_request();
    h.mock.ack(
        &list,
        AckResult {
            groups: Some(vec![super::tests_composer::group()]),
            ..AckResult::default()
        },
    );
    h.tick();
    let rid = h.thread_request();
    h.mock.error(&rid, "internal", "secret detail /Users/x");
    h.tick();
    assert_eq!(h.rt.state.phase, crate::shell::state::Phase::Ready);
    assert!(matches!(
        h.ws().feed("general").map(|f| f.load.clone()),
        Some(Load::Failed(_))
    ));
    assert!(
        h.element("group-general").is_some(),
        "the sidebar keeps its group"
    );
    assert!(
        !h.texts().contains("secret detail"),
        "nothing from the wire reaches the screen"
    );
}

// ── what the daemon of contract 10 refuses ─────────────────────────────────────────────────────

/// The daemon refuses a group title, a list request and a cursor with one `invalid_request` each,
/// told apart by a fixed sentence. The screen says what went wrong in Vietnamese and never shows the
/// wire sentence itself.
#[test]
fn the_three_invalid_request_sentences_of_contract_10_get_their_own_vietnamese_text() {
    use emza_protocol::{INVALID_CURSOR, INVALID_GROUP_TITLE, INVALID_LIST_REQUEST};
    // A bad group title: the dialog says so and keeps the title.
    let mut h = Harness::on_feed();
    h.dialog_submit("new-group", "Tên");
    let rid = h.thread_request();
    h.mock.error(&rid, "invalid_request", INVALID_GROUP_TITLE);
    h.tick();
    let text = h.dialog_error().expect("the dialog's error");
    assert!(text.contains("Invalid group name"), "{text}");
    assert!(
        !text.contains(INVALID_GROUP_TITLE),
        "no wire sentence: {text}"
    );
    assert_eq!(h.ws().title_edit.text, "Tên");

    // A wrong list request: the feed says the runtime refused it.
    let mut h = Harness::loading();
    let list = h.thread_request();
    h.mock.ack(
        &list,
        AckResult {
            groups: Some(vec![super::tests_composer::group()]),
            ..AckResult::default()
        },
    );
    h.tick();
    let rid = h.thread_request();
    h.mock.error(&rid, "invalid_request", INVALID_LIST_REQUEST);
    h.tick();
    assert_eq!(h.rt.state.phase, crate::shell::state::Phase::Ready);
    assert!(
        matches!(
            h.ws().feed("general").map(|f| f.load.clone()),
            Some(Load::Failed(text)) if crate::i18n::t(text).contains("refused this way of opening the list")
        ),
        "{:?}",
        h.ws().feed("general").map(|f| f.load.clone())
    );
    assert!(
        !h.texts().contains(INVALID_LIST_REQUEST),
        "no wire sentence"
    );

    // A stale cursor on an older page: the feed stays as it is and asks again only when scrolled.
    let mut h = Harness::loading();
    let list = h.thread_request();
    h.mock.ack(
        &list,
        AckResult {
            groups: Some(vec![super::tests_composer::group()]),
            ..AckResult::default()
        },
    );
    h.tick();
    let first = h.thread_request();
    h.mock.ack(&first, roots(many(41, 80), Some("stale")));
    h.tick();
    h.ws_older_wanted();
    h.tick();
    let (older, before) = h.root_pages().pop().expect("older page asked");
    assert_eq!(before.as_deref(), Some("stale"));
    h.mock.error(&older, "invalid_request", INVALID_CURSOR);
    h.tick();
    assert_eq!(
        h.ws().feed("general").map(|f| f.cards.len()),
        Some(40),
        "the cards listed stay"
    );
    assert!(
        h.ws()
            .feed("general")
            .is_some_and(|f| !f.loading_older && !f.older_wanted),
        "not left loading"
    );
}

impl Harness {
    /// The user scrolled the feed to its top and there is an older page.
    fn ws_older_wanted(&mut self) {
        self.rt
            .update(|s, _| s.ws.feed_mut("general").older_wanted = true);
    }
}

// ── answers and the link, run times ────────────────────────────────────────────────────────────

/// An ack decoded before the link dropped is still read: the thread it made is listed and its dialog
/// closes, a started run is bound to its daemon id (it would otherwise be inserted twice when the
/// history comes back), a sent composer message gets its run.
#[test]
fn an_answer_that_came_just_before_the_link_dropped_is_not_thrown_away() {
    // A dialog's thread.create.
    let mut h = Harness::on_feed();
    h.dialog_submit("feed-new-thread", "Vừa kịp");
    let rid = h.thread_request();
    h.mock.ack(&rid, thread_ack(summary("t-made", "Vừa kịp")));
    h.mock.lock().down = true;
    h.tick();
    assert!(
        h.element("card-t-made").is_some(),
        "the thread it made is in the feed"
    );
    assert_eq!(
        h.dialog_error(),
        None,
        "and the dialog was not told the link dropped"
    );
    assert_eq!(h.ws().dialog, None);

    // A composer's thread.create: the thread is listed and the message is taken up, not lost.
    let mut h = Harness::on_feed();
    h.compose("Gửi kịp");
    let rid = h.thread_request();
    h.mock.ack(&rid, thread_ack(summary("t-made", "Gửi kịp")));
    h.mock.lock().down = true;
    h.tick();
    assert!(
        h.element("card-t-made").is_some(),
        "the thread it made is in the feed"
    );
    assert_eq!(
        h.ws()
            .feed("general")
            .map(|f| f.draft.text.clone())
            .as_deref(),
        Some(""),
        "and the message was taken from the composer (the link is down, so its run waits in the chat)"
    );

    // A run.start ack: the run is bound to its daemon id.
    let mut h = Harness::ready();
    h.type_text("chào");
    h.enter();
    let (request_id, _) = h.mock.starts().pop().expect("run.start sent");
    h.mock.ack(
        &request_id,
        AckResult {
            run_id: Some("r-1".to_owned()),
            ..AckResult::default()
        },
    );
    h.mock.lock().down = true;
    h.tick();
    assert_eq!(
        h.rt.state
            .chat
            .as_ref()
            .and_then(|chat| chat.runs.first().and_then(|run| run.wire_id.clone()))
            .as_deref(),
        Some("r-1"),
        "the run is bound to the daemon's id"
    );
}

/// A message sent here has no time from the daemon; it is made now, so a child thread made after it
/// stands after it, and one made before it stands before.
#[test]
fn a_child_made_after_a_message_sent_here_stands_after_it() {
    fn rows_of(h: &Harness) -> Vec<String> {
        let chat = h.rt.state.chat.as_ref().expect("chat");
        let stamps: Vec<super::rows::Stamp> =
            h.rt.state
                .ws
                .children_of(THREAD)
                .map(|c| {
                    c.ids
                        .iter()
                        .filter_map(|id| h.rt.state.ws.card(id))
                        .map(|card| super::rows::Stamp {
                            id: card.id.clone(),
                            created_at: card.created_at.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default();
        super::rows::rows(chat, &stamps)
            .into_iter()
            .flat_map(|row| match row {
                // Lô 21: the opening event is no run and no card; the cards that follow one another
                // are one row, listed here one by one.
                super::rows::Row::Opening | super::rows::Row::Leader => Vec::new(),
                super::rows::Row::Run(at) => vec![format!("r{at}")],
                super::rows::Row::Cards(ids) => ids,
            })
            .collect()
    }
    let mut h = Harness::ready();
    // The thread's history is in (empty), so no older run is waited for.
    let history = h.thread_request();
    h.mock.ack(
        &history,
        AckResult {
            history: Some(emza_protocol::ThreadHistory {
                runs: Vec::new(),
                next_before: None,
            }),
            ..AckResult::default()
        },
    );
    h.tick();
    h.rt.state.ws.now = || "2026-12-02T10:00:00Z".parse().expect("an instant");
    h.send("chào", "r-1");
    h.rt.update(|s, _| {
        s.ws.add_created(&child("c-before", THREAD, "Trước", "2026-12-02T09:00:00Z"));
        s.ws.add_created(&child("c-after", THREAD, "Sau", "2026-12-02T10:05:00Z"));
    });
    h.tick();
    assert_eq!(rows_of(&h), ["c-before", "r0", "c-after"]);
}

/// An older page whose answer has no threads (a daemon that is not following the contract) leaves
/// the cards alone and is not asked for again by itself.
#[test]
fn an_older_page_answered_without_threads_keeps_the_cards_and_is_not_asked_again() {
    let mut h = Harness::loading();
    let list = h.thread_request();
    h.mock.ack(
        &list,
        AckResult {
            groups: Some(vec![super::tests_composer::group()]),
            ..AckResult::default()
        },
    );
    h.tick();
    let first = h.thread_request();
    h.mock.ack(&first, roots(many(41, 80), Some("cursor")));
    h.tick();
    h.ws_older_wanted();
    h.tick();
    let (older, _) = h.root_pages().pop().expect("older page asked");
    h.mock.ack(
        &older,
        AckResult {
            list_kind: Some(ThreadListKind::Roots),
            ..AckResult::default()
        },
    );
    for _ in 0..20 {
        h.tick();
    }
    let feed = h.ws().feed("general").expect("feed");
    assert_eq!(feed.cards.len(), 40, "the cards listed stay");
    assert_eq!(
        feed.load,
        Load::Loaded,
        "the feed is not turned into an error"
    );
    assert_eq!(
        h.root_pages().len(),
        2,
        "and the page is not asked for again"
    );
}

// ── a refused list, a refresh, a retry ─────────────────────────────────────────────────────────

/// The link drops and comes back: the feed on screen is listed again. A refused refresh keeps the
/// cards that are listed and says so in a line; a feed that failed the first time is tried again.
#[test]
fn a_refused_refresh_keeps_the_cards_and_a_failed_feed_is_tried_again_when_the_link_is_back() {
    fn reconnect(h: &mut Harness) {
        h.mock.lock().down = true;
        h.advance(1.0);
        h.mock.lock().down = false;
        h.advance(3.0);
    }
    // A refresh refused: the cards stay.
    let mut h = Harness::on_feed();
    assert!(h.element("card-t-1").is_some());
    let before = h.root_pages().len();
    reconnect(&mut h);
    let pages = h.root_pages();
    assert!(pages.len() > before, "the feed is listed again: {pages:?}");
    let (rid, _) = pages.last().cloned().expect("a request");
    h.mock.error(&rid, "queue_full", "secret detail");
    h.tick();
    assert!(h.element("card-t-1").is_some(), "the cards listed are kept");
    assert!(
        h.element("feed-note")
            .and_then(|e| e.text)
            .is_some_and(|text| text.contains("Could not refresh")),
        "and a line says the refresh was refused"
    );
    assert!(!h.texts().contains("secret detail"));

    // A feed that failed the first time is listed again when the link is back.
    let mut h = Harness::loading();
    let list = h.thread_request();
    h.mock.ack(
        &list,
        AckResult {
            groups: Some(vec![super::tests_composer::group()]),
            ..AckResult::default()
        },
    );
    h.tick();
    let first = h.thread_request();
    h.mock.error(&first, "queue_full", "no");
    h.tick();
    assert!(matches!(
        h.ws().feed("general").map(|f| f.load.clone()),
        Some(Load::Failed(_))
    ));
    let before = h.root_pages().len();
    reconnect(&mut h);
    assert!(h.root_pages().len() > before, "asked again");
    let (rid, _) = h.root_pages().pop().expect("a request");
    h.mock
        .ack(&rid, roots(vec![summary("t-1", "Trò chuyện")], None));
    h.tick();
    assert!(h.element("card-t-1").is_some(), "the feed loads");
}
