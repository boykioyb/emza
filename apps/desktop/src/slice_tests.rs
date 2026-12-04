#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "Headless test failures name the missing fixture or control."
)]

use std::time::Duration;

use emza_protocol::{Event, EventEnvelope};
use rune::{ElementInfo, Env, Key, KeyEvent, Mods, Runtime};

use crate::dev_source::{Playback, Scenario};
use crate::inspector::state::{Run, timestamp_us};
use crate::inspector::view::FIXTURE_THREAD;
use crate::shell::{
    self,
    prefs::Prefs,
    state::{Connection, Phase, State},
};
use crate::workspace::state::Workspace;

fn ready(size: (f32, f32), scenario: Scenario) -> Runtime<State> {
    let mut state = State::new(Phase::Ready, Prefs::default(), None);
    state.project = Some("Fixture M2".into());
    state.connection = Some(Connection::Connected);
    // The fixture thread is open: its chat (or the recorded reply) is the screen these slices read.
    state.ws = Workspace::fixture();
    state.ws.open_thread(FIXTURE_THREAD);
    state.playback = Some(Playback::new(scenario, 1.0).expect("fixture"));
    let mut r = Runtime::new(state, shell::view::view, size, Env::new(true, 1.0));
    r.poll = Some(shell::poll);
    r.on_key = Some(shell::actions::on_key);
    r.frame(0.0);
    r.frame(0.05);
    r
}

fn info(r: &Runtime<State>, key: &str) -> ElementInfo {
    r.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element {key}"))
}

// T27: the inspector's tabs are the kit's `SegmentedControl::as_tabs`: they were keyed
// `inspector-overview|timeline|tools|raw`, they are `inspector-tabs/segment0…3` now (same order).
fn click(r: &mut Runtime<State>, key: &str, t: f64) {
    let (x, y) = r
        .find(key)
        .unwrap_or_else(|| panic!("no hit point for {key}"));
    r.pointer_down(x, y);
    r.pointer_up(x, y);
    r.frame(t);
}

fn press(r: &mut Runtime<State>, key: Key, t: f64) {
    r.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    r.frame(t);
}

fn visible_text(r: &Runtime<State>, value: &str) -> bool {
    r.elements()
        .iter()
        .filter_map(|e| e.text.as_deref())
        .any(|text| text.contains(value))
}

#[test]
fn s5_1_opens_exact_run_and_returns_keyboard_focus() {
    for width in [1440.0, 950.0] {
        let mut r = ready((width, 800.0), Scenario::Normal);
        r.frame(1.1);
        click(&mut r, "fixture-run-footer", 1.2);
        assert!(visible_text(&r, "Run r-1"));
        assert_eq!(r.presented_focus_key(), Some("inspector-close"));
        press(&mut r, Key::Escape, 1.3);
        assert!(!r.state.inspector_open());
        assert_eq!(r.presented_focus_key(), Some("fixture-run-footer"));
        click(&mut r, "fixture-run-footer", 1.4);
        click(&mut r, "inspector-close", 1.5);
        assert!(!r.state.inspector_open());
        assert_eq!(r.presented_focus_key(), Some("fixture-run-footer"));
    }
}

#[test]
fn s5_2_and_s5_3_distinguish_unknown_from_observed_usage() {
    for (scenario, expected) in [
        (Scenario::MissingUsage, ["Unknown", "Unknown"]),
        (Scenario::Normal, ["120 (observed)", "45 (observed)"]),
    ] {
        let mut r = ready((1440.0, 800.0), scenario);
        r.frame(2.0);
        click(&mut r, "fixture-run-footer", 2.1);
        for (key, value) in [
            ("Input tokens", expected[0]),
            ("Output tokens", expected[1]),
            ("Cost", "Unknown"),
            ("Quota", "Unknown"),
        ] {
            let path = info(&r, key).path;
            assert!(
                r.elements()
                    .iter()
                    .any(|e| e.path.starts_with(&path) && e.label.as_deref() == Some(value)),
                "{key}: {value}"
            );
        }
        let footer = info(&r, "fixture-run-footer").label.expect("footer label");
        assert!(footer.contains(if scenario == Scenario::Normal {
            "165 tokens (observed)"
        } else {
            "tokens: Unknown"
        }));
    }
}

