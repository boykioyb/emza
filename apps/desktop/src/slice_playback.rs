//! Debug-only composition of the protocol fixtures and the in-memory workspace.

use std::time::Duration;

use rune::Tx;

use crate::dev_source::{Playback, Scenario};
use crate::inspector::state::Run;
use crate::inspector::view::FIXTURE_THREAD;
use crate::shell::state::{Connection, State};
use crate::workspace::state::Workspace;

pub fn configure(s: &mut State) {
    // Lô 21 and 22 evidence: the owner's screen (`EMZA_DEV_FIXTURE=owner-empty`), the mockup's first
    // one (a group per day, an empty thread); `owner-children` is the same thread with two child
    // threads that already exist (old data: the UI makes none since ADR-0027).
    s.ws = match std::env::var("EMZA_DEV_FIXTURE").as_deref() {
        Ok("owner-empty") => Workspace::owner_screen(),
        Ok("owner-children") => Workspace::owner_screen_with_children(),
        _ => Workspace::fixture(),
    };
    // Lô 13 evidence: the empty workspace (no group yet), for the empty-state snaps.
    if std::env::var_os("EMZA_DEV_EMPTY").is_some() {
        s.ws = Workspace::default();
        s.ws.set_groups(&[]);
    }
    // Lô 15 evidence: the second group has news the user has not seen (the dot in the sidebar).
    if std::env::var_os("EMZA_DEV_UNREAD").is_some()
        && let Some(group) = s.ws.groups.iter_mut().find(|group| group.id == "g-jp")
    {
        group.seen_at = "2026-11-01T00:00:00Z".to_owned();
    }
    // Lô 16 evidence: text in the feed's composer, so Gửi is the accent (`EMZA_DEV_FEED_DRAFT`).
    if let Some(text) = std::env::var_os("EMZA_DEV_FEED_DRAFT")
        && let Some(group) = s.ws.open_group_id().map(str::to_owned)
    {
        s.ws.feed_mut(&group).draft = rune::TextEdit::new(text.to_string_lossy());
    }
    // Lô 18 evidence: chips in the feed's composer (`EMZA_DEV_ATTACH=feed`, or `feed-drop`).
    if let Ok(kind) = std::env::var("EMZA_DEV_ATTACH")
        && kind.starts_with("feed")
        && let Some(group) = s.ws.open_group_id().map(str::to_owned)
    {
        s.ws.feed_mut(&group).attach = crate::attach::Attach::demo(kind == "feed-drop");
    }
    // Lô 14.2 evidence: the project switcher's menu open (`EMZA_DEV_PROJECT_MENU`), and the second
    // (empty) project on screen (`EMZA_DEV_PROJECT=second`).
    if std::env::var("EMZA_DEV_PROJECT").as_deref() == Ok("second") {
        s.ws.select_project(crate::workspace::fixture::OTHER_PROJECT);
        // Nothing is listed from a daemon here: the project is empty, and says so.
        s.ws.groups_load = crate::workspace::state::Load::Loaded;
    }
    s.project_menu_open = std::env::var_os("EMZA_DEV_PROJECT_MENU").is_some();
    // Lô 12 evidence: `--snap` cannot press a card, so the thread screen can be opened from the
    // start (`EMZA_DEV_ROUTE=thread`).
    if std::env::var("EMZA_DEV_ROUTE").as_deref() == Ok("thread") {
        s.ws.open_thread(FIXTURE_THREAD);
    }
    s.connection = Some(Connection::Connected);
    let scenario = match std::env::var("EMZA_DEV_SCENARIO").as_deref() {
        Ok("missing-usage") => Scenario::MissingUsage,
        Ok("failed") => Scenario::Failed,
        Ok("duplicates") => Scenario::Duplicates,
        Ok("interrupted") => Scenario::Interrupted,
        _ => Scenario::Normal,
    };
    if s.chat.is_none() {
        s.playback = Playback::new(scenario, 1.0).ok();
    }
    if std::env::var_os("EMZA_DEV_INSPECTOR").is_some() {
        s.set_inspector_open(true);
        // The run the chat shows, so the tabs have data to draw (it was the sidebar fixture's
        // "Run data is no longer available" when the chat fixture is on).
        if let Some(id) = s.chat.as_ref().and_then(crate::chat::Chat::latest_attempt) {
            s.inspector.target = crate::inspector::state::Target::Chat(id);
        }
        // T27 evidence: `--snap` cannot press a tab, so one can be chosen from the start.
        s.inspector.tab = match std::env::var("EMZA_DEV_INSPECTOR_TAB").as_deref() {
            Ok("timeline") => crate::inspector::state::Tab::Timeline,
            Ok("tools") => crate::inspector::state::Tab::Tools,
            Ok("raw") => crate::inspector::state::Tab::Raw,
            _ => crate::inspector::state::Tab::Overview,
        };
    }
    // T19 evidence: `--snap` cannot press ⌘K, so the palette can be opened from the start.
    if std::env::var_os("EMZA_DEV_PALETTE").is_some() {
        s.palette_open = true;
        // T28 evidence: the filter typed from the start, for the narrowed-list snap.
        if let Ok(query) = std::env::var("EMZA_DEV_PALETTE_QUERY") {
            s.palette.query = rune::TextEdit::new(query);
        }
    }
    // T21/T22 evidence: the Settings screen (T21: popover) opened from the start, same reason.
    if std::env::var_os("EMZA_DEV_SETTINGS").is_some() {
        s.settings_open = true;
    }
    // T20-fix evidence: the drawer (windows < 560) opened from the start, same reason.
    if std::env::var_os("EMZA_DEV_DRAWER").is_some() {
        s.drawer_open = true;
    }
    // T23 evidence: a creation dialog opened from the start, same reason: `group`, `project` (Lô 14.2), `rename-project` (Lô 14.3), `group-text` (a
    // name typed), `thread` (today's date selected), `child` (of the fixture thread, opened first).
    match std::env::var("EMZA_DEV_DIALOG").as_deref() {
        Ok("group") => {
            s.ws.begin_group();
        }
        Ok("project") => {
            s.ws.begin_project();
        }
        Ok("rename-project") => {
            s.ws.begin_rename_project();
        }
        Ok("group-text") => {
            s.ws.begin_group();
            s.ws.title_edit.replace_text("Thiết kế hệ thống");
        }
        Ok("thread") => {
            if let Some(group) = s.ws.open_group_id().map(str::to_owned) {
                s.ws.begin_thread(&group);
            }
        }
        _ => {}
    }
    // T30 evidence: each connection banner and the toast, from the start (`--snap` cannot lose the
    // link or press a copy button).
    if let Ok(kind) = std::env::var("EMZA_DEV_BANNER") {
        apply_playback(s, Duration::from_secs(60));
        match kind.as_str() {
            "reconnecting" => s.connection = Some(Connection::Reconnecting),
            "restored" => s.notice.restored_at = Some(0.0),
            "down" => s.phase = crate::shell::state::Phase::RuntimeDown,
            _ => s.connection = Some(Connection::Disconnected),
        }
    }
    if std::env::var_os("EMZA_DEV_STOP_SEND").is_some()
        && let Some(chat) = s.chat.as_mut()
    {
        chat.dev_open_stop_send("Tiếp theo: tóm tắt giúp mình phần còn lại");
    }
    if std::env::var_os("EMZA_DEV_TOAST").is_some() {
        crate::shell::toast::show(s, crate::shell::toast::COPIED);
    }
    if std::env::var_os("EMZA_DEV_DISCONNECTED").is_some() {
        // Preload the cached fixture through the usual projection before simulating loss.
        apply_playback(s, Duration::from_secs(60));
        s.connection = Some(Connection::Disconnected);
    }
}

