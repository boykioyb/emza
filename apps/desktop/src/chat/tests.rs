use std::time::{Duration, Instant};

use emza_design_system::components::Reported;
use emza_protocol::{Event, UsageSource};
use rune::{ElementInfo, Env, Runtime};

use crate::dev_source::Scenario;
use crate::shell::{
    prefs::Prefs,
    state::{Phase, State},
    view::view,
};

use super::state::{Chat, Run, RunState};

const FRAME: f64 = 1.0 / 60.0;

fn runtime(scenario: Scenario, speed: f64, size: (f32, f32)) -> Runtime<State> {
    runtime_in(scenario, speed, size, false)
}

fn runtime_in(scenario: Scenario, speed: f64, size: (f32, f32), dark: bool) -> Runtime<State> {
    let mut state = State::new(Phase::Ready, Prefs::default(), None);
    // The fixture thread is the screen (breadcrumb "Thiết kế shell › Dựng khung cho workspace").
    state.ws = crate::workspace::state::Workspace::fixture();
    state.ws.open_thread(crate::inspector::view::FIXTURE_THREAD);
    state.chat = Some(Chat::new(scenario, speed).expect("valid fixture"));
    let mut rt = Runtime::new(state, view, size, Env::new(dark, 1.0));
    rt.frame(0.0);
    rt
}

fn chat(rt: &Runtime<State>) -> &Chat {
    rt.state.chat.as_ref().expect("mounted chat")
}

fn tick(rt: &mut Runtime<State>, clock: f64) {
    rt.update(|state, tx| {
        super::poll(state, clock, tx);
    });
    rt.frame(FRAME);
}

fn advance(rt: &mut Runtime<State>, millis: u64) {
    rt.update(|s, _| {
        s.chat
            .as_mut()
            .expect("mounted chat")
            .advance(Duration::from_millis(millis));
    });
    rt.frame(FRAME);
}

fn element(rt: &Runtime<State>, key: &str) -> Option<ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|el| el.key.as_deref() == Some(key) && !el.exiting)
}

/// The text the element shows. T26: a reply is the kit's `Markdown`, whose text sits in blocks
/// inside the keyed root, so an element without text of its own reads as its descendants' texts
/// in order (it was one text element; the same assertions hold on what the user sees).
fn visible_text(rt: &Runtime<State>, key: &str) -> String {
    let Some(root) = element(rt, key) else {
        return String::new();
    };
    if let Some(text) = root.text {
        return text;
    }
    let prefix = format!("{}/", root.path);
    rt.elements()
        .into_iter()
        .filter(|el| !el.exiting && el.path.starts_with(&prefix))
        .filter_map(|el| el.text)
        .collect()
}

fn click(rt: &mut Runtime<State>, key: &str) {
    for _ in 0..30 {
        rt.frame(FRAME);
    }
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("no hit point for {key}"));
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(FRAME);
}

#[test]
fn all_seven_protocol_fixtures_project_into_headless_chat() {
    use Scenario::*;
    for scenario in Scenario::ALL {
        let mut rt = runtime(scenario, 1.0, (1100.0, 720.0));
        advance(&mut rt, 220);
        assert_eq!(
            element(&rt, "stop-run").is_some(),
            scenario != NoInterruptSupport
        );
        assert!(
            visible_text(&rt, "run-text-0").ends_with('▍'),
            "{scenario:?}"
        );
        advance(&mut rt, 1_000);

        let expected = match scenario {
            Normal => "Xin chào, đây là kết quả 日本語.",
            MissingUsage => "Không có số usage.",
            Failed => "Đang xử lý…",
            Interrupted => "Câu trả lời dài, bị dừng giữa chừng",
            NoInterruptSupport => "Provider này không dừng được.",
            Duplicates => "AB",
            Unknown => "Vẫn chạy tiếp.",
        };
        assert_eq!(visible_text(&rt, "run-text-0"), expected, "{scenario:?}");
        let status = match scenario {
            Failed => "Lỗi",
            Interrupted => "Đã dừng",
            _ => "Hoàn tất",
        };
        // T20: a finished reply no longer draws "Hoàn tất" over its text (the footer says it
        // ended); the status element keeps the word as its accessible name, so assistive tech
        // still gets it. Stopped and failed runs keep the visible word.
        let run_status = element(&rt, "run-status-0").expect("run status");
        assert_eq!(run_status.label.as_deref(), Some(status), "{scenario:?}");
        if status == "Hoàn tất" {
            assert!(run_status.text.is_none(), "{scenario:?}");
        } else {
            assert_eq!(visible_text(&rt, "run-status-0"), status, "{scenario:?}");
        }
        let usage = if scenario == Normal {
            "165 token (đo được)"
        } else {
            "token: Unknown"
        };
        assert!(
            rt.elements()
                .into_iter()
                .any(|el| el.text.is_some_and(|s| s.contains(usage))),
            "{scenario:?}"
        );
    }
}

#[test]
fn s3_1_user_and_starting_show_at_first_frame_then_first_delta() {
    let mut rt = runtime(Scenario::Normal, 1.0, (1100.0, 720.0));
    assert!(element(&rt, "user-bubble-0").is_some());
    assert_eq!(visible_text(&rt, "run-status-0"), "Đang khởi động…");
    advance(&mut rt, 199);
    assert!(element(&rt, "run-text-0").is_none());
    advance(&mut rt, 200);
    // T26: the kit's Markdown trims the paragraph's trailing space; the caret follows the last
    // character on the line after a layout gap (it was one text run "Xin chào, ▍").
    assert_eq!(visible_text(&rt, "run-text-0"), "Xin chào,▍");
    advance(&mut rt, 400);
    assert_eq!(visible_text(&rt, "run-status-0"), "Đang chạy công cụ");
    advance(&mut rt, 650);
    assert_eq!(visible_text(&rt, "run-status-0"), "Đang trả lời");
}