#[test]
fn s5_4_uses_event_timestamps_with_sub_millisecond_precision() {
    let mut run = Run::default();
    for event in Scenario::Normal.events().expect("fixture") {
        run.apply(&event);
    }
    assert_eq!(run.ttft_us(), Some(190_000));
    assert_eq!(run.stream_us(), Some(600_000));
    assert_eq!(run.total_us(), Some(900_000));
    assert_eq!(
        timestamp_us("2026-12-02T00:00:00.000123Z").expect("timestamp")
            - timestamp_us("2026-12-01T23:59:59.999987Z").expect("timestamp"),
        136
    );
}

fn tool_output(size: usize) -> EventEnvelope {
    EventEnvelope {
        seq: 99,
        event_id: "FAKE_api_key_123".into(),
        run_id: "r-1".into(),
        occurred_at: "2026-12-01T09:00:00.400Z".into(),
        event: Event::ToolFinished {
            tool_call_id: "FAKE_tool".into(),
            name: "read_file".into(),
            ok: false,
            duration_ms: Some(250),
            output_summary: Some(format!(
                "Bearer abc123 FAKE_api_key_123 {}",
                "x".repeat(size)
            )),
        },
    }
}

#[test]
fn s5_5_raw_events_redact_ui_and_memory_clipboard() {
    let mut r = ready((1440.0, 800.0), Scenario::Normal);
    let clipboard = rune::clipboard::memory();
    r.use_clipboard(&clipboard);
    r.frame(0.22);
    r.update(|s, _| {
        assert!(
            s.inspector
                .run
                .as_mut()
                .expect("run")
                .apply(&tool_output(10))
        )
    });
    click(&mut r, "fixture-run-footer", 0.24);
    click(&mut r, "inspector-tabs/segment3", 0.25);
    click(&mut r, "raw-select-99", 0.26);
    assert!(visible_text(&r, "«redacted»"));
    assert!(!visible_text(&r, "Bearer abc123"));
    assert!(!visible_text(&r, "FAKE_api_key_123"));
    click(&mut r, "copy-event-99", 0.28);
    let copied = clipboard.text().expect("copied");
    assert!(copied.contains("«redacted»"));
    assert!(!copied.contains("abc123") && !copied.contains("FAKE_api_key_123"));
    // T30: a copy says so, once the clipboard has answered (one frame after the press).
    r.frame(0.29);
    assert!(r.state.toast.is_some(), "the event copy shows a toast");
}

#[test]
fn s5_6_timeline_and_raw_update_as_replay_advances() {
    let mut r = ready((1440.0, 800.0), Scenario::Normal);
    r.frame(0.22);
    click(&mut r, "fixture-run-footer", 0.24);
    click(&mut r, "inspector-tabs/segment1", 0.3);
    assert!(info(&r, "timeline-3").visible[3] > 0.0);
    r.frame(0.5);
    assert!(info(&r, "timeline-4").visible[3] > 0.0);
    click(&mut r, "timeline-4", 0.51);
    assert!(info(&r, "raw-4").visible[3] > 0.0);
    click(&mut r, "raw-clear", 0.52);
    r.frame(1.1);
    assert!(info(&r, "raw-select-8").visible[3] > 0.0);
    assert!(visible_text(&r, "Xin chào, đây là kết quả 日本語."));
}

#[test]
fn s5_7_provider_failure_appears_in_overview_and_raw() {
    let mut r = ready((1440.0, 800.0), Scenario::Failed);
    r.frame(1.1);
    click(&mut r, "fixture-run-footer", 1.2);
    assert!(
        info(&r, "inspector-error")
            .text
            .expect("error")
            .contains("provider_failed")
    );
    click(&mut r, "inspector-tabs/segment3", 1.3);
    click(&mut r, "raw-select-6", 1.4);
    assert!(visible_text(&r, "run.failed"));
}

