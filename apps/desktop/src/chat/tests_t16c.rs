//! M2-T16c: close the UI and open it again — the history and the real state of every run come
//! back. Headless over a mock daemon transport: the wire is `thread.history` (contract 7), the
//! replay is `run.subscribe` from the start. The daemon side is tested in `emza-storage`,
//! `emza-transport` and `emza-server`; the e2e script ties them together with the real thing.

use std::collections::{BTreeSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

use emza_client::{Transport, TransportError};
use emza_protocol::{
    AckResult, Command, ErrorBody, EventEnvelope, GroupSummary, Reply, RunStatus, RunSummary,
    ThreadCommand, ThreadHistory, ThreadListKind, ThreadSummary, error_code,
};
use rune::{Env, Runtime};
use serde_json::{Value, json};

use super::live::{Live, Stats};
use super::state::RunState;
use crate::shell::{
    prefs::Prefs,
    state::{Phase, State},
    view::view,
};

const FRAME: f64 = 1.0 / 60.0;
const THREAD: &str = "t-1";

#[derive(Default)]
struct Inner {
    sent: Vec<Command>,
    threads: Vec<ThreadCommand>,
    inbox: VecDeque<Result<EventEnvelope, TransportError>>,
    replies: Vec<Reply>,
    down: bool,
}

#[derive(Clone, Default)]
struct Mock(Arc<Mutex<Inner>>);

impl Mock {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().expect("mock lock")
    }

    fn ack(&self, request_id: &str, result: AckResult) {
        self.lock().replies.push(Reply::Ack {
            request_id: request_id.to_owned(),
            result,
        });
    }

    fn error(&self, request_id: &str, code: &str) {
        self.lock().replies.push(Reply::Error {
            request_id: Some(request_id.to_owned()),
            error: ErrorBody {
                code: code.to_owned(),
                message: "no".to_owned(),
                retryable: false,
            },
        });
    }

    fn history_requests(&self) -> Vec<(String, Option<String>)> {
        self.lock()
            .threads
            .iter()
            .filter_map(|command| match command {
                ThreadCommand::History {
                    request_id, before, ..
                } => Some((request_id.clone(), before.clone())),
                _ => None,
            })
            .collect()
    }

    /// The request id of the last thread command the app sent, whatever it was.
    fn last_request(&self) -> String {
        match self
            .lock()
            .threads
            .last()
            .expect("a thread command was sent")
        {
            ThreadCommand::List { request_id, .. }
            | ThreadCommand::Create { request_id, .. }
            | ThreadCommand::History { request_id, .. }
            | ThreadCommand::GroupList { request_id, .. }
            | ThreadCommand::GroupCreate { request_id, .. }
            | ThreadCommand::ProjectList { request_id, .. }
            | ThreadCommand::ProjectCreate { request_id, .. }
            | ThreadCommand::ProjectRename { request_id, .. }
            | ThreadCommand::AttachmentLimits { request_id, .. }
            | ThreadCommand::AttachmentBegin { request_id, .. }
            | ThreadCommand::AttachmentChunk { request_id, .. }
            | ThreadCommand::AttachmentFinish { request_id, .. }
            | ThreadCommand::AttachmentCancel { request_id, .. } => request_id.clone(),
        }
    }

    /// `(request_id, run_id)` of every subscribe sent, in order.
    fn subscribes(&self) -> Vec<(String, String)> {
        self.lock()
            .sent
            .iter()
            .filter_map(|command| match command {
                Command::RunSubscribe {
                    request_id, run_id, ..
                } => Some((request_id.clone(), run_id.clone())),
                _ => None,
            })
            .collect()
    }

    fn subscribed(&self, run: &str) -> Option<String> {
        self.subscribes()
            .into_iter()
            .rev()
            .find(|(_, id)| id == run)
            .map(|(rid, _)| rid)
    }

    fn event(&self, run: &str, seq: u64, event: &Value) {
        let mut value = json!({
            "event_id": format!("{run}-e{seq}"),
            "run_id": run,
            "seq": seq,
            "occurred_at": "2026-12-01T09:00:00.000Z",
        });
        if let (Some(target), Some(fields)) = (value.as_object_mut(), event.as_object()) {
            for (key, field) in fields {
                target.insert(key.clone(), field.clone());
            }
        }
        let envelope = serde_json::from_value(value).expect("valid envelope");
        self.lock().inbox.push_back(Ok(envelope));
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

    fn take_replies(&mut self) -> Vec<Reply> {
        std::mem::take(&mut self.lock().replies)
    }
}

fn group(id: &str, title: &str) -> GroupSummary {
    GroupSummary {
        group_id: id.to_owned(),
        title: title.to_owned(),
        created_at: "2026-11-01T08:00:00Z".to_owned(),
        last_activity_at: "2026-12-01T08:00:00Z".to_owned(),
        thread_count: 1,
        latest_thread_title: None,
    }
}

fn groups(list: Vec<GroupSummary>) -> AckResult {
    AckResult {
        groups: Some(list),
        ..AckResult::default()
    }
}

/// A root thread as `thread.list` kind `roots` lists it (the card fields told, none is running).
fn card(id: &str, group: &str, title: &str) -> ThreadSummary {
    ThreadSummary {
        thread_id: id.to_owned(),
        group_id: group.to_owned(),
        title: title.to_owned(),
        parent_id: None,
        created_at: Some("2026-12-01T08:00:00Z".to_owned()),
        last_activity_at: Some("2026-12-01T08:00:00Z".to_owned()),
        run_count: Some(0),
        child_count: Some(0),
        last_run_state: None,
    }
}

/// One page of the roots (newest first, as the daemon lists them) with its `list_kind` echo.
fn roots_page(list: Vec<ThreadSummary>) -> AckResult {
    AckResult {
        threads: Some(list),
        list_kind: Some(ThreadListKind::Roots),
        ..AckResult::default()
    }
}

fn handle(n: usize) -> String {
    format!("{THREAD}:r-{n:03}")
}

fn summary(n: usize, state: RunStatus, text: Option<&str>, last_seq: u64) -> RunSummary {
    RunSummary {
        run_id: handle(n),
        state,
        user_text: text.map(str::to_owned),
        created_at: format!("2026-12-02T01:{n:02}:00.000Z"),
        last_seq,
        duration_ms: (state.is_final() && state != RunStatus::Lost).then_some(1_500),
        attachments: Vec::new(),
        snapshot: None,
    }
}

fn page(runs: Vec<RunSummary>, next_before: Option<String>) -> AckResult {
    AckResult {
        history: Some(ThreadHistory { runs, next_before }),
        ..AckResult::default()
    }
}

struct Ui {
    rt: Runtime<State>,
    mock: Mock,
    clock: f64,
}

impl Ui {
    /// Live desktop that has listed group `general` and its root thread `t-1`, with the feed of
    /// the group on screen (the first group opens by itself).
    fn open_feed() -> Self {
        let mock = Mock::default();
        let mut state = State::new(Phase::Loading, Prefs::default(), None);
        state.live = Some(Live::new(mock.clone()));
        let mut rt = Runtime::new(state, view, (1100.0, 720.0), Env::new(false, 1.0));
        rt.frame(0.0);
        let mut ui = Self {
            rt,
            mock,
            clock: 0.0,
        };
        ui.tick();
        // A daemon that predates projects: it refuses `project.list`, the groups are listed as
        // they always were.
        let projects = ui.mock.last_request();
        ui.mock.error(&projects, "unsupported");
        ui.tick();
        let list = ui.mock.last_request();
        ui.mock.ack(&list, groups(vec![group("general", "Chung")]));
        ui.tick();
        assert_eq!(ui.rt.state.phase, Phase::Ready);
        let roots = ui.mock.last_request();
        ui.mock.ack(
            &roots,
            roots_page(vec![card(THREAD, "general", "Trò chuyện")]),
        );
        ui.tick();
        ui
    }

    /// [`Ui::open_feed`] and the card `t-1` opened: its chat is on screen and its first
    /// `thread.history` has gone out.
    fn open() -> Self {
        let mut ui = Self::open_feed();
        ui.open_thread(THREAD);
        ui
    }

    /// Opens a thread as a press on its card does.
    fn open_thread(&mut self, id: &str) {
        let id = id.to_owned();
        self.rt
            .update(move |s, tx| crate::workspace::nav::open_thread(s, tx, &id));
        self.tick();
    }

    fn tick(&mut self) {
        self.tick_by(0.05);
    }

    fn tick_by(&mut self, dt: f64) {
        self.clock += dt;
        let clock = self.clock;
        self.rt.update(|s, tx| {
            crate::shell::poll(s, clock, tx);
        });
        self.rt.frame(FRAME);
    }

    fn settle(&mut self, seconds: f64) {
        let ticks = (seconds / 0.05).ceil() as usize;
        for _ in 0..ticks {
            self.tick();
        }
    }

    fn answer_first_history(&mut self, result: AckResult) {
        let (rid, before) = self.mock.history_requests().pop().expect("history asked");
        assert_eq!(before, None, "the first page has no cursor");
        self.mock.ack(&rid, result);
        self.tick();
    }

    fn chat(&self) -> &super::state::Chat {
        self.rt.state.chat.as_ref().expect("chat")
    }

    fn stats(&self) -> Stats {
        self.rt.state.live.as_ref().expect("live").stats()
    }

    fn states(&self) -> Vec<String> {
        self.chat()
            .runs
            .iter()
            .map(|run| match &run.state {
                RunState::Failed(error) => format!("failed:{}", error.code),
                other => other.status().to_owned(),
            })
            .collect()
    }

    fn texts(&self) -> Vec<String> {
        self.chat()
            .runs
            .iter()
            .map(|run| run.text.clone())
            .collect()
    }

    /// Replays one finished run's log: `n` deltas then the terminal event (if any).
    fn replay(&self, n: usize, deltas: u64, end: Option<Value>) {
        let run = handle(n);
        let mut seq = 0;
        seq += 1;
        self.mock
            .event(&run, seq, &json!({"type":"run.started","thread_id":THREAD}));
        for i in 0..deltas {
            seq += 1;
            self.mock.event(
                &run,
                seq,
                &json!({"type":"message.delta","text":format!("đáp {n}.{i} ")}),
            );
        }
        if let Some(end) = end {
            seq += 1;
            self.mock.event(&run, seq, &end);
        }
    }
}

fn completed() -> Option<Value> {
    Some(json!({"type":"run.completed"}))
}

#[test]
fn reopening_shows_every_question_and_the_true_final_state() {
    let mut ui = Ui::open();
    assert_eq!(
        ui.mock.history_requests().len(),
        1,
        "one history request on open"
    );
    // Newest first: 9 streaming (the daemon is alive), 8 lost, 7 failed, 6 no-text, 5..1 completed.
    let mut runs = vec![
        summary(9, RunStatus::Streaming, Some("câu 9"), 2),
        summary(8, RunStatus::Lost, Some("câu 8"), 2),
        summary(7, RunStatus::Failed, Some("câu 7"), 3),
        summary(6, RunStatus::Completed, None, 0),
        summary(5, RunStatus::Interrupted, Some("câu 5"), 3),
    ];
    runs.extend(
        (1..=4)
            .rev()
            .map(|n| summary(n, RunStatus::Completed, Some(&format!("câu {n}")), 3)),
    );
    ui.answer_first_history(page(runs, None));

    let ids: Vec<_> = ui.chat().runs.iter().map(|r| r.id).collect();
    let unique: BTreeSet<_> = ids.iter().collect();
    assert_eq!(unique.len(), ids.len(), "run ids stay unique");
    assert_eq!(
        ui.chat()
            .runs
            .iter()
            .map(|r| r.prompt.clone().unwrap_or_default())
            .collect::<Vec<_>>(),
        [
            "câu 1", "câu 2", "câu 3", "câu 4", "câu 5", "", "câu 7", "câu 8", "câu 9"
        ],
        "oldest first, text exactly as sent"
    );
    // Final states come from the summary at once, before any event is replayed.
    assert_eq!(
        ui.states(),
        [
            "Completed",
            "Completed",
            "Completed",
            "Completed",
            "Stopped",
            "Completed",
            "failed:failed",
            "failed:run_lost",
            "Starting…"
        ]
    );
    // Replay budget: the 3 newest finished runs with events + the unfinished one. Not 9.
    let subscribed: Vec<_> = ui.mock.subscribes().into_iter().map(|(_, id)| id).collect();
    assert_eq!(subscribed, [handle(9), handle(8), handle(7), handle(5)]);
    assert_eq!(ui.stats().subscribes, 4);

    // The logs arrive. A finished run keeps its state while its content fills in.
    ui.replay(8, 1, None); // lost: no terminal event exists
    ui.replay(7, 1, Some(json!({"type":"run.failed","error":{"code":"provider_failed","message":"x","retryable":false}})));
    ui.replay(5, 1, Some(json!({"type":"run.interrupted"})));
    ui.mock.event(
        &handle(9),
        1,
        &json!({"type":"run.started","thread_id":THREAD}),
    );
    ui.mock.event(
        &handle(9),
        2,
        &json!({"type":"message.delta","text":"đang nói "}),
    );
    ui.tick();
    let texts = ui.texts();
    assert_eq!(texts[7], "đáp 8.0 ", "the lost run keeps what was said");
    assert_eq!(texts[4], "đáp 5.0 ");
    assert_eq!(texts[8], "đang nói ");
    // The daemon then answers the lost run's subscribe with an error reply, never an event.
    let rid = ui.mock.subscribed(&handle(8)).expect("subscribed");
    ui.mock.error(&rid, error_code::REPLAY_UNAVAILABLE);
    ui.tick();
    let states = ui.states();
    assert_eq!(
        states[7], "failed:run_lost",
        "lost stays lost: no fake completion or failure"
    );
    assert_eq!(
        states[6], "failed:provider_failed",
        "the event refines the failure detail"
    );
    assert_eq!(states[4], "Stopped");
    assert_eq!(states[8], "Answering", "an unfinished run goes on live");
    assert!(
        ui.chat().in_flight(),
        "the daemon's unfinished run locks Send as it should"
    );
    assert!(
        !ui.chat().replaying() || ui.chat().runs.iter().filter(|r| r.state.terminal()).count() > 0
    );
    eprintln!(
        "T16c-EVIDENCE open: history_requests={} subscribes={} events_applied={}",
        ui.stats().history_requests,
        ui.stats().subscribes,
        ui.stats().events
    );
}

#[test]
fn a_run_without_stored_text_cannot_be_retried_but_one_with_text_resends_its_own() {
    let mut ui = Ui::open();
    ui.answer_first_history(page(
        vec![
            summary(2, RunStatus::Lost, None, 0),
            summary(1, RunStatus::Lost, Some("câu của run 1"), 0),
        ],
        None,
    ));
    let runs = &ui.chat().runs;
    assert!(runs[0].can_retry(), "run 1 has its text");
    assert!(
        !runs[1].can_retry(),
        "run 2 has none: Retry would resend another run's text"
    );
}

#[test]
fn sending_before_the_history_arrives_keeps_ids_unique_and_the_new_run_last() {
    let mut ui = Ui::open();
    // The user types and sends before the page comes back.
    ui.rt.update(|s, _| {
        let chat = s.chat.as_mut().expect("chat");
        chat.draft.replace_text("tin mới".to_owned());
        assert!(chat.submit(true, 1.0));
    });
    ui.tick();
    ui.answer_first_history(page(
        vec![
            summary(2, RunStatus::Completed, Some("cũ 2"), 0),
            summary(1, RunStatus::Completed, Some("cũ 1"), 0),
        ],
        None,
    ));
    let chat = ui.chat();
    assert_eq!(
        chat.runs
            .iter()
            .map(|r| r.prompt.clone().unwrap_or_default())
            .collect::<Vec<_>>(),
        ["cũ 1", "cũ 2", "tin mới"]
    );
    let ids: BTreeSet<_> = chat.runs.iter().map(|r| r.id).collect();
    assert_eq!(ids.len(), 3);
    assert!(
        chat.rows_epoch > 0,
        "rows were inserted before existing ones: the list must know"
    );
    assert!(
        chat.in_flight(),
        "the run sent in this session is still the one in flight"
    );
}

/// Lô 12: a thread opens on a press, not as the arrow keys pass over it (the T16c debounce is gone
/// with the selection it guarded). Holding ↓ on the feed moves the keyboard's card and sends
/// nothing: no request, no subscribe.
#[test]
fn holding_an_arrow_key_on_the_feed_sends_nothing() {
    let mut ui = Ui::open_feed();
    ui.rt.update(|s, _| {
        for n in 2..=5 {
            s.ws.add_created(&card(&format!("t-{n}"), "general", &format!("Thread {n}")));
        }
    });
    ui.tick();
    ui.rt.update(|_, tx| tx.focus("feed-list", true));
    ui.tick();
    let counts = |ui: &Ui| {
        let inner = ui.mock.lock();
        (inner.threads.len(), inner.sent.len())
    };
    let before = (counts(&ui), ui.stats());
    for _ in 0..40 {
        ui.rt.key(rune::KeyEvent {
            key: rune::Key::Up,
            mods: rune::Mods::default(),
        });
        ui.tick_by(0.016);
    }
    assert_eq!(
        (counts(&ui), ui.stats()),
        before,
        "nothing is asked while the cursor moves"
    );
    assert_ne!(
        ui.rt
            .state
            .ws
            .feed("general")
            .and_then(|feed| feed.cursor.clone())
            .as_deref(),
        Some("t-5"),
        "the cursor did move"
    );
    assert_eq!(
        ui.rt.state.ws.open_thread_id(),
        None,
        "and nothing was opened"
    );
}

#[test]
fn after_a_reconnect_the_thread_is_listed_again_and_only_new_runs_are_added() {
    let mut ui = Ui::open();
    ui.answer_first_history(page(
        vec![summary(1, RunStatus::Completed, Some("một"), 0)],
        None,
    ));
    assert_eq!(ui.mock.history_requests().len(), 1);
    ui.mock.lock().down = true;
    ui.settle(0.2); // link drops
    ui.mock.lock().down = false;
    ui.settle(2.0); // backoff, reconnect, Resumed
    let asked = ui.mock.history_requests();
    assert_eq!(
        asked.len(),
        2,
        "Resumed asks for the history again: {asked:?}"
    );
    let rid = asked[1].0.clone();
    ui.mock.ack(
        &rid,
        page(
            vec![
                summary(2, RunStatus::Completed, Some("hai, từ nơi khác"), 0),
                summary(1, RunStatus::Lost, Some("một"), 0),
            ],
            None,
        ),
    );
    ui.tick();
    assert_eq!(ui.chat().runs.len(), 2, "run 1 is not duplicated");
    assert_eq!(
        ui.states(),
        ["Completed", "Completed"],
        "a known run is left as it is; its end comes from its own subscription"
    );
}

#[test]
fn an_error_or_silence_from_the_daemon_leaves_a_working_chat_and_does_not_loop() {
    // Older daemon: refuses the unknown command.
    let mut ui = Ui::open();
    let (rid, _) = ui.mock.history_requests().pop().expect("asked");
    ui.mock.error(&rid, error_code::INVALID_REQUEST);
    ui.settle(1.0);
    assert!(ui.chat().runs.is_empty());
    assert_eq!(
        ui.mock.history_requests().len(),
        1,
        "no retry after a refusal"
    );
    // Silence: the request is dropped after its timeout, once.
    let mut ui = Ui::open();
    ui.settle(15.0);
    assert_eq!(
        ui.mock.history_requests().len(),
        1,
        "no retry after a timeout"
    );
    ui.rt.update(|s, _| {
        let chat = s.chat.as_mut().expect("chat");
        chat.draft.replace_text("vẫn gửi được".to_owned());
        assert!(chat.submit(true, 20.0));
    });
}

#[test]
fn older_runs_load_by_request_replay_first_then_the_next_page() {
    let mut ui = Ui::open();
    // Page of 5 finished runs with logs; the 3 newest replay, 2 wait; an older page exists.
    let runs: Vec<_> = (6..=10)
        .rev()
        .map(|n| summary(n, RunStatus::Completed, Some(&format!("câu {n}")), 2))
        .collect();
    ui.answer_first_history(page(runs, Some(handle(6))));
    assert_eq!(
        ui.stats().subscribes,
        3,
        "only the newest three are replayed"
    );
    for n in [10, 9, 8] {
        ui.replay(n, 0, completed());
    }
    ui.tick();

    // The user scrolls to the top: the view sets the flag, the next step reacts.
    ui.rt
        .update(|s, _| s.chat.as_mut().expect("chat").request_older = true);
    ui.settle(0.3);
    assert_eq!(ui.stats().subscribes, 5, "the two unloaded runs load first");
    assert_eq!(
        ui.mock.history_requests().len(),
        1,
        "no page request while replays remain"
    );
    for n in [7, 6] {
        ui.replay(n, 1, completed());
    }
    ui.tick();
    assert_eq!(
        ui.texts()[1],
        "đáp 7.0 ",
        "an older run got its reply when asked"
    );

    // Next request: the next page, cursor = the oldest run listed.
    ui.rt
        .update(|s, _| s.chat.as_mut().expect("chat").request_older = true);
    ui.settle(0.3);
    let asked = ui.mock.history_requests();
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[1].1.as_deref(), Some(handle(6).as_str()));
    let epoch = ui.chat().rows_epoch;
    ui.mock.ack(
        &asked[1].0,
        page(
            vec![
                summary(5, RunStatus::Completed, Some("câu 5"), 1),
                summary(4, RunStatus::Completed, Some("câu 4"), 1),
            ],
            None,
        ),
    );
    ui.tick();
    assert_eq!(
        ui.chat()
            .runs
            .iter()
            .map(|r| r.prompt.clone().unwrap_or_default())
            .take(2)
            .collect::<Vec<_>>(),
        ["câu 4", "câu 5"],
        "older runs go in front, in order"
    );
    assert!(
        ui.chat().rows_epoch > epoch,
        "inserting in front bumps the rows epoch"
    );
    // No more pages: asking again does nothing.
    ui.rt
        .update(|s, _| s.live.as_mut().expect("live").load_older());
    ui.settle(0.3);
    assert_eq!(ui.mock.history_requests().len(), 2);
}