#[test]
fn s3_2_and_s3_3_streaming_growth_keeps_scroll_and_jump_resumes_follow() {
    let mut rt = runtime(Scenario::Normal, 1.0, (580.0, 350.0));
    advance(&mut rt, 200);
    let chunk: String = "Lời chào 日本語 ".chars().cycle().take(250).collect();
    let mut samples = Vec::new();
    for _ in 0..20 {
        let start = Instant::now();
        append(&mut rt, &chunk);
        samples.push(start.elapsed());
    }
    samples.sort_unstable();
    eprintln!(
        "20 headless update+frame samples: p95={:?}, max={:?}",
        samples[18], samples[19]
    );
    assert_eq!(chat(&rt).runs[0].text.chars().count(), 5_010);
    assert!(chat(&rt).at_bottom);

    let (x, y) = rt.find("message-list").expect("transcript bounds");
    rt.wheel(x, y, 180.0);
    for _ in 0..60 {
        rt.frame(FRAME);
    }
    assert!(!chat(&rt).at_bottom, "scroll up should unpin");
    let old = element(&rt, "run-text-0").expect("stream body").scrolled[1];
    append(&mut rt, &chunk);
    assert_eq!(
        element(&rt, "run-text-0").expect("stream body").scrolled[1],
        old
    );
    assert!(element(&rt, "jump-latest").is_some());
    click(&mut rt, "jump-latest");
    rt.frame(FRAME);
    assert!(chat(&rt).at_bottom);
    assert!(element(&rt, "jump-latest").is_none());
}

fn append(rt: &mut Runtime<State>, chunk: &str) {
    rt.update(|state, _| {
        state.chat.as_mut().expect("chat").runs[0]
            .apply(Event::MessageDelta { text: chunk.into() });
    });
    rt.frame(FRAME);
}

#[test]
fn s3_4_stop_shows_pending_and_ack_freezes_partial() {
    let mut rt = runtime(Scenario::Interrupted, 1.0, (1100.0, 720.0));
    advance(&mut rt, 220);
    click(&mut rt, "stop-run");
    assert_eq!(visible_text(&rt, "run-status-0"), "Đang dừng…");
    assert!(element(&rt, "stop-pending").is_some());
    let partial = chat(&rt).runs[0].text.clone();
    advance(&mut rt, 600);
    assert_eq!(visible_text(&rt, "run-status-0"), "Đã dừng");
    append(&mut rt, "late delta");
    assert_eq!(visible_text(&rt, "run-text-0"), partial);
}

#[test]
fn s3_5_unconfirmed_stop_stays_unconfirmed_until_fixture_ack() {
    let mut rt = runtime(Scenario::Interrupted, 0.05, (1100.0, 720.0));
    tick(&mut rt, 0.0);
    tick(&mut rt, 4.0);
    rt.update(|state, _| state.chat.as_mut().expect("chat").stop(4.0, false));
    tick(&mut rt, 8.999);
    assert_eq!(visible_text(&rt, "run-status-0"), "Đang dừng…");
    tick(&mut rt, 9.0);
    assert_eq!(visible_text(&rt, "run-status-0"), "Dừng chưa xác nhận");
    assert!(element(&rt, "retry-stop").is_some());
    tick(&mut rt, 12.001);
    assert_eq!(visible_text(&rt, "run-status-0"), "Đã dừng");
}

#[test]
fn s3_6_retry_keeps_error_and_starts_a_separate_row() {
    let mut rt = runtime(Scenario::Failed, 1.0, (1100.0, 720.0));
    advance(&mut rt, 1000);
    let old_error = element(&rt, "run-error-0").expect("provider error");
    assert!(
        old_error
            .label
            .expect("accessible error")
            .contains("provider_failed")
    );
    click(&mut rt, "retry-0");
    assert_eq!(chat(&rt).runs.len(), 2);
    assert_eq!(visible_text(&rt, "run-status-0"), "Lỗi");
    assert_eq!(visible_text(&rt, "run-status-1"), "Đang khởi động…");
    advance(&mut rt, 220);
    assert_eq!(visible_text(&rt, "run-text-1"), "Đang xử lý…▍");
}

#[test]
fn s3_9_code_copies_and_wide_table_scrolls_inside_reply() {
    let mut rt = runtime(Scenario::Normal, 1.0, (500.0, 720.0));
    advance(&mut rt, 200);
    append(
        &mut rt,
        "\n\n```rs\nlet x = 1;\n```\n\n| Cột thứ nhất khá dài | 日本語のとても長い見出し | Cột thứ ba cũng dài | Cột thứ tư rất dài luôn | Cột thứ năm |\n| --- | --- | --- | --- | --- |\n| a | b | c | d | e |",
    );
    advance(&mut rt, 1000);
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    // T26: the headers are longer than the old fixed 144 px cells made them (the kit sizes columns
    // to their content, so the short ones fit a 500 px shell and nothing scrolled).
    // The kit's `Markdown` numbers fenced blocks only, so the first code block is
    // `copy-code-0-0` (it was the second block of the reply, `copy-code-0-1`); its table is the
    // kit's `b2` (role table) inside the reply (it was `table-0-2`).
    click(&mut rt, "copy-code-0-0");
    assert_eq!(
        clipboard.text().as_deref().map(String::as_str),
        Some("let x = 1;")
    );
    // T30: a copy says so, once the clipboard has answered (one frame after the press).
    rt.frame(0.02);
    assert_eq!(
        rt.state.toast.as_ref().map(|t| t.text.as_str()),
        Some("Đã sao chép")
    );
    let table = element(&rt, "b2").expect("table");
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.role == "table" && e.path.starts_with(&table.path)),
        "a table inside the scroll block"
    );
    assert!(
        table.rect[0] + table.rect[2] <= 500.5,
        "table spills past shell: {table:?}"
    );
    let (x, y) = rt.find("b2").expect("table hit point");
    rt.wheel_xy(x, y, -160.0, 0.0);
    for _ in 0..45 {
        rt.frame(FRAME);
    }
    assert!(
        rt.elements()
            .iter()
            .any(|el| el.text.as_deref() == Some("Cột thứ nhất khá dài") && el.scrolled[0] > 0.0)
    );
}

