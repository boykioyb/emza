//! Lô 12 screens on the headless `Runtime` with the fixture workspace (`workspace::fixture`, no
//! daemon): the group sidebar, the feed, the thread screen, the way back and the keyboard. The same
//! screens over a mock daemon are in `chat::tests_feed`; the dialogs are in `shell::tests_t23`.

use emza_design_system::Theme;
use emza_protocol::ThreadSummary;
use rune::{ElementInfo, Env, Ime, Key, KeyEvent, Mods, Runtime};

use crate::chat::Chat;
use crate::dev_source::Scenario;
use crate::inspector::view::FIXTURE_THREAD;
use crate::shell::actions;
use crate::shell::prefs::Prefs;
use crate::shell::state::{Connection, Phase, State};
use crate::shell::view::view;
use crate::workspace::fixture::{FIXTURE_CHILDREN, FIXTURE_GROUP};
use crate::workspace::state::{Route, Workspace};

const FRAME: f64 = 1.0 / 60.0;
const WIDE: (f32, f32) = (1440.0, 900.0);

fn state(thread: bool) -> State {
    let mut s = State::new(Phase::Ready, Prefs::default(), None);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = Workspace::fixture();
    if thread {
        s.ws.open_thread(FIXTURE_THREAD);
        s.chat = Some(Chat::from_fixture(Scenario::Normal).expect("fixture"));
    }
    s
}

fn runtime_of(state: State, size: (f32, f32)) -> Runtime<State> {
    let mut r = Runtime::new(state, view, size, Env::new(true, 1.0));
    r.on_key = Some(actions::on_key);
    r.poll = Some(crate::shell::poll);
    r.frame(0.0);
    settle(&mut r);
    r
}

/// The feed of the first fixture group.
fn feed() -> Runtime<State> {
    runtime_of(state(false), WIDE)
}

/// The fixture thread with its chat and its two child threads.
fn thread() -> Runtime<State> {
    runtime_of(state(true), WIDE)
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

fn click(r: &mut Runtime<State>, key: &str) {
    let (x, y) = r.find(key).unwrap_or_else(|| panic!("no hit point {key}"));
    r.pointer_move(x, y);
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    settle(r);
}

fn press(r: &mut Runtime<State>, key: Key) {
    r.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    r.frame(FRAME);
}

fn command(r: &mut Runtime<State>, c: char) {
    r.key(KeyEvent {
        key: Key::Command(c),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    });
    settle(r);
}

/// A key as the app hears it: the window's capture (`actions::on_key`, installed with
/// `App::on_key_capture`) first, before the focused control, and the focused control when the
/// window leaves it. The headless runtime only has the fallback, which a focused text field
/// would consume.
fn window_key(r: &mut Runtime<State>, key: Key, mods: Mods) {
    let ev = KeyEvent { key, mods };
    let mut taken = false;
    r.update(|s, tx| taken = actions::on_key(s, &ev, tx));
    if !taken {
        r.key(ev);
    }
    settle(r);
}

fn theme(r: &Runtime<State>) -> Theme {
    r.state.theme(true, false)
}

fn route(r: &Runtime<State>) -> Option<Route> {
    r.state.ws.route.clone()
}

fn on_feed(r: &Runtime<State>) -> bool {
    route(r) == Some(Route::Feed(FIXTURE_GROUP.to_owned()))
}

fn card(id: &str) -> String {
    crate::workspace::card::key(id)
}

fn local_card(n: usize) -> ThreadSummary {
    ThreadSummary {
        thread_id: format!("t-x-{n:03}"),
        group_id: FIXTURE_GROUP.to_owned(),
        title: format!("Thread {n}"),
        parent_id: None,
        created_at: Some(format!("2026-12-01T{:02}:{:02}:00Z", 10 + n / 60, n % 60)),
        last_activity_at: Some(format!("2026-12-01T{:02}:{:02}:00Z", 10 + n / 60, n % 60)),
        run_count: Some(1),
        child_count: Some(0),
        last_run_state: Some(emza_protocol::RunStatus::Completed),
    }
}

// ── the sidebar ────────────────────────────────────────────────────────────────────────────────

/// Groups, newest activity first; a row says its title, the preview line, the thread count and the
/// time, in its name too; the open one is the selected row.
#[test]
fn the_sidebar_lists_groups_with_preview_time_and_the_open_one_selected() {
    let r = feed();
    let shell = info(&r, "group-g-shell");
    assert_eq!(shell.role, "listitem");
    let label = shell.label.expect("a name");
    for part in ["Thiết kế shell", "Báo cáo tuần", "4 thread", "active"] {
        assert!(label.contains(part), "{part:?} in {label:?}");
    }
    assert!(shell.item_selected, "the open group is the selected row");
    let jp = info(&r, "group-g-jp");
    assert!(!jp.item_selected);
    assert!(
        shell.rect[1] < jp.rect[1],
        "newest activity first: {:?} above {:?}",
        shell.rect,
        jp.rect
    );
    // With projects (the fixture has two) the top row is the switcher's button; the plain heading
    // is for a daemon without projects (`a_daemon_that_predates_projects_…` in `chat::tests_projects`).
    assert_eq!(info(&r, "sidebar-project").role, "button");
}

/// News in a group the user is not looking at lights its dot and moves it up; opening it clears
/// the dot. The open group never shows one.
#[test]
fn a_group_with_news_shows_a_dot_and_opening_it_clears_the_dot() {
    let mut r = feed();
    assert!(
        !info(&r, "group-g-jp")
            .label
            .expect("name")
            .contains("has new changes")
    );
    r.update(|s, _| {
        s.ws.touch_group("g-jp", "2026-12-01T12:00:00Z", Some("Việc mới"));
    });
    settle(&mut r);
    let jp = info(&r, "group-g-jp");
    assert!(
        jp.label
            .as_deref()
            .is_some_and(|l| l.contains("has new changes") && l.contains("Việc mới")),
        "{:?}",
        jp.label
    );
    assert!(
        jp.rect[1] < info(&r, "group-g-shell").rect[1],
        "and it moved up"
    );
    click(&mut r, "group-g-jp");
    assert_eq!(r.state.ws.open_group_id(), Some("g-jp"));
    assert!(
        !info(&r, "group-g-jp")
            .label
            .expect("name")
            .contains("has new changes")
    );
    // Activity in the group that is open is not news to the user who is looking at it.
    r.update(|s, _| {
        s.ws.touch_group("g-jp", "2026-12-01T13:00:00Z", Some("Nữa"));
    });
    settle(&mut r);
    assert!(
        !info(&r, "group-g-jp")
            .label
            .expect("name")
            .contains("has new changes")
    );
}

/// Lô 13: Inbox, My Work and Calendar are gone (nothing behind them, and in English): the sidebar
/// is the project, "New group", the search, the groups and Settings. Tab goes from the search to the
/// group list.
#[test]
fn the_sidebar_has_no_fake_inbox_my_work_or_calendar() {
    let mut r = feed();
    for key in ["inbox", "my-work", "calendar"] {
        assert!(!has(&r, key), "{key}");
    }
    let sidebar = info(&r, "sidebar").rect;
    for e in live(&r) {
        if let Some(text) = e.text.as_deref()
            && e.rect[0] < sidebar[0] + sidebar[2]
        {
            for gone in ["Inbox", "My Work", "Calendar"] {
                assert!(!text.contains(gone), "{gone} in {text:?}");
            }
        }
    }
    r.update(|_, tx| tx.focus("new-group", true));
    r.frame(FRAME);
    press(&mut r, Key::Tab);
    assert!(
        r.presented_focus_key()
            .is_some_and(|key| key.starts_with("group-g-")),
        "from the navigation rows straight to the group list: {:?}",
        r.presented_focus_key()
    );
}

/// The group list is one Tab stop, on the row the keyboard is on (the open group, or where ↑/↓ moved
/// it): Tab does not walk every group.
#[test]
fn the_group_list_is_one_tab_stop_on_the_current_row() {
    let stops = |r: &mut Runtime<State>| {
        let mut seen = Vec::new();
        for _ in 0..30 {
            press(r, Key::Tab);
            if let Some(key) = r.presented_focus_key()
                && key.starts_with("group-g-")
                && !seen.contains(&key.to_owned())
            {
                seen.push(key.to_owned());
            }
        }
        seen
    };
    let mut r = feed();
    assert_eq!(stops(&mut r), ["group-g-shell"], "one stop: the open group");
    // ↓ moves the cursor to the next group without opening it, and the stop moves with it.
    r.update(|_, tx| tx.focus("group-g-shell", true));
    r.frame(FRAME);
    press(&mut r, Key::Down);
    assert!(on_feed(&r), "the group stays unopened");
    assert_eq!(r.state.ws.current_group().as_deref(), Some("g-jp"));
    assert_eq!(stops(&mut r), ["group-g-jp"]);
}

/// A title of 200 graphemes is cut inside the row, never past the sidebar's edge.
#[test]
fn a_long_unicode_group_title_is_cut_inside_its_row() {
    let mut s = state(false);
    let long = "Việt語".repeat(40);
    s.ws.set_groups(&[emza_protocol::GroupSummary {
        group_id: "g-long".into(),
        title: long.clone(),
        created_at: "2026-11-01T08:00:00Z".into(),
        last_activity_at: "2026-12-01T09:00:00Z".into(),
        thread_count: 1,
        latest_thread_title: None,
    }]);
    let r = runtime_of(s, (850.0, 720.0));
    let row = info(&r, "group-g-long");
    let text = live(&r)
        .into_iter()
        .find(|e| {
            e.path.starts_with(&row.path)
                && e.text.as_deref().is_some_and(|t| t.starts_with("Việt語"))
        })
        .expect("the row's title");
    assert!(text.truncate && text.text_cut, "cut with an ellipsis");
    let sidebar = info(&r, "sidebar");
    assert!(text.rect[0] + text.rect[2] <= sidebar.rect[0] + sidebar.rect[2] + 0.5);
}

/// A thousand groups mount a window of rows, scroll, and picking one is local.
#[test]
fn a_thousand_groups_mount_a_window_of_rows_and_picking_one_stays_local() {
    let mut s = state(false);
    let many: Vec<_> = (0..1000)
        .map(|i| emza_protocol::GroupSummary {
            group_id: format!("g-{i:04}"),
            title: format!("Group {i}"),
            created_at: "2026-11-01T08:00:00Z".into(),
            last_activity_at: "2026-11-01T08:00:00Z".into(),
            thread_count: 1,
            latest_thread_title: None,
        })
        .collect();
    s.ws.set_groups(&many);
    let mut r = runtime_of(s, (1440.0, 800.0));
    let mounted = |r: &Runtime<State>| {
        live(r)
            .iter()
            .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("group-g-")))
            .count()
    };
    assert!(mounted(&r) < 80, "{}", mounted(&r));
    r.update(|_, tx| tx.scroll_to_bottom_instant("sidebar-scroll"));
    settle(&mut r);
    assert!(mounted(&r) < 80, "{}", mounted(&r));
    assert!(
        has(&r, "group-g-0999"),
        "the last row is mounted at the bottom"
    );
    click(&mut r, "group-g-0999");
    assert_eq!(r.state.ws.open_group_id(), Some("g-0999"));
    assert!(r.state.outbox.is_empty(), "picking is entirely local");
}

