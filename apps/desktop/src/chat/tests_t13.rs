//! M2-T13 acceptance that runs headless (S4 "Running", A-IME-4): Enter on a busy composer asks
//! "Dừng rồi gửi / Huỷ"; "Stop and send" stops the run and sends the confirmed text once the run has
//! ended (never when the stop is unconfirmed, the run failed, the draft was edited, the link is down
//! or an IME composition is open); Huỷ, Esc, the ✕ and a press outside change nothing; the dialog
//! is a real modal (Esc and the window shortcuts do not reach the shell under it); what is sent is NFC.
//! Fixture mode (`Scenario::Interrupted` ends with `run.interrupted` at 600 ms whether or not a stop
//! was asked), headless `Runtime`. S4-3 (drag and drop files, paste an image) and the restart half of
//! S4-4 (a draft that survives an app restart) are not done; see `evidence/T13-acceptance/README.md`.

use std::time::Duration;

use rune::{ElementInfo, Env, Ime, Key, KeyEvent, Mods, Runtime};
use unicode_normalization::UnicodeNormalization;

use super::state::{Chat, PendingSend, RunState};
use crate::dev_source::Scenario;
use crate::inspector::view::FIXTURE_THREAD;
use crate::shell::{
    prefs::Prefs,
    state::{Connection, Phase, State},
    view::view,
};
use crate::workspace::state::Workspace;

const FRAME: f64 = 1.0 / 60.0;
const SIZE: (f32, f32) = (1100.0, 720.0);

fn runtime(scenario: Scenario, connected: bool) -> Runtime<State> {
    let mut state = State::new(Phase::Ready, Prefs::default(), None);
    state.chat = Some(Chat::new(scenario, 1.0).expect("valid fixture"));
    state.connection = connected.then_some(Connection::Connected);
    let mut rt = Runtime::new(state, view, SIZE, Env::new(false, 1.0));
    rt.on_key = Some(crate::shell::actions::on_key);
    rt.poll = Some(crate::shell::poll);
    rt.frame(0.0);
    rt
}

fn chat(rt: &Runtime<State>) -> &Chat {
    rt.state.chat.as_ref().expect("chat")
}

fn frames(rt: &mut Runtime<State>, n: usize) {
    for _ in 0..n {
        rt.frame(FRAME);
    }
}

fn advance(rt: &mut Runtime<State>, millis: u64) {
    rt.update(|s, _| {
        s.chat
            .as_mut()
            .expect("chat")
            .advance(Duration::from_millis(millis));
    });
    frames(rt, 3);
}

fn element(rt: &Runtime<State>, key: &str) -> Option<ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn focused_path(rt: &Runtime<State>) -> String {
    rt.elements()
        .into_iter()
        .find(|e| e.focused && !e.exiting)
        .map(|e| e.path)
        .unwrap_or_default()
}

/// Puts `text` in the composer and focuses it (the draft is state; focus is what Enter needs).
fn draft(rt: &mut Runtime<State>, text: &str) {
    rt.update(|s, tx| {
        s.chat.as_mut().expect("chat").draft.replace_text(text);
        tx.focus(super::COMPOSER_INPUT, true);
    });
    frames(rt, 30);
}

fn press(rt: &mut Runtime<State>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    frames(rt, 30);
}

fn click(rt: &mut Runtime<State>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no {key}"));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    frames(rt, 30);
}