#[test]
fn s3_9b_table_cells_break_long_words_inside_the_fixed_width() {
    let mut rt = runtime(Scenario::Normal, 1.0, (800.0, 720.0));
    advance(&mut rt, 200);
    let cell = "x".repeat(200);
    append(
        &mut rt,
        &format!("\n\n| A | B |\n| --- | --- |\n| {cell} | ok |\n\nSau bảng."),
    );
    advance(&mut rt, 1_000);
    let text = rt
        .elements()
        .into_iter()
        .find(|el| el.text.as_deref() == Some(cell.as_str()))
        .expect("table cell text");
    // T26: with S3-9's "wide tables scroll sideways inside the block" (kit `scroll_wide`) the cell
    // keeps the 200-character word whole instead of breaking it inside a 144 px cell. What T16c-F01
    // protects is that it never runs out of the window: it sits in the table's own horizontal
    // scroll block, and what shows stays inside the window.
    let block = element(&rt, "b1").expect("table block");
    assert!(
        block.scroll_axes[0],
        "the table scrolls sideways: {block:?}"
    );
    assert!(
        text.visible[0] + text.visible[2] <= 800.5,
        "cell stays inside the 800 px window: {text:?}"
    );
}

#[test]
fn late_usage_cannot_downgrade_observed_tokens() {
    let mut run = Run::new(0);
    run.apply(Event::Usage {
        input: Some(10),
        output: Some(5),
        source: UsageSource::Provider,
    });
    run.apply(Event::Usage {
        input: Some(99),
        output: Some(99),
        source: UsageSource::Estimate,
    });
    assert_eq!(run.tokens, Reported::Observed("15".to_string()));
    run.apply(Event::Usage {
        input: Some(1),
        output: Some(1),
        source: UsageSource::Provider,
    });
    assert_eq!(run.tokens, Reported::Observed("2".to_string()));
}

#[test]
fn s3_10_two_thousand_messages_mount_only_a_window_of_rows() {
    let mut rt = runtime(Scenario::Normal, 1.0, (800.0, 560.0));
    rt.update(|state, _| {
        let chat = state.chat.as_mut().expect("chat");
        chat.runs.extend((1..1999).map(|id| {
            let mut run = Run::new(id);
            run.apply(Event::MessageDelta {
                text: format!("Mẫu {id}"),
            });
            run.apply(Event::RunCompleted);
            run
        }));
    });
    rt.frame(FRAME);
    rt.frame(FRAME);
    assert_eq!(chat(&rt).runs.len() + 1, 2000);
    assert!(
        rt.elements()
            .iter()
            .filter(|el| el
                .key
                .as_ref()
                .is_some_and(|k| k.starts_with("bot-bubble-")))
            .count()
            < 100
    );
    assert!(element(&rt, "bot-bubble-1998").is_some());
}

#[test]
fn s3_11_and_s3_12_stream_and_status_have_accessible_text_and_no_reasoning_ui() {
    let mut rt = runtime(Scenario::Unknown, 1.0, (1100.0, 720.0));
    advance(&mut rt, 220);
    // T26: the reply is the kit's Markdown: its text is exposed as text blocks inside the keyed
    // root (no label on the root); the stream's caret is hidden from screen readers.
    assert_eq!(visible_text(&rt, "run-text-0"), "Vẫn chạy tiếp.▍");
    let caret = element(&rt, "stream-caret-0").expect("caret");
    assert_eq!(caret.text.as_deref(), Some("▍"));
    assert_eq!(
        element(&rt, "run-status-0")
            .and_then(|el| el.label)
            .as_deref(),
        Some("Đang trả lời")
    );
    assert!(!rt.elements().into_iter().any(|el| {
        el.text
            .is_some_and(|s| s.contains("Thinking") || s.contains("future_thing"))
    }));
    assert_eq!(chat(&rt).runs[0].state, RunState::Streaming);
}

/// Point 4 of the T16c rework: Design's `Breadcrumb` (with `Avatar`) heads the chat and its
/// `StatusBar` closes the window. A fixture preview says it is mock data; with no link state the
/// footer says `Unknown` ("Chưa rõ") rather than connected.
#[test]
fn t16c_fixture_chat_has_breadcrumb_header_and_unknown_status_bar() {
    // No project yet: the fixture preview shows (`slice_playback::show_chat`); same fallback
    // name as the sidebar header. Lô 12: the breadcrumb is "Group › Thread".
    let rt = runtime(Scenario::Normal, 1.0, (1100.0, 720.0));
    let header = element(&rt, "thread-header").expect("breadcrumb header");
    assert_eq!(header.role, "heading");
    assert_eq!(
        header.label.as_deref(),
        Some("Emza › Thiết kế shell › Dựng khung cho workspace")
    );
    assert!(
        rt.elements()
            .iter()
            .any(|el| el.text.as_deref() == Some(crate::i18n::t(super::view::FIXTURE_NOTE))),
        "fixture preview is labelled as mock data"
    );
    let bar = element(&rt, "status-bar").expect("status bar");
    assert_eq!(bar.role, "status");
    assert_eq!(bar.label.as_deref(), Some("Chưa rõ"));
    // The footer sits under the composer, inside the window.
    let composer = element(&rt, "composer-input").expect("composer");
    assert!(bar.target[1] >= composer.target[1] + composer.target[3]);
    assert!(
        bar.target[1] + bar.target[3] <= 720.0 + 0.5,
        "{:?}",
        bar.target
    );
}

