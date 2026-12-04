//! M2-T16c against a REAL `emza-server` + mock provider over the real UDS, driving the desktop's
//! own `Live` source, composer and views headlessly (no window). Ignored by default because it
//! needs a running daemon: `scripts/dev-desktop.sh --check` starts one per scenario and runs this
//! with `EMZA_T16C_SOCKET=<socket>` and `EMZA_T16C_SCENARIO=usage|no_usage|slow` (slow: Stop).

use std::path::PathBuf;
use std::time::{Duration, Instant};

use emza_design_system::components::Reported;
use rune::{Env, Ime, Key, KeyEvent, Mods, Runtime};

use super::live::Live;
use super::state::RunState;
use crate::shell::{
    prefs::Prefs,
    state::{Connection, Phase, State},
    view::view,
};

const FRAME: f64 = 1.0 / 60.0;
const LIMIT: Duration = Duration::from_secs(30);

struct Real {
    rt: Runtime<State>,
    t0: Instant,
}

impl Real {
    fn connect() -> Self {
        let path = std::env::var_os("EMZA_T16C_SOCKET")
            .map(PathBuf::from)
            .expect("EMZA_T16C_SOCKET must name the socket of a running emza-server");
        let mut state = State::new(Phase::Loading, Prefs::default(), None);
        state.live = Some(Live::connect(&path));
        let mut rt = Runtime::new(state, view, (1100.0, 720.0), Env::new(false, 1.0));
        rt.frame(0.0);
        Self {
            rt,
            t0: Instant::now(),
        }
    }

    fn tick(&mut self) {
        let clock = self.t0.elapsed().as_secs_f64();
        self.rt.update(|s, tx| {
            crate::shell::poll(s, clock, tx);
        });
        self.rt.frame(FRAME);
        std::thread::sleep(Duration::from_millis(10));
    }

    fn until(&mut self, what: &str, done: impl Fn(&State) -> bool) {
        let start = Instant::now();
        while !done(&self.rt.state) {
            assert!(
                start.elapsed() < LIMIT,
                "timed out waiting for {what}: phase={:?} connection={:?} runs={:?}",
                self.rt.state.phase,
                self.rt.state.connection,
                self.rt.state.chat.as_ref().map(|chat| chat
                    .runs
                    .iter()
                    .map(|run| &run.state)
                    .collect::<Vec<_>>()),
            );
            self.tick();
        }
    }

    fn focus(&mut self) {
        for _ in 0..10 {
            self.rt.frame(FRAME);
        }
        self.rt
            .update(|_, tx| tx.focus(super::composer::INPUT, true));
        self.rt.frame(FRAME);
    }

    fn type_text(&mut self, value: &str) {
        self.rt.ime(Ime::Commit(value.to_owned()));
        self.rt.frame(FRAME);
    }

    fn enter(&mut self) {
        self.rt.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        self.rt.frame(FRAME);
    }

    fn runs(&self) -> usize {
        self.rt
            .state
            .chat
            .as_ref()
            .map_or(0, |chat| chat.runs.len())
    }

    fn draft(&self) -> String {
        self.rt
            .state
            .chat
            .as_ref()
            .map(|chat| chat.draft.text.clone())
            .unwrap_or_default()
    }

    fn texts(&self) -> Vec<String> {
        self.rt
            .elements()
            .into_iter()
            .filter(|el| !el.exiting)
            .filter_map(|el| el.text.or(el.label))
            .collect()
    }

    fn run_state(&self, index: usize) -> RunState {
        let chat = self.rt.state.chat.as_ref().expect("chat");
        match &chat.runs[index].state {
            RunState::Interrupted => RunState::Interrupted,
            RunState::Completed => RunState::Completed,
            other => panic!("run {index} not settled as expected: {other:?}"),
        }
    }

    /// Waits for the Dừng button (it appears once the daemon reports interrupt support), clicks it.
    fn stop_when_offered(&mut self) {
        let start = Instant::now();
        while !self.has_key("stop-run") {
            assert!(start.elapsed() < LIMIT, "Dừng never offered");
            self.tick();
        }
        for _ in 0..20 {
            self.rt.frame(FRAME);
        }
        let (x, y) = self.rt.find("stop-run").expect("stop-run hit point");
        self.rt.pointer_move(x, y);
        self.rt.pointer_down(x, y);
        self.rt.pointer_up(x, y);
        self.rt.frame(FRAME);
    }