#[test]
fn t13_enter_while_running_asks_and_cancel_changes_nothing() {
    let mut rt = runtime(Scenario::Interrupted, true);
    advance(&mut rt, 220);
    assert!(chat(&rt).busy(), "the run is going");
    draft(&mut rt, "Tiếp theo nhé");
    press(&mut rt, Key::Enter);
    let dialog = element(&rt, "stop-send-dialog").expect("Enter on a busy composer asks");
    assert_eq!(dialog.role, "dialog");
    assert_eq!(dialog.label.as_deref(), Some("Stop and send?"));
    assert!(chat(&rt).confirm_stop_send);
    assert_eq!(chat(&rt).runs.len(), 1, "nothing was sent");
    assert!(
        focused_path(&rt).contains("stop-send-cancel"),
        "focus starts on the safe choice: {}",
        focused_path(&rt)
    );
    // Huỷ: no stop, no send, the draft is still there.
    click(&mut rt, "stop-send-cancel");
    assert!(element(&rt, "stop-send-dialog").is_none());
    assert!(!chat(&rt).confirm_stop_send && chat(&rt).send_after_stop.is_none());
    assert_ne!(chat(&rt).runs[0].state, RunState::Interrupting);
    assert_eq!(chat(&rt).draft.text, "Tiếp theo nhé");
    assert!(
        focused_path(&rt).split('/').any(|s| s == "composer-input"),
        "focus is back in the composer: {}",
        focused_path(&rt)
    );
    // Esc cancels the same way.
    press(&mut rt, Key::Enter);
    assert!(element(&rt, "stop-send-dialog").is_some());
    press(&mut rt, Key::Escape);
    assert!(element(&rt, "stop-send-dialog").is_none());
    assert_eq!(chat(&rt).runs.len(), 1);
    assert_eq!(chat(&rt).draft.text, "Tiếp theo nhé");
}

#[test]
fn t13_stop_then_send_stops_first_and_sends_the_draft_once() {
    let mut rt = runtime(Scenario::Interrupted, true);
    advance(&mut rt, 220);
    draft(&mut rt, "Tiếp theo nhé");
    press(&mut rt, Key::Enter);
    click(&mut rt, "stop-send-confirm");
    assert!(element(&rt, "stop-send-dialog").is_none());
    assert_eq!(
        chat(&rt).runs[0].state,
        RunState::Interrupting,
        "the stop goes first"
    );
    assert_eq!(
        chat(&rt).runs.len(),
        1,
        "not sent until the stop is confirmed"
    );
    assert_eq!(chat(&rt).draft.text, "Tiếp theo nhé", "the draft waits");
    // The runtime confirms the stop (the fixture's `run.interrupted`): the draft goes out.
    advance(&mut rt, 700);
    frames(&mut rt, 10);
    assert_eq!(chat(&rt).runs[0].state, RunState::Interrupted);
    assert_eq!(chat(&rt).runs.len(), 2, "exactly one new run");
    assert_eq!(chat(&rt).runs[1].prompt.as_deref(), Some("Tiếp theo nhé"));
    assert_eq!(chat(&rt).draft.text, "", "the draft was sent");
    assert!(chat(&rt).send_after_stop.is_none());
    frames(&mut rt, 60);
    assert_eq!(chat(&rt).runs.len(), 2, "and not again");
}

#[test]
fn t13_nothing_is_asked_without_a_draft_during_a_composition_or_offline() {
    // No draft: Enter does nothing.
    let mut rt = runtime(Scenario::Interrupted, true);
    advance(&mut rt, 220);
    draft(&mut rt, "   ");
    press(&mut rt, Key::Enter);
    assert!(
        element(&rt, "stop-send-dialog").is_none(),
        "blank is no draft"
    );
    // An IME composition over a draft that already has text: Enter belongs to the IME.
    draft(&mut rt, "Đã có chữ");
    rt.ime(Ime::Preedit("にほん".into(), Some((9, 9)), Vec::new()));
    frames(&mut rt, 10);
    press(&mut rt, Key::Enter);
    assert!(
        element(&rt, "stop-send-dialog").is_none(),
        "no dialog during a composition"
    );
    // The runtime already drops Enter while composing; the composer's own guard keeps it true for
    // any other path that reaches `submit` (the Gửi button, a stale handler).
    rt.update(super::composer::submit);
    frames(&mut rt, 10);
    assert!(
        element(&rt, "stop-send-dialog").is_none(),
        "`submit` itself asks nothing during a composition"
    );
    // Offline: sending is locked, so nothing to stop for.
    let mut rt = runtime(Scenario::Interrupted, false);
    advance(&mut rt, 220);
    assert!(chat(&rt).busy(), "the run is going");
    draft(&mut rt, "Tiếp theo nhé");
    press(&mut rt, Key::Enter);
    assert!(
        element(&rt, "stop-send-dialog").is_none(),
        "offline: no dialog"
    );
}