/// T19 item 8: hover actions under a reply. Copy puts the reply text on the clipboard, Inspect
/// opens the run in the inspector, Retry exists only for a run that may be retried and keeps
/// the row visible; for a finished run the row shows only on hover/focus.
#[test]
fn t19_bot_hover_actions_copy_inspect_and_retry_only_when_failed() {
    let board = rune::clipboard::memory();
    let mut rt = runtime(Scenario::Normal, 1.0, (1100.0, 720.0));
    rt.use_clipboard(&board);
    advance(&mut rt, 10_000);
    assert!(chat(&rt).runs[0].state.terminal());
    assert!(
        element(&rt, "retry-0").is_none(),
        "no retry for a finished run"
    );
    let row = element(&rt, "bot-actions-0").expect("actions row");
    assert_eq!(row.role, "toolbar");
    assert!(row.opacity < 0.01, "hidden until hover: {}", row.opacity);
    for (key, name) in [
        ("copy-0", "Sao chép"),
        ("inspect-0", "Xem run trong Inspector"),
    ] {
        let e = element(&rt, key).expect(key);
        assert_eq!(e.label.as_deref(), Some(name));
        assert!(e.text.is_none(), "{key} is an icon button");
    }
    let (x, y) = rt.find("bot-bubble-0").expect("bubble");
    rt.pointer_move(x, y);
    for _ in 0..30 {
        rt.frame(FRAME);
    }
    assert!(
        element(&rt, "bot-actions-0").expect("row").opacity > 0.99,
        "shown on hover"
    );
    click(&mut rt, "copy-0");
    let copied = board.text().expect("copied text");
    assert_eq!(copied.as_str(), chat(&rt).runs[0].text);
    // T30: a copy says so, once the clipboard has answered (one frame after the press).
    rt.frame(0.02);
    assert!(rt.state.toast.is_some(), "the reply copy shows a toast");
    click(&mut rt, "inspect-0");
    assert!(rt.state.inspector_open());

    let mut rt = runtime(Scenario::Failed, 1.0, (1100.0, 720.0));
    advance(&mut rt, 1000);
    let retry = element(&rt, "retry-0").expect("retry for a failed run");
    assert_eq!(retry.label.as_deref(), Some("Thử lại"));
    for _ in 0..30 {
        rt.frame(FRAME);
    }
    let row = element(&rt, "bot-actions-0").expect("row");
    assert!(
        row.opacity > 0.99,
        "retry keeps it visible: {}",
        row.opacity
    );
}

/// T14-F02: a reply's text is capped (it was unbounded: 64 MiB in the QA case). The cut is on a
/// character boundary, later deltas are dropped, the run still moves on, and the bubble says so.
#[test]
fn t14_f02_reply_text_is_capped_and_says_so() {
    use super::state::MAX_REPLY_BYTES;
    let mut run = Run::new(0);
    // 4 MiB of deltas that end in the middle of a 3-byte character at the cap.
    let chunk = "あ".repeat(10_000);
    for _ in 0..140 {
        run.apply(Event::MessageDelta {
            text: chunk.clone(),
        });
    }
    assert!(run.text.len() <= MAX_REPLY_BYTES, "{}", run.text.len());
    assert!(
        MAX_REPLY_BYTES - run.text.len() < 3,
        "keeps everything up to the last whole character"
    );
    assert!(run.truncated);
    assert!(
        run.text.chars().all(|c| c == 'あ'),
        "valid UTF-8, nothing mangled"
    );
    let kept = run.text.len();
    run.apply(Event::MessageDelta {
        text: "late".into(),
    });
    assert_eq!(run.text.len(), kept, "nothing after the cap is kept");
    assert!(run.apply(Event::RunCompleted), "the run still ends");
    assert_eq!(run.state, RunState::Completed);
    // The bubble says the reply was cut.
    let mut rt = runtime(Scenario::Normal, 1.0, (1100.0, 720.0));
    advance(&mut rt, 220);
    rt.update(|state, _| {
        let run = &mut state.chat.as_mut().expect("chat").runs[0];
        for _ in 0..60 {
            run.apply(Event::MessageDelta {
                text: "x".repeat(10_000),
            });
        }
    });
    rt.frame(FRAME);
    assert!(element(&rt, "run-truncated-0").is_some(), "cut note shown");
    let mut rt = runtime(Scenario::Normal, 1.0, (1100.0, 720.0));
    advance(&mut rt, 220);
    assert!(
        element(&rt, "run-truncated-0").is_none(),
        "not shown for a short reply"
    );
}

/// T14-F03: a run bound to a daemon run takes only that run's envelopes.
#[test]
fn t14_f03_a_bound_run_ignores_another_runs_events() {
    use emza_protocol::EventEnvelope;
    let envelope = |run: &str, seq: u64, event: Event| EventEnvelope {
        event_id: format!("{run}-{seq}"),
        run_id: run.to_owned(),
        seq,
        occurred_at: "2026-12-01T09:00:00Z".to_owned(),
        event,
    };
    let mut run = Run::new(0);
    run.wire_id = Some("r-1".into());
    assert!(run.apply_envelope(
        envelope(
            "r-1",
            1,
            Event::MessageDelta {
                text: "một".into()
            }
        ),
        Duration::default
    ));
    assert!(!run.apply_envelope(
        envelope("r-2", 1, Event::MessageDelta { text: "hai".into() }),
        Duration::default
    ));
    assert!(!run.apply_envelope(envelope("r-2", 2, Event::RunCompleted), Duration::default));
    assert_eq!(run.text, "một");
    assert_eq!(
        run.state,
        RunState::Streaming,
        "another run's end is not this run's"
    );
}

/// T14-F04: "đang chạy công cụ" does not outlive the tool: text after it (its `tool.finished`
/// lost in a gap, or never sent) returns the run to streaming, and the tool line stops saying it
/// is running.
#[test]
fn t14_f04_text_after_a_tool_leaves_the_running_state() {
    let mut run = Run::new(0);
    run.apply(Event::ToolStarted {
        tool_call_id: "c1".into(),
        name: "read_file".into(),
        input_summary: None,
    });
    assert_eq!(run.state, RunState::ToolRunning);
    run.apply(Event::MessageDelta {
        text: "đã đọc xong".into(),
    });
    assert_eq!(
        run.state,
        RunState::Streaming,
        "text means the tool is over"
    );
    // A later tool still works as before.
    run.apply(Event::ToolStarted {
        tool_call_id: "c2".into(),
        name: "write_file".into(),
        input_summary: None,
    });
    assert_eq!(run.state, RunState::ToolRunning);
    run.apply(Event::ToolFinished {
        tool_call_id: "c2".into(),
        name: "write_file".into(),
        ok: true,
        duration_ms: None,
        output_summary: None,
    });
    assert_eq!(run.state, RunState::Streaming);
    // The view: a tool that never reported its end is "không rõ kết quả", not "đang chạy".
    let mut rt = runtime(Scenario::Normal, 1.0, (1100.0, 720.0));
    advance(&mut rt, 220);
    rt.update(|state, _| {
        let run = &mut state.chat.as_mut().expect("chat").runs[0];
        run.apply(Event::ToolStarted {
            tool_call_id: "lost".into(),
            name: "grep".into(),
            input_summary: None,
        });
        run.apply(Event::MessageDelta {
            text: " tiếp".into(),
        });
        run.tools_open = true;
    });
    rt.frame(FRAME);
    assert_eq!(
        visible_text(&rt, "run-tools-detail-0"),
        "grep · không rõ kết quả"
    );
}