    /// A press on the element keyed `key` (after a few frames so it is laid out).
    fn click(&mut self, key: &str) {
        for _ in 0..20 {
            self.rt.frame(FRAME);
        }
        // On a busy machine the element may take longer than 20 frames to be there (a dialog
        // closing, a list that was just answered): wait for it, the way `until` waits for state.
        let start = Instant::now();
        let (x, y) = loop {
            if let Some(point) = self.rt.find(key) {
                break point;
            }
            assert!(start.elapsed() < LIMIT, "no hit point for {key}");
            self.tick();
        };
        self.rt.pointer_move(x, y);
        self.rt.pointer_down(x, y);
        self.rt.pointer_up(x, y);
        self.rt.frame(FRAME);
    }

    /// Lists the projects again, the way "Retry" does, and waits for the daemon's answer: the
    /// rows are marked first, so the answer is told by the marks being gone (a daemon that says
    /// nothing times out in `until`).
    fn relist_projects(&mut self) {
        const MARK: &str = "(chờ nạp lại)";
        self.rt.update(|s, _| {
            for row in &mut s.ws.projects {
                row.title = MARK.to_owned();
                row.last_activity_at.clear();
            }
            s.outbox.push(crate::shell::state::Command::RetryConnection);
        });
        self.until("project.list again", |s| {
            !s.ws.projects.is_empty() && s.ws.projects.iter().all(|row| row.title != MARK)
        });
    }

    /// Bootstraps (`group.list`), makes the first group of an empty daemon through the empty pane's "Create group" and
    /// waits for its feed (`thread.list` kind `roots`).
    fn boot(&mut self) {
        self.until("bootstrap (group.list)", |s| {
            s.phase == Phase::Ready && s.connection == Some(Connection::Connected)
        });
        if self.rt.state.ws.groups.is_empty() {
            self.click("empty-new-group");
            self.type_text("Chung");
            self.enter();
            self.until("group.create", |s| s.ws.open_group_id().is_some());
        }
        self.until("the feed of the group (thread.list roots)", |s| {
            s.ws.open_group_id()
                .and_then(|group| s.ws.feed(group))
                .is_some_and(|feed| feed.load == crate::workspace::state::Load::Loaded)
        });
    }

    /// Opens the card of the thread at `index` of the feed (oldest first) and waits for its chat.
    fn open_card(&mut self, index: usize) {
        self.until("a card in the feed", |s| {
            s.ws.open_group_id()
                .and_then(|group| s.ws.feed(group))
                .is_some_and(|feed| feed.cards.len() > index)
        });
        let id = {
            let group = self
                .rt
                .state
                .ws
                .open_group_id()
                .expect("a group")
                .to_owned();
            self.rt.state.ws.feed(&group).expect("feed").cards[index].clone()
        };
        self.click(&crate::workspace::card::key(&id));
        self.until("the thread screen", |s| s.ws.open_thread_id().is_some());
        self.until("the chat of the thread", |s| s.chat.is_some());
    }

    fn has_key(&self, key: &str) -> bool {
        self.rt
            .elements()
            .iter()
            .any(|el| el.key.as_deref() == Some(key) && !el.exiting)
    }
}

