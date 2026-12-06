//! M2-T13 composer (S4) and M2-T16c live mode, headless over a mock daemon transport.
//! Real IME input methods (Telex, Japanese) are only simulated here with `Ime::Preedit/Commit`;
//! A-IME-1…4 still need a person on a real machine (`evidence/T13/README.md`).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use emza_client::{Transport, TransportError};
use emza_protocol::{
    AccountCommand, AckResult, Command, ErrorBody, EventEnvelope, GroupSummary, LeaderCommand,
    PackageCommand, Reply, ThreadCommand, ThreadListKind, ThreadSummary,
};
use rune::{ElementInfo, Env, Ime, Key, KeyEvent, Mods, Runtime};
use serde_json::{Value, json};

use super::live::Live;
use crate::shell::{
    prefs::Prefs,
    state::{Connection, Phase, State},
    view::view,
};

pub(super) const FRAME: f64 = 1.0 / 60.0;
pub(super) const THREAD: &str = "t-1";

#[derive(Default)]
pub(super) struct Inner {
    pub(super) sent: Vec<Command>,
    pub(super) threads: Vec<ThreadCommand>,
    pub(super) accounts: Vec<AccountCommand>,
    pub(super) leaders: Vec<LeaderCommand>,
    pub(super) packages: Vec<PackageCommand>,
    pub(super) inbox: VecDeque<Result<EventEnvelope, TransportError>>,
    pub(super) replies: Vec<Reply>,
    pub(super) down: bool,
    pub(super) last_seq: std::collections::BTreeMap<String, u64>,
}

/// Daemon stand-in shared between the test and the `Live` source it is boxed into.
#[derive(Clone, Default)]
pub(super) struct Mock(pub(super) Arc<Mutex<Inner>>);

impl Mock {
    pub(super) fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().expect("mock lock")
    }

    pub(super) fn starts(&self) -> Vec<(String, String)> {
        self.lock()
            .sent
            .iter()
            .filter_map(|command| match command {
                Command::RunStart {
                    request_id, text, ..
                } => Some((request_id.clone(), text.clone())),
                _ => None,
            })
            .collect()
    }

    pub(super) fn interrupts(&self) -> Vec<String> {
        self.lock()
            .sent
            .iter()
            .filter_map(|command| match command {
                Command::RunInterrupt { run_id, .. } => Some(run_id.clone()),
                _ => None,
            })
            .collect()
    }

    pub(super) fn ack(&self, request_id: &str, result: AckResult) {
        self.lock().replies.push(Reply::Ack {
            request_id: request_id.to_owned(),
            result,
        });
    }

    /// Answers `request_id` with an error.
    pub(super) fn error(&self, request_id: &str, code: &str, message: &str) {
        self.lock().replies.push(Reply::Error {
            request_id: Some(request_id.to_owned()),
            error: ErrorBody {
                code: code.to_owned(),
                message: message.to_owned(),
                retryable: false,
            },
        });
    }

    pub(super) fn events(&self, run_id: &str, events: &[Value]) {
        let mut inner = self.lock();
        for event in events {
            let last = inner.last_seq.get(run_id).copied().unwrap_or(0);
            let seq = event["seq"].as_u64().unwrap_or(last + 1);
            inner.last_seq.insert(run_id.to_owned(), seq);
            inner.inbox.push_back(Ok(envelope(run_id, seq, event)));
        }
    }
}

impl Transport for Mock {
    fn send(&mut self, cmd: Command) -> Result<(), TransportError> {
        let mut inner = self.lock();
        if inner.down {
            return Err(TransportError);
        }
        inner.sent.push(cmd);
        Ok(())
    }

    fn try_recv(&mut self) -> Result<Option<EventEnvelope>, TransportError> {
        let mut inner = self.lock();
        if inner.down {
            return Err(TransportError);
        }
        inner.inbox.pop_front().transpose()
    }

    fn reconnect(&mut self) -> Result<(), TransportError> {
        if self.lock().down {
            Err(TransportError)
        } else {
            Ok(())
        }
    }

    fn send_thread(&mut self, cmd: ThreadCommand) -> Result<(), TransportError> {
        let mut inner = self.lock();
        if inner.down {
            return Err(TransportError);
        }
        inner.threads.push(cmd);
        Ok(())
    }

    fn send_account(&mut self, cmd: AccountCommand) -> Result<(), TransportError> {
        let mut inner = self.lock();
        if inner.down {
            return Err(TransportError);
        }
        inner.accounts.push(cmd);
        Ok(())
    }

    fn send_leader(&mut self, cmd: LeaderCommand) -> Result<(), TransportError> {
        let mut inner = self.lock();
        if inner.down {
            return Err(TransportError);
        }
        inner.leaders.push(cmd);
        Ok(())
    }

    fn send_package(&mut self, cmd: PackageCommand) -> Result<(), TransportError> {
        let mut inner = self.lock();
        if inner.down {
            return Err(TransportError);
        }
        inner.packages.push(cmd);
        Ok(())
    }

    fn take_replies(&mut self) -> Vec<Reply> {
        std::mem::take(&mut self.lock().replies)
    }
}

pub(super) fn envelope(run_id: &str, seq: u64, event: &Value) -> EventEnvelope {
    let mut value = json!({
        "event_id": format!("{run_id}-e{seq}"),
        "run_id": run_id,
        "seq": seq,
        "occurred_at": "2026-12-01T09:00:00.000Z",
    });
    if let (Some(target), Some(fields)) = (value.as_object_mut(), event.as_object()) {
        for (key, field) in fields {
            if key != "seq" {
                target.insert(key.clone(), field.clone());
            }
        }
    }
    serde_json::from_value(value).expect("valid envelope")
}

pub(super) struct Harness {
    pub(super) rt: Runtime<State>,
    pub(super) mock: Mock,
    pub(super) clock: f64,
}

impl Harness {
    /// Live desktop bootstrapped against a daemon that already has group `general` with its root
    /// thread `t-1`, opened (as a press on its card does): the chat is on screen.
    pub(super) fn ready() -> Self {
        let mut harness = Self::on_feed();
        harness
            .rt
            .update(|s, tx| crate::workspace::nav::open_thread(s, tx, THREAD));
        harness.tick();
        harness.focus();
        harness
    }

