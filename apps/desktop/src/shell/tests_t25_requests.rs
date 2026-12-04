//! T25: holding ↓ in the sidebar must not make the desktop talk to the daemon. Lô 12: the sidebar
//! lists groups, and ↓ over a group row moves the focus without opening the group (a group opens on
//! a click, Enter or Space), so nothing is asked.
//!
//! The desktop runs live (`State::live`) over a counting transport that answers `group.list` with
//! several groups and the root list of the first one with one thread, so the app is ready exactly
//! as it is against the real daemon. Once ready, the number of frames the transport has been given
//! is noted and ↓ is pressed (as holding the key repeats it). Nothing may be sent.

use std::sync::{Arc, Mutex};

use emza_client::{Transport, TransportError};
use emza_protocol::{
    AckResult, Command as Wire, EventEnvelope, GroupSummary, Reply, ThreadCommand, ThreadListKind,
    ThreadSummary,
};
use rune::{Env, Key, KeyEvent, Mods, Runtime};

use super::prefs::Prefs;
use super::state::{Phase, State};
use super::view::view;

const FRAME: f64 = 1.0 / 60.0;

/// What the app asked the daemon, in order (`Debug` of each frame).
type Log = Arc<Mutex<Vec<String>>>;

struct Counting {
    log: Log,
    replies: Vec<Reply>,
}

impl Transport for Counting {
    fn send(&mut self, cmd: Wire) -> Result<(), TransportError> {
        self.log.lock().expect("log").push(format!("{cmd:?}"));
        Ok(())
    }

    fn try_recv(&mut self) -> Result<Option<EventEnvelope>, TransportError> {
        Ok(None)
    }

    fn reconnect(&mut self) -> Result<(), TransportError> {
        Ok(())
    }

    fn send_thread(&mut self, cmd: ThreadCommand) -> Result<(), TransportError> {
        self.log.lock().expect("log").push(format!("{cmd:?}"));
        match cmd {
            // A daemon that predates projects: it refuses, and the groups are listed as before.
            ThreadCommand::ProjectList { request_id, .. } => self.replies.push(Reply::Error {
                request_id: Some(request_id),
                error: emza_protocol::ErrorBody {
                    code: "unsupported".into(),
                    message: "no".into(),
                    retryable: false,
                },
            }),
            ThreadCommand::GroupList { request_id, .. } => self.replies.push(Reply::Ack {
                request_id,
                result: AckResult {
                    groups: Some(
                        ["g-1", "g-2", "g-3", "g-4"]
                            .map(|id| GroupSummary {
                                group_id: id.into(),
                                title: format!("Group {id}"),
                                created_at: "2026-11-01T08:00:00Z".into(),
                                last_activity_at: "2026-12-01T08:00:00Z".into(),
                                thread_count: 1,
                                latest_thread_title: None,
                            })
                            .to_vec(),
                    ),
                    ..AckResult::default()
                },
            }),
            ThreadCommand::List { request_id, .. } => self.replies.push(Reply::Ack {
                request_id,
                result: AckResult {
                    threads: Some(vec![ThreadSummary {
                        thread_id: "t-1".into(),
                        group_id: "g-1".into(),
                        title: "Trò chuyện".into(),
                        created_at: Some("2026-12-01T08:00:00Z".into()),
                        last_activity_at: Some("2026-12-01T08:00:00Z".into()),
                        run_count: Some(0),
                        child_count: Some(0),
                        ..ThreadSummary::default()
                    }]),
                    list_kind: Some(ThreadListKind::Roots),
                    ..AckResult::default()
                },
            }),
            _ => {}
        }
        Ok(())
    }

    fn take_replies(&mut self) -> Vec<Reply> {
        std::mem::take(&mut self.replies)
    }
}

fn press(r: &mut Runtime<State>, key: Key) {
    r.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    r.frame(FRAME);
}

/// `r.frame` runs `poll`, so the live source is driven by it.
fn run_frames(r: &mut Runtime<State>, frames: usize) {
    for _ in 0..frames {
        r.frame(FRAME);
    }
}

#[test]
fn t25_holding_down_in_the_sidebar_sends_nothing_to_the_daemon() {
    let log: Log = Arc::default();
    let mut s = State::new(Phase::Loading, Prefs::default(), None);
    s.live = Some(super::super::chat::live::Live::new(Counting {
        log: log.clone(),
        replies: Vec::new(),
    }));
    let mut r = Runtime::new(s, view, (1440.0, 900.0), Env::new(true, 1.0));
    r.on_key = Some(super::actions::on_key);
    r.poll = Some(super::poll);
    r.frame(0.0);
    run_frames(&mut r, 120);
    assert_eq!(r.state.phase, Phase::Ready, "bootstrapped over the mock");
    let after_bootstrap = log.lock().expect("log").clone();
    assert_eq!(
        after_bootstrap.len(),
        4,
        "attachment.limits (Lô 18), project.list, group.list, then the roots of the first group: {after_bootstrap:?}"
    );
    assert!(
        after_bootstrap[0].starts_with("AttachmentLimits {")
            && after_bootstrap[1].starts_with("ProjectList {")
            && after_bootstrap[2].starts_with("GroupList {"),
        "the probe, project.list, then group.list: {after_bootstrap:?}"
    );
    assert!(
        after_bootstrap[3].starts_with("List {")
            && after_bootstrap[3].contains("group_id: Some(\"g-1\")")
            && after_bootstrap[3].contains("Roots"),
        "then the first page of the root threads of the first group: {after_bootstrap:?}"
    );
    assert_eq!(r.state.ws.open_group_id(), Some("g-1"));

    // Focus on the open group's row, so ↓ has somewhere to go.
    r.update(|_, tx| tx.focus("group-g-1", true));
    run_frames(&mut r, 10);
    let before = log.lock().expect("log").len();

    // Holding ↓ repeats the key: 30 presses.
    for _ in 0..30 {
        press(&mut r, Key::Down);
    }
    run_frames(&mut r, 30);

    let sent = log.lock().expect("log").clone();
    assert_eq!(
        sent.len(),
        before,
        "30 × ↓ sent requests to the daemon: {:?}",
        &sent[before..]
    );
    assert_eq!(
        r.state.ws.open_group_id(),
        Some("g-1"),
        "walking over the rows opens nothing"
    );
    assert!(
        r.presented_focus_key()
            .is_some_and(|key| key.starts_with("group-g-") && key != "group-g-1"),
        "the focus did move down the list (the keys reached it): {:?}",
        r.presented_focus_key()
    );
}