/// T26: the reply is the kit's `Markdown` while it streams: an unclosed code fence is a code block
/// that keeps growing, the caret follows the last line, and it goes when the run ends.
#[test]
fn t26_streaming_markdown_draws_an_open_fence_and_a_caret() {
    let mut rt = runtime(Scenario::Normal, 1.0, (1100.0, 720.0));
    advance(&mut rt, 220);
    append(&mut rt, "\n\n```rs\nlet x = 1;\nlet y");
    let root = element(&rt, "run-text-0").expect("reply");
    let inside = |role: &str| {
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.role == role && e.path.starts_with(&format!("{}/", root.path)))
    };
    assert!(inside("code"), "the open fence is a code block");
    assert!(
        element(&rt, "stream-caret-0").is_some(),
        "caret while streaming"
    );
    assert!(visible_text(&rt, "run-text-0").contains("let y"));
    append(&mut rt, " = 2;\n```");
    assert!(visible_text(&rt, "run-text-0").contains("let y = 2;"));
    advance(&mut rt, 5_000);
    assert!(chat(&rt).runs[0].state.terminal());
    assert!(
        element(&rt, "stream-caret-0").is_none(),
        "no caret once finished"
    );
}

/// T26: a link in a reply is styled text. No `on_link`: it is not a Tab stop and nothing opens by
/// itself; an external-open policy is a later decision (Security reviews it with the first real link
/// action).
#[test]
fn t26_links_in_a_reply_are_text_not_tab_stops() {
    let mut rt = runtime(Scenario::Normal, 1.0, (1100.0, 720.0));
    advance(&mut rt, 220);
    append(
        &mut rt,
        "\n\nXem [tài liệu](https://example.com/docs) và https://example.org.",
    );
    let root = element(&rt, "run-text-0").expect("reply");
    assert!(
        visible_text(&rt, "run-text-0").contains("tài liệu"),
        "the link text is shown"
    );
    assert!(
        !rt.elements().into_iter().any(|e| {
            !e.exiting && e.focusable && e.path.starts_with(&format!("{}/", root.path))
        }),
        "nothing inside the reply takes focus: links are not Tab stops"
    );
}

/// T30: a connection banner coming and going takes nothing from the composer and a chat that was at
/// its bottom stays there (the banner pushes the transcript down by its height, then gives it back).
#[test]
fn t30_a_banner_coming_and_going_keeps_the_composer_focus_and_the_bottom() {
    use crate::shell::state::Connection;
    let composer_focused = |rt: &Runtime<State>| {
        rt.elements().into_iter().any(|e| {
            e.focused
                && !e.exiting
                && e.path
                    .split('/')
                    .any(|seg| seg == crate::chat::COMPOSER_INPUT)
        })
    };
    let mut rt = runtime(Scenario::Normal, 1.0, (900.0, 600.0));
    advance(&mut rt, 1500);
    rt.update(|_, tx| tx.focus(crate::chat::COMPOSER_INPUT, true));
    for _ in 0..30 {
        rt.frame(FRAME);
    }
    assert!(composer_focused(&rt), "the composer has focus");
    assert!(chat(&rt).at_bottom, "at the bottom to begin with");
    for connection in [
        Connection::Disconnected,
        Connection::Reconnecting,
        Connection::Disconnected,
        Connection::Connected,
    ] {
        rt.update(|s, _| s.connection = Some(connection));
        for _ in 0..30 {
            rt.frame(FRAME);
        }
        assert!(
            composer_focused(&rt),
            "{connection:?}: the banner did not take the composer's focus"
        );
        assert!(chat(&rt).at_bottom, "{connection:?}: still at the bottom");
    }
}

/// Lô 17: the header's token total is the sum over the thread's runs, and only when every run reported
/// its own and nothing older is left to load: an estimate, an unknown, or history not loaded makes the
/// sum a part of the truth, so there is none.
#[test]
fn lo17_measured_tokens_is_the_sum_only_when_every_run_observed() {
    use emza_design_system::components::Reported;
    let played = || {
        let mut chat = Chat::from_fixture(Scenario::Normal).expect("fixture");
        assert!(chat.finish_fixture());
        chat
    };
    let mut chat = played();
    assert_eq!(chat.measured_tokens(), Some(165), "the fixture's one run");
    let mut second = played().runs.remove(0);
    second.tokens = Reported::Observed("35".into());
    chat.runs.push(second);
    assert_eq!(chat.measured_tokens(), Some(200), "the sum of the runs");
    chat.runs[1].tokens = Reported::Estimated("35".into());
    assert_eq!(chat.measured_tokens(), None, "one estimate: no total");
    chat.runs[1].tokens = Reported::unknown("Provider chưa báo usage");
    assert_eq!(chat.measured_tokens(), None, "one unknown: no total");
    chat.runs[1].tokens = Reported::Observed("not a number".into());
    assert_eq!(chat.measured_tokens(), None, "a figure that is not one");
    chat.runs[1].tokens = Reported::Observed("35".into());
    chat.older_available = true;
    assert_eq!(chat.measured_tokens(), None, "older runs not loaded yet");
    chat.older_available = false;
    chat.runs.clear();
    assert_eq!(chat.measured_tokens(), None, "no runs, no number");
    assert_eq!(super::compact_count(0), "0");
    assert_eq!(super::compact_count(165), "165");
    assert_eq!(super::compact_count(999), "999");
    assert_eq!(super::compact_count(1_000), "1.0K");
    assert_eq!(super::compact_count(64_600), "64.6K");
    assert_eq!(super::compact_count(1_250_000), "1.2M");
}