    /// The same, with the feed of `general` on screen and `t-1` listed in it.
    pub(super) fn on_feed() -> Self {
        let mut harness = Self::loading();
        let list = harness.thread_request();
        harness.mock.ack(
            &list,
            AckResult {
                groups: Some(vec![group()]),
                ..AckResult::default()
            },
        );
        harness.tick();
        assert_eq!(harness.rt.state.phase, Phase::Ready);
        let roots = harness.thread_request();
        harness.mock.ack(
            &roots,
            AckResult {
                threads: Some(vec![summary(THREAD, "Trò chuyện")]),
                list_kind: Some(ThreadListKind::Roots),
                ..AckResult::default()
            },
        );
        harness.tick();
        harness
    }

    pub(super) fn loading() -> Self {
        let mock = Mock::default();
        let mut state = State::new(Phase::Loading, Prefs::default(), None);
        state.live = Some(Live::new(mock.clone()));
        let mut rt = Runtime::new(state, view, (1100.0, 720.0), Env::new(false, 1.0));
        rt.frame(0.0);
        let mut harness = Self {
            rt,
            mock,
            clock: 0.0,
        };
        harness.tick();
        harness.refuse_projects();
        harness
    }

    /// The same, but the daemon has projects (contract 11): `project.list` is left unanswered
    /// for the test to answer.
    pub(super) fn loading_with_projects() -> Self {
        Self::loading_with_projects_and(Prefs::default())
    }

    /// [`Harness::loading_with_projects`] for a user whose prefs are `prefs` (the project they had
    /// last time).
    pub(super) fn loading_with_projects_and(prefs: Prefs) -> Self {
        let mock = Mock::default();
        let mut state = State::new(Phase::Loading, prefs, None);
        state.live = Some(Live::new(mock.clone()));
        let mut rt = Runtime::new(state, view, (1100.0, 720.0), Env::new(false, 1.0));
        rt.frame(0.0);
        let mut harness = Self {
            rt,
            mock,
            clock: 0.0,
        };
        harness.tick();
        harness
    }

    /// A daemon that predates projects (what most tests here are about): it refuses `project.list`
    /// as an unknown command, and the sidebar lists the groups as it always did.
    pub(super) fn refuse_projects(&mut self) {
        let rid = self.thread_request();
        self.mock
            .error(&rid, "invalid_request", emza_protocol::UNKNOWN_COMMAND_TYPE);
        self.tick();
    }

    /// The id of the newest thread command that is not attachment traffic (the probe and the
    /// uploads of Lô 18 come and go beside what the tests drive).
    pub(super) fn thread_request(&self) -> String {
        match self.mock.lock().threads.iter().rev().find(|command| {
            !matches!(
                command,
                ThreadCommand::AttachmentLimits { .. }
                    | ThreadCommand::AttachmentBegin { .. }
                    | ThreadCommand::AttachmentChunk { .. }
                    | ThreadCommand::AttachmentFinish { .. }
                    | ThreadCommand::AttachmentCancel { .. }
            )
        }) {
            Some(
                ThreadCommand::List { request_id, .. }
                | ThreadCommand::Create { request_id, .. }
                | ThreadCommand::History { request_id, .. }
                | ThreadCommand::GroupList { request_id, .. }
                | ThreadCommand::GroupCreate { request_id, .. }
                | ThreadCommand::ProjectList { request_id, .. }
                | ThreadCommand::ProjectCreate { request_id, .. }
                | ThreadCommand::ProjectRename { request_id, .. },
            ) => request_id.clone(),
            Some(other) => panic!("not a thread command this helper knows: {other:?}"),
            None => panic!("no thread command sent"),
        }
    }

    pub(super) fn account_request(&self) -> String {
        self.mock
            .lock()
            .accounts
            .last()
            .map(|command| command.request_id().to_owned())
            .expect("no account command sent")
    }

    pub(super) fn leader_request(&self) -> String {
        self.mock
            .lock()
            .leaders
            .last()
            .map(|command| command.request_id().to_owned())
            .expect("no leader command sent")
    }

    pub(super) fn package_request(&self) -> String {
        self.mock
            .lock()
            .packages
            .last()
            .map(|command| command.request_id().to_owned())
            .expect("no package command sent")
    }

    /// Lets `seconds` pass in steps of 0.5 s (timeouts are measured on this clock).
    pub(super) fn advance(&mut self, seconds: f64) {
        let steps = (seconds / 0.5).ceil() as usize;
        for _ in 0..steps {
            self.clock += 0.5;
            let clock = self.clock;
            self.rt.update(|s, tx| {
                crate::shell::poll(s, clock, tx);
            });
            self.rt.frame(FRAME);
        }
    }

    pub(super) fn tick(&mut self) {
        self.clock += 0.05;
        let clock = self.clock;
        self.rt.update(|s, tx| {
            crate::shell::poll(s, clock, tx);
        });
        self.rt.frame(FRAME);
    }

    pub(super) fn focus(&mut self) {
        for _ in 0..10 {
            self.rt.frame(FRAME);
        }
        self.rt
            .update(|_, tx| tx.focus(super::composer::INPUT, true));
        self.rt.frame(FRAME);
    }

    pub(super) fn key(&mut self, key: Key, shift: bool) {
        self.rt.key(KeyEvent {
            key,
            mods: Mods {
                shift,
                ..Mods::default()
            },
        });
        self.rt.frame(FRAME);
        self.tick();
    }

    pub(super) fn type_text(&mut self, value: &str) {
        self.rt.ime(Ime::Commit(value.to_owned()));
        self.rt.frame(FRAME);
    }

    pub(super) fn enter(&mut self) {
        self.key(Key::Enter, false);
    }

    /// Focus the field again (Tab moved it away), then Enter, and ack the start as `r-1`.
    pub(super) fn enter_from_field(&mut self) {
        self.focus();
        self.enter();
        let (request_id, _) = self.mock.starts().pop().expect("run.start sent");
        self.mock.ack(
            &request_id,
            AckResult {
                run_id: Some("r-1".to_owned()),
                ..AckResult::default()
            },
        );
        self.tick();
    }

    pub(super) fn draft(&self) -> String {
        self.rt
            .state
            .chat
            .as_ref()
            .map(|chat| chat.draft.text.clone())
            .unwrap_or_default()
    }

    pub(super) fn element(&self, key: &str) -> Option<ElementInfo> {
        self.rt
            .elements()
            .into_iter()
            .find(|el| el.key.as_deref() == Some(key) && !el.exiting)
    }