/// "New group" is the sidebar's one action; without groups the main pane offers "Create group".
#[test]
fn with_no_group_the_main_pane_says_so_and_offers_group_moi() {
    let mut s = state(false);
    s.ws = Workspace::default();
    s.ws.set_groups(&[]);
    let mut r = runtime_of(s, WIDE);
    assert!(has(&r, "main-empty"));
    assert!(has(&r, "empty-new-group"));
    click(&mut r, "empty-new-group");
    assert!(has(&r, "create-dialog"));
}

// ── the feed ───────────────────────────────────────────────────────────────────────────────────

/// Cards oldest on top, newest at the bottom, each with its title, counts and state; the newest
/// card is the one that is "answering".
#[test]
fn the_feed_stacks_cards_oldest_to_newest_with_their_counts_and_state() {
    let r = feed();
    let order = ["t-connect", "t-layout", FIXTURE_THREAD, "t-weekly"];
    let ys: Vec<f32> = order.iter().map(|id| info(&r, &card(id)).rect[1]).collect();
    assert!(ys.windows(2).all(|w| w[0] < w[1]), "oldest on top: {ys:?}");
    let weekly = info(&r, &card("t-weekly")).label.expect("a name");
    for part in ["Báo cáo tuần", "4 replies", "answering"] {
        assert!(weekly.contains(part), "{part:?} in {weekly:?}");
    }
    assert!(
        !weekly.contains("0 thread con"),
        "a zero is not said: {weekly:?}"
    );
    let root = info(&r, &card(FIXTURE_THREAD)).label.expect("a name");
    assert!(
        !root.contains("thread con"),
        "child threads are not counted on screen (ADR-0027): {root:?}"
    );
    assert!(!root.contains("answering"), "{root:?}");
    assert!(has(&r, "feed-new-thread"));
    assert!(has(&r, "feed-composer"));
    // The newest card sits above the composer, inside the window.
    let newest = info(&r, &card("t-weekly")).rect;
    let composer = info(&r, "feed-composer").rect;
    assert!(
        newest[1] + newest[3] <= composer[1] + 0.5,
        "{newest:?} {composer:?}"
    );
}

/// ↑/↓ move the keyboard's card (the list is one Tab stop), Home/End go to the ends, Enter opens
/// the card the cursor is on.
#[test]
fn the_feed_is_one_list_arrows_move_the_card_and_enter_opens_it() {
    let mut r = feed();
    r.update(|_, tx| tx.focus("feed-list", true));
    r.frame(FRAME);
    let cursor = |r: &Runtime<State>| {
        r.state
            .ws
            .feed(FIXTURE_GROUP)
            .and_then(|feed| feed.cursor.clone())
    };
    assert_eq!(
        cursor(&r).as_deref(),
        Some("t-weekly"),
        "starts on the newest"
    );
    press(&mut r, Key::Up);
    assert_eq!(cursor(&r).as_deref(), Some(FIXTURE_THREAD));
    press(&mut r, Key::Up);
    press(&mut r, Key::Up);
    press(&mut r, Key::Up);
    assert_eq!(cursor(&r).as_deref(), Some("t-connect"), "stops at the top");
    press(&mut r, Key::Down);
    assert_eq!(cursor(&r).as_deref(), Some("t-layout"));
    press(&mut r, Key::End);
    assert_eq!(cursor(&r).as_deref(), Some("t-weekly"));
    press(&mut r, Key::Home);
    assert_eq!(cursor(&r).as_deref(), Some("t-connect"));
    press(&mut r, Key::Enter);
    settle(&mut r);
    assert_eq!(route(&r), Some(Route::Thread("t-connect".to_owned())));
    // Tab order: the list is one stop, the composer another, in that order.
    let mut r = feed();
    let mut seen = Vec::new();
    for _ in 0..30 {
        press(&mut r, Key::Tab);
        let name = live(&r)
            .into_iter()
            .find(|e| e.focused)
            .map(|e| {
                if e.path.split('/').any(|seg| seg == "feed-composer") {
                    "feed-composer".to_owned()
                } else {
                    e.key.unwrap_or_default()
                }
            })
            .unwrap_or_default();
        if !seen.contains(&name) {
            seen.push(name);
        }
    }
    let at = |k: &str| {
        seen.iter()
            .position(|s| s == k)
            .unwrap_or_else(|| panic!("{k}: {seen:?}"))
    };
    assert!(at("sidebar-find") < at("new-group") && at("new-group") < at("group-g-shell"));
    assert!(
        at("group-g-shell") < at("feed-list"),
        "sidebar, then the feed: {seen:?}"
    );
    assert!(
        at("feed-list") < at("feed-composer"),
        "then its composer: {seen:?}"
    );
}

/// Without a daemon the composer makes a thread titled by the first line, at the end of the feed,
/// and opens nothing.
#[test]
fn the_composer_makes_a_card_titled_by_the_first_line_at_the_end() {
    let mut r = feed();
    r.update(|_, tx| tx.focus("feed-composer", true));
    r.frame(FRAME);
    r.paste("Dòng đầu tiên\nDòng thứ hai".to_owned());
    r.frame(FRAME);
    press(&mut r, Key::Enter);
    settle(&mut r);
    let cards = r.state.ws.feed(FIXTURE_GROUP).expect("feed").cards.clone();
    let last = cards.last().expect("a card").clone();
    assert_eq!(r.state.ws.card(&last).expect("card").title, "Dòng đầu tiên");
    assert!(on_feed(&r), "nothing is opened");
    assert!(has(&r, &card(&last)));
    assert_eq!(
        r.state.ws.feed(FIXTURE_GROUP).map(|f| f.draft.text.clone()),
        Some(String::new())
    );
}

// ── the thread screen and the way back ─────────────────────────────────────────────────────────

/// A card opens its thread: breadcrumb "Group › Thread" (its last step, the group, is the way back: there
/// is no back button since Lô 21), the chat with the child cards among its messages and the composer.
/// Back returns to the feed (the group step, Esc and ⌘[).
#[test]
fn a_card_opens_its_thread_and_back_returns_to_the_feed_by_button_esc_and_cmd_bracket() {
    for how in ["button", "esc", "cmd-bracket"] {
        let mut s = state(false);
        s.chat = Some(Chat::from_fixture(Scenario::Normal).expect("fixture"));
        let mut r = runtime_of(s, WIDE);
        assert!(
            !has(&r, "nav-back"),
            "{how}: nothing to go back to on a feed"
        );
        click(&mut r, &card(FIXTURE_THREAD));
        assert_eq!(
            route(&r),
            Some(Route::Thread(FIXTURE_THREAD.to_owned())),
            "{how}"
        );
        assert_eq!(
            info(&r, "thread-header").label.as_deref(),
            Some("Emza › Thiết kế shell › Dựng khung cho workspace")
        );
        assert!(
            has(&r, "message-list") && has(&r, "composer-input"),
            "{how}: the chat"
        );
        for child in FIXTURE_CHILDREN {
            assert!(
                has(&r, &card(child)),
                "{how}: child card {child} among the messages"
            );
        }
        assert!(
            !has(&r, "thread-new-child"),
            "no child thread button (ADR-0027)"
        );
        match how {
            "button" => click(&mut r, "crumb-0"),
            "esc" => window_key(&mut r, Key::Escape, Mods::default()),
            _ => window_key(
                &mut r,
                Key::Command('['),
                Mods {
                    cmd: true,
                    ..Mods::default()
                },
            ),
        }
        assert!(on_feed(&r), "{how}: back on the feed");
        assert!(!has(&r, "nav-back"), "{how}: and nothing further back");
        assert!(r.state.ws.back.is_empty(), "{how}");
    }
}