/// Lô 20 (the owner asked for a Slack or MausBot thread look): the user's message and the bot's are
/// the same flat row, left-aligned in one column: the sender's avatar tile with its initial, the name
/// and the time on one line, the text under them, in the same place for both senders; nothing is boxed
/// (no fill, no edge), and the user's is no longer a right-aligned bubble.
#[test]
fn lo20_both_senders_are_flat_left_aligned_rows_with_an_avatar_a_name_and_a_time() {
    for dark in [false, true] {
        let mut rt = runtime_in(Scenario::Normal, 1.0, (1100.0, 720.0), dark);
        advance(&mut rt, 1_500);
        for _ in 0..30 {
            rt.frame(FRAME);
        }
        let mut text_left = Vec::new();
        for (bubble, name, initial) in [
            ("user-bubble-0", "Bạn", "B"),
            ("bot-bubble-0", "Leader", "L"),
        ] {
            let line = element(&rt, bubble).unwrap_or_else(|| panic!("{bubble}"));
            let inside = |key: &str| {
                rt.elements()
                    .into_iter()
                    .find(|e| {
                        e.path.starts_with(&format!("{}/", line.path))
                            && e.key.as_deref() == Some(key)
                    })
                    .unwrap_or_else(|| panic!("{key} in {bubble}"))
            };
            let message = inside("message");
            assert_eq!(
                message
                    .label
                    .as_deref()
                    .map(|l| l.starts_with(&format!("{name}, "))),
                Some(true),
                "the group says who and when"
            );
            assert_eq!(
                message.fill.a, 0.0,
                "{bubble}: nothing is boxed, dark {dark}"
            );
            assert!(
                message.border_color.is_none_or(|c| c.a == 0.0),
                "{bubble}: no edge"
            );
            assert_eq!(inside("message-name").text.as_deref(), Some(name));
            assert!(inside("message-time").text.is_some(), "a time");
            let tile = rt
                .elements()
                .into_iter()
                .find(|e| {
                    e.path.starts_with(&format!("{}/", line.path))
                        && e.text.as_deref() == Some(initial)
                })
                .unwrap_or_else(|| panic!("the {initial} avatar tile in {bubble}"));
            assert!(
                tile.rect[0] < inside("message-name").rect[0],
                "avatar first"
            );
            // Where the text starts: the column after the avatar, the same for both senders.
            text_left.push(inside("message-column").rect[0]);
            assert!(
                (inside("message-name").rect[0] - inside("message-column").rect[0]).abs() < 1.0,
                "the name starts the text column"
            );
        }
        assert!(
            (text_left[0] - text_left[1]).abs() < 1.0,
            "both senders' text starts at one x: {text_left:?}"
        );
    }
}

/// Lô 15, Lô 20: a bot's message is a Slack-style row (the avatar tile, the name and the dim time on one
/// line, the reply under them); the run's meta line starts where the reply's text starts and the tools
/// line is dim with a chevron; the composer says "Ngữ cảnh: chưa rõ" (a word for an unknown, never a
/// number).
#[test]
fn lo15_bot_reply_has_a_one_line_dim_header_aligned_meta_and_dim_tools() {
    for dark in [false, true] {
        lo15_bot_reply(dark);
    }
}

fn lo15_bot_reply(dark: bool) {
    let mut rt = runtime_in(Scenario::Normal, 1.0, (1100.0, 720.0), dark);
    advance(&mut rt, 1_500);
    for _ in 0..30 {
        rt.frame(FRAME);
    }
    let theme = rt.state.theme(dark, false);
    let luminance = |c: rune::Color| 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
    let contrast = |a: rune::Color, b: rune::Color| {
        let (hi, lo) = (
            luminance(a).max(luminance(b)),
            luminance(a).min(luminance(b)),
        );
        (hi + 0.05) / (lo + 0.05)
    };
    // Lô 20 (a Slack thread's look): the sender's avatar tile with its initial, then the name (the
    // primary ink, medium) and the time (dim, a caption) on one line, the reply under them.
    let bubble = element(&rt, "bot-bubble-0").expect("the bubble");
    let inside = |key: &str| {
        rt.elements()
            .into_iter()
            .find(|e| {
                e.path.starts_with(&format!("{}/", bubble.path)) && e.key.as_deref() == Some(key)
            })
            .unwrap_or_else(|| panic!("{key} in the bot message"))
    };
    let (name, time) = (inside("message-name"), inside("message-time"));
    assert_eq!(name.text.as_deref(), Some("Leader"));
    assert_eq!(name.text_color, Some(theme.text), "the name, dark {dark}");
    assert!(
        name.text_style.expect("style").weight > theme.fonts().ui.weight,
        "the name is bold"
    );
    assert_eq!(time.text.as_deref(), Some("09:00"));
    assert_eq!(
        time.text_color,
        Some(theme.text_secondary),
        "the time is dim, dark {dark}"
    );
    assert!(time.text_style.expect("style").size <= 12.0, "a caption");
    assert!(
        (name.rect[1] - time.rect[1]).abs() < 8.0 && time.rect[0] > name.rect[0] + name.rect[2],
        "the time follows the name on its line: {:?} {:?}",
        name.rect,
        time.rect
    );
    let tile = rt
        .elements()
        .into_iter()
        .find(|e| {
            e.path.starts_with(&format!("{}/", bubble.path)) && e.text.as_deref() == Some("L")
        })
        .expect("the avatar tile with the bot's initial");
    assert!(
        tile.rect[0] < name.rect[0],
        "the avatar is at the left of the name"
    );
    assert!(
        (element(&rt, "run-text-0").expect("reply").rect[0] - name.rect[0]).abs() <= 1.0,
        "the reply starts where the name does"
    );
    // The reply sits right under the name: the zero-size status line leaves no blank line.
    let reply = element(&rt, "run-text-0").expect("reply").rect;
    assert!(
        reply[1] - (name.rect[1] + name.rect[3]) <= emza_design_system::space::XS + 2.0,
        "no blank line between the name {:?} and the reply {:?}",
        name.rect,
        reply
    );
    assert!(
        rt.elements().iter().any(|e| {
            e.path.starts_with(&bubble.path)
                && e.label
                    .as_deref()
                    .is_some_and(|l| l.starts_with("Leader, "))
        }),
        "the group still says who and when"
    );
    // The meta line: text starts where the reply's does.
    let reply = element(&rt, "run-text-0").expect("reply").rect[0];
    let footer = element(&rt, "chat-run-footer-0").expect("footer");
    let meta = rt
        .elements()
        .into_iter()
        .find(|e| e.path.starts_with(&format!("{}/", footer.path)) && e.text.is_some())
        .expect("the meta text");
    assert!(
        (meta.rect[0] - reply).abs() <= 1.0,
        "meta {:?} lined up with the reply at {reply}",
        meta.rect
    );
    assert!(
        meta.text
            .as_deref()
            .is_some_and(|t| t.contains("(đo được)") && !t.contains("observed"))
    );
    // Dim (not the body text) and still readable (4.5:1 on the window), in both themes.
    let ink = meta.text_color.expect("an ink");
    assert_ne!(ink, theme.text, "the meta line is dimmer than the text");
    assert!(
        contrast(ink, theme.window) >= 4.5,
        "meta {ink:?} dark {dark}"
    );
    // Tools: the secondary ink, with a chevron that is always drawn.
    let tools = element(&rt, "run-tools-0").expect("tools line");
    let title = rt
        .elements()
        .into_iter()
        .find(|e| {
            e.path.starts_with(&format!("{}/", tools.path))
                && e.text.as_deref().is_some_and(|t| t.starts_with("Đã dùng"))
        })
        .expect("the tools title");
    assert_eq!(
        title.text_color,
        Some(theme.text_secondary),
        "tools, dark {dark}"
    );
    // The composer.
    let context = element(&rt, "composer-context").expect("the context line");
    assert_eq!(context.label.as_deref(), Some("Ngữ cảnh: chưa rõ"));
    assert!(context.help.is_some(), "the reason is the tooltip");
    assert_eq!(context.text_color, Some(theme.text_secondary));
}