fn pending(text: &str) -> Option<PendingSend> {
    Some(PendingSend {
        run: 0,
        text: text.into(),
    })
}

/// A stop the runtime does not confirm, a failed run, an edited draft, a dropped link: each sends
/// nothing, drops the wish, keeps the draft and says why. A stop still in progress keeps waiting.
#[test]
fn t13_only_a_safe_end_sends_and_every_refusal_says_why() {
    let mk = |state: RunState, draft: &str| {
        let mut chat = Chat::new(Scenario::Interrupted, 0.05).expect("fixture");
        chat.draft.replace_text(draft);
        chat.runs[0].state = state;
        chat.send_after_stop = pending("Tiếp theo nhé");
        chat
    };
    // Unconfirmed stop.
    let mut chat = mk(RunState::StopUnconfirmed, "Tiếp theo nhé");
    assert_eq!(chat.take_send_after_stop(true), None);
    assert!(chat.send_after_stop.is_none(), "the wish is dropped");
    assert_eq!(chat.draft.text, "Tiếp theo nhé");
    assert!(
        chat.composer_error_text()
            .is_some_and(|e| e.contains("was not sent")),
        "{:?}",
        chat.composer_error
    );
    // Failed (a lost run is a failed one): not sent by itself.
    let failed = emza_protocol::ErrorBody {
        code: "run_lost".into(),
        message: "x".into(),
        retryable: true,
    };
    let mut chat = mk(RunState::Failed(failed), "Tiếp theo nhé");
    assert_eq!(chat.take_send_after_stop(true), None);
    assert!(chat.send_after_stop.is_none() && chat.composer_error.is_some());
    // The draft was edited after the confirmation.
    let mut chat = mk(RunState::Interrupted, "Tiếp theo nhé!");
    assert_eq!(chat.take_send_after_stop(true), None);
    assert!(
        chat.composer_error_text()
            .is_some_and(|e| e.contains("changed after you confirmed")),
        "{:?}",
        chat.composer_error
    );
    assert_eq!(
        chat.draft.text, "Tiếp theo nhé!",
        "what the user typed stays"
    );
    // The link is down.
    let mut chat = mk(RunState::Interrupted, "Tiếp theo nhé");
    assert_eq!(chat.take_send_after_stop(false), None);
    assert!(
        chat.composer_error_text()
            .is_some_and(|e| e.contains("Not connected")),
        "{:?}",
        chat.composer_error
    );
    // A newer run started by another way: the wish is void, nothing is said.
    let mut chat = mk(RunState::Interrupted, "Tiếp theo nhé");
    chat.send_after_stop = Some(PendingSend {
        run: 7,
        text: "Tiếp theo nhé".into(),
    });
    assert_eq!(chat.take_send_after_stop(true), None);
    assert!(chat.send_after_stop.is_none() && chat.composer_error.is_none());
    // Still stopping: keep waiting.
    let mut chat = mk(RunState::Interrupting, "Tiếp theo nhé");
    assert_eq!(chat.take_send_after_stop(true), None);
    assert!(
        chat.send_after_stop.is_some(),
        "still waiting for the confirmation"
    );
    // Safe ends send exactly the confirmed text.
    for state in [RunState::Interrupted, RunState::Completed] {
        let mut chat = mk(state, "Tiếp theo nhé");
        assert_eq!(
            chat.take_send_after_stop(true).as_deref(),
            Some("Tiếp theo nhé")
        );
        assert!(chat.send_after_stop.is_none());
    }
    // Confirming when the run has already ended leaves nothing to stop: it is sent at the next poll.
    let mut chat = Chat::new(Scenario::Normal, 1.0).expect("fixture");
    chat.runs[0].state = RunState::Completed;
    chat.draft.replace_text("Đã hết rồi");
    chat.confirm_stop_and_send(0.0);
    assert_eq!(
        chat.take_send_after_stop(true).as_deref(),
        Some("Đã hết rồi")
    );
}