/// Esc during an IME composition belongs to the IME: the thread screen stays. After the commit it
/// is the window's again.
#[test]
fn esc_during_an_ime_composition_does_not_leave_the_thread() {
    let mut r = thread();
    r.update(|_, tx| tx.focus("composer-input", true));
    r.frame(FRAME);
    r.ime(Ime::Preedit("にほん".into(), Some((9, 9)), Vec::new()));
    r.frame(FRAME);
    let esc = KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    };
    let mut tx = rune::Tx::default();
    assert!(
        !actions::on_key(&mut r.state, &esc, &mut tx),
        "the window leaves Esc to the IME"
    );
    assert_eq!(route(&r), Some(Route::Thread(FIXTURE_THREAD.to_owned())));
    r.ime(Ime::Commit("日本".into()));
    r.frame(FRAME);
    assert!(
        actions::on_key(&mut r.state, &esc, &mut tx),
        "after the commit it goes back"
    );
    assert!(on_feed(&r));
}

/// The child cards among the messages are Tab stops of their own: Enter and Space open them, and
/// their name says what the chip shows (Lô 21: its title and "2 replies" or "no messages yet").
#[test]
fn child_cards_among_the_messages_are_reachable_and_open_with_enter_and_space() {
    let mut r = thread();
    let first = card(FIXTURE_CHILDREN[0]);
    let name = info(&r, &first).label.expect("a name");
    assert!(
        name.contains("Kiểm tra kết nối") && name.contains("2 replies"),
        "{name:?}"
    );
    assert!(info(&r, &first).focusable, "a Tab stop");
    // Tab walks to both, between the transcript and the composer.
    let mut seen = Vec::new();
    for _ in 0..40 {
        press(&mut r, Key::Tab);
        let name = live(&r)
            .into_iter()
            .find(|e| e.focused)
            .map(|e| {
                if e.path.split('/').any(|seg| seg == "composer-input") {
                    "composer-input".to_owned()
                } else {
                    e.key.unwrap_or_default()
                }
            })
            .unwrap_or_default();
        if !seen.contains(&name) {
            seen.push(name);
        }
    }
    let at = |k: &str| {
        seen.iter()
            .position(|s| s == k)
            .unwrap_or_else(|| panic!("{k}: {seen:?}"))
    };
    assert!(at("message-list") < at(&first));
    assert!(at(&first) < at(&card(FIXTURE_CHILDREN[1])));
    assert!(at(&card(FIXTURE_CHILDREN[1])) < at("composer-input"));
    // Enter.
    r.update(|_, tx| tx.focus(first.clone(), true));
    r.frame(FRAME);
    press(&mut r, Key::Enter);
    settle(&mut r);
    assert_eq!(
        route(&r),
        Some(Route::Thread(FIXTURE_CHILDREN[0].to_owned()))
    );
    // Back, then Space on the second.
    window_key(&mut r, Key::Escape, Mods::default());
    assert_eq!(route(&r), Some(Route::Thread(FIXTURE_THREAD.to_owned())));
    let second = card(FIXTURE_CHILDREN[1]);
    r.update(|_, tx| tx.focus(second.clone(), true));
    r.frame(FRAME);
    press(&mut r, Key::Text(" ".into()));
    settle(&mut r);
    assert_eq!(
        route(&r),
        Some(Route::Thread(FIXTURE_CHILDREN[1].to_owned()))
    );
}

/// feed → thread → child, then a breadcrumb step to the thread: Back lands on the feed, not on the
/// child it came from (a step above the screen is a way back, it does not pile on).
#[test]
fn a_breadcrumb_step_trims_the_way_back_instead_of_growing_it() {
    let mut r = thread();
    click(&mut r, &card(FIXTURE_CHILDREN[0]));
    assert_eq!(
        route(&r),
        Some(Route::Thread(FIXTURE_CHILDREN[0].to_owned()))
    );
    assert_eq!(
        info(&r, "thread-header").label.as_deref(),
        Some("Emza › Thiết kế shell › Dựng khung cho workspace › Kiểm tra kết nối"),
        "Group › Thread › Thread con"
    );
    click(&mut r, "crumb-1");
    assert_eq!(route(&r), Some(Route::Thread(FIXTURE_THREAD.to_owned())));
    assert_eq!(r.state.ws.back.len(), 1, "only the feed is behind");
    click(&mut r, "crumb-0");
    assert!(on_feed(&r), "Back lands on the feed");
    // And the group step goes straight to the feed.
    let mut r = thread();
    click(&mut r, &card(FIXTURE_CHILDREN[1]));
    click(&mut r, "crumb-0");
    assert!(on_feed(&r));
    assert!(r.state.ws.back.is_empty());
}

/// A sidebar pick is not "forward": it starts over, with nothing to go back to.
#[test]
fn picking_a_group_from_a_thread_leaves_nothing_to_go_back_to() {
    let mut r = thread();
    assert!(!r.state.ws.back.is_empty(), "the feed is behind the thread");
    click(&mut r, "group-g-jp");
    assert_eq!(r.state.ws.open_group_id(), Some("g-jp"));
    assert!(r.state.ws.back.is_empty());
}

/// Back puts the feed where the user left it, scrolled: by the button, by Esc and by ⌘[.
#[test]
fn back_restores_the_scroll_of_the_feed_by_button_esc_and_cmd_bracket() {
    for how in ["button", "esc", "cmd-bracket"] {
        let mut s = state(false);
        for n in 0..60 {
            s.ws.add_created(&local_card(n));
        }
        let mut r = runtime_of(s, WIDE);
        let scroll = r.state.ws.feed(FIXTURE_GROUP).expect("feed").scroll.clone();
        assert!(scroll.get().at_bottom(), "{how}: starts on the newest");
        let list = info(&r, "feed-list").rect;
        let (cx, cy) = (list[0] + list[2] / 2.0, list[1] + list[3] / 2.0);
        for _ in 0..12 {
            r.wheel(cx, cy, 120.0);
            r.frame(FRAME);
        }
        settle(&mut r);
        let before = scroll.get();
        assert!(
            !before.at_bottom() && before.offset > 0.0,
            "{how}: scrolled up: {before:?}"
        );
        // A card in view.
        let list = info(&r, "feed-list").rect;
        let target = live(&r)
            .into_iter()
            .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with("card-t-x-")))
            .find(|e| {
                e.rect[1] > list[1] + 10.0 && e.rect[1] + e.rect[3] < list[1] + list[3] - 10.0
            })
            .and_then(|e| e.key)
            .expect("a card in view");
        let y_before = info(&r, &target).rect[1];
        click(&mut r, &target);
        assert!(
            r.state.ws.open_thread_id().is_some(),
            "{how}: a thread opened"
        );
        match how {
            "button" => click(&mut r, "crumb-0"),
            "esc" => window_key(&mut r, Key::Escape, Mods::default()),
            _ => window_key(
                &mut r,
                Key::Command('['),
                Mods {
                    cmd: true,
                    ..Mods::default()
                },
            ),
        }
        assert!(on_feed(&r), "{how}");
        let after = scroll.get();
        assert!(
            !after.at_bottom(),
            "{how}: not thrown to the newest: {after:?}"
        );
        // The rows are measured again as they remount, so the offset moves a few points; what
        // matters is that the card the user was looking at is where they left it.
        assert!(has(&r, &target), "{how}: the same card is on screen");
        let y_after = info(&r, &target).rect[1];
        assert!(
            (y_after - y_before).abs() < 30.0,
            "{how}: the card moved from {y_before} to {y_after} ({before:?} -> {after:?})"
        );
    }
}

/// ⌘N opens "New thread" in the group on screen, also from a thread of it; "New thread" of the
/// feed does the same and prefills today's date.
#[test]
fn cmd_n_opens_a_new_thread_in_the_open_group_also_from_a_thread() {
    let mut r = thread();
    command(&mut r, 'n');
    assert_eq!(
        r.state.ws.dialog,
        Some(crate::workspace::state::Dialog::NewThread {
            group: FIXTURE_GROUP.to_owned()
        })
    );
    assert!(has(&r, "create-dialog"));
    let _ = theme(&r);
}

/// ⌘N does not replace a dialog that is open (what was typed in it would be lost).
#[test]
fn cmd_n_does_not_replace_a_dialog_that_is_open() {
    let mut r = feed();
    click(&mut r, "new-group");
    r.paste("Đang gõ".to_owned());
    r.frame(FRAME);
    assert_eq!(
        r.state.ws.dialog,
        Some(crate::workspace::state::Dialog::NewGroup)
    );
    window_key(
        &mut r,
        Key::Command('n'),
        Mods {
            cmd: true,
            ..Mods::default()
        },
    );
    assert_eq!(
        r.state.ws.dialog,
        Some(crate::workspace::state::Dialog::NewGroup),
        "the group dialog is still the one open"
    );
    assert_eq!(r.state.ws.title_edit.text, "Đang gõ", "with what was typed");
}