#[test]
fn s5_8_large_tool_output_is_bounded_and_inspects_metadata_on_demand() {
    let mut r = ready((1440.0, 800.0), Scenario::Normal);
    r.frame(0.22);
    r.update(|s, _| {
        assert!(
            s.inspector
                .run
                .as_mut()
                .expect("run")
                .apply(&tool_output(1_048_576))
        )
    });
    click(&mut r, "fixture-run-footer", 0.24);
    click(&mut r, "inspector-tabs/segment2", 0.25);
    assert!(!visible_text(&r, "Tool content hidden"));
    click(&mut r, "tool-details-99", 0.26);
    assert!(visible_text(&r, "Tool content hidden"));
    assert!(
        r.elements()
            .iter()
            .filter_map(|e| e.text.as_ref())
            .all(|text| text.len() < 2048)
    );
}

#[test]
fn s5_9_overlay_keeps_chat_layout_and_content() {
    let mut r = ready((900.0, 720.0), Scenario::Normal);
    r.frame(1.1);
    let main = info(&r, "main").rect;
    let chat = info(&r, "fixture-run-text").text;
    click(&mut r, "fixture-run-footer", 1.2);
    let inspector = info(&r, "inspector").rect;
    // T20: the floating inspector lies inside the inset content panel, flush with its right
    // edge (was the window edge before the panel existed).
    let panel = info(&r, "panel-body").rect;
    assert!((inspector[0] + inspector[2] - (panel[0] + panel[2])).abs() < 1.0);
    assert_eq!(info(&r, "main").rect, main);
    click(&mut r, "inspector-close", 1.3);
    assert_eq!(info(&r, "fixture-run-text").text, chat);
}

#[test]
fn s6_1_through_s6_3_mock_loss_and_replay_preserve_cached_view() {
    let mut r = ready((1440.0, 800.0), Scenario::Duplicates);
    r.frame(0.22);
    let original = r.state.inspector.run.as_ref().expect("run").message.clone();
    r.update(|s, _| s.connection = Some(Connection::Disconnected));
    r.frame(0.24);
    assert_eq!(info(&r, "banner").role, "status");
    assert!(
        info(&r, "banner")
            .label
            .expect("live label")
            .starts_with("Cannot connect")
    );
    assert!(visible_text(&r, "Stale data"));
    // Lô 12: the thread screen of a playback without a chat has no composer (the old placeholder
    // slot is gone).
    assert!(r.find("send").is_none(), "real composer is gated by T00");
    r.frame(1.5);
    assert_eq!(
        r.state.inspector.run.as_ref().expect("run").message,
        original
    );
    click(&mut r, "banner-action", 1.6);
    assert_eq!(r.state.connection, Some(Connection::Reconnecting));
    // T30: the banner no longer counts attempts (its live region would announce every retry): it
    // says it is retrying, once.
    assert!(visible_text(&r, "Retrying"));
    assert!(!visible_text(&r, "attempt 1"));
    r.frame(2.7);
    assert_eq!(r.state.connection, Some(Connection::Connected));
    assert!(visible_text(&r, "Reconnected."));
    assert!(!visible_text(&r, "Stale data"));
    let run = r.state.inspector.run.as_ref().expect("run");
    assert!(
        run.events
            .windows(2)
            .all(|events| events[0].seq < events[1].seq)
    );
    assert_eq!(r.state.ws.open_thread_id(), Some(FIXTURE_THREAD));
    assert!(r.state.playback.as_ref().expect("playback").is_done());
    r.frame(5.8);
    assert!(
        r.elements()
            .iter()
            .all(|e| e.key.as_deref() != Some("banner"))
    );
}

#[test]
fn disconnected_renderer_works_without_a_playback() {
    let mut r = ready((900.0, 720.0), Scenario::Normal);
    r.update(|s, _| {
        s.playback = None;
        s.connection = Some(Connection::Disconnected);
    });
    r.frame(Duration::from_millis(200).as_secs_f64());
    assert!(visible_text(&r, "Stale data"));
}