/// The question goes moot when the run ends on its own while it is open: it closes, the draft stays
/// and nothing is sent or stopped.
#[test]
fn t13_a_question_that_went_moot_closes_by_itself() {
    let mut rt = runtime(Scenario::Interrupted, true);
    advance(&mut rt, 220);
    draft(&mut rt, "Tiếp theo nhé");
    press(&mut rt, Key::Enter);
    assert!(element(&rt, "stop-send-dialog").is_some());
    advance(&mut rt, 700);
    frames(&mut rt, 10);
    assert!(!chat(&rt).busy(), "the run ended by itself");
    assert!(
        element(&rt, "stop-send-dialog").is_none(),
        "the question closed"
    );
    assert_eq!(chat(&rt).runs.len(), 1, "nothing was sent");
    assert_eq!(chat(&rt).draft.text, "Tiếp theo nhé");
}

/// After confirming, an edited draft is not sent, a composition waits, a dropped link refuses; each
/// through the real poll, and what the user typed stays.
#[test]
fn t13_after_confirming_an_edit_a_composition_and_a_dropped_link_are_respected() {
    // Edited.
    let mut rt = runtime(Scenario::Interrupted, true);
    advance(&mut rt, 220);
    draft(&mut rt, "Tiếp theo nhé");
    press(&mut rt, Key::Enter);
    click(&mut rt, "stop-send-confirm");
    rt.update(|s, _| {
        s.chat
            .as_mut()
            .expect("chat")
            .draft
            .replace_text("Tiếp theo nhé, sửa")
    });
    advance(&mut rt, 700);
    frames(&mut rt, 10);
    assert_eq!(chat(&rt).runs.len(), 1, "the edited text was not sent");
    assert_eq!(chat(&rt).draft.text, "Tiếp theo nhé, sửa");
    assert!(
        element(&rt, "composer-error").is_some(),
        "and the composer says why"
    );
    // Composition open when the run ends: wait, then send once it is closed.
    let mut rt = runtime(Scenario::Interrupted, true);
    advance(&mut rt, 220);
    draft(&mut rt, "Tiếp theo nhé");
    press(&mut rt, Key::Enter);
    click(&mut rt, "stop-send-confirm");
    rt.ime(Ime::Preedit("に".into(), Some((3, 3)), Vec::new()));
    frames(&mut rt, 5);
    advance(&mut rt, 700);
    frames(&mut rt, 10);
    assert_eq!(chat(&rt).runs.len(), 1, "not while a composition is open");
    assert!(chat(&rt).send_after_stop.is_some(), "the wish waits");
    rt.ime(Ime::Preedit(String::new(), None, Vec::new()));
    frames(&mut rt, 10);
    assert_eq!(
        chat(&rt).runs.len(),
        2,
        "sent once the composition is closed"
    );
    assert_eq!(chat(&rt).runs[1].prompt.as_deref(), Some("Tiếp theo nhé"));
    // The link drops before the stop is confirmed: nothing is sent offline, the draft stays.
    let mut rt = runtime(Scenario::Interrupted, true);
    advance(&mut rt, 220);
    draft(&mut rt, "Tiếp theo nhé");
    press(&mut rt, Key::Enter);
    click(&mut rt, "stop-send-confirm");
    rt.update(|s, _| s.connection = Some(Connection::Disconnected));
    advance(&mut rt, 700);
    frames(&mut rt, 10);
    assert_eq!(chat(&rt).runs.len(), 1);
    assert_eq!(chat(&rt).draft.text, "Tiếp theo nhé");
    assert!(
        element(&rt, "composer-error")
            .and_then(|e| e.text)
            .is_some_and(|t| t.contains("Not connected")),
        "the composer says the message was not sent"
    );
}