// ── Lô 13: the polish ──────────────────────────────────────────────────────────────────────────

/// A card says its meta on one line and leaves out what is zero: no "0 reply". It never counts child
/// threads (Lô 22, ADR-0027), though the card of the fixture's root thread has two.
#[test]
fn a_card_says_its_meta_on_one_line_with_dots_and_leaves_out_zeros() {
    let r = feed();
    let meta = |id: &str| {
        live(&r)
            .into_iter()
            .find(|e| {
                e.key.as_deref() == Some("meta") && e.path.contains(&format!("{}/", card(id)))
            })
            .and_then(|e| e.text)
            .unwrap_or_else(|| panic!("no meta in {id}"))
    };
    // Lô 15: only the counts, dimmed, after the title (the time is at the right, the day above).
    let root = meta(FIXTURE_THREAD);
    assert_eq!(root, "1 reply", "its two child threads are not counted");
    let weekly = meta("t-weekly");
    assert_eq!(weekly, "4 replies");
    // One line: the title row and this one only (the meta is a single text).
    let line = live(&r)
        .into_iter()
        .find(|e| e.key.as_deref() == Some("meta") && e.path.contains(&card("t-weekly")))
        .expect("the meta line");
    assert!(line.rect[3] <= 20.5, "one 20 pt line: {:?}", line.rect);
    // Counts that are zero are not spoken either.
    let name = info(&r, &card("t-connect")).label.expect("a name");
    assert!(
        !name.split(", ").any(|part| part.starts_with("0 ")),
        "{name:?}"
    );
}

/// Lô 13: captions are 12 / 16 on screen (they were 11), with the secondary ink. Lô 15: a feed row's
/// counts and time are the UI size (13 / 20) in the secondary ink, like the demo's dim meta. Lô 17:
/// the "N thread" line over the list is gone (the list's name says the count), and the headings over
/// the groups are dim captions.
#[test]
fn feed_secondary_text_uses_the_secondary_ink_and_there_is_no_thread_count_line() {
    let r = feed();
    for key in ["meta", "when"] {
        let e = live(&r)
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("a {key} text"));
        let style = e.text_style.expect("a text style");
        assert_eq!((style.size, style.line_height), (13.0, 20.0), "{key}");
        assert_eq!(e.text_color, Some(theme(&r).text_secondary), "{key}");
    }
    assert!(!has(&r, "feed-count"), "no \"N thread\" line over the list");
    assert!(
        !live(&r).iter().any(|e| e.text.as_deref().is_some_and(|t| t
            .split(' ')
            .next()
            .is_some_and(|n| n.parse::<u32>().is_ok())
            && (t.ends_with(" thread") || t.ends_with(" threads")))),
        "and no count drawn anywhere"
    );
    // The count is in the list's name, once.
    let list = info(&r, "feed-list");
    assert!(
        list.label
            .as_deref()
            .is_some_and(|l| l.ends_with(", 4 threads")),
        "{:?}",
        list.label
    );
    let heading = live(&r)
        .into_iter()
        .find(|e| e.key.as_deref() == Some("day"))
        .expect("a heading");
    assert_eq!(heading.text_style.expect("style").size, 12.0, "a caption");
}

/// Lô 15: a thread is one line: the title, the dim counts and (while it is being answered) "đang
/// trả lời" after it, the time since its last news at the right edge, in that order and on one
/// baseline.
#[test]
fn a_feed_row_is_one_line_with_the_time_at_the_right() {
    let r = feed();
    let row = info(&r, &card("t-weekly"));
    let part = |key: &str| {
        live(&r)
            .into_iter()
            .find(|e| {
                e.key.as_deref() == Some(key) && e.path.starts_with(&format!("{}/", row.path))
            })
            .unwrap_or_else(|| panic!("no {key} in the row"))
    };
    let (title, meta, answering, when) =
        (part("title"), part("meta"), part("answering"), part("when"));
    let middle = |e: &ElementInfo| e.rect[1] + e.rect[3] / 2.0;
    for e in [&meta, &answering, &when] {
        assert!(
            (middle(e) - middle(&title)).abs() < 1.5,
            "one line: {:?}",
            e.rect
        );
    }
    assert!(
        meta.rect[0] >= title.rect[0] + title.rect[2],
        "counts after the title"
    );
    assert!(
        answering.rect[0] >= meta.rect[0] + meta.rect[2],
        "then the state"
    );
    assert!(
        when.rect[0] > answering.rect[0] + answering.rect[2],
        "the time last"
    );
    let edge = row.rect[0] + row.rect[2];
    assert!(
        (edge - (when.rect[0] + when.rect[2]) - emza_design_system::space::MD).abs() < 1.0,
        "the time ends at the row's padding: {edge} {:?}",
        when.rect
    );
    let limit = theme(&r).metrics().row_height + 2.0 * emza_design_system::space::XS;
    assert!(row.rect[3] <= limit + 0.5, "{} <= {limit}", row.rect[3]);
    let name = row.label.expect("a name");
    assert!(
        name.contains("4 replies") && name.contains("created ") && name.contains("answering"),
        "{name}"
    );
    // What the row shows at its right is in its name (voice control says what it sees), and
    // "answering" is still a status that is announced.
    let shown = when.text.clone().expect("a time");
    assert!(
        name.contains(&format!("active {shown}")),
        "{name} / {shown}"
    );
    assert_eq!(answering.role, "status");
    assert!(
        title.text.as_deref() == Some("Báo cáo tuần")
            && when.text.as_deref().is_some_and(|t| !t.is_empty()),
        "the title and a time"
    );
}

/// Lô 15, Lô 20, Lô 21: a child thread among the messages is a flat link, as Slack's "N replies" line:
/// no border and no fill at rest, 26 high, "↳" and the title in the link colour, what it holds dimmed,
/// no chevron; a Tab stop that Enter, Space and a press open; the "Xem thread ›" it shows under the
/// pointer takes its room at rest (the line does not change size) but is not drawn.
#[test]
fn a_child_thread_in_a_chat_is_a_flat_link_with_a_hook_and_no_chevron() {
    let mut r = thread();
    for _ in 0..30 {
        r.frame(FRAME);
    }
    let key = card("t-child-1");
    let row = info(&r, &key);
    assert_eq!(row.fill.a, 0.0, "no fill at rest");
    assert!(row.border_color.is_none_or(|c| c.a == 0.0), "no border");
    assert!(row.focusable, "a Tab stop");
    assert!((row.rect[3] - 26.0).abs() < 0.5, "26 high: {:?}", row.rect);
    let part = |name: &str| {
        live(&r)
            .into_iter()
            .find(|e| {
                e.key.as_deref() == Some(name) && e.path.starts_with(&format!("{}/", row.path))
            })
            .unwrap_or_else(|| panic!("no {name} in the row"))
    };
    let (hook, title, meta) = (part("hook"), part("title"), part("meta"));
    assert!(
        hook.rect[0] + hook.rect[2] <= title.rect[0],
        "↳ before the title"
    );
    assert!(
        title.rect[0] + title.rect[2] <= meta.rect[0],
        "then what it holds"
    );
    let t = theme(&r);
    assert_eq!(
        title.text_color,
        Some(t.link),
        "the title is in the link colour"
    );
    assert_eq!(title.text_style.expect("style").weight, 600.0, "bold");
    assert_eq!(
        meta.text.as_deref().map(|m| m.starts_with("2 replies")),
        Some(true)
    );
    assert!(
        !live(&r)
            .iter()
            .any(|e| e.key.as_deref() == Some("chevron") && e.path.starts_with(&row.path)),
        "no arrow after the title"
    );
    let hint = part("open-hint");
    assert_eq!(
        hint.opacity, 0.0,
        "the hint shows under the pointer or the keyboard only"
    );
    assert!(
        hint.rect[0] >= meta.rect[0] + meta.rect[2],
        "and has its room after what the line holds"
    );
    assert!(
        row.label
            .as_deref()
            .is_some_and(|l| l.starts_with("Kiểm tra kết nối, 2 replies")),
        "named by its title and what it holds: {:?}",
        row.label
    );
    // Press opens the child.
    click(&mut r, &key);
    settle(&mut r);
    assert_eq!(route(&r), Some(Route::Thread("t-child-1".to_owned())));
}

/// Lô 20, Lô 21: a child thread's link is as wide as its content (not the whole column) and its icon
/// is where the messages' text starts (after their avatar), the line reaching out by `LINK_PAD` on the
/// left, so it reads as part of the thread's flow.
#[test]
fn a_child_thread_link_is_as_wide_as_its_content_and_lined_up_with_the_text() {
    let mut r = thread();
    for _ in 0..30 {
        r.frame(FRAME);
    }
    let link = info(&r, &card("t-child-1"));
    let hook = live(&r)
        .into_iter()
        .find(|e| {
            e.key.as_deref() == Some("hook") && e.path.starts_with(&format!("{}/", link.path))
        })
        .expect("the icon");
    // The column's left edge is the chat pane's centre less half the 640 column.
    let pane = info(&r, "chat").rect;
    let column_left = pane[0] + pane[2] / 2.0 - emza_design_system::size::THREAD_COLUMN / 2.0;
    assert!(
        (hook.rect[0] - (column_left + emza_design_system::components::MessageBubble::INDENT))
            .abs()
            < 1.5,
        "the icon in the messages' text column: {:?} vs {column_left}",
        hook.rect
    );
    assert!(
        link.rect[2] < 480.0,
        "as wide as its content: {:?}",
        link.rect
    );
    assert!(link.rect[3] <= 26.5, "a line, not a card: {:?}", link.rect);
}