    /// The field's editor (T26): the kit `TextArea` is keyed `composer-input` on its outer element
    /// and the focusable textbox inside it is the kit's `input`; focus, the IME and the label live
    /// there.
    pub(super) fn editor(&self) -> ElementInfo {
        self.rt
            .elements()
            .into_iter()
            .find(|el| {
                el.key.as_deref() == Some("input")
                    && !el.exiting
                    && el.path.split('/').any(|seg| seg == "composer-input")
            })
            .expect("the composer's editor")
    }

    /// Focus is on the composer's editor.
    pub(super) fn composer_focused(&self) -> bool {
        self.rt.elements().into_iter().any(|el| {
            el.focused && !el.exiting && el.path.split('/').any(|seg| seg == "composer-input")
        })
    }

    pub(super) fn texts(&self) -> String {
        self.rt
            .elements()
            .into_iter()
            .filter(|el| !el.exiting)
            .filter_map(|el| el.text.or(el.label))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub(super) fn click(&mut self, key: &str) {
        for _ in 0..20 {
            self.rt.frame(FRAME);
        }
        let (x, y) = self
            .rt
            .find(key)
            .unwrap_or_else(|| panic!("no hit point for {key}"));
        self.rt.pointer_move(x, y);
        self.rt.pointer_down(x, y);
        self.rt.pointer_up(x, y);
        self.rt.frame(FRAME);
        self.tick();
    }

    /// Sends `text` with Enter and acks it as daemon run `run_id`.
    pub(super) fn send(&mut self, text: &str, run_id: &str) {
        self.type_text(text);
        self.enter();
        let (request_id, sent) = self.mock.starts().pop().expect("run.start sent");
        assert_eq!(sent, text);
        self.mock.ack(
            &request_id,
            AckResult {
                run_id: Some(run_id.to_owned()),
                ..AckResult::default()
            },
        );
        self.tick();
    }
}

pub(super) fn group() -> GroupSummary {
    GroupSummary {
        group_id: "general".to_owned(),
        title: "Chung".to_owned(),
        created_at: "2026-11-01T08:00:00Z".to_owned(),
        last_activity_at: "2026-12-01T08:00:00Z".to_owned(),
        thread_count: 1,
        latest_thread_title: None,
    }
}

/// A root thread of `general` as `thread.list` kind `roots` lists it (no replies, no children).
pub(super) fn summary(thread_id: &str, title: &str) -> ThreadSummary {
    ThreadSummary {
        thread_id: thread_id.to_owned(),
        group_id: "general".to_owned(),
        title: title.to_owned(),
        parent_id: None,
        created_at: Some("2026-12-01T08:00:00Z".to_owned()),
        last_activity_at: Some("2026-12-01T08:00:00Z".to_owned()),
        run_count: Some(0),
        child_count: Some(0),
        last_run_state: None,
    }
}

pub(super) fn capabilities(interrupt: bool) -> Value {
    json!({"type": "provider.capabilities", "interrupt": interrupt, "steer": false, "queue": false, "resume": false})
}

pub(super) fn started() -> Value {
    json!({"type": "run.started", "thread_id": THREAD})
}

pub(super) fn delta(text: &str) -> Value {
    json!({"type": "message.delta", "text": text})
}

/// Lô 12 bootstrap: `group.list` first; an empty daemon shows "No groups yet" and the way to
/// make one ("Create group" on the empty pane). Its dialog → `group.create`; the new group's feed lists its roots (none); the feed's
/// composer starts a thread titled by the message (`thread.create`) and then its first run
/// (`run.start`), and the card that appears opens the chat.
#[test]
fn lo12_bootstrap_lists_groups_and_an_empty_daemon_starts_from_group_moi() {
    let mut h = Harness::loading();
    assert_eq!(h.rt.state.phase, Phase::Loading);
    assert_eq!(h.rt.state.connection, Some(Connection::Connected));
    // `attachment.limits` first (Lô 18: what the daemon takes, asked once the link is up; nobody
    // answers it here), then `project.list` (refused here: a daemon that predates projects), then
    // the groups as they always were, with no project named.
    assert!(matches!(
        h.mock.lock().threads.as_slice(),
        [
            ThreadCommand::AttachmentLimits { .. },
            ThreadCommand::ProjectList { .. },
            ThreadCommand::GroupList {
                before: None,
                project_id: None,
                ..
            }
        ]
    ));
    let list = h.thread_request();
    h.mock.ack(
        &list,
        AckResult {
            groups: Some(Vec::new()),
            ..AckResult::default()
        },
    );
    h.tick();
    assert_eq!(h.rt.state.phase, Phase::Ready);
    assert!(h.texts().contains("No groups yet"), "{}", h.texts());
    assert_eq!(
        h.mock.lock().threads.len(),
        3,
        "no thread is asked for without a group (attachment.limits, project.list and group.list only)"
    );

    // "Create group" on the empty pane, then the dialog.
    h.click("empty-new-group");
    h.type_text("Chung");
    h.key(Key::Enter, false);
    let create = h.thread_request();
    assert!(matches!(
        h.mock.lock().threads.last(),
        Some(ThreadCommand::GroupCreate { title, .. }) if title == "Chung"
    ));
    h.mock.ack(
        &create,
        AckResult {
            group: Some(group()),
            ..AckResult::default()
        },
    );
    h.tick();
    assert_eq!(
        h.rt.state.ws.open_group_id(),
        Some("general"),
        "the new group opens"
    );
    let roots = h.thread_request();
    assert!(matches!(
        h.mock.lock().threads.last(),
        Some(ThreadCommand::List { group_id: Some(g), kind: Some(ThreadListKind::Roots), .. })
            if g == "general"
    ));
    h.mock.ack(
        &roots,
        AckResult {
            threads: Some(Vec::new()),
            list_kind: Some(ThreadListKind::Roots),
            ..AckResult::default()
        },
    );
    h.tick();

    // The composer of the feed.
    h.rt.update(|_, tx| tx.focus(crate::workspace::feed::COMPOSER, true));
    h.rt.frame(FRAME);
    h.type_text("chào");
    h.key(Key::Enter, false);
    assert!(matches!(
        h.mock.lock().threads.last(),
        Some(ThreadCommand::Create { group_id, title, parent_id: None, .. })
            if group_id == "general" && title == "chào"
    ));
    let create = h.thread_request();
    h.mock.ack(
        &create,
        AckResult {
            thread: Some(summary("t-new", "chào")),
            ..AckResult::default()
        },
    );
    h.tick();
    // The whole message is the first run of the new thread; its card is at the end, not opened.
    assert!(matches!(
        h.mock.lock().sent.last(),
        Some(Command::RunStart { thread_id, text, .. }) if thread_id == "t-new" && text == "chào"
    ));
    assert_eq!(h.rt.state.ws.open_thread_id(), None);
    assert!(h.element("card-t-new").is_some(), "the card is in the feed");

    // Open it: the chat of the thread, with its breadcrumb and the footer.
    h.click("card-t-new");
    h.focus();
    let header = h.element("thread-header").expect("breadcrumb header");
    assert_eq!(header.role, "heading");
    assert_eq!(header.label.as_deref(), Some("Emza › Chung › chào"));
    assert!(
        !h.texts()
            .contains(crate::i18n::t(super::view::FIXTURE_NOTE)),
        "live is not labelled mock data"
    );
    assert_eq!(
        h.element("status-bar").and_then(|el| el.label).as_deref(),
        Some("Connected")
    );
    assert!(h.element(super::composer::INPUT).is_some());
    // Quota/context is not reported by any provider in this slice: the word Unknown, never 0.
    assert!(h.element("composer-context").is_some());
    assert!(h.texts().contains("Unknown"));
    // The first run (not acked yet) is in flight: the composer offers Stop, not Send.
    assert!(h.element("composer-busy").is_some());
    assert!(
        h.element("user-bubble-0").is_some(),
        "the first message is the first run"
    );
}

#[test]
fn s4_1_enter_sends_shift_enter_adds_a_line_and_blank_never_sends() {
    let mut h = Harness::ready();
    assert!(h.composer_focused(), "composer takes focus");
    h.enter();
    h.type_text("   ");
    h.enter();
    assert!(h.mock.starts().is_empty(), "empty/whitespace never sends");

    h.rt.update(|s, _| {
        if let Some(chat) = &mut s.chat {
            chat.draft = rune::TextEdit::new("");
        }
    });
    h.rt.frame(FRAME);
    h.focus();
    h.type_text("dòng 1");
    h.key(Key::Enter, true);
    assert!(h.mock.starts().is_empty(), "Shift+Enter does not send");
    assert_eq!(h.draft(), "dòng 1\n");
    h.type_text("dòng 2");
    h.enter();
    let starts = h.mock.starts();
    assert_eq!(starts.len(), 1);
    assert_eq!(starts[0].1, "dòng 1\ndòng 2");
    assert_eq!(h.draft(), "", "draft clears after a send");
    assert!(h.element("user-bubble-0").is_some());
    assert!(h.element("bot-bubble-0").is_some());
}

#[test]
fn s4_send_is_locked_while_a_run_is_busy_and_typing_is_kept() {
    let mut h = Harness::ready();
    h.send("câu đầu", "r-1");
    h.mock
        .events("r-1", &[capabilities(false), started(), delta("Answering")]);
    h.tick();
    assert!(h.element("composer-send").is_none());
    assert_eq!(
        h.element("composer-busy")
            .and_then(|el| el.label)
            .as_deref(),
        Some("The provider does not support stopping")
    );
    h.focus();
    h.type_text("câu sau");
    h.enter();
    assert_eq!(h.mock.starts().len(), 1, "no second run.start while busy");
    assert_eq!(h.draft(), "câu sau", "typing while busy is kept");

    h.mock.events("r-1", &[json!({"type": "run.completed"})]);
    h.tick();
    assert!(h.element("composer-send").is_some());
    h.focus();
    h.enter();
    let starts = h.mock.starts();
    assert_eq!(starts.len(), 2);
    assert_eq!(starts[1].1, "câu sau");
}

#[test]
fn s4_stop_sends_interrupt_and_only_the_interrupted_event_unlocks() {
    let mut h = Harness::ready();
    h.send("viết dài", "r-1");
    h.mock
        .events("r-1", &[capabilities(true), started(), delta("Một")]);
    h.tick();
    assert!(h.element("stop-run").is_some());
    h.click("stop-run");
    assert_eq!(h.mock.interrupts(), ["r-1"]);
    assert!(
        h.element("stop-pending").is_some(),
        "stop waits for the runtime"
    );
    assert!(h.element("composer-send").is_none());

    h.mock.events("r-1", &[json!({"type": "run.interrupted"})]);
    h.tick();
    assert!(h.element("stop-pending").is_none());
    assert!(h.element("composer-send").is_some());
    assert!(h.texts().contains("Stopped"));
}

/// T13 "Stop and send" on the live path (mock daemon): Enter on a busy composer asks; confirming sends
/// `run.interrupt` first and holds the draft; only the `run.interrupted` event releases it as a new
/// `run.start`, once, with the confirmed text.
#[test]
fn t13_stop_then_send_over_the_daemon_interrupts_first_and_starts_once() {
    let mut h = Harness::ready();
    h.send("viết dài", "r-1");
    h.mock
        .events("r-1", &[capabilities(true), started(), delta("Một")]);
    h.tick();
    h.focus();
    h.type_text("câu sau");
    h.enter();
    assert!(h.element("stop-send-dialog").is_some(), "Enter asks");
    assert!(h.mock.interrupts().is_empty(), "asking stops nothing");
    assert_eq!(h.mock.starts().len(), 1);
    h.click("stop-send-confirm");
    assert_eq!(h.mock.interrupts(), ["r-1"], "the stop goes first");
    assert_eq!(
        h.mock.starts().len(),
        1,
        "no run.start until it is confirmed"
    );
    assert_eq!(h.draft(), "câu sau", "the draft waits");
    for _ in 0..5 {
        h.tick();
    }
    assert_eq!(
        h.mock.starts().len(),
        1,
        "still waiting for run.interrupted"
    );
    h.mock.events("r-1", &[json!({"type": "run.interrupted"})]);
    h.tick();
    h.tick();
    let starts = h.mock.starts();
    assert_eq!(starts.len(), 2, "one new run.start");
    assert_eq!(starts[1].1, "câu sau", "with the text that was confirmed");
    assert_eq!(h.draft(), "", "the draft went out");
    for _ in 0..10 {
        h.tick();
    }
    assert_eq!(h.mock.starts().len(), 2, "and not again");
}

#[test]
fn s4_unconfirmed_stop_offers_retry_and_does_not_lock_send_forever() {
    let mut h = Harness::ready();
    h.send("viết dài", "r-1");
    h.mock
        .events("r-1", &[capabilities(true), started(), delta("Một")]);
    h.tick();
    h.click("stop-run");
    for _ in 0..120 {
        h.tick();
    }
    assert!(
        h.element("retry-stop").is_some(),
        "no run.interrupted within 5 s"
    );
    assert!(h.element("composer-send").is_some());
    h.click("retry-stop");
    assert_eq!(h.mock.interrupts(), ["r-1", "r-1"]);
}

#[test]
fn a_ime_enter_during_composition_never_sends() {
    let mut h = Harness::ready();
    // Committed text before the composition, so only the IME rule can stop a send.
    h.type_text("Xin ");
    // Japanese: Enter confirms the conversion, it does not send.
    h.rt.ime(Ime::Preedit("にほん".into(), Some((9, 9)), Vec::new()));
    h.rt.frame(FRAME);
    assert!(
        h.rt.state
            .chat
            .as_ref()
            .is_some_and(|c| c.draft.is_composing())
    );
    h.enter();
    assert!(
        h.mock.starts().is_empty(),
        "Enter while composing must not send"
    );
    // Even a direct submit (button path) refuses while composing.
    h.rt.update(super::composer::submit);
    h.tick();
    assert!(
        h.mock.starts().is_empty(),
        "submit while composing must not send"
    );
    h.rt.ime(Ime::Commit("日本".into()));
    h.rt.frame(FRAME);
    assert_eq!(h.draft(), "Xin 日本");
    h.enter();
    assert_eq!(
        h.mock.starts().last().map(|s| s.1.as_str()),
        Some("Xin 日本")
    );

    // Vietnamese Telex marks the syllable being composed the same way.
    let mut h = Harness::ready();
    h.type_text("Học ");
    h.rt.ime(Ime::Preedit("Tiế".into(), Some((5, 5)), Vec::new()));
    h.rt.frame(FRAME);
    h.enter();
    h.rt.update(super::composer::submit);
    h.tick();
    assert!(h.mock.starts().is_empty());
    h.rt.ime(Ime::Commit("Tiếng Việt".into()));
    h.rt.frame(FRAME);
    h.enter();
    assert_eq!(
        h.mock.starts().last().map(|s| s.1.as_str()),
        Some("Học Tiếng Việt")
    );
}

#[test]
fn s3_run_failed_is_shown_and_unlocks_the_composer() {
    let mut h = Harness::ready();
    h.send("lỗi nhé", "r-1");
    h.mock.events(
        "r-1",
        &[
            capabilities(true),
            started(),
            json!({"type": "run.failed", "error": {"code": "provider_failed", "message": "The provider exited with an error.", "retryable": true}}),
        ],
    );
    h.tick();
    let error = h.element("run-error-0").expect("run.failed is shown");
    assert_eq!(
        error.label.as_deref(),
        Some("provider_failed · The provider exited with an error.")
    );
    assert!(h.element("composer-send").is_some());
    assert!(h.element("retry-0").is_some());
}

#[test]
fn retryable_typed_errors_keep_their_fixed_message_and_user_retry_action() {
    for (code, message) in [
        (
            "rate_limited",
            "The provider is rate limited. Retry time is unknown.",
        ),
        ("network", "The provider could not reach its service."),
        ("cli_exited", "The provider CLI exited."),
    ] {
        let mut h = Harness::ready();
        h.send("thử lại", "r-typed");
        h.mock.events(
            "r-typed",
            &[
                capabilities(true),
                started(),
                json!({"type": "run.failed", "error": {"code": code, "message": "raw provider text must stay hidden", "retryable": true}}),
            ],
        );
        h.tick();
        let error = h.element("run-error-0").expect("typed failure shown");
        assert_eq!(
            error.label.as_deref(),
            Some(format!("{code} · {message}").as_str())
        );
        assert!(h.element("retry-0").is_some(), "{code} has retry");
        let before = h.mock.starts().len();
        h.click("retry-0");
        assert_eq!(
            h.mock.starts().len(),
            before + 1,
            "{code} retry is user-initiated"
        );
    }
}

#[test]
fn auth_required_error_opens_settings_and_loads_accounts() {
    let mut h = Harness::ready();
    h.send("cần đăng nhập", "r-auth");
    h.mock.events(
        "r-auth",
        &[
            capabilities(true),
            started(),
            json!({"type": "run.failed", "error": {"code": "auth_required", "message": "raw provider text must stay hidden", "retryable": false}}),
        ],
    );
    h.tick();
    assert!(h.element("run-error-sign-in-0").is_some());
    h.click("run-error-sign-in-0");
    assert!(h.rt.state.settings_open, "the action opens Settings");
    assert!(h.element("settings-accounts-section").is_some());
    assert!(matches!(
        h.mock.lock().accounts.last(),
        Some(AccountCommand::List { limit, .. }) if *limit == Some(100)
    ));
}

#[test]
fn no_leader_error_opens_settings_for_assistant_configuration() {
    let mut h = Harness::ready();
    h.type_text("xin chào");
    h.enter();
    let (request_id, _) = h.mock.starts().pop().expect("run.start sent");
    h.mock.lock().replies.push(Reply::Error {
        request_id: Some(request_id),
        error: ErrorBody {
            code: "no_leader".into(),
            message: "raw daemon text must stay hidden".into(),
            retryable: false,
        },
    });
    h.tick();
    assert!(h.element("run-error-configure-assistant-0").is_some());
    h.click("run-error-configure-assistant-0");
    assert!(h.rt.state.settings_open, "the action opens Settings");
    assert!(h.element("settings-bot-section").is_some());
}

#[test]
fn session_not_found_error_can_start_a_new_session_by_user_action() {
    let mut h = Harness::ready();
    h.send("tiếp tục", "r-stale");
    h.mock.events(
        "r-stale",
        &[
            capabilities(true),
            started(),
            json!({"type": "run.failed", "error": {"code": "session_not_found", "message": "raw provider text must stay hidden", "retryable": false}}),
        ],
    );
    h.tick();
    assert!(h.element("run-error-new-session-0").is_some());
    let before = h.mock.starts().len();
    h.click("run-error-new-session-0");
    assert_eq!(
        h.mock.starts().len(),
        before + 1,
        "the action sends one user-initiated new run"
    );
}

/// T16c `window-after-send.png`: after launch nothing had focus, so keys typed into the native
/// window went nowhere and the transcript stayed empty. The composer takes focus as soon as the
/// live bootstrap is ready, with no click and no `Harness::focus`.
#[test]
fn t16c_composer_has_focus_after_bootstrap_without_a_click() {
    let mut h = Harness::loading();
    let list = h.thread_request();
    h.mock.ack(
        &list,
        AckResult {
            groups: Some(vec![group()]),
            ..AckResult::default()
        },
    );
    h.tick();
    let roots = h.thread_request();
    h.mock.ack(
        &roots,
        AckResult {
            threads: Some(vec![summary(THREAD, "Trò chuyện")]),
            list_kind: Some(ThreadListKind::Roots),
            ..AckResult::default()
        },
    );
    h.tick();
    settle(&mut h);
    // Lô 12: the screen after launch is the feed of the first group; its composer has the focus.
    assert!(
        h.rt.elements().into_iter().any(|el| el.focused
            && !el.exiting
            && el
                .path
                .split('/')
                .any(|seg| seg == crate::workspace::feed::COMPOSER)),
        "the feed's composer is focused once ready"
    );
    h.type_text("chào");
    h.enter();
    assert!(
        matches!(h.mock.lock().threads.last(), Some(ThreadCommand::Create { title, .. }) if title == "chào"),
        "Enter starts a thread from the first frame"
    );
}

/// Live mode lists the daemon's groups only, never a sample group (T16c).
#[test]
fn t16c_live_sidebar_has_no_sample_groups() {
    let h = Harness::ready();
    let names: Vec<&str> =
        h.rt.state
            .ws
            .groups
            .iter()
            .map(|group| group.title.as_str())
            .collect();
    assert_eq!(names, ["Chung"]);
    assert!(!h.texts().contains("research"));
}

/// T14-F01: free text in an error (provider or runtime) never reaches the screen or the
/// accessibility tree; only allow-listed codes with fixed messages do. Values are fake.
#[test]
fn t14_f01_error_text_from_the_wire_is_never_shown() {
    const LEAKS: [&str; 6] = [
        "Bearer",
        "FAKE_tok_123",
        "abc123",
        ".ssh",
        "/Users/",
        "sk-FAKE",
    ];
    let leaked = |h: &Harness| {
        let shown: Vec<String> =
            h.rt.elements()
                .into_iter()
                .filter(|el| !el.exiting)
                .flat_map(|el| [el.text, el.label])
                .flatten()
                .collect();
        LEAKS
            .iter()
            .filter(|leak| shown.iter().any(|t| t.contains(**leak)))
            .map(|leak| leak.to_string())
            .collect::<Vec<_>>()
    };

    // Known code: its fixed message, not the provider's.
    let mut h = Harness::ready();
    h.send("lỗi nhé", "r-1");
    h.mock.events(
        "r-1",
        &[
            capabilities(true),
            started(),
            json!({"type": "run.failed", "error": {"code": "provider_failed", "message": "Bearer FAKE_tok_123 at /Users/x/.ssh/id_ed25519", "retryable": true}}),
        ],
    );
    h.tick();
    let error = h.element("run-error-0").expect("run.failed is shown");
    assert_eq!(
        error.label.as_deref(),
        Some("provider_failed · The provider exited with an error.")
    );
    assert_eq!(leaked(&h), Vec::<String>::new());

    // Unknown code that itself carries a secret: generic code and message.
    h.focus();
    h.send("lần hai", "r-2");
    h.mock.events(
        "r-2",
        &[
            started(),
            json!({"type": "run.failed", "error": {"code": "sk-FAKE-in-code", "message": "Bearer FAKE_tok_123", "retryable": false}}),
        ],
    );
    h.tick();
    let error = h.element("run-error-1").expect("second failure shown");
    assert_eq!(
        error.label.as_deref(),
        Some("unknown_error · The run hit an error.")
    );
    assert_eq!(leaked(&h), Vec::<String>::new());

    // The exact message from the PO brief, on the code the `error` mock scenario sends.
    h.focus();
    h.send("lần ba", "r-3");
    h.mock.events(
        "r-3",
        &[
            started(),
            json!({"type": "run.failed", "error": {"code": "provider_quota", "message": "Bearer abc123 /Users/demo/.ssh", "retryable": false}}),
        ],
    );
    h.tick();
    let error = h.element("run-error-2").expect("third failure shown");
    assert_eq!(
        error.label.as_deref(),
        Some("provider_quota · The provider reports its quota is used up.")
    );
    assert_eq!(leaked(&h), Vec::<String>::new());
    assert!(!h.texts().contains("Bearer abc123 /Users/demo/.ssh"));

    // A refused start (runtime reply) follows the same rule.
    let mut h = Harness::ready();
    h.type_text("bị từ chối");
    h.enter();
    let (request_id, _) = h.mock.starts().pop().expect("run.start sent");
    h.mock.lock().replies.push(Reply::Error {
        request_id: Some(request_id),
        error: ErrorBody {
            code: "run_busy".into(),
            message: "Bearer FAKE_tok_123 /Users/x/.ssh".into(),
            retryable: true,
        },
    });
    h.tick();
    let error = h.element("run-error-0").expect("refusal shown");
    assert_eq!(
        error.label.as_deref(),
        Some("run_busy · The runtime is busy. Try again later.")
    );
    assert_eq!(leaked(&h), Vec::<String>::new());
}

#[test]
fn s4_refused_start_restores_the_draft() {
    let mut h = Harness::ready();
    h.type_text("giữ lại tôi");
    h.enter();
    let (request_id, _) = h.mock.starts().pop().expect("run.start sent");
    h.mock.lock().replies.push(Reply::Error {
        request_id: Some(request_id),
        error: ErrorBody {
            code: "busy".into(),
            message: "thread đang có run".into(),
            retryable: true,
        },
    });
    h.tick();
    assert_eq!(h.draft(), "giữ lại tôi", "failed send gives the text back");
    assert!(h.element("run-error-0").is_some());
}

#[test]
fn s6_disconnected_keeps_typing_and_locks_send() {
    let mut h = Harness::ready();
    h.mock.lock().down = true;
    h.tick();
    assert_eq!(h.rt.state.connection, Some(Connection::Reconnecting));
    assert!(h.element("composer-offline").is_some());
    h.focus();
    h.type_text("đợi mạng");
    h.enter();
    assert!(h.mock.starts().is_empty());
    assert_eq!(h.draft(), "đợi mạng");
    assert!(
        !h.rt
            .state
            .chat
            .as_ref()
            .is_some_and(|chat| chat.can_send(false))
    );

    h.mock.lock().down = false;
    h.rt.state
        .outbox
        .push(crate::shell::state::Command::RetryConnection);
    h.tick();
    h.tick();
    assert_eq!(h.rt.state.connection, Some(Connection::Connected));
    assert!(
        h.mock.starts().is_empty(),
        "reconnecting never sends by itself"
    );
    assert_eq!(h.draft(), "đợi mạng");
    h.focus();
    h.enter();
    assert_eq!(
        h.mock.starts().last().map(|s| s.1.as_str()),
        Some("đợi mạng")
    );
}

#[test]
fn s4_oversized_message_warns_and_is_never_cut() {
    let mut h = Harness::ready();
    let long = "a".repeat(70 * 1024);
    h.rt.update(|s, _| {
        if let Some(chat) = &mut s.chat {
            chat.draft = rune::TextEdit::new(long.clone());
        }
    });
    h.rt.frame(FRAME);
    h.rt.update(super::composer::submit);
    h.tick();
    assert!(h.mock.starts().is_empty());
    assert_eq!(h.draft().len(), long.len(), "never cut silently");
    assert!(h.element("composer-error").is_some());
}

#[test]
fn s4_focus_stays_in_the_composer_after_send_and_after_a_refused_start() {
    let mut h = Harness::ready();
    h.type_text("câu một");
    h.enter();
    for _ in 0..10 {
        h.rt.frame(FRAME);
    }
    assert!(h.composer_focused(), "Enter must not blur the field");
    h.type_text("gõ tiếp");
    assert_eq!(
        h.draft(),
        "gõ tiếp",
        "typing continues without clicking back"
    );

    // A refused start restores the prompt into the (now empty) draft without stealing focus.
    let mut h = Harness::ready();
    h.type_text("bị từ chối");
    h.enter();
    let (request_id, _) = h.mock.starts().pop().expect("run.start sent");
    h.mock.lock().replies.push(Reply::Error {
        request_id: Some(request_id),
        error: ErrorBody {
            code: "thread_busy".to_owned(),
            message: "busy".to_owned(),
            retryable: true,
        },
    });
    h.tick();
    for _ in 0..10 {
        h.rt.frame(FRAME);
    }
    assert_eq!(h.draft(), "bị từ chối");
    assert!(h.composer_focused());
}

#[test]
fn a_ime_5_preedit_and_focus_survive_streaming_and_the_run_ending() {
    let mut h = Harness::ready();
    h.send("kể chuyện", "r-1");
    h.mock
        .events("r-1", &[capabilities(true), started(), delta("Ngày xửa")]);
    h.tick();
    h.type_text("Cảm ");
    h.rt.ime(Ime::Preedit("ơ".to_owned(), Some((2, 2)), vec![]));
    h.rt.frame(FRAME);
    for i in 0..20 {
        h.mock.events("r-1", &[delta(&format!(" đoạn {i}\n"))]);
        h.tick();
        let chat = h.rt.state.chat.as_ref().expect("chat");
        assert!(chat.draft.is_composing(), "preedit survives delta {i}");
        assert_eq!(chat.draft.text, "Cảm ");
        assert!(h.composer_focused());
    }
    // The run ending swaps Dừng for Gửi; the composition and focus stay, nothing is sent.
    h.mock.events("r-1", &[json!({"type": "run.completed"})]);
    h.tick();
    assert!(h.element("composer-send").is_some());
    assert!(
        h.rt.state
            .chat
            .as_ref()
            .is_some_and(|c| c.draft.is_composing())
    );
    assert!(h.composer_focused());
    h.rt.ime(Ime::Commit("ơn".to_owned()));
    h.rt.frame(FRAME);
    assert_eq!(h.draft(), "Cảm ơn");
    assert_eq!(h.mock.starts().len(), 1, "streaming never sends the draft");
}

/// Found on the native screenshot (T16c): a token with no break opportunity (hash, URL, base64)
/// ran past the window while streaming and after the run ended.
#[test]
fn t16c_long_unbroken_token_wraps_inside_the_transcript() {
    let mut h = Harness::ready();
    h.send("kể chuyện", "r-1");
    let token = "x".repeat(600);
    h.mock
        .events("r-1", &[capabilities(true), started(), delta(&token)]);
    h.tick();
    settle(&mut h);
    let list = rect(&h, "message-list");
    let check = |h: &Harness, key: &str, phase: &str| {
        let body = rect(h, key);
        assert!(
            body[0] + body[2] <= list[0] + list[2] + 0.5,
            "{phase}: text {body:?} stays inside the transcript {list:?}"
        );
        // 600 glyphs fill about 8 lines at 616 px; unwrapped they are one 22 px line.
        assert!(
            body[3] > 150.0,
            "{phase}: the token wraps onto lines: {body:?}"
        );
    };
    check(&h, "run-text-0", "streaming");
    h.mock.events("r-1", &[json!({"type": "run.completed"})]);
    h.tick();
    settle(&mut h);
    check(&h, "run-text-0", "completed");
    // A code block switches the finished reply to the rich view; its paragraphs must wrap too.
    h.send("thêm code", "r-2");
    let rich = format!("{token}\n\n```\nok\n```");
    h.mock.events(
        "r-2",
        &[
            capabilities(true),
            started(),
            delta(&rich),
            json!({"type": "run.completed"}),
        ],
    );
    h.tick();
    settle(&mut h);
    check(&h, "run-text-1", "rich");
}

fn rect(h: &Harness, key: &str) -> [f32; 4] {
    h.element(key)
        .unwrap_or_else(|| panic!("no element {key}"))
        .rect
}

/// The auto-grow viewport around the field (`auto_grow` keys it `scroll`).
fn composer_viewport(h: &Harness) -> [f32; 4] {
    h.rt.elements()
        .into_iter()
        .find(|el| el.path.ends_with("/composer-input/scroll") && !el.exiting)
        .expect("composer viewport")
        .rect
}

pub(super) fn settle(h: &mut Harness) {
    for _ in 0..20 {
        h.rt.frame(FRAME);
    }
}

#[test]
fn s4_2_composer_grows_to_eight_lines_then_scrolls_inside() {
    let mut h = Harness::ready();
    settle(&mut h);
    // T20: the field rests at `MIN_LINES` (2) lines; one line is that height over the count.
    let one = composer_viewport(&h)[3] / super::composer::MIN_LINES as f32;
    for line in 0..7 {
        h.type_text(&format!("dòng {line}"));
        h.key(Key::Enter, true);
    }
    h.type_text("dòng 8");
    settle(&mut h);
    let eight = composer_viewport(&h)[3];
    assert!(
        (eight - 8.0 * one).abs() < 1.0,
        "8 lines: {eight} vs 1 line {one}"
    );
    for line in 8..12 {
        h.key(Key::Enter, true);
        h.type_text(&format!("dòng {line}"));
    }
    settle(&mut h);
    assert_eq!(h.draft().lines().count(), 12);
    assert!(
        (composer_viewport(&h)[3] - eight).abs() < 1.0,
        "stops at 8 lines"
    );
    assert!(
        h.editor().rect[3] > eight,
        "the rest scrolls inside the field"
    );
    let list = rect(&h, "message-list");
    assert!(
        list[3] > 200.0 && list[1] + list[3] <= 720.0,
        "list stays on screen: {list:?}"
    );
    assert!(h.mock.starts().is_empty());
}

#[test]
fn s4_7_controls_are_labelled_tab_reaches_send_and_targets_are_large_enough() {
    let mut h = Harness::ready();
    settle(&mut h);
    assert_eq!(h.editor().label, Some("Type a message".to_owned()));
    h.type_text("xin chào");
    settle(&mut h);
    let send = h.element("composer-send").expect("send button");
    assert_eq!(send.label.as_deref(), Some("Send"));
    assert!(
        send.rect[2] >= 28.0 && send.rect[3] >= 28.0,
        "{:?}",
        send.rect
    );
    h.key(Key::Tab, false);
    settle(&mut h);
    assert_eq!(h.rt.presented_focus_key(), Some("composer-send"));
    assert_eq!(h.draft(), "xin chào", "Tab moves focus, it does not type");

    // Running: the same slot is Dừng, labelled and large enough.
    h.enter_from_field();
    h.mock
        .events("r-1", &[capabilities(true), started(), delta("…")]);
    h.tick();
    settle(&mut h);
    let stop = h.element("stop-run").expect("stop button");
    assert_eq!(stop.label.as_deref(), Some("Stop"));
    assert!(stop.rect[2] >= 28.0 && stop.rect[3] >= 28.0);
}

#[test]
fn s4_8_resize_keeps_draft_and_preedit_and_sends_nothing() {
    let mut h = Harness::ready();
    h.type_text("Xin ");
    h.rt.ime(Ime::Preedit("chà".to_owned(), Some((3, 3)), vec![]));
    h.rt.frame(FRAME);
    for size in [(800.0, 560.0), (1400.0, 900.0), (1100.0, 720.0)] {
        h.rt.set_viewport(size, 1.0);
        settle(&mut h);
        h.tick();
        let chat = h.rt.state.chat.as_ref().expect("chat");
        assert_eq!(chat.draft.text, "Xin ");
        assert!(chat.draft.is_composing(), "preedit survives {size:?}");
    }
    assert!(h.mock.starts().is_empty());
    h.rt.ime(Ime::Commit("chào".to_owned()));
    h.rt.frame(FRAME);
    assert_eq!(h.draft(), "Xin chào");
}

/// T19 item 4: the composer toolbar is icons (attach disabled with its reason, out of the Tab
/// order), Send and Stop are icon buttons with names, the field shows a focus ring, and the
/// T13 rules still hold (empty draft sends nothing, Tab goes field → Gửi).
#[test]
fn t19_composer_toolbar_is_icon_buttons_with_names_and_focus_ring() {
    let mut h = Harness::ready();
    settle(&mut h);
    let field = h.editor();
    assert!(
        field.focused && field.focus_visible,
        "focus ring on connect"
    );
    let attach = h.element("composer-attach").expect("attach button");
    assert_eq!(attach.label.as_deref(), Some("Attach"));
    assert!(!attach.focusable, "disabled attach is not a Tab stop");
    assert!(attach.opacity < 1.0, "attach looks disabled");
    assert!(attach.text.is_none(), "icon, not text");

    let send = h.element("composer-send").expect("send");
    assert!(send.text.is_none(), "Gửi is an icon button");
    h.click("composer-send");
    assert!(h.mock.starts().is_empty(), "empty draft sends nothing");

    h.focus();
    h.type_text("xin chào");
    settle(&mut h);
    h.key(Key::Tab, false);
    settle(&mut h);
    let send = h.element("composer-send").expect("send");
    assert!(
        send.focused && send.focus_visible,
        "Tab lands on Gửi with a ring"
    );

    h.enter_from_field();
    h.mock
        .events("r-1", &[capabilities(true), started(), delta("…")]);
    h.tick();
    settle(&mut h);
    let stop = h.element("stop-run").expect("stop");
    assert!(stop.text.is_none(), "Dừng is an icon button");
    assert_eq!(stop.label.as_deref(), Some("Stop"));
}

/// T26: the composer field is the kit's `TextArea::plain` (the same core editor under it). VNI
/// ("Tie6ng1") and Telex ("Tieengs") show the syllable as a composition, Enter waits for the
/// commit, the commit lands in the draft, and Enter then sends. IME is simulated with
/// `Ime::Preedit/Commit`; A-IME-1…4 with a real input method stay BLOCKED-USER.
#[test]
fn t26_textarea_commits_vni_and_telex_and_enter_waits_for_the_commit() {
    for (preedit, committed) in [("Tiê", "Tiếng"), ("Tiế", "Tiếng")] {
        let mut h = Harness::ready();
        h.type_text("Học ");
        h.rt.ime(Ime::Preedit(preedit.into(), Some((4, 4)), Vec::new()));
        h.rt.frame(FRAME);
        assert!(
            h.rt.state
                .chat
                .as_ref()
                .is_some_and(|c| c.draft.is_composing()),
            "{preedit}: the syllable is a composition"
        );
        assert!(h.composer_focused());
        h.enter();
        assert!(
            h.mock.starts().is_empty(),
            "{preedit}: Enter during the composition sends nothing"
        );
        h.rt.ime(Ime::Commit(committed.into()));
        h.rt.frame(FRAME);
        assert_eq!(h.draft(), format!("Học {committed}"));
        h.type_text(" Việt");
        h.enter();
        assert_eq!(
            h.mock.starts().last().map(|s| s.1.as_str()),
            Some(format!("Học {committed} Việt").as_str()),
            "{preedit}: Enter after the commit sends"
        );
    }
}