#[test]
fn an_unknown_state_is_never_shown_as_finished_successfully() {
    let mut ui = Ui::open();
    ui.answer_first_history(page(
        vec![summary(1, RunStatus::Unknown, Some("câu"), 5)],
        None,
    ));
    assert_eq!(ui.states(), ["failed:unknown_state"]);
}

#[test]
fn a_replay_that_never_finishes_is_dropped_after_the_watchdog_and_keeps_the_summary_state() {
    let mut ui = Ui::open();
    ui.answer_first_history(page(
        vec![summary(1, RunStatus::Completed, Some("câu"), 9)],
        None,
    ));
    assert!(ui.chat().replaying());
    // Only part of the log arrives.
    ui.replay(1, 1, None);
    ui.settle(12.0);
    assert!(!ui.chat().replaying(), "the watchdog ended the replay");
    assert_eq!(ui.states(), ["Completed"]);
    assert_eq!(ui.texts(), ["đáp 1.0 "]);
}

#[test]
fn a_full_page_of_twenty_finished_runs_costs_one_request_and_three_replays() {
    let mut ui = Ui::open();
    let runs: Vec<_> = (1..=20)
        .rev()
        .map(|n| summary(n, RunStatus::Completed, Some(&format!("câu {n}")), 3))
        .collect();
    ui.answer_first_history(page(runs, Some(handle(1))));
    for n in [20, 19, 18] {
        ui.replay(n, 1, completed());
    }
    ui.tick();
    assert_eq!(ui.chat().runs.len(), 20);
    let stats = ui.stats();
    assert_eq!(
        (stats.history_requests, stats.subscribes, stats.events),
        (1, 3, 9),
        "20 runs on screen for 1 history request, 3 replays and 9 events (not 20 replays)"
    );
    assert!(!ui.chat().replaying());
    eprintln!(
        "T16c-EVIDENCE page20: runs=20 history_requests={} subscribes={} events_applied={}",
        stats.history_requests, stats.subscribes, stats.events
    );
}