/// Closes the UI and opens a new one against the same daemon (T16c): every question, every
/// run's true final state and its reply text must come back from `thread.history` + replay.
fn reopen_and_check(old: Real, prompts: &[&str], state: RunState, scenario: &str) {
    let ids: Vec<_> = old
        .rt
        .state
        .chat
        .as_ref()
        .expect("chat")
        .runs
        .iter()
        .map(|run| run.wire_id.clone())
        .collect();
    let texts: Vec<_> = old
        .rt
        .state
        .chat
        .as_ref()
        .expect("chat")
        .runs
        .iter()
        .map(|run| run.text.clone())
        .collect();
    drop(old); // the first UI is closed
    let mut app = Real::connect();
    app.boot();
    app.open_card(0);
    // The child thread comes back from `thread.list` kind `children`, and its card is drawn.
    let parent = app
        .rt
        .state
        .ws
        .open_thread_id()
        .expect("a thread")
        .to_owned();
    app.until("the child threads of the reopened thread", |s| {
        s.ws.children_of(&parent)
            .is_some_and(|c| c.ids.len() == 1 && c.load == crate::workspace::state::Load::Loaded)
    });
    let child = app.rt.state.ws.children_of(&parent).expect("children").ids[0].clone();
    assert_eq!(
        app.rt.state.ws.card(&child).map(|c| c.title.as_str()),
        Some("Việc con (T16c)")
    );
    app.until("the card of the child in the transcript", |s| {
        s.chat
            .as_ref()
            .is_some_and(|chat| chat.runs.len() == prompts.len())
    });
    app.tick();
    assert!(
        app.has_key(&crate::workspace::card::key(&child)),
        "the child's card is among the messages after reopening"
    );
    app.until("history of the closed UI", |s| {
        s.chat.as_ref().is_some_and(|chat| {
            chat.runs.len() == prompts.len() && chat.runs.iter().all(|run| run.state.terminal())
        })
    });
    // Replay fills the reply text; wait until it matches what the first UI had streamed.
    app.until("replayed reply text", |s| {
        s.chat.as_ref().is_some_and(|chat| {
            chat.runs
                .iter()
                .zip(&texts)
                .all(|(run, text)| &run.text == text)
        })
    });
    let chat = app.rt.state.chat.as_ref().expect("chat");
    for (i, run) in chat.runs.iter().enumerate() {
        assert_eq!(run.prompt.as_deref(), Some(prompts[i]), "question {i}");
        assert_eq!(run.state, state, "final state of run {i} ({scenario})");
        assert_eq!(run.wire_id, ids[i], "same daemon run {i}");
    }
    let stats = app.rt.state.live.as_ref().expect("live").stats();
    eprintln!(
        "T16C-REOPEN {scenario}: runs={} history_requests={} subscribes={} events_applied={}",
        chat.runs.len(),
        stats.history_requests,
        stats.subscribes,
        stats.events
    );
    assert_eq!(stats.history_requests, 1);
}