pub fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    // Lô 13 evidence: `--snap` cannot press Tab, so the feed's list can be focused from the keyboard
    // once (`EMZA_DEV_FEED_KEYBOARD`), to show the ring of the keyboard's card.
    static FOCUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if std::env::var_os("EMZA_DEV_FEED_KEYBOARD").is_some()
        && s.ws.open_thread_id().is_none()
        && !FOCUSED.swap(true, std::sync::atomic::Ordering::Relaxed)
    {
        tx.focus(crate::workspace::nav::FEED_LIST, true);
    }
    let changed = crate::banner::simulate(s, now, tx);
    if s.connection != Some(Connection::Connected) {
        return changed;
    }
    if s.chat.is_some() {
        let changed_chat = crate::chat::poll(s, now, tx);
        return changed || changed_chat;
    }
    let projected = apply_playback(s, Duration::from_secs_f64(now));
    if s.playback.as_ref().is_some_and(|p| !p.is_done()) {
        tx.wake_after(Duration::from_millis(32));
    }
    changed || projected
}

pub fn apply_playback(s: &mut State, elapsed: Duration) -> bool {
    let Some(playback) = &mut s.playback else {
        return false;
    };
    let events = playback.poll(elapsed);
    let mut changed = false;
    for event in events {
        let run = s.inspector.run.get_or_insert_with(Run::default);
        changed |= run.apply(&event);
    }
    changed
}

/// The fixture chat is the one of the fixture thread (`workspace::fixture`). A bare state with a
/// chat and nothing else (no project, no route: the headless chat tests) shows it as well, on the
/// main pane's `None` route.
pub fn show_chat(s: &State) -> bool {
    s.ws.open_thread_id() == Some(FIXTURE_THREAD) || (s.ws.route.is_none() && s.project.is_none())
}