/// Lô 15, Lô 17: a heading stands over the first row of each group ("Older", "Yesterday", "Today"),
/// not of each day: two older days share one; the rows keep oldest on top.
#[test]
fn a_heading_stands_over_the_first_row_of_each_group_only() {
    use crate::workspace::time::bucket;
    let stamp = |n: usize, at: &str| ThreadSummary {
        created_at: Some(at.to_owned()),
        last_activity_at: Some(at.to_owned()),
        ..local_card(n)
    };
    let mut s = state(false);
    s.ws.add_created(&stamp(1, "2026-12-01T10:20:00Z"));
    s.ws.add_created(&stamp(2, "2026-12-01T10:25:00Z"));
    let r = runtime_of(s, WIDE);
    let now = (r.state.ws.now)();
    let order = r
        .state
        .ws
        .feed(FIXTURE_GROUP)
        .expect("a feed")
        .cards
        .clone();
    let cards: Vec<_> = order.iter().filter_map(|id| r.state.ws.card(id)).collect();
    let group = |at: usize| bucket(cards[at].created_at.as_deref().unwrap_or_default(), now);
    let first_of_group = |at: usize| at == 0 || group(at - 1) != group(at);
    let headings: Vec<_> = live(&r)
        .into_iter()
        .filter(|e| e.key.as_deref() == Some("day"))
        .collect();
    for (at, card) in cards.iter().enumerate() {
        // The heading is a row of its own, `row-day-{id}`, right over the thread's row.
        let row = format!("row-day-{}", card.id);
        let heading = headings
            .iter()
            .find(|e| e.path.split('/').any(|seg| seg == row));
        assert_eq!(heading.is_some(), first_of_group(at), "{}", card.id);
        if let Some(heading) = heading {
            let below = info(&r, &crate::workspace::card::key(&card.id)).rect[1];
            assert!(
                heading.rect[1] + heading.rect[3] <= below,
                "the heading is over the row it names"
            );
        }
    }
    assert!(
        headings.len() < cards.len(),
        "two rows of one group share a heading: {} headings for {} rows",
        headings.len(),
        cards.len()
    );
    // The fixture has two older days, yesterday and today: three headings, in that order, said in
    // words, dim.
    let said: Vec<_> = headings.iter().filter_map(|h| h.text.as_deref()).collect();
    assert_eq!(
        said,
        ["Older", "Yesterday", "Today"],
        "one heading per group"
    );
    for heading in &headings {
        assert_eq!(heading.text_color, Some(theme(&r).text_secondary));
    }
    // Oldest on top still: each row is below the one before it.
    let tops: Vec<f32> = cards
        .iter()
        .map(|c| info(&r, &card(&c.id)).rect[1])
        .collect();
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "{tops:?}");
}

/// Lô 17: a feed row is 32 pt tall and rows are 40 pt apart (the demo's rhythm; they were 34 and 42),
/// and "New thread" is on its own line over the list, at the right edge of the reading column, as
/// tall as a button: no count line beside it.
#[test]
fn lo17_feed_rows_are_32_tall_and_the_new_thread_action_is_at_the_columns_right_edge() {
    let r = feed();
    let first = info(&r, &card("t-connect"));
    let second = info(&r, &card("t-layout"));
    assert!((first.rect[3] - 32.0).abs() < 0.5, "{:?}", first.rect);
    assert!(
        (second.rect[1] - first.rect[1] - 40.0).abs() < 0.5,
        "two rows of one group are one pitch apart: {} then {}",
        first.rect[1],
        second.rect[1]
    );
    let bar = info(&r, "feed-bar");
    let button = info(&r, "feed-new-thread");
    assert!(bar.rect[3] <= 36.5, "a slim line: {:?}", bar.rect);
    assert!(
        (button.rect[0] + button.rect[2]
            - (bar.rect[0] + bar.rect[2] - emza_design_system::space::MD))
            .abs()
            < 1.5,
        "the button ends at the column's padding: {:?} in {:?}",
        button.rect,
        bar.rect
    );
    // The bar is the column's width, so its right edge is the rows' right edge.
    assert!(
        (bar.rect[0] + bar.rect[2] - (first.rect[0] + first.rect[2])).abs() < 1.5,
        "the bar and the rows share one column"
    );
}

/// Lô 17: with nothing to list, the feed says so in one dim line under the bar, left-aligned with the
/// rows, not in the middle of the screen; a failure to load is told in the danger ink, so it does not
/// read as "nothing here".
#[test]
fn lo17_an_empty_feed_is_one_dim_line_and_a_failed_one_reads_as_a_failure() {
    use crate::workspace::state::Load;
    let line = |r: &Runtime<State>| {
        let empty = info(r, "feed-empty");
        live(r)
            .into_iter()
            .find(|e| e.path.starts_with(&format!("{}/", empty.path)) && e.text.is_some())
            .expect("the line")
    };
    for (load, danger) in [
        (Load::Loaded, false),
        (Load::Loading, false),
        (Load::Failed("Không tải được các thread."), true),
    ] {
        let mut s = state(false);
        let feed = s.ws.feed_mut(FIXTURE_GROUP);
        feed.cards.clear();
        feed.load = load;
        let r = runtime_of(s, WIDE);
        let line = line(&r);
        let pane = info(&r, "feed").rect;
        assert!(
            line.rect[0] < pane[0] + pane[2] / 2.0 - 150.0,
            "left-aligned in the column, not centred: {:?} in {pane:?}",
            line.rect
        );
        assert!(
            line.rect[1] < pane[1] + 120.0,
            "just under the bar, not in the middle: {:?}",
            line.rect
        );
        let t = theme(&r);
        assert_eq!(
            line.text_color,
            Some(if danger { t.danger } else { t.text_secondary })
        );
        assert!(has(&r, "feed-new-thread"), "the action stays on the bar");
    }
}

/// Lô 17: at midnight the groups move ("Yesterday" becomes "Older", "Today" becomes "Yesterday") while
/// nothing else changes: a heading row in the middle of the list goes away and the headings are read
/// again, so none is stale.
#[test]
fn lo17_the_groups_move_on_when_the_day_changes() {
    use std::sync::atomic::{AtomicI64, Ordering};
    static NOW: AtomicI64 = AtomicI64::new(1_796_119_200); // 2026-12-01T10:00:00Z
    fn clock() -> jiff::Timestamp {
        jiff::Timestamp::from_second(NOW.load(Ordering::Relaxed)).expect("a time")
    }
    let mut s = state(false);
    s.ws.now = clock;
    let mut r = runtime_of(s, WIDE);
    r.poll = Some(crate::shell::poll);
    let headings = |r: &Runtime<State>| -> Vec<String> {
        live(r)
            .into_iter()
            .filter(|e| e.key.as_deref() == Some("day"))
            .filter_map(|e| e.text)
            .collect()
    };
    assert_eq!(headings(&r), ["Older", "Yesterday", "Today"]);
    // A day on: what was today is yesterday, what was yesterday is older, and the two older days and
    // yesterday's thread now share one heading.
    NOW.store(1_796_119_200 + 86_400, Ordering::Relaxed);
    settle(&mut r);
    assert_eq!(
        headings(&r),
        ["Older", "Yesterday"],
        "the headings are read again"
    );
    // The same number of rows with another word over one of them: one thread, made yesterday, is
    // under "Yesterday" now and under "Older" a day on. The heading row keeps its key and its place,
    // so only a new version of the list makes it read again.
    NOW.store(1_796_119_200, Ordering::Relaxed);
    let mut s = state(false);
    s.ws.now = clock;
    s.ws.feed_mut(FIXTURE_GROUP)
        .cards
        .retain(|id| id == "t-fixture");
    let mut r = runtime_of(s, WIDE);
    r.poll = Some(crate::shell::poll);
    assert_eq!(headings(&r), ["Yesterday"]);
    NOW.store(1_796_119_200 + 86_400, Ordering::Relaxed);
    settle(&mut r);
    assert_eq!(
        headings(&r),
        ["Older"],
        "the word over the same row moved on"
    );
}