/// Lô 16: the thread's toolbar is the shared one: "Đính kèm", the context line, then Gửi (or Dừng
/// while a run goes), in that order, under the keys the feed's composer uses.
#[test]
fn lo16_the_thread_composer_toolbar_is_attach_context_then_the_action() {
    let mut rt = runtime(Scenario::Normal, 1.0, (1100.0, 720.0));
    advance(&mut rt, 1_500);
    for _ in 0..30 {
        rt.frame(FRAME);
    }
    let toolbar = element(&rt, "composer-toolbar").expect("the toolbar");
    let attach = element(&rt, "composer-attach").expect("attach");
    let context = element(&rt, "composer-context").expect("context");
    let send = element(&rt, "composer-send").expect("send, the run is over");
    assert!(attach.rect[0] < context.rect[0] && context.rect[0] + context.rect[2] <= send.rect[0]);
    assert!(
        (toolbar.rect[0] + toolbar.rect[2] - (send.rect[0] + send.rect[2])).abs() < 1.0,
        "the action ends the toolbar"
    );
    assert!(!attach.focusable, "disabled: out of the Tab order");
}

/// A block in a reply that is still going (the fixture's run ends after a few seconds), as the
/// markdown tests above do it.
const CODE_REPLY: &str = "\n\n```rs\nfn main() {\n    println!(\"xin chào\");\n}\n```\n";

/// The block frame, its code card and the button of block 0 of run 0. The kit keys the frame itself
/// (`b1`), so it is found as the parent of the button's backing.
fn code_block(rt: &Runtime<State>) -> (ElementInfo, ElementInfo, ElementInfo) {
    let backing = element(rt, "copy-code-backing-0-0").expect("the button's backing");
    let parent = backing
        .path
        .rsplit_once('/')
        .expect("a parent")
        .0
        .to_owned();
    let frame = rt
        .elements()
        .into_iter()
        .find(|e| e.path == parent && !e.exiting)
        .expect("the block's frame");
    let card = rt
        .elements()
        .into_iter()
        .find(|e| e.role == "code" && e.path.starts_with(&format!("{parent}/")) && !e.exiting)
        .expect("the code card inside the frame");
    let button = element(rt, "copy-code-0-0").expect("the copy button");
    (frame, card, button)
}

fn center(e: &ElementInfo) -> (f32, f32) {
    (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0)
}

fn settle(rt: &mut Runtime<State>) {
    for _ in 0..40 {
        rt.frame(FRAME);
    }
}

/// Lô 21.1 (the owner: "sao cái nút copy lại nằm ở dưới kia, tôi tưởng nó phải ở góc trên phải"):
/// the copy button of a code block is in the block's top-right corner, inside it, and there is no
/// row under the block. Hidden at rest, shown while the pointer is over the block or the keyboard is
/// on the button, with the block's own fill behind it. Name, key, toast and Tab order are as before.
#[test]
fn lo211_the_copy_button_is_in_the_blocks_top_right_corner_and_there_is_no_row_under_it() {
    let mut rt = runtime(Scenario::Normal, 1.0, (1100.0, 720.0));
    advance(&mut rt, 200);
    append(&mut rt, CODE_REPLY);
    advance(&mut rt, 1000);
    settle(&mut rt);
    let (frame, card, button) = code_block(&rt);
    let inset = super::view::COPY_INSET;
    // Inside the block, at its top-right corner, `COPY_INSET` from both edges.
    assert!(
        button.rect[0] >= card.rect[0]
            && button.rect[0] + button.rect[2] <= card.rect[0] + card.rect[2] + 0.5,
        "inside the block horizontally: {:?} in {:?}",
        button.rect,
        card.rect
    );
    assert!(
        (card.rect[0] + card.rect[2] - (button.rect[0] + button.rect[2]) - inset).abs() < 1.0,
        "{inset} from the right edge: {:?} in {:?}",
        button.rect,
        card.rect
    );
    assert!(
        (button.rect[1] - card.rect[1] - inset).abs() < 1.0,
        "{inset} from the top edge: {:?} in {:?}",
        button.rect,
        card.rect
    );
    // No row of its own under the block: the frame is exactly as tall as the card.
    assert!(
        (frame.rect[3] - card.rect[3]).abs() < 0.5,
        "frame {:?} card {:?}",
        frame.rect,
        card.rect
    );
    // Name and key as before.
    assert_eq!(button.label.as_deref(), Some("Sao chép mã"));
}