/// The ✕ and a press outside the dialog cancel like Huỷ, and Esc does not reach the shell under it
/// (the docked inspector stays open); the window shortcuts wait while it is open.
#[test]
fn t13_the_dialog_is_a_real_modal() {
    for how in ["close", "outside"] {
        let mut rt = runtime(Scenario::Interrupted, true);
        advance(&mut rt, 220);
        draft(&mut rt, "Tiếp theo nhé");
        press(&mut rt, Key::Enter);
        assert!(element(&rt, "stop-send-dialog").is_some());
        if how == "close" {
            click(&mut rt, "stop-send-dialog/header/close");
        } else {
            rt.pointer_move(5.0, 5.0);
            rt.pointer_down(5.0, 5.0);
            rt.pointer_up(5.0, 5.0);
            frames(&mut rt, 30);
        }
        assert!(element(&rt, "stop-send-dialog").is_none(), "{how} cancels");
        assert_eq!(chat(&rt).runs.len(), 1);
        assert_ne!(chat(&rt).runs[0].state, RunState::Interrupting);
        assert_eq!(chat(&rt).draft.text, "Tiếp theo nhé");
    }
    let mut rt = runtime(Scenario::Interrupted, true);
    rt.update(|s, _| s.set_inspector_open(true));
    advance(&mut rt, 220);
    draft(&mut rt, "Tiếp theo nhé");
    press(&mut rt, Key::Enter);
    assert!(element(&rt, "stop-send-dialog").is_some());
    // The window's key capture (the app's `on_key`; the headless runtime does not run it for
    // `key`, so it is called directly): ⌘K, ⌘N, ⌘, and ⌘⇧I are taken and do nothing while the
    // question is open, and Esc is left to the dialog (the inspector is not closed by it).
    let run = |rt: &mut Runtime<State>, ev: KeyEvent| {
        let mut taken = false;
        rt.update(|s, tx| taken = crate::shell::actions::on_key(s, &ev, tx));
        frames(rt, 5);
        taken
    };
    for (c, shift) in [
        ('k', false),
        ('n', false),
        ('[', false),
        (',', false),
        ('i', true),
    ] {
        let ev = KeyEvent {
            key: Key::Command(c),
            mods: Mods {
                cmd: true,
                shift,
                ..Mods::default()
            },
        };
        assert!(run(&mut rt, ev), "⌘{c} is taken while the dialog is open");
        // Checked after each key: a later shortcut would undo an earlier one's effect.
        assert!(
            !rt.state.palette_open && !rt.state.settings_open,
            "⌘{c} ran under the dialog"
        );
        assert!(
            rt.state.outbox.is_empty() && rt.state.ws.dialog.is_none(),
            "⌘{c} created a thread under the dialog"
        );
        assert!(rt.state.inspector_open(), "⌘{c} closed the inspector");
    }
    let esc = KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    };
    assert!(!run(&mut rt, esc), "Esc is left to the dialog");
    assert!(
        rt.state.inspector_open(),
        "and the shell did not use it to close the inspector"
    );
    press(&mut rt, Key::Escape);
    assert!(
        element(&rt, "stop-send-dialog").is_none(),
        "Esc closes the dialog"
    );
    assert!(
        rt.state.inspector_open(),
        "and only the dialog: the inspector stays"
    );
}