/// Lô 15: "3 hours" moves on by itself: the view is rebuilt once a minute even when nothing
/// else changes (a clock that goes forward is read at each rebuild).
#[test]
fn the_times_on_screen_move_on_each_minute_without_any_other_change() {
    use std::sync::atomic::{AtomicI64, Ordering};
    static NOW: AtomicI64 = AtomicI64::new(1_796_119_200); // 2026-12-01T10:00:00Z
    fn clock() -> jiff::Timestamp {
        jiff::Timestamp::from_second(NOW.load(Ordering::Relaxed)).expect("a time")
    }
    let mut s = state(false);
    s.ws.now = clock;
    s.ws.add_created(&ThreadSummary {
        created_at: Some("2026-12-01T09:56:00Z".into()),
        last_activity_at: Some("2026-12-01T09:56:00Z".into()),
        ..local_card(7)
    });
    let mut r = runtime_of(s, WIDE);
    r.poll = Some(crate::shell::poll);
    let when = |r: &Runtime<State>| {
        let row = info(r, &card("t-x-007")).path;
        live(r)
            .into_iter()
            .find(|e| e.key.as_deref() == Some("when") && e.path.starts_with(&format!("{row}/")))
            .and_then(|e| e.text)
            .expect("a time")
    };
    assert_eq!(when(&r), "4 minutes");
    // Within the same wall-clock minute nothing is rebuilt (the clock moves by seconds).
    NOW.store(1_796_119_200 + 30, Ordering::Relaxed);
    settle(&mut r);
    assert_eq!(when(&r), "4 minutes");
    // A minute and more on: the times are read again, with no other change in the app.
    NOW.store(1_796_119_200 + 3600, Ordering::Relaxed);
    settle(&mut r);
    assert_eq!(when(&r), "1 hour");
    // Not on the Settings screen, which shows no times: nothing to rebuild there.
    r.update(|s, _| s.settings_open = true);
    settle(&mut r);
    let minute = r.state.times_minute;
    NOW.store(1_796_119_200 + 7200, Ordering::Relaxed);
    settle(&mut r);
    assert_eq!(
        r.state.times_minute,
        minute + 60,
        "the minute is still tracked"
    );
}

/// The feed's list takes the keyboard ring only when the keyboard put focus on it: not after a click
/// on a card and Back by the button, yes after ⌘[ (a key) or Tab. (The ring itself is the
/// cursor card's, `Element::focus_ring_for`; Rune shows no ring in `ElementInfo`, so the snap
/// `feed-keyboard-*` is the picture of it.)
#[test]
fn the_feed_list_shows_focus_only_from_the_keyboard() {
    let list = |r: &Runtime<State>| info(r, "feed-list");
    let mut r = feed();
    assert!(!list(&r).focus_visible, "not on open");
    // A click on a card, then Back with the button: focus returns to the list without a ring.
    click(&mut r, &card(FIXTURE_THREAD));
    click(&mut r, "crumb-0");
    assert!(on_feed(&r));
    assert!(!list(&r).focus_visible, "not after a click");
    // The same with a key: the ring comes back with focus.
    click(&mut r, &card(FIXTURE_THREAD));
    command(&mut r, '[');
    assert!(on_feed(&r));
    assert!(list(&r).focus_visible, "after ⌘[");
    // Tab onto the list.
    let mut r = feed();
    r.update(|_, tx| tx.focus("group-g-shell", true));
    r.frame(FRAME);
    for _ in 0..14 {
        press(&mut r, Key::Tab);
        if r.presented_focus_key() == Some("feed-list") {
            break;
        }
    }
    assert_eq!(r.presented_focus_key(), Some("feed-list"));
    assert!(list(&r).focus_visible, "after Tab");
}

/// Lô 15: a group is one line: a letter badge (not a folder icon), its name and, when there is news,
/// a dot. The newest thread, the count and the time are in the tooltip and the accessible name.
#[test]
fn a_group_is_one_line_with_a_letter_badge() {
    let r = feed();
    let rows = theme(&r).metrics().row_height;
    let row = info(&r, "group-g-shell");
    assert_eq!(
        row.rect[3], rows,
        "one line, the height of a navigation row"
    );
    assert!(
        r.find("group-g-shell/avatar").is_some(),
        "a badge leads the row"
    );
    assert!(
        r.find("group-g-shell/icon").is_none(),
        "no folder icon any more"
    );
    assert!(
        r.find("group-g-shell/subtitle").is_none() && r.find("group-g-shell/line2").is_none(),
        "no second line"
    );
    assert!(
        r.find("group-g-shell/detail").is_none(),
        "the time is not drawn on the row"
    );
    let label = row.label.expect("a name");
    assert!(
        label.starts_with("Thiết kế shell, ")
            && label.contains("thread")
            && label.contains("active"),
        "{label}"
    );
    // The badge is the group's initial, in a tint fixed by its id: two groups can differ, and a
    // renamed group would keep its colour.
    let initial = live(&r)
        .into_iter()
        .find(|e| e.path.starts_with(&format!("{}/", row.path)) && e.text.is_some())
        .and_then(|e| e.text);
    assert_eq!(initial.as_deref(), Some("T"));
}

/// Lô 15: a group's badge keeps its tint when the group is renamed (the tint comes from its id), and
/// the tile is tinted (not the letter).
#[test]
fn a_group_badge_keeps_its_tint_when_the_group_is_renamed() {
    use emza_design_system::components::Avatar;
    let tile = |r: &Runtime<State>| {
        let avatar = live(r)
            .into_iter()
            .find(|e| e.path.contains("group-g-shell/") && e.key.as_deref() == Some("avatar"))
            .expect("the badge slot")
            .path;
        live(r)
            .into_iter()
            .find(|e| e.path.starts_with(&format!("{avatar}/")) && e.fill.a > 0.0)
            .map(|e| e.fill)
            .expect("the tinted tile")
    };
    let mut r = feed();
    let before = tile(&r);
    // A new name whose own tint (derived from the name) would differ from the id's.
    let by_id = Avatar::new("x").keyed("g-shell").slot();
    let renamed = [
        "Xin chào",
        "Báo cáo",
        "Quản lý",
        "Projects",
        "Kiểm thử",
        "Hạ tầng",
        "Mới",
        "Cũ",
    ]
    .into_iter()
    .find(|name| Avatar::new(*name).slot() != by_id)
    .expect("a name with another tint");
    r.update(|s, _| {
        if let Some(group) = s.ws.groups.iter_mut().find(|g| g.id == "g-shell") {
            group.title = renamed.to_owned();
        }
    });
    settle(&mut r);
    assert_eq!(tile(&r), before, "same id, same colour after a rename");
    // The colour is the id's: the tile and the letter are the theme's tokens for that slot (Lô 19),
    // and the other group (another id) has its own.
    let letter = live(&r)
        .into_iter()
        .find(|e| e.path.contains("group-g-shell/") && e.text.as_deref() == Some(&renamed[..1]))
        .and_then(|e| e.text_color);
    let tint = Avatar::new(renamed).keyed("g-shell").tint(&theme(&r));
    // The tile has its 1 pt edge in the hue's border colour, as the demo draws it (Lô 17).
    let badge = live(&r)
        .into_iter()
        .find(|e| e.path.contains("group-g-shell/") && e.fill == tint.tile)
        .expect("the tile");
    assert_eq!(badge.border_color, Some(tint.edge), "the tile's edge");
    assert_eq!(
        tile(&r),
        tint.tile,
        "the tile is the theme's tile for the id's slot"
    );
    assert_eq!(
        letter,
        Some(tint.letter),
        "the letter is the theme's letter for that slot"
    );
}

/// Lô 15: an older page goes in front of the feed without moving the thread the reader looks at,
/// whether the page ends on the same day as that thread (its heading goes away) or on another (it
/// keeps it): a heading is a row of its own, so the thread's row keeps its place and its height.
#[test]
fn an_older_page_in_front_leaves_the_row_in_view_where_it_is() {
    // Lô 17: the headings are groups, not days: an older page in front is "Older" like the card that
    // was first, so the heading moves to the new first row either way, and the row in view stays.
    for (older_at, heading_stays) in [
        ("2026-11-20T07:00:00Z", false), // the same day as the oldest card (20-11, 08:00)
        ("2026-10-02T07:00:00Z", false), // another day, the same group
    ] {
        let mut s = state(false);
        for n in 1..60 {
            s.ws.add_created(&local_card(n));
        }
        s.ws.feed_mut(FIXTURE_GROUP).next_before = Some("older".to_owned());
        let mut r = runtime_of(s, WIDE);
        // Scrolled to the top, where the reader asks for older threads.
        let list = info(&r, "feed-list").rect;
        for _ in 0..60 {
            r.wheel(list[0] + list[2] / 2.0, list[1] + list[3] / 2.0, 400.0);
            r.frame(FRAME);
        }
        settle(&mut r);
        let oldest = r
            .state
            .ws
            .feed(FIXTURE_GROUP)
            .and_then(|f| f.cards.first().cloned())
            .expect("a first card");
        let key = card(&oldest);
        let before = info(&r, &key).rect[1];
        let had_heading = |r: &Runtime<State>| {
            live(r).iter().any(|e| {
                e.key.as_deref() == Some("day") && e.path.contains(&format!("row-day-{oldest}"))
            })
        };
        assert!(had_heading(&r), "the first card has its heading");
        r.update(|s, _| {
            s.ws.apply_roots(
                FIXTURE_GROUP,
                &[ThreadSummary {
                    created_at: Some(older_at.to_owned()),
                    last_activity_at: Some(older_at.to_owned()),
                    ..local_card(0)
                }],
                None,
                crate::workspace::state::Page::Older,
            );
        });
        settle(&mut r);
        assert_eq!(had_heading(&r), heading_stays, "{older_at}");
        let after = info(&r, &key).rect[1];
        assert!(
            (after - before).abs() <= 1.0,
            "{older_at}: the row in view moved {before} -> {after}"
        );
    }
}