/// What another client does over the same socket: a child thread under `parent` (the UI makes none).
fn make_child_with_another_client(group: &str, parent: &str, title: &str) {
    let path = std::env::var_os("EMZA_T16C_SOCKET")
        .map(PathBuf::from)
        .expect("EMZA_T16C_SOCKET");
    let transport = emza_client::uds::UdsTransport::connect(&path).expect("a second connection");
    let mut client = emza_client::Client::new(transport);
    let rid = client
        .create_thread_in(group, Some(parent), title)
        .expect("sent");
    let start = Instant::now();
    while start.elapsed() < LIMIT {
        client.poll(0);
        for reply in client.take_replies() {
            match reply {
                emza_protocol::Reply::Ack { request_id, result } if request_id == rid => {
                    let card = result.thread.expect("the new thread");
                    assert_eq!(card.parent_id.as_deref(), Some(parent));
                    assert_eq!(card.group_id, group, "in the parent's group");
                    return;
                }
                emza_protocol::Reply::Error { request_id, error }
                    if request_id.as_deref() == Some(&rid) =>
                {
                    panic!("the daemon refused the child: {error:?}")
                }
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the daemon never answered the child thread");
}

fn last_terminal(s: &State) -> bool {
    s.chat
        .as_ref()
        .and_then(|chat| chat.runs.last())
        .is_some_and(|run| run.state.terminal())
}

#[test]
#[ignore = "needs a running emza-server: scripts/dev-desktop.sh --check"]
fn t16c_real_daemon_round_trip_through_the_composer() {
    let scenario = std::env::var("EMZA_T16C_SCENARIO").unwrap_or_else(|_| "usage".to_owned());
    let mut app = Real::connect();
    app.boot();
    assert!(
        app.has_key("feed-composer"),
        "the feed's composer is mounted"
    );
    assert!(
        app.texts().iter().any(|t| t == "Emza"),
        "the project name is shown (Lô 13: it was the daemon's name, \"Runtime cục bộ\")"
    );

    // Lô 14.2: the daemon has projects (contract 11). The switcher shows its default one; a new
    // project opens empty and has groups of its own; the default one still has its own.
    {
        use crate::workspace::projects::{NEW, TRIGGER, item_key};
        assert!(
            app.rt.state.ws.has_projects(),
            "the daemon lists its default project"
        );
        let default = app
            .rt
            .state
            .ws
            .project
            .clone()
            .expect("a project on screen");
        let kept = app.rt.state.ws.groups.len();
        assert!(kept >= 1, "the default project has the group boot made");
        app.click(TRIGGER);
        app.click(NEW);
        app.type_text("Project hai (T34)");
        app.enter();
        app.until("project.create (the new project opens)", |s| {
            s.ws.project.as_deref() != Some(default.as_str()) && s.ws.dialog.is_none()
        });
        app.until("the new project's groups are listed (none)", |s| {
            s.ws.groups_load == crate::workspace::state::Load::Loaded && s.ws.groups.is_empty()
        });
        assert!(
            app.rt.state.ws.projects.len() >= 2,
            "the default project and the new one"
        );
        app.click("empty-new-group");
        app.type_text("Nhóm của dự án hai");
        app.enter();
        app.until("group.create in the new project", |s| {
            s.ws.groups.len() == 1 && s.ws.open_group_id().is_some()
        });
        // "Rename project" against the real daemon, which serves `project.rename`: it must succeed
        // (a refusal here is a bug; the refusal path is tested over the mock), the new name shows
        // everywhere the project's name shows, the daemon kept it, and a rename is not activity.
        {
            use crate::workspace::projects::RENAME;
            let id = app
                .rt
                .state
                .ws
                .project
                .clone()
                .expect("a project on screen");
            let activity = |app: &Real| {
                app.rt
                    .state
                    .ws
                    .projects
                    .iter()
                    .find(|row| row.id == id)
                    .map(|row| row.last_activity_at.clone())
                    .expect("the project is listed")
            };
            let title = |app: &Real| {
                app.rt
                    .state
                    .ws
                    .project_title()
                    .map(str::to_owned)
                    .expect("a title")
            };
            // What the daemon says about the project before the rename (the group made above has
            // moved its activity, which the row made by `project.create` does not know).
            app.relist_projects();
            let before = activity(&app);
            assert!(
                !before.is_empty(),
                "the daemon says when the project was last active"
            );
            let new_name = "Project hai đã đổi tên";
            app.click(TRIGGER);
            app.click(RENAME);
            app.type_text(new_name);
            app.enter();
            app.until("project.rename (answered or refused)", |s| {
                s.ws.dialog.is_none() || s.ws.create_error.is_some()
            });
            assert_eq!(
                app.rt.state.ws.create_error, None,
                "the daemon serves project.rename: no refusal"
            );
            for _ in 0..10 {
                app.rt.frame(FRAME);
            }
            assert_eq!(title(&app), new_name, "the switcher's row");
            let button = app
                .rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(TRIGGER) && !e.exiting)
                .and_then(|e| e.label);
            assert_eq!(
                button.as_deref(),
                Some(format!("Project {new_name}").as_str()),
                "the button"
            );
            let crumb = app
                .rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("thread-header") && !e.exiting)
                .and_then(|e| e.label);
            assert!(
                crumb
                    .as_deref()
                    .is_some_and(|label| label.starts_with(&format!("{new_name} › "))),
                "the breadcrumb: {crumb:?}"
            );
            app.click(TRIGGER);
            assert!(
                app.texts().iter().any(|text| text == new_name),
                "the menu lists it under its new name"
            );
            app.rt.key(KeyEvent {
                key: Key::Escape,
                mods: Mods::default(),
            });
            app.rt.frame(FRAME);
            // The daemon kept it, and a rename is not activity.
            app.relist_projects();
            assert_eq!(title(&app), new_name, "the daemon kept the new name");
            assert_eq!(activity(&app), before, "a rename is not activity");
        }
        // Back to the default project: its groups, not the new project's.
        app.click(TRIGGER);
        app.click(&item_key(&default));
        app.until("the default project's groups are back", |s| {
            s.ws.project.as_deref() == Some(default.as_str())
                && s.ws.groups.len() == kept
                && s.ws.open_group_id().is_some()
        });
        assert!(
            app.rt
                .state
                .ws
                .groups
                .iter()
                .all(|group| group.title != "Nhóm của dự án hai"),
            "a group of another project is not in this sidebar"
        );
    }

    // First message, from the composer of the feed (Lô 12): `thread.create` titled by it, then
    // `run.start` with the whole message over the UDS, the daemon acks with a run id; the card
    // that appears opens the chat.
    let first = "xin chào (T16c)";
    app.rt
        .update(|_, tx| tx.focus(crate::workspace::feed::COMPOSER, true));
    app.rt.frame(FRAME);
    app.type_text(first);
    app.enter();
    app.open_card(0);
    app.until("the first run is in the chat", |s| {
        s.chat.as_ref().is_some_and(|chat| chat.runs.len() == 1)
    });
    assert_eq!(
        app.rt
            .state
            .ws
            .open_thread_id()
            .and_then(|id| app.rt.state.ws.card(id))
            .map(|card| card.title.as_str()),
        Some(first),
        "the thread is titled by the message"
    );
    assert!(app.has_key("composer-input"), "composer mounted");
    // A child thread under this one, made by ANOTHER client over the same socket (ADR-0027: the UI
    // makes no child thread, but any client can: `parent_id` stays on the wire). The reopened UI
    // below must list it from `thread.list` kind `children` and draw its link in the timeline.
    let parent = app
        .rt
        .state
        .ws
        .open_thread_id()
        .expect("a thread")
        .to_owned();
    let group = app
        .rt
        .state
        .ws
        .card(&parent)
        .map(|card| card.group_id.clone())
        .expect("the parent's card");
    make_child_with_another_client(&group, &parent, "Việc con (T16c)");
    app.focus();
    assert_eq!(app.runs(), 1, "the message started one run");
    assert_eq!(app.draft(), "", "nothing left in the thread's draft");

    // While that run is in flight, Enter keeps the new text and starts nothing. `slow` makes the
    // in-flight window certain; the fast scenarios check it only if the run is still going.
    app.type_text("tiếp");
    let busy = app.rt.state.chat.as_ref().is_some_and(|chat| chat.busy());
    assert!(
        busy || scenario != "slow",
        "slow run must still be in flight"
    );
    if busy {
        app.enter();
        assert_eq!(app.runs(), 1, "send locked while the run is busy");
        assert_eq!(app.draft(), "tiếp", "typing kept while locked");
        // Lô 12: the run was started a moment earlier from the feed, so by now the daemon has told
        // it can be stopped and Enter asks "Stop and send"; Esc cancels the question (T13: nothing
        // stops, the draft stays) and the test goes on to press Dừng itself.
        if app.has_key("stop-send-dialog") {
            app.rt.key(KeyEvent {
                key: Key::Escape,
                mods: Mods::default(),
            });
            app.rt.frame(FRAME);
            assert!(!app.has_key("stop-send-dialog"), "Esc closes the question");
            assert_eq!(app.draft(), "tiếp", "and keeps the draft");
        }
    }

    if scenario == "slow" {
        // Stop -> run.interrupt over the UDS; only the daemon's run.interrupted unlocks.
        app.stop_when_offered();
        app.until("first run interrupted", last_terminal);
        assert_eq!(app.run_state(0), RunState::Interrupted);
        assert_eq!(app.draft(), "tiếp", "draft survives the stop");
        app.enter();
        assert_eq!(app.runs(), 2, "send unlocked after the stop");
        app.stop_when_offered();
        app.until("second run interrupted", last_terminal);
        assert_eq!(app.run_state(1), RunState::Interrupted);
        reopen_and_check(app, &[first, "tiếp"], RunState::Interrupted, &scenario);
        return;
    }

    app.until("first run terminal", last_terminal);
    {
        let chat = app.rt.state.chat.as_ref().expect("chat");
        let run = &chat.runs[0];
        assert_eq!(run.state, RunState::Completed, "mock {scenario} completes");
        assert!(run.wire_id.is_some(), "run bound to the daemon run id");
        assert_eq!(run.prompt.as_deref(), Some(first));
        assert!(!run.text.is_empty(), "assistant text streamed back");
        match (scenario.as_str(), &run.tokens) {
            ("no_usage", Reported::Unknown { .. }) => {}
            ("no_usage", other) => panic!("no usage reported, tokens must be Unknown: {other:?}"),
            (_, Reported::Observed(_) | Reported::Estimated(_)) => {}
            (_, other) => panic!("mock {scenario} reports usage, got {other:?}"),
        }
    }
    app.tick();
    assert!(app.has_key("bot-bubble-0"), "assistant bubble rendered");
    assert!(
        // Lô 15: the context is one dim line, "Context: unknown" (it was a `Badge` "Context: Unknown").
        app.texts().iter().any(|t| t == "Context: unknown"),
        "context usage shows Unknown (never 0 or a guess)"
    );

    // Composer unlocked: the kept draft (or a new one) is sent as a second run.
    if app.draft().is_empty() {
        app.type_text("tiếp");
    }
    app.enter();
    assert_eq!(app.runs(), 2, "send unlocked after the run ended");
    app.until("second run terminal", last_terminal);
    let chat = app.rt.state.chat.as_ref().expect("chat");
    assert_eq!(chat.runs[1].state, RunState::Completed);
    assert_ne!(
        chat.runs[0].wire_id, chat.runs[1].wire_id,
        "two daemon runs"
    );
    reopen_and_check(app, &[first, "tiếp"], RunState::Completed, &scenario);
}

/// What the mock provider reports about a file it was given: it reads every byte through the host
/// and hashes it, so this line is the proof that the daemon stored the file's bytes and the
/// provider read them back, whole.
fn received_line(name: &str, bytes: &[u8]) -> String {
    format!(
        "- {name}: {} byte, sha256 {}",
        bytes.len(),
        &emza_protocol::sha256_hex(bytes)[..8]
    )
}

/// Lô 18 against the REAL daemon, with the mock provider reading what it is given: a file dropped and
/// an image pasted into the feed's composer start a thread with them; a file chosen with the dialog
/// goes with a second message in the thread. Every file is checked on the provider's side (name,
/// size, the first eight hex digits of the sha256 of the bytes it read), the chips are under the
/// messages, and a reopened UI finds them again from `thread.history`.
#[test]
#[ignore = "needs a running emza-server: scripts/dev-desktop.sh --check"]
fn t18_real_daemon_takes_a_file_and_a_pasted_image() {
    let mut app = Real::connect();
    app.boot();
    // `attachment.limits` was asked when the link came up and the daemon answered it.
    app.until("attachment.limits answered", |s| {
        s.attach.limits().is_some()
    });

    // The files: one chosen like a person's, one pasted (a screenshot has no path).
    let dir = crate::attach::tests::Dir::new();
    // A few MiB: past one window of chunks and the client's shared budget, so the refill after acks
    // and the budget run through the real socket while the pasted image goes up beside it.
    let report: Vec<u8> = (0..3_145_851u32)
        .map(|i| b'a' + u8::try_from(i % 26).unwrap_or(0))
        .collect();
    let path = dir.file("báo-cáo.txt", &report);
    let mut image = b"\x89PNG\r\n\x1a\n".to_vec();
    image.extend_from_slice(&[0, 0, 0, 13]);
    image.extend_from_slice(b"IHDR");
    image.extend_from_slice(&[
        0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1f, 0x15, 0xc4, 0x89,
    ]);

    // The feed's composer: a drop, then a paste.
    app.rt
        .update(|_, tx| tx.focus(crate::workspace::feed::COMPOSER, true));
    app.rt.frame(FRAME);
    let at = app.rt.find("feed").expect("the feed");
    app.rt.drop_files(vec![path], Some(at));
    app.rt.paste_content(
        rune::ClipboardContent::new("")
            .with_image(rune::ClipboardImage::from_png(image.clone()).expect("a png")),
    );
    app.rt.frame(FRAME);
    let group = app.rt.state.ws.open_group_id().expect("a group").to_owned();
    let stored = |s: &State, group: &str, n: usize| {
        s.ws.feed(group)
            .is_some_and(|feed| feed.attach.ids().len() == n && feed.attach.len() == n)
    };
    app.until("both files stored on the daemon", |s| stored(s, &group, 2));
    let chips = app
        .rt
        .state
        .ws
        .feed(&group)
        .expect("feed")
        .attach
        .chips(None);
    let pasted_name = chips[1].1.name.clone();
    assert_eq!(chips[0].1.name, "báo-cáo.txt");
    assert!(pasted_name.starts_with("Ảnh dán ") && pasted_name.ends_with(".png"));
    // Lô 18.1: this provider never said it reads files, so the composer says it once under the cards
    // (the card itself is only its name and its size).
    app.rt.frame(FRAME);
    assert!(
        app.rt
            .elements()
            .iter()
            .filter(|e| e.key.as_deref() == Some(crate::attach::ui::PROVIDER_NOTE))
            .map(|e| e.label.as_deref())
            .eq([Some(crate::i18n::t(crate::attach::PROVIDER_MAYBE))]),
        "this provider never said it reads files"
    );
    assert_eq!(
        chips[0].1.aria_label(),
        format!("báo-cáo.txt, {}", chips[0].1.size)
    );
    app.type_text("đọc hai tệp này");
    app.enter();
    app.until("the thread is made and its first run settles", |s| {
        s.ws.feed(&group)
            .is_some_and(|feed| feed.attach.is_empty() && !feed.cards.is_empty())
    });
    app.open_card(0);
    app.until("the first reply", |s| {
        s.chat.as_ref().is_some_and(|chat| {
            chat.runs.len() == 1 && chat.runs[0].state.terminal() && !chat.runs[0].text.is_empty()
        })
    });
    let text = app.rt.state.chat.as_ref().expect("chat").runs[0]
        .text
        .clone();
    assert!(text.contains("Đã nhận 2 tệp:"), "{text}");
    assert!(
        text.contains(&received_line("báo-cáo.txt", &report)),
        "{text}"
    );
    assert!(
        text.contains(&received_line(&pasted_name, &image)),
        "{text}"
    );
    assert!(
        !text.contains("KHÔNG khớp"),
        "the provider read the bytes sent: {text}"
    );
    app.tick();
    for i in 0..2 {
        assert!(
            app.has_key(&format!("user-file-0-{i}")),
            "chip {i} stands under the message"
        );
    }

    // Second message, in the thread: a file chosen with the dialog.
    let second: Vec<u8> = b"du lieu thu hai\n".repeat(50);
    let second_path = dir.file("hai.csv", &second);
    app.click("composer-attach");
    assert!(
        app.rt.file_dialog().is_some(),
        "the paperclip opens the dialog"
    );
    app.rt
        .resolve_file_dialog_files(Some(vec![second_path]))
        .expect("a dialog is open");
    app.rt.frame(FRAME);
    app.until("the second file stored", |s| {
        s.chat
            .as_ref()
            .is_some_and(|chat| chat.attach.ids().len() == 1 && chat.attach.len() == 1)
    });
    app.rt
        .update(|_, tx| tx.focus(super::composer::INPUT, true));
    app.rt.frame(FRAME);
    app.type_text("còn tệp này");
    app.enter();
    app.until("the second reply", |s| {
        s.chat.as_ref().is_some_and(|chat| {
            chat.runs.len() == 2 && chat.runs[1].state.terminal() && !chat.runs[1].text.is_empty()
        })
    });
    let text = app.rt.state.chat.as_ref().expect("chat").runs[1]
        .text
        .clone();
    assert!(text.contains("Đã nhận 1 tệp:"), "{text}");
    assert!(text.contains(&received_line("hai.csv", &second)), "{text}");

    // A new UI against the same daemon: the files of both messages come back from the history.
    drop(app);
    let mut app = Real::connect();
    app.boot();
    app.open_card(0);
    app.until("both runs from history, with their files", |s| {
        s.chat.as_ref().is_some_and(|chat| {
            chat.runs.len() == 2 && chat.runs[0].files.len() == 2 && chat.runs[1].files.len() == 1
        })
    });
    let chat = app.rt.state.chat.as_ref().expect("chat");
    assert_eq!(chat.runs[0].files[0].name, "báo-cáo.txt");
    assert_eq!(chat.runs[0].files[0].size, report.len() as u64);
    assert_eq!(chat.runs[1].files[0].name, "hai.csv");
    assert!(
        chat.runs.iter().all(|run| !run.can_retry()),
        "a file of the history cannot be uploaded again"
    );
}