#[test]
fn lo211_the_copy_button_shows_on_hover_or_focus_covers_the_code_and_copies_the_source() {
    let board = rune::clipboard::memory();
    for dark in [false, true] {
        let mut rt = runtime_in(Scenario::Normal, 1.0, (1100.0, 720.0), dark);
        rt.use_clipboard(&board);
        advance(&mut rt, 200);
        append(&mut rt, CODE_REPLY);
        advance(&mut rt, 1000);
        settle(&mut rt);
        let shown = |rt: &Runtime<State>| {
            element(rt, "copy-code-backing-0-0")
                .expect("the button's backing")
                .opacity
        };
        assert!(
            shown(&rt) < 0.01,
            "hidden at rest (dark {dark}): {}",
            shown(&rt)
        );
        // The pointer over the block shows it.
        let (x, y) = center(&code_block(&rt).1);
        rt.pointer_move(x, y);
        settle(&mut rt);
        assert!(
            shown(&rt) > 0.99,
            "shown on hover (dark {dark}): {}",
            shown(&rt)
        );
        // The pointer on the reply's other text, inside the bubble but not on the block: hidden. The
        // reveal is the block's own, not the bubble's.
        let paragraph = element(&rt, "b0").expect("the reply's first paragraph");
        let (x, y) = center(&paragraph);
        rt.pointer_move(x, y);
        settle(&mut rt);
        assert!(
            shown(&rt) < 0.01,
            "the pointer is on the bubble, not the block (dark {dark}): {}",
            shown(&rt)
        );
        // The pointer leaves: hidden again; the keyboard on the button shows it.
        rt.pointer_move(2.0, 2.0);
        settle(&mut rt);
        assert!(
            shown(&rt) < 0.01,
            "hidden again (dark {dark}): {}",
            shown(&rt)
        );
        rt.update(|_, tx| tx.focus("copy-code-0-0", true));
        settle(&mut rt);
        assert!(
            shown(&rt) > 0.99,
            "shown while the button has the focus (dark {dark}): {}",
            shown(&rt)
        );
        // It covers the code under it with the block's own fill.
        let (_, card, _) = code_block(&rt);
        let backing = element(&rt, "copy-code-backing-0-0").expect("backing");
        assert_eq!(
            backing.fill, card.fill,
            "the block's fill behind the button (dark {dark})"
        );
        // Pressing it copies the source as written, and says so.
        click(&mut rt, "copy-code-0-0");
        assert_eq!(
            board.text().as_deref().map(String::as_str),
            Some("fn main() {\n    println!(\"xin chào\");\n}")
        );
        rt.frame(0.02);
        assert_eq!(
            rt.state.toast.as_ref().map(|t| t.text.as_str()),
            Some("Đã sao chép")
        );
    }
}

/// A block wider than the bubble scrolls its code sideways inside the card; the button is pinned to
/// the frame, which does not scroll, so it stays in the visible corner. And it comes after its block
/// in the Tab order.
#[test]
fn lo211_the_button_stays_in_the_corner_when_a_wide_block_scrolls_sideways() {
    let mut rt = runtime(Scenario::Normal, 1.0, (500.0, 720.0));
    advance(&mut rt, 200);
    let wide = format!(
        "\n\n```rs\nlet dong_rat_dai = \"{}\";\n```\n",
        "x".repeat(200)
    );
    append(&mut rt, &wide);
    advance(&mut rt, 1000);
    settle(&mut rt);
    let (_, card_before, button_before) = code_block(&rt);
    let (x, y) = center(&card_before);
    rt.pointer_move(x, y);
    rt.wheel_xy(x, y, -200.0, 0.0);
    settle(&mut rt);
    let (_, card_after, button_after) = code_block(&rt);
    assert_eq!(
        card_before.rect, card_after.rect,
        "the card itself does not move"
    );
    assert_eq!(
        button_before.rect, button_after.rect,
        "the button stays in the corner while the code scrolls under it"
    );
    // Tab order: the button follows its block.
    let order = rt.elements();
    let at = |key: &str| {
        order
            .iter()
            .position(|e| e.key.as_deref() == Some(key) && !e.exiting)
            .unwrap_or_else(|| panic!("no {key}"))
    };
    assert!(at("card") < at("copy-code-0-0"));
}

/// While a block is still arriving (its fence is open) it has the button too, in the same corner, and
/// copies what has arrived so far: what it did under the block, unchanged by Lô 21.1.
#[test]
fn lo211_a_block_that_is_still_arriving_has_the_button_in_the_corner_too() {
    let board = rune::clipboard::memory();
    let mut rt = runtime(Scenario::Normal, 1.0, (1100.0, 720.0));
    rt.use_clipboard(&board);
    advance(&mut rt, 200);
    append(&mut rt, "\n\n```rs\nfn arrives() {");
    advance(&mut rt, 50);
    settle(&mut rt);
    assert!(
        !chat(&rt).runs[0].state.terminal(),
        "the run is still going"
    );
    let (_, card, button) = code_block(&rt);
    assert!(button.rect[0] + button.rect[2] <= card.rect[0] + card.rect[2] + 0.5);
    assert!((button.rect[1] - card.rect[1] - super::view::COPY_INSET).abs() < 1.0);
    click(&mut rt, "copy-code-0-0");
    assert!(
        board
            .text()
            .as_deref()
            .is_some_and(|text| text.starts_with("fn arrives() {")),
        "{:?}",
        board.text()
    );
}