/// Leaving the thread while the question is open cancels it: it cannot stop a run the user no
/// longer sees.
#[test]
fn t13_the_question_does_not_outlive_the_thread() {
    let mut state = State::new(Phase::Ready, Prefs::default(), None);
    state.ws = Workspace::fixture();
    state.ws.open_thread(FIXTURE_THREAD);
    state.chat = Some(Chat::new(Scenario::Interrupted, 1.0).expect("fixture"));
    state.connection = Some(Connection::Connected);
    let mut rt = Runtime::new(state, view, SIZE, Env::new(false, 1.0));
    rt.poll = Some(crate::shell::poll);
    rt.frame(0.0);
    advance(&mut rt, 220);
    draft(&mut rt, "Tiếp theo nhé");
    press(&mut rt, Key::Enter);
    assert!(element(&rt, "stop-send-dialog").is_some());
    rt.update(|s, _| s.ws.open_group("g-jp"));
    frames(&mut rt, 30);
    assert!(
        element(&rt, "stop-send-dialog").is_none(),
        "not drawn for another screen"
    );
    assert!(!chat(&rt).confirm_stop_send, "and cancelled");
    assert!(chat(&rt).send_after_stop.is_none());
}

/// A-IME-4: what is sent is NFC, whatever the keyboard produced (here an NFD "Tiếng Việt").
#[test]
fn t13_the_sent_message_is_nfc() {
    let nfd: String = "Tiếng Việt, 日本語".nfd().collect();
    let nfc: String = nfd.nfc().collect();
    assert_ne!(nfd, nfc, "the input really is decomposed");
    let mut rt = runtime(Scenario::Normal, true);
    advance(&mut rt, 1500);
    assert!(!chat(&rt).busy(), "the first run is over");
    draft(&mut rt, &nfd);
    press(&mut rt, Key::Enter);
    assert_eq!(chat(&rt).runs.len(), 2, "sent");
    assert_eq!(chat(&rt).runs[1].prompt.as_deref(), Some(nfc.as_str()));
}

/// S4-4 (first half): leaving the thread and coming back keeps the draft. The chat is one object, so
/// this pins that nothing clears the draft on a selection change; it does not prove one draft per
/// thread. Surviving an app restart is not done: the draft is not saved to disk.
#[test]
fn t13_the_draft_survives_leaving_the_thread_and_coming_back() {
    let mut state = State::new(Phase::Ready, Prefs::default(), None);
    state.ws = Workspace::fixture();
    state.ws.open_thread(FIXTURE_THREAD);
    state.chat = Some(Chat::new(Scenario::Normal, 1.0).expect("fixture"));
    state.connection = Some(Connection::Connected);
    let mut rt = Runtime::new(state, view, SIZE, Env::new(false, 1.0));
    rt.frame(0.0);
    advance(&mut rt, 1500);
    draft(&mut rt, "Chưa gửi, soạn dở");
    rt.update(|s, _| s.ws.open_group("g-jp"));
    frames(&mut rt, 30);
    assert!(
        element(&rt, "composer-input").is_none(),
        "another screen has no composer"
    );
    rt.update(|s, _| s.ws.open_thread(FIXTURE_THREAD));
    frames(&mut rt, 30);
    assert!(
        element(&rt, "composer-input").is_some(),
        "back on the thread"
    );
    assert_eq!(
        chat(&rt).draft.text,
        "Chưa gửi, soạn dở",
        "the draft is as it was left"
    );
}

// ---- T14 (S3) acceptance that runs headless ------------------------------------------------