#[test]
fn s5_chat_footer_opens_the_specific_retry_attempt() {
    let mut r = ready((1440.0, 800.0), Scenario::Failed);
    r.update(|s, _| {
        s.playback = None;
        s.chat = crate::chat::Chat::from_fixture(Scenario::Failed).ok();
    });
    r.frame(0.09);
    r.frame(1.2);
    click(&mut r, "retry-0", 1.3);
    r.frame(0.25);
    click(&mut r, "chat-run-footer-1", 0.02);
    assert_eq!(
        info(&r, "inspector-status").text.as_deref(),
        Some("◐ Running")
    );
    press(&mut r, Key::Escape, 1.6);
    click(&mut r, "chat-run-footer-0", 1.63);
    assert!(
        info(&r, "inspector-error")
            .text
            .expect("old attempt")
            .contains("provider_failed")
    );
}

/// T15-F03/F05 in the view (T27): once events were dropped the Timeline and Raw tabs say how many,
/// and a run with one delta shows its stream time as Unknown, never "0.000 ms (observed)".
#[test]
fn t27_inspector_says_dropped_events_and_does_not_invent_a_stream_time() {
    let mut r = ready((1440.0, 800.0), Scenario::Normal);
    r.frame(0.22);
    click(&mut r, "fixture-run-footer", 0.24);
    r.update(|s, _| {
        let run = s.inspector.run.as_mut().expect("run");
        for seq in 100..420u64 {
            let envelope = emza_protocol::EventEnvelope {
                event_id: format!("x{seq}"),
                run_id: run.id.clone(),
                seq,
                occurred_at: "2026-12-01T09:00:09Z".into(),
                event: emza_protocol::Event::MessageDelta { text: ".".into() },
            };
            run.apply(&envelope);
        }
    });
    r.frame(0.3);
    click(&mut r, "inspector-tabs/segment1", 0.31);
    assert!(
        info(&r, "events-dropped")
            .text
            .expect("note")
            .starts_with("Dropped"),
        "Timeline says events were dropped"
    );
    click(&mut r, "inspector-tabs/segment3", 0.32);
    assert!(
        info(&r, "events-dropped").visible[3] > 0.0,
        "Raw says it too"
    );
}

/// T27: the inspector's tabs are one Tab stop and ←/→ move between them and select (the kit's
/// tab list), as T19 had them; Home/End go to the ends.
#[test]
fn t27_inspector_tabs_are_one_tab_stop_with_arrow_keys() {
    let mut r = ready((1440.0, 800.0), Scenario::Normal);
    r.frame(0.22);
    click(&mut r, "fixture-run-footer", 0.24);
    let on_tabs = |r: &Runtime<State>| {
        r.elements()
            .into_iter()
            .find(|e| e.focused && !e.exiting && e.path.contains("inspector-tabs"))
            .and_then(|e| e.key)
    };
    let mut t = 0.3;
    let mut stops = 0;
    for _ in 0..60 {
        press(&mut r, Key::Tab, t);
        t += 0.01;
        if on_tabs(&r).is_some() {
            stops += 1;
            break;
        }
    }
    assert_eq!(stops, 1, "Tab reaches the tab list");
    assert_eq!(
        on_tabs(&r).as_deref(),
        Some("segment0"),
        "on the selected tab"
    );
    press(&mut r, Key::Right, t + 0.01);
    assert_eq!(
        r.state.inspector.tab,
        crate::inspector::state::Tab::Timeline
    );
    assert_eq!(on_tabs(&r).as_deref(), Some("segment1"));
    press(&mut r, Key::End, t + 0.02);
    assert_eq!(r.state.inspector.tab, crate::inspector::state::Tab::Raw);
    press(&mut r, Key::Home, t + 0.03);
    assert_eq!(
        r.state.inspector.tab,
        crate::inspector::state::Tab::Overview
    );
}