/// Lô 14.2 in fixture mode (no daemon): the menu swaps between the two sample projects, each with
/// its own groups, and "New project" makes a project here and opens it, empty.
#[test]
fn in_fixture_mode_the_switcher_swaps_projects_and_a_new_one_is_made_here() {
    use crate::workspace::fixture::{FIXTURE_PROJECT, OTHER_PROJECT};
    use crate::workspace::projects::{NEW, TRIGGER, item_key};
    let mut r = feed();
    assert_eq!(info(&r, TRIGGER).label.as_deref(), Some("Project Emza"));
    assert!(has(&r, "group-g-shell"));
    // The second project is empty: the sidebar shows none of the first's groups.
    click(&mut r, TRIGGER);
    assert!(r.state.project_menu_open);
    click(&mut r, &item_key(OTHER_PROJECT));
    settle(&mut r);
    assert_eq!(r.state.ws.project.as_deref(), Some(OTHER_PROJECT));
    assert!(!r.state.project_menu_open, "the menu closes on a pick");
    assert!(!has(&r, "group-g-shell") && !has(&r, "group-g-jp"));
    assert_eq!(
        info(&r, TRIGGER).label.as_deref(),
        Some("Project Project thứ hai")
    );
    assert!(has(&r, "empty-new-group"), "the empty pane offers a group");
    // "New group" there makes a group in it, and only in it.
    click(&mut r, "new-group");
    r.paste("Nhóm của dự án hai".to_owned());
    press(&mut r, Key::Enter);
    settle(&mut r);
    assert_eq!(r.state.ws.groups.len(), 1);
    // Back to the first: its groups are back, the second's is not in its sidebar.
    click(&mut r, TRIGGER);
    click(&mut r, &item_key(FIXTURE_PROJECT));
    settle(&mut r);
    assert!(has(&r, "group-g-shell") && has(&r, "group-g-jp"));
    assert_eq!(r.state.ws.groups.len(), 2);
    // "New project": a name is required; with one the project opens, empty.
    click(&mut r, TRIGGER);
    click(&mut r, NEW);
    assert!(has(&r, "create-dialog"));
    press(&mut r, Key::Enter);
    assert!(r.state.ws.title_error, "no name, no project");
    r.paste("Project mới của tôi".to_owned());
    press(&mut r, Key::Enter);
    settle(&mut r);
    assert!(!has(&r, "create-dialog"));
    assert_eq!(
        info(&r, TRIGGER).label.as_deref(),
        Some("Project Project mới của tôi")
    );
    assert!(r.state.ws.groups.is_empty());
    assert!(has(&r, "empty-new-group"));
    assert_eq!(r.state.ws.projects.len(), 3);
    // "Rename project": the name is there, selected; a new one renames it here (fixture mode).
    click(&mut r, TRIGGER);
    click(&mut r, crate::workspace::projects::RENAME);
    assert!(has(&r, "create-dialog"));
    assert_eq!(r.state.ws.title_edit.text, "Project mới của tôi");
    r.paste("Tên mới".to_owned());
    press(&mut r, Key::Enter);
    settle(&mut r);
    assert!(!has(&r, "create-dialog"));
    assert_eq!(info(&r, TRIGGER).label.as_deref(), Some("Project Tên mới"));
}

/// Lô 14.2 on a window too narrow for the sidebar: the switcher is in the drawer, its menu opens
/// over it, a pick keeps the drawer open (the next thing to pick is a group), and Esc closes the
/// menu before the drawer.
#[test]
fn in_the_drawer_the_menu_opens_over_it_and_a_pick_keeps_the_drawer() {
    use crate::workspace::fixture::OTHER_PROJECT;
    use crate::workspace::projects::{TRIGGER, item_key};
    let mut r = runtime_of(state(false), (420.0, 800.0));
    r.update(|s, _| s.drawer_open = true);
    settle(&mut r);
    click(&mut r, TRIGGER);
    assert!(r.state.project_menu_open && r.state.drawer_open);
    assert!(has(&r, &item_key(OTHER_PROJECT)), "the menu is up");
    press(&mut r, Key::Escape);
    settle(&mut r);
    assert!(!r.state.project_menu_open, "Esc closes the menu first");
    assert!(r.state.drawer_open, "and leaves the drawer");
    click(&mut r, TRIGGER);
    click(&mut r, &item_key(OTHER_PROJECT));
    settle(&mut r);
    assert_eq!(r.state.ws.project.as_deref(), Some(OTHER_PROJECT));
    assert!(!r.state.project_menu_open);
    assert!(r.state.drawer_open, "the drawer stays: a group is next");
}

// ── Lô 16: "New thread" and the composers ────────────────────────────────────────────────────────

/// The same as `runtime_of`, in the light theme (the owner looked at the light one).
fn light(state: State) -> Runtime<State> {
    let mut r = Runtime::new(state, view, WIDE, Env::new(false, 1.0));
    r.on_key = Some(actions::on_key);
    r.poll = Some(crate::shell::poll);
    r.frame(0.0);
    settle(&mut r);
    r
}

/// Lô 16: "New thread" is the light action of `home.png`'s "New session": the pen and the word in the
/// muted ink, no fill and no edge at rest, a fill on hover, 28 pt like an `IconButton`, the same
/// accessible name and the ⌘N tooltip, and it still opens the dialog.
#[test]
fn thread_moi_is_a_light_action_not_a_boxed_button() {
    for r in [light(state(false)), feed()] {
        let button = info(&r, "feed-new-thread");
        assert_eq!(
            button.label.as_deref(),
            Some("New thread"),
            "the name is kept"
        );
        assert_eq!(
            button.help.as_deref(),
            Some("New thread  ⌘N"),
            "with its shortcut"
        );
        assert_eq!(button.fill.a, 0.0, "no fill at rest: {:?}", button.fill);
        assert!(
            button.border_color.is_none_or(|c| c.a == 0.0),
            "no edge at rest: {:?}",
            button.border_color
        );
        assert_eq!(button.rect[3], 28.0, "as tall as an icon button");
        assert!(button.focusable, "reachable by keyboard");
        let under = |e: &ElementInfo| e.path.starts_with(&format!("{}/", button.path));
        assert!(
            live(&r).iter().any(|e| under(e) && e.role == "icon"),
            "the pen is there"
        );
        assert!(
            live(&r)
                .iter()
                .any(|e| under(e) && e.text.as_deref() == Some("New thread")),
            "and the word"
        );
        // It keeps its place on the feed's bar: left of the bar's end, on the bar's row.
        let bar = info(&r, "feed-bar");
        assert!(button.rect[0] + button.rect[2] <= bar.rect[0] + bar.rect[2]);
        assert!(
            (button.rect[1] + button.rect[3] / 2.0 - (bar.rect[1] + bar.rect[3] / 2.0)).abs() < 2.0
        );
    }
    // The fill is for hover (and press).
    let mut r = light(state(false));
    let button = info(&r, "feed-new-thread");
    let (x, y) = (
        button.rect[0] + button.rect[2] / 2.0,
        button.rect[1] + button.rect[3] / 2.0,
    );
    r.pointer_move(x, y);
    for _ in 0..10 {
        r.frame(FRAME);
    }
    assert!(
        info(&r, "feed-new-thread").hover > 0.0,
        "hover paints the fill"
    );
    // It still opens the dialog, and the keyboard reaches it with a ring.
    click(&mut r, "feed-new-thread");
    assert!(has(&r, "create-dialog"));
}