// ── Lô 5: the transcript list with runs inserted in front ────────────────────────────────────

impl Ui {
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.rt.frame(FRAME);
        }
    }

    fn scroll_to_top(&mut self) {
        let (x, y) = self.rt.find("message-list").expect("transcript bounds");
        for _ in 0..40 {
            self.rt.wheel(x, y, 2_000.0);
            self.frames(5);
        }
        self.settle(0.3);
    }

    fn row(&self, run_id: usize) -> Option<rune::ElementInfo> {
        self.rt
            .elements()
            .into_iter()
            .find(|el| el.key.as_deref() == Some(&format!("run-{run_id}")) && !el.exiting)
    }

    fn first_visible_run(&self) -> usize {
        // Row keys are `run-{id}`; the visible one with the smallest y is the top row.
        self.rt
            .elements()
            .into_iter()
            .filter(|el| !el.exiting)
            .filter_map(|el| {
                let id = el
                    .key
                    .as_deref()?
                    .strip_prefix("run-")?
                    .parse::<usize>()
                    .ok()?;
                (el.rect[1] >= -1.0).then_some((el.rect[1], id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
            .expect("a visible run row")
    }

    fn older_requests(&self) -> Vec<(String, Option<String>)> {
        self.mock
            .history_requests()
            .into_iter()
            .filter(|(_, before)| before.is_some())
            .collect()
    }
}

/// A long page (tall rows: each run has a long reply) so the list scrolls.
fn tall_page(from: usize, to: usize, next: Option<String>) -> AckResult {
    let runs = (from..=to)
        .rev()
        .map(|n| summary(n, RunStatus::Completed, Some(&format!("câu {n}")), 0))
        .collect();
    page(runs, next)
}

#[test]
fn runs_inserted_in_front_keep_the_rows_on_screen_where_they_are() {
    let mut ui = Ui::open();
    ui.answer_first_history(tall_page(20, 40, Some(handle(20))));
    ui.settle(0.5);
    ui.scroll_to_top();
    let top = ui.first_visible_run();
    let before = ui.row(top).expect("top row").rect;
    // The request goes out because the top row is on screen; the older page arrives.
    let asked = ui.older_requests();
    assert_eq!(asked.len(), 1, "the view asked once: {asked:?}");
    let epoch = ui.chat().rows_epoch;
    ui.mock.ack(&asked[0].0, tall_page(1, 19, None));
    ui.settle(0.5);
    assert!(
        ui.chat().rows_epoch > epoch,
        "the epoch moved with the insert"
    );
    assert_eq!(ui.chat().runs.len(), 40);
    let after = ui.row(top).expect("the same row is still mounted").rect;
    assert!(
        (after[1] - before[1]).abs() < 2.0,
        "the row on screen moved from {before:?} to {after:?}: the list lost its place"
    );
}

#[test]
fn the_top_row_asks_for_older_runs_once_per_load_and_never_without_a_page() {
    let mut ui = Ui::open();
    ui.answer_first_history(tall_page(20, 40, Some(handle(20))));
    ui.settle(0.5);
    ui.scroll_to_top();
    ui.settle(1.0);
    assert_eq!(
        ui.older_requests().len(),
        1,
        "one request while it is still loading"
    );
    // Answered with the last page: nothing more to ask, however long the top stays on screen.
    let rid = ui.older_requests()[0].0.clone();
    ui.mock.ack(&rid, tall_page(1, 19, None));
    ui.settle(1.0);
    ui.scroll_to_top();
    ui.settle(1.0);
    assert_eq!(ui.older_requests().len(), 1, "no page left, no request");
    assert!(!ui.chat().wants_older());
    assert!(!ui.chat().request_older);
}

#[test]
fn a_short_history_keeps_loading_until_the_screen_is_full_then_waits_for_the_user() {
    let mut ui = Ui::open();
    // Two runs leave the screen mostly empty and older pages exist (one run each). The list asks
    // by itself while its first row is on screen; once rows fill the viewport it stops.
    ui.answer_first_history(tall_page(9, 10, Some(handle(9))));
    let mut answered = 0;
    for step in (1..=8).rev() {
        ui.settle(0.5);
        let asked = ui.older_requests();
        if asked.len() <= answered {
            break; // the screen is full: nothing asked for it
        }
        let last = asked.last().expect("asked").clone();
        assert_eq!(
            last.1.as_deref(),
            Some(handle(step + 1).as_str()),
            "cursor walks back one run"
        );
        ui.mock.ack(
            &last.0,
            tall_page(step, step, (step > 1).then(|| handle(step))),
        );
        answered += 1;
    }
    ui.settle(1.0);
    assert!(
        answered >= 1,
        "an almost empty screen loads at least one older page"
    );
    assert!(
        answered < 8,
        "but it stops once the screen is full instead of draining every page"
    );
    assert!(
        ui.chat().wants_older(),
        "older runs remain for when the user scrolls up"
    );
    let quiet = ui.older_requests().len();
    ui.settle(2.0);
    assert_eq!(
        ui.older_requests().len(),
        quiet,
        "no request while the top row is off screen"
    );
    // Scrolling to the top asks again, once.
    ui.scroll_to_top();
    ui.settle(0.5);
    assert_eq!(
        ui.older_requests().len(),
        quiet + 1,
        "the top row on screen asks for the next page"
    );
}

#[test]
fn a_chat_pinned_to_the_bottom_stays_there_when_history_arrives() {
    let mut ui = Ui::open();
    ui.rt.update(|s, _| {
        let chat = s.chat.as_mut().expect("chat");
        chat.draft.replace_text("tin mới".to_owned());
        assert!(chat.submit(true, 1.0));
    });
    ui.settle(0.3);
    assert!(ui.chat().at_bottom);
    ui.answer_first_history(tall_page(1, 30, None));
    ui.settle(0.5);
    assert!(
        ui.chat().at_bottom,
        "history inserted in front must not unpin the bottom"
    );
    assert!(
        ui.chat()
            .runs
            .last()
            .is_some_and(|run| run.prompt.as_deref() == Some("tin mới"))
    );
}

// ── Lô 7: "Nội dung trả lời chưa tải" on finished runs whose reply was not replayed ─────────

const TRANSCRIPT_KEY: &str = "message-list";

impl Ui {
    /// Sidebar-independent id of history run `n` (ids follow insertion, not `n`).
    fn id_of(&self, n: usize) -> usize {
        let wire = handle(n);
        self.chat()
            .runs
            .iter()
            .find(|run| run.wire_id.as_deref() == Some(wire.as_str()))
            .map(|run| run.id)
            .expect("history run listed")
    }

    fn run_of(&self, n: usize) -> &super::state::Run {
        let id = self.id_of(n);
        self.chat()
            .runs
            .iter()
            .find(|run| run.id == id)
            .expect("run")
    }

    fn has(&self, key: &str) -> bool {
        self.rt
            .elements()
            .into_iter()
            .any(|el| el.key.as_deref() == Some(key) && !el.exiting)
    }

    /// Scrolls the transcript a little at a time until `key` is inside it (as a user would
    /// scroll up to an older run), never all the way to the first row.
    fn reveal(&mut self, key: &str) {
        self.frames(20);
        let list = self
            .rt
            .elements()
            .into_iter()
            .find(|el| el.key.as_deref() == Some(TRANSCRIPT_KEY))
            .map(|el| el.rect)
            .expect("transcript");
        let (cx, cy) = (list[0] + list[2] / 2.0, list[1] + list[3] / 2.0);
        for _ in 0..40 {
            match self.rt.find(key) {
                Some((_, y)) if y > list[1] + 20.0 && y < list[1] + list[3] - 20.0 => return,
                Some((_, y)) if y >= list[1] + list[3] - 20.0 => self.rt.wheel(cx, cy, -120.0),
                _ => self.rt.wheel(cx, cy, 120.0),
            }
            self.frames(5);
        }
        panic!("{key} never scrolled into view");
    }

    fn click(&mut self, key: &str) {
        self.reveal(key);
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

    fn subscribes_to(&self, n: usize) -> usize {
        let wire = handle(n);
        self.mock
            .subscribes()
            .iter()
            .filter(|(_, run)| *run == wire)
            .count()
    }

    /// A page of 20 finished runs (no older page); the newest three replay with one delta each.
    /// The list sits at the bottom, so the first row is off screen and nothing loads by itself.
    fn twenty_runs() -> Self {
        let mut ui = Self::open();
        let runs: Vec<_> = (1..=20)
            .rev()
            .map(|n| summary(n, RunStatus::Completed, Some(&format!("câu {n}")), 3))
            .collect();
        ui.answer_first_history(page(runs, None));
        for n in [20, 19, 18] {
            ui.replay(n, 1, completed());
        }
        ui.settle(0.3);
        assert_eq!(ui.stats().subscribes, 3, "only the newest three replay");
        ui
    }
}

#[test]
fn lo7_an_older_run_says_its_reply_is_not_loaded_and_offers_to_load_it() {
    let ui = Ui::twenty_runs();
    for n in [20, 19, 18] {
        assert!(!ui.run_of(n).reply_unloaded(), "run {n} was replayed");
        assert_eq!(ui.run_of(n).text, format!("đáp {n}.0 "));
    }
    for n in 1..=17 {
        assert!(ui.run_of(n).reply_unloaded(), "run {n} waits for its reply");
        assert!(ui.run_of(n).text.is_empty());
    }
    let id = ui.id_of(17);
    assert!(
        ui.has(&format!("run-unloaded-{id}")) && ui.has(&format!("load-reply-{id}")),
        "the newest unloaded run on screen shows the note and the button"
    );
    let replayed = ui.id_of(18);
    assert!(
        !ui.has(&format!("run-unloaded-{replayed}")),
        "a replayed run has no note"
    );
}

#[test]
fn lo7_pressing_load_replays_exactly_that_run_and_the_scroll_batch_skips_it() {
    let mut ui = Ui::twenty_runs();
    // Run 16 is second in the queue (17 is next): the button must load 16 and only 16.
    let id = ui.id_of(16);
    ui.click(&format!("load-reply-{id}"));
    assert_eq!(ui.stats().subscribes, 4, "one subscribe for one press");
    assert_eq!(ui.subscribes_to(16), 1);
    assert_eq!(
        ui.subscribes_to(17),
        0,
        "the head of the queue is left alone"
    );
    assert!(ui.run_of(16).loading_reply());
    ui.frames(5);
    assert!(
        ui.has(&format!("run-loading-{id}")),
        "the row says the reply is on its way"
    );
    assert!(!ui.has(&format!("load-reply-{id}")));

    ui.replay(16, 2, completed());
    ui.settle(0.2);
    assert_eq!(ui.run_of(16).text, "đáp 16.0 đáp 16.1 ");
    assert!(!ui.run_of(16).reply_unloaded() && !ui.run_of(16).loading_reply());
    ui.frames(5);
    assert!(!ui.has(&format!("run-unloaded-{id}")) && !ui.has(&format!("run-loading-{id}")));

    // Scrolling to the top later loads the next batch without 16.
    ui.rt
        .update(|s, _| s.chat.as_mut().expect("chat").request_older = true);
    ui.settle(0.3);
    assert_eq!(ui.stats().subscribes, 7);
    for n in [17, 15, 14] {
        assert_eq!(ui.subscribes_to(n), 1, "batch loads run {n}");
    }
    assert_eq!(ui.subscribes_to(16), 1, "16 is never replayed twice");
}

#[test]
fn lo7_a_load_asked_while_the_link_is_down_goes_out_once_it_is_back() {
    let mut ui = Ui::twenty_runs();
    let id = ui.id_of(17);
    ui.mock.lock().down = true;
    ui.settle(0.2);
    ui.click(&format!("load-reply-{id}"));
    assert_eq!(ui.subscribes_to(17), 0, "nothing goes out while down");
    assert!(
        ui.run_of(17).loading_reply(),
        "the row still answers the press"
    );
    ui.mock.lock().down = false;
    ui.settle(2.0); // backoff, reconnect, Resumed
    assert_eq!(ui.subscribes_to(17), 1, "sent once the link is back");
    ui.settle(0.5);
    assert_eq!(ui.subscribes_to(17), 1, "and only once");
    // The load sent after the reconnect has its watchdog: if it stalls too, the button comes back
    // instead of "Loading content…" forever.
    ui.settle(12.0);
    assert!(
        ui.run_of(17).reply_unloaded(),
        "a stalled load after a reconnect offers the button again"
    );
}

#[test]
fn lo7_a_load_that_stalls_offers_the_button_again() {
    let mut ui = Ui::twenty_runs();
    let id = ui.id_of(17);
    ui.click(&format!("load-reply-{id}"));
    assert_eq!(ui.subscribes_to(17), 1);
    ui.settle(12.0); // no event: the watchdog gives up
    assert!(!ui.chat().replaying());
    assert!(
        ui.run_of(17).reply_unloaded(),
        "no text came: the button is back"
    );
    ui.click(&format!("load-reply-{id}"));
    assert_eq!(ui.subscribes_to(17), 2, "a second press tries again");
}

#[test]
fn lo7_a_live_run_or_a_run_without_events_never_shows_the_note() {
    let mut ui = Ui::open();
    ui.answer_first_history(page(
        vec![
            summary(5, RunStatus::Streaming, Some("running"), 3),
            summary(4, RunStatus::Completed, Some("không có event"), 0),
            summary(3, RunStatus::Unknown, Some("lạ"), 5),
            summary(2, RunStatus::Interrupted, Some("không có event"), 0),
        ],
        None,
    ));
    ui.settle(0.3);
    for n in 2..=5 {
        assert!(!ui.run_of(n).reply_unloaded(), "run {n}");
    }
    // Live (5) goes on with its own status; no events (4, 2): nothing to load. An unknown state
    // with events (3) is among the first replays, so it says it is loading, not "chưa tải".
    for n in [5, 4, 2] {
        assert!(
            !ui.run_of(n).loading_reply(),
            "run {n} is not loading anything"
        );
    }
    assert!(ui.run_of(3).loading_reply());
    assert!(
        !ui.rt
            .elements()
            .into_iter()
            .any(|el| el.key.as_deref().is_some_and(
                |key| key.starts_with("run-unloaded-") || key.starts_with("load-reply-")
            )),
        "no note anywhere"
    );
}

impl Mock {
    /// `since_seq` of every subscribe to `run`, in order.
    fn since_seqs(&self, run: &str) -> Vec<Option<u64>> {
        self.lock()
            .sent
            .iter()
            .filter_map(|command| match command {
                Command::RunSubscribe {
                    run_id, since_seq, ..
                } if run_id == run => Some(*since_seq),
                _ => None,
            })
            .collect()
    }
}

#[test]
fn lo7_events_that_arrive_after_the_watchdog_still_fill_the_reply() {
    let mut ui = Ui::twenty_runs();
    let id = ui.id_of(17);
    ui.click(&format!("load-reply-{id}"));
    let run = handle(17);
    ui.mock
        .event(&run, 1, &json!({"type":"run.started","thread_id":THREAD}));
    ui.tick();
    ui.settle(12.0); // the rest is late: the watchdog gives up
    assert!(!ui.chat().replaying());
    assert!(
        ui.run_of(17).reply_unloaded(),
        "no text yet: the button is back"
    );
    // The daemon was only slow: the log arrives after all. The client has moved its cursor
    // past these events, so the chat must take them now; no later subscription would send them.
    ui.mock
        .event(&run, 2, &json!({"type":"message.delta","text":"đến muộn"}));
    ui.mock.event(&run, 3, &json!({"type":"run.completed"}));
    ui.settle(0.2);
    assert_eq!(ui.run_of(17).text, "đến muộn");
    assert!(!ui.run_of(17).reply_unloaded() && !ui.run_of(17).loading_reply());
    ui.frames(5);
    assert!(!ui.has(&format!("run-unloaded-{id}")) && !ui.has(&format!("load-reply-{id}")));
}

#[test]
fn lo7_pressing_again_after_a_stall_resumes_from_what_already_arrived() {
    let mut ui = Ui::twenty_runs();
    let id = ui.id_of(17);
    let run = handle(17);
    ui.click(&format!("load-reply-{id}"));
    ui.mock
        .event(&run, 1, &json!({"type":"run.started","thread_id":THREAD}));
    ui.tick();
    ui.settle(12.0);
    assert!(ui.run_of(17).reply_unloaded());
    ui.click(&format!("load-reply-{id}"));
    assert_eq!(
        ui.mock.since_seqs(&run),
        [None, Some(1)],
        "the second load asks for what is missing, from the cursor"
    );
    assert!(ui.run_of(17).loading_reply());
    ui.mock.event(
        &run,
        2,
        &json!({"type":"message.delta","text":"phần còn lại"}),
    );
    ui.mock.event(&run, 3, &json!({"type":"run.completed"}));
    ui.settle(0.2);
    assert_eq!(ui.run_of(17).text, "phần còn lại");
    assert!(!ui.run_of(17).reply_unloaded() && !ui.chat().replaying());
}

#[test]
fn lo7_a_late_log_without_text_still_ends_the_note() {
    let mut ui = Ui::twenty_runs();
    let id = ui.id_of(17);
    let run = handle(17);
    ui.click(&format!("load-reply-{id}"));
    ui.mock
        .event(&run, 1, &json!({"type":"run.started","thread_id":THREAD}));
    ui.tick();
    ui.settle(12.0);
    assert!(ui.run_of(17).reply_unloaded());
    // The rest of the log is a tool call and the end: no reply text at all.
    ui.mock.event(
        &run,
        2,
        &json!({"type":"tool.started","tool_call_id":"c-1","name":"read_file"}),
    );
    ui.mock.event(
        &run,
        3,
        &json!({"type":"tool.finished","tool_call_id":"c-1","name":"read_file","ok":true}),
    );
    ui.settle(0.2);
    assert!(ui.run_of(17).text.is_empty());
    assert!(
        !ui.run_of(17).reply_unloaded() && !ui.run_of(17).loading_reply(),
        "the whole log is in: nothing is left to load, even with no text"
    );
}

// ── Lô 12: child-thread cards among the runs ───────────────────────────────────────────────────

/// A child thread of `t-1` made at `01:{minute}:30` (history run `n` is made at `01:{n}:00`).
fn child_card(id: &str, minute: usize) -> ThreadSummary {
    ThreadSummary {
        thread_id: id.to_owned(),
        group_id: "general".to_owned(),
        title: format!("Con {id}"),
        parent_id: Some(THREAD.to_owned()),
        created_at: Some(format!("2026-12-02T01:{minute:02}:30.000Z")),
        last_activity_at: Some(format!("2026-12-02T01:{minute:02}:30.000Z")),
        run_count: Some(0),
        child_count: Some(0),
        last_run_state: None,
    }
}

/// The rows of the thread on screen, as `chat::rows` orders them, as text (`r<n>` for history run
/// `n`, the card ids as they are).
fn rows_text(ui: &Ui) -> Vec<String> {
    let chat = ui.chat();
    let stamps: Vec<super::rows::Stamp> = ui
        .rt
        .state
        .ws
        .children_of(THREAD)
        .map(|children| {
            children
                .ids
                .iter()
                .filter_map(|id| ui.rt.state.ws.card(id))
                .map(|card| super::rows::Stamp {
                    id: card.id.clone(),
                    created_at: card.created_at.clone(),
                })
                .collect()
        })
        .unwrap_or_default();
    super::rows::rows(chat, &stamps)
        .into_iter()
        // Lô 21: the opening event is neither a run nor a card, and the cards that follow one another
        // are one row, listed here one by one.
        .flat_map(|row| match row {
            super::rows::Row::Opening | super::rows::Row::Leader => Vec::new(),
            super::rows::Row::Run(at) => {
                let wire = chat.runs[at].wire_id.clone().unwrap_or_default();
                vec![format!(
                    "r{}",
                    wire.rsplit('-')
                        .next()
                        .unwrap_or("?")
                        .trim_start_matches('0')
                )]
            }
            super::rows::Row::Cards(ids) => ids,
        })
        .collect()
}

fn five_runs(next_before: Option<String>) -> Ui {
    let mut ui = Ui::open();
    let runs: Vec<_> = (10..=14)
        .rev()
        .map(|n| summary(n, RunStatus::Completed, Some(&format!("câu {n}")), 3))
        .collect();
    ui.answer_first_history(page(runs, next_before));
    for n in [14, 13, 12] {
        ui.replay(n, 1, completed());
    }
    ui.settle(0.3);
    ui
}

/// Replies not yet loaded are runs already listed, not older runs: a card older than every run
/// listed shows when no older *page* exists, even with unloaded replies left (it would otherwise
/// hide for as long as the user does not press "Load content").
#[test]
fn lo12_unloaded_replies_do_not_hide_a_card_older_than_the_oldest_run() {
    let mut ui = five_runs(None);
    assert!(
        ui.run_of(10).reply_unloaded(),
        "run 10's reply is not loaded"
    );
    ui.rt
        .update(|s, _| s.ws.add_created(&child_card("c-old", 5)));
    ui.settle(0.2);
    assert!(!ui.chat().runs_may_come_before());
    assert_eq!(rows_text(&ui)[0], "c-old", "{:?}", rows_text(&ui));
    ui.reveal("card-c-old");
}

/// While an older page exists, a card older than the oldest run listed waits: it might belong
/// after a run that has not arrived. When the page comes, every card stands where its time puts it.
#[test]
fn lo12_a_card_older_than_the_oldest_run_waits_for_an_older_page_and_then_takes_its_place() {
    let mut ui = five_runs(Some(handle(10)));
    ui.rt.update(|s, _| {
        s.ws.add_created(&child_card("c-old", 5));
        s.ws.add_created(&child_card("c-mid", 11));
    });
    ui.settle(0.2);
    assert!(ui.chat().runs_may_come_before());
    assert_eq!(
        rows_text(&ui),
        ["r10", "r11", "c-mid", "r12", "r13", "r14"],
        "c-old is held back; c-mid (made at 01:11:30, after run 11) stands after it"
    );
    // The user scrolls to the top: the two unloaded replies load first, then the older page.
    ui.rt
        .update(|s, _| s.chat.as_mut().expect("chat").request_older = true);
    ui.settle(0.3);
    for n in [11, 10] {
        ui.replay(n, 1, completed());
    }
    ui.tick();
    assert!(
        ui.chat().runs_may_come_before(),
        "replaying listed runs does not settle what is older"
    );
    assert_eq!(rows_text(&ui)[0], "r10", "c-old is still held back");
    ui.rt
        .update(|s, _| s.chat.as_mut().expect("chat").request_older = true);
    ui.settle(0.3);
    // The older page arrives (runs 4..=9, no more pages).
    let (rid, before) = ui.mock.history_requests().pop().expect("older page asked");
    assert_eq!(before.as_deref(), Some(handle(10).as_str()));
    let older: Vec<_> = (4..=9)
        .rev()
        .map(|n| summary(n, RunStatus::Completed, Some(&format!("câu {n}")), 0))
        .collect();
    ui.mock.ack(&rid, page(older, None));
    ui.settle(0.3);
    assert!(!ui.chat().runs_may_come_before());
    assert_eq!(
        rows_text(&ui),
        [
            "r4", "r5", "c-old", "r6", "r7", "r8", "r9", "r10", "r11", "c-mid", "r12", "r13", "r14"
        ]
        .map(|row| row.to_owned()),
        "cards by creation time among the runs"
    );
}

/// The same order on screen: a card is between the runs around its time (and a root thread's
/// rows are the only ones with cards: a child thread has none).
#[test]
fn lo12_cards_are_drawn_between_the_runs_they_were_made_between() {
    let mut ui = five_runs(None);
    ui.rt.update(|s, _| {
        s.ws.add_created(&child_card("c-a", 11));
    });
    ui.settle(0.2);
    let id11 = ui.id_of(11);
    let id12 = ui.id_of(12);
    ui.reveal("card-c-a");
    let y = |ui: &Ui, key: &str| {
        ui.rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
            .map(|e| e.rect[1])
    };
    let card = y(&ui, "card-c-a").expect("card");
    let before = y(&ui, &format!("user-bubble-{id11}"));
    let after = y(&ui, &format!("user-bubble-{id12}"));
    if let Some(before) = before {
        assert!(before < card, "run 11 is above the card");
    }
    if let Some(after) = after {
        assert!(card < after, "run 12 is below it");
    }
    assert!(
        before.is_some() || after.is_some(),
        "a neighbour is on screen"
    );
}

/// root → child → back: the transcript of the root is scrolled where the user left it.
#[test]
fn lo12_back_from_a_child_thread_restores_the_transcript_scroll() {
    let mut ui = Ui::twenty_runs();
    ui.rt
        .update(|s, _| s.ws.add_created(&child_card("c-deep", 3)));
    ui.settle(0.2);
    ui.reveal("card-c-deep");
    ui.settle(0.2);
    let scroll = ui.rt.state.ws.thread_scroll(THREAD);
    let before = scroll.get();
    assert!(
        !before.at_bottom(),
        "scrolled up to the old card: {before:?}"
    );
    let y_before = ui
        .rt
        .find("card-c-deep")
        .map(|(_, y)| y)
        .expect("the card is on screen");
    // Open it (a press on the card), then go back.
    let (x, y) = ui.rt.find("card-c-deep").expect("hit point");
    ui.rt.pointer_move(x, y);
    ui.rt.pointer_down(x, y);
    ui.rt.pointer_up(x, y);
    ui.rt.frame(FRAME);
    ui.settle(0.3);
    assert_eq!(
        ui.rt.state.ws.open_thread_id(),
        Some("c-deep"),
        "the child opened"
    );
    ui.rt.update(|s, tx| {
        assert!(crate::workspace::nav::back(s, tx));
    });
    ui.settle(0.5);
    assert_eq!(ui.rt.state.ws.open_thread_id(), Some(THREAD));
    let after = scroll.get();
    assert!(!after.at_bottom(), "not thrown to the newest: {after:?}");
    let y_after = ui
        .rt
        .find("card-c-deep")
        .map(|(_, y)| y)
        .unwrap_or_else(|| panic!("the card is not on screen again; {before:?} -> {after:?}"));
    assert!(
        (y_after - y_before).abs() < 40.0,
        "the card moved from {y_before} to {y_after} ({before:?} -> {after:?})"
    );
}