/// S3-7 (the UI half): the link drops while the user is writing. The banner shows at once, the
/// draft is not lost, Send says why it is locked, and after the reconnect the draft is as it was and
/// Send is back. (Only the UI half is here: that the run's state matches the runtime after a
/// reconnect needs the daemon; `tests_composer::s6_disconnected_keeps_typing_and_locks_send` is the
/// nearest mock-daemon test and `scripts/e2e-slice.sh` resumes at the client level.)
#[test]
fn t14_s3_7_a_dropped_link_keeps_the_draft_and_locks_send_with_a_reason() {
    let mut rt = runtime(Scenario::Interrupted, true);
    advance(&mut rt, 220);
    assert!(chat(&rt).busy(), "the link drops in the middle of a stream");
    draft(&mut rt, "Đang soạn dở thì mất mạng");
    rt.update(|s, _| s.connection = Some(Connection::Disconnected));
    frames(&mut rt, 30);
    assert!(element(&rt, "banner").is_some(), "S6 shows at once");
    assert_eq!(chat(&rt).draft.text, "Đang soạn dở thì mất mạng");
    assert!(
        element(&rt, "composer-offline").is_some(),
        "the composer says it is offline and why Send waits"
    );
    press(&mut rt, Key::Enter);
    assert!(
        element(&rt, "stop-send-dialog").is_none(),
        "Enter offline asks nothing"
    );
    assert_eq!(chat(&rt).runs.len(), 1, "and sends nothing");
    assert_eq!(chat(&rt).draft.text, "Đang soạn dở thì mất mạng");
    rt.update(|s, _| s.connection = Some(Connection::Connected));
    frames(&mut rt, 30);
    assert!(
        element(&rt, "composer-offline").is_none(),
        "the offline note goes away"
    );
    assert_eq!(
        chat(&rt).draft.text,
        "Đang soạn dở thì mất mạng",
        "the draft survived the reconnect"
    );
    // The stream ends: Send is back, enabled, with the draft still in the field.
    advance(&mut rt, 700);
    frames(&mut rt, 10);
    assert!(
        element(&rt, "composer-send").is_some_and(|e| e.focusable),
        "Send is back once the run is over"
    );
    assert_eq!(chat(&rt).draft.text, "Đang soạn dở thì mất mạng");
}

/// S3-10: an empty thread shows its composer and nothing invented (no reply bubble, no
/// "simulated data" note, no run footer, no figure); the loading phase has its own skeleton
/// (`s1_1_…`) and a thread of 2,000 messages mounts a window of rows
/// (`s3_10_two_thousand_messages_…`). Lô 22 (ADR-0027): what an empty thread does show of the bot is
/// exactly one row, "Leader took this thread" (the display's convention that one bot takes every
/// thread; not a message, so no text of a reply, no copy button, no time of its own).
#[test]
fn t14_s3_10_an_empty_thread_shows_the_composer_and_nothing_invented() {
    let mut state = State::new(Phase::Ready, Prefs::default(), None);
    let mut live = Chat::live();
    // The thread's history is in (it has no run): nothing older is waited for, so the thread opens
    // with its event and the row that says who took it.
    live.mark_history_loaded();
    state.chat = Some(live);
    state.connection = Some(Connection::Connected);
    let mut rt = Runtime::new(state, view, SIZE, Env::new(false, 1.0));
    rt.frame(0.0);
    frames(&mut rt, 30);
    assert!(
        element(&rt, "composer-input").is_some(),
        "the composer is there"
    );
    assert!(chat(&rt).runs.is_empty());
    let texts: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
    for invented in ["Simulated data", "tokens:", "token", "0,9 s"] {
        assert!(
            !texts.iter().any(|t| t.contains(invented)),
            "no {invented:?} in an empty thread: {texts:?}"
        );
    }
    // Exactly one row says who took the thread; it is named for assistive tech.
    let leaders: Vec<ElementInfo> = rt
        .elements()
        .into_iter()
        .filter(|e| e.key.as_deref() == Some("thread-leader") && !e.exiting)
        .collect();
    assert_eq!(leaders.len(), 1, "one Leader row: {leaders:?}");
    assert_eq!(leaders[0].label.as_deref(), Some("Leader took this thread"));
    assert_eq!(
        texts.iter().filter(|t| t.as_str() == "Leader").count(),
        1,
        "the name is said once, in that row: {texts:?}"
    );
    assert!(!leaders[0].focusable, "not a control");
    assert!(!rt.elements().into_iter().any(|e| {
        e.key
            .as_deref()
            .is_some_and(|k| k.starts_with("run-text") || k.starts_with("copy-"))
    }));
}