/// Lô 16: the composer of the feed and the composer of a thread are built by one toolbar
/// (`ComposerToolbar`): "Attach" (disabled, "Not in this version yet"), then the send button at the
/// end, with the same keys, the same order and the same insets. The context line belongs to the
/// thread (where runs are), not to the feed, which has no run to speak of.
#[test]
fn the_feed_and_the_thread_composers_share_one_toolbar() {
    let facts = |r: &Runtime<State>| {
        let toolbar = info(r, "composer-toolbar");
        let frame = live(r)
            .into_iter()
            .find(|e| e.key.as_deref() == Some("composer") && e.fill.a > 0.0)
            .expect("the composer's frame");
        let attach = info(r, "composer-attach");
        // The action: Gửi on the feed; on the thread of the fixture, whose run goes on, Dừng. Either
        // way it is what ends the toolbar.
        let send = if has(r, "composer-send") {
            info(r, "composer-send")
        } else {
            info(r, "stop-run")
        };
        (toolbar, frame, attach, send)
    };
    let feed = light(state(false));
    let thread = light(state(true));
    let (ft, ff, fa, fs) = facts(&feed);
    let (tt, tf, ta, ts) = facts(&thread);
    for (name, attach, send, toolbar, frame) in
        [("feed", &fa, &fs, &ft, &ff), ("thread", &ta, &ts, &tt, &tf)]
    {
        assert_eq!(attach.label.as_deref(), Some("Attach"), "{name}");
        assert!(!attach.focusable, "{name}: disabled, out of the Tab order");
        assert!(
            attach
                .help
                .as_deref()
                // Lô 18: it is off with the reason the daemon's answer gives; with no daemon
                // asked (these screens are built without one) nobody knows yet.
                .is_some_and(|h| h.contains(crate::i18n::t(crate::attach::UNKNOWN))),
            "{name}: says why: {:?}",
            attach.help
        );
        assert!(attach.rect[0] < send.rect[0], "{name}: attach before send");
        assert!(
            (send.rect[0] + send.rect[2]) <= (toolbar.rect[0] + toolbar.rect[2]) + 0.5
                && (toolbar.rect[0] + toolbar.rect[2] - (send.rect[0] + send.rect[2])).abs() < 1.0,
            "{name}: send is the last thing on the toolbar"
        );
        assert!(
            attach.rect[0] >= toolbar.rect[0] && (attach.rect[0] - toolbar.rect[0]).abs() < 1.0,
            "{name}: attach is the first"
        );
        assert!(
            toolbar.rect[1] + toolbar.rect[3] <= frame.rect[1] + frame.rect[3] + 0.5,
            "{name}: the toolbar is inside its frame"
        );
        assert_eq!(attach.rect[3], 28.0, "{name}: the same size");
        assert_eq!(send.rect[3], 28.0, "{name}");
    }
    // The same insets in both frames.
    assert!(
        ((fa.rect[0] - ff.rect[0]) - (ta.rect[0] - tf.rect[0])).abs() < 1.0,
        "attach sits the same distance from the frame's edge"
    );
    assert!(
        ((ff.rect[0] + ff.rect[2] - fs.rect[0] - fs.rect[2])
            - (tf.rect[0] + tf.rect[2] - ts.rect[0] - ts.rect[2]))
            .abs()
            < 1.0,
        "and so does send"
    );
    // The context line: only where there are runs.
    assert!(
        !has(&feed, "composer-context"),
        "a feed has no run: nothing is made up"
    );
    assert!(has(&thread, "composer-context"), "a thread has");
    assert!(!has(&feed, "feed-composer-send") && !has(&feed, "feed-composer-toolbar"));
}

/// Lô 16: the light composer is the panel's own white, not the kit's blue-grey `layer_01`; the dark
/// one keeps its layer. Both composers, the same frame.
#[test]
fn the_light_composer_is_neutral_white_and_the_dark_one_keeps_its_layer() {
    let fill = |r: &Runtime<State>| {
        live(r)
            .into_iter()
            .find(|e| e.key.as_deref() == Some("composer") && e.fill.a > 0.0)
            .map(|e| e.fill)
            .expect("the composer's frame")
    };
    for with_thread in [false, true] {
        let r = light(state(with_thread));
        let t = r.state.theme(false, false);
        assert_eq!(
            fill(&r),
            t.window,
            "light, thread {with_thread}: the panel's white"
        );
        assert_ne!(fill(&r), t.kit().c.layer_01, "not the blue-grey layer");
        let r = runtime_of(state(with_thread), WIDE);
        let t = r.state.theme(true, false);
        assert_eq!(fill(&r), t.kit().c.layer_01, "dark, thread {with_thread}");
    }
}

/// Lô 16: the feed's Send is a faint tile with a faint arrow while there is nothing to send (as
/// `session-bottom.png`), the accent once there is, and it is the same button as the thread's.
#[test]
fn the_feed_send_is_faint_until_there_is_something_to_send() {
    let mut r = light(state(false));
    let t = r.state.theme(false, false);
    let off = info(&r, "composer-send");
    assert_eq!(
        off.fill,
        t.kit().alpha(
            t.text_secondary,
            emza_design_system::kit::SEND_OFF_TILE_ALPHA
        ),
        "a faint neutral tile"
    );
    assert!(!off.focusable);
    r.update(|s, tx| {
        tx.focus(crate::workspace::feed::COMPOSER, true);
        s.ws.feed_mut(FIXTURE_GROUP).draft = rune::TextEdit::new("Start a task");
    });
    settle(&mut r);
    let on = info(&r, "composer-send");
    assert_eq!(
        on.fill, t.accent,
        "the accent once there is something to send"
    );
    assert!(on.focusable);
    assert_eq!(
        on.label.as_deref(),
        Some("Start thread"),
        "the feed's own name"
    );
}

/// Lô 15: the sidebar's two navigation rows each have an icon and the order Tìm, Group mới.
#[test]
fn the_sidebar_has_find_and_new_group_rows_and_no_search_field() {
    let r = feed();
    assert!(!has(&r, "group-search"), "no bordered field");
    let find = info(&r, "sidebar-find");
    let new = info(&r, "new-group");
    assert!(find.rect[1] < new.rect[1], "Tìm above Group mới");
    for key in ["sidebar-find", "new-group"] {
        assert!(
            r.find(&format!("{key}/icon")).is_some(),
            "{key} has an icon"
        );
    }
    let first_group = info(&r, "group-g-shell");
    assert!(
        new.rect[1] + new.rect[3] <= first_group.rect[1],
        "groups below"
    );
}

/// Nothing in the sidebar says "Project" or "Runtime cục bộ": the header names the project, the
/// footer says only the link state, and the empty sidebar line lines up with the rows.
#[test]
fn the_chrome_names_the_project_once_and_the_footer_says_only_the_link() {
    let mut r = runtime_of(state(false), WIDE);
    let bar = info(&r, "status-bar");
    assert_eq!(bar.label.as_deref(), Some("Connected"));
    assert!(
        !has(&r, "status-folder"),
        "no folder and project name in the footer"
    );
    // Empty sidebar: the line starts where the rows' content does and has room above it.
    r.update(|s, _| {
        s.ws = Workspace::default();
        s.ws.set_groups(&[]);
    });
    settle(&mut r);
    let line = info(&r, "sidebar-empty");
    let action = info(&r, "new-group");
    let text = live(&r)
        .into_iter()
        .find(|e| e.path.starts_with(&line.path) && e.text.is_some())
        .expect("the line's text");
    assert!(
        (text.rect[0] - (action.rect[0] + emza_design_system::space::SM)).abs() < 2.0,
        "lined up with the rows: text {:?}, row {:?}",
        text.rect,
        action.rect
    );
    assert!(
        line.rect[1] >= action.rect[1] + action.rect[3] + emza_design_system::space::XS,
        "room under the navigation rows: {:?} {:?}",
        line.rect,
        action.rect
    );
}

/// The empty main pane is a screen of its own: what a group is, and one accent button.
#[test]
fn the_empty_main_pane_explains_a_group_and_offers_one_accent_button() {
    let mut s = state(false);
    s.ws = Workspace::default();
    s.ws.set_groups(&[]);
    let mut r = runtime_of(s, WIDE);
    assert_eq!(
        info(&r, "empty-title").text.as_deref(),
        Some("No groups yet")
    );
    assert!(
        info(&r, "empty-hint")
            .text
            .is_some_and(|t| t.contains("A group gathers threads on one topic"))
    );
    let button = info(&r, "empty-new-group");
    assert_eq!(button.fill, theme(&r).accent, "the primary button");
    assert!(
        live(&r)
            .iter()
            .any(|e| e.path.starts_with(&button.path) && e.text.as_deref() == Some("Create group")),
        "named Tạo group"
    );
    click(&mut r, "empty-new-group");
    assert!(has(&r, "create-dialog"));
}

/// Tab onto the feed's list brings the cursor card into view, so the ring (which is the card's)
/// is never off screen: with the feed scrolled away from its newest card, a keyboard focus on the
/// list would otherwise show nothing.
#[test]
fn tab_onto_the_feed_list_shows_the_cursor_card() {
    let mut s = state(false);
    for n in 0..300 {
        s.ws.add_created(&local_card(n));
    }
    let mut r = runtime_of(s, WIDE);
    let newest = card("t-x-299");
    assert!(
        has(&r, &newest),
        "the newest card is on screen at the start"
    );
    let list = info(&r, "feed-list").rect;
    for _ in 0..40 {
        r.wheel(list[0] + list[2] / 2.0, list[1] + list[3] / 2.0, 400.0);
        r.frame(FRAME);
    }
    settle(&mut r);
    assert!(
        !has(&r, &newest),
        "scrolled away: the cursor card is not mounted"
    );
    r.update(|_, tx| tx.focus("group-g-shell", true));
    r.frame(FRAME);
    for _ in 0..14 {
        press(&mut r, Key::Tab);
        if r.presented_focus_key() == Some("feed-list") {
            break;
        }
    }
    settle(&mut r);
    assert_eq!(r.presented_focus_key(), Some("feed-list"));
    assert!(
        has(&r, &newest),
        "the cursor card is brought into view by the keyboard focus"
    );
}

/// Home on the feed's list moves the cursor to the oldest card, which is not mounted when the feed is
/// at its newest end: the list scrolls to it (the virtual row's key, not the card's).
#[test]
fn home_scrolls_an_unmounted_card_into_view() {
    let mut s = state(false);
    for n in 0..60 {
        s.ws.add_created(&local_card(n));
    }
    let mut r = runtime_of(s, WIDE);
    r.update(|_, tx| tx.focus("feed-list", true));
    r.frame(FRAME);
    assert!(
        !has(&r, &card("t-connect")),
        "the oldest card is far off screen"
    );
    press(&mut r, Key::Home);
    settle(&mut r);
    assert!(has(&r, &card("t-connect")), "Home brought it into view");
}
