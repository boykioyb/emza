use emza_design_system::components::Reported;

use emza_protocol::{Event, EventEnvelope, RunSnapshotSummary, UsageSource, is_rfc3339_utc};
use serde_json::{Value, json};

use crate::i18n::t;
use crate::safe_error::safe_error;

const MAX_EVENTS: usize = 256;
const MAX_TEXT_BYTES: usize = 64 * 1024;
const REDACTED: &str = "«redacted»";
/// Keys of the states of a tool call ([`ToolEvent::status`]).
pub const TOOL_RUNNING: &str = "inspector.tool.running";
pub const TOOL_DONE: &str = "inspector.tool.done";
pub const TOOL_FAILED: &str = "inspector.tool.failed";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Overview,
    Timeline,
    Tools,
    Raw,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Loading,
    Running,
    Completed,
    Interrupted,
    Failed,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Loading => t("inspector.status.loading"),
            Self::Running => t("inspector.status.running"),
            Self::Completed => t("inspector.status.completed"),
            Self::Interrupted => t("inspector.status.interrupted"),
            Self::Failed => t("inspector.status.failed"),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub enum Target {
    #[default]
    Sidebar,
    Chat(usize),
}

#[derive(Debug, Default)]
pub struct Inspector {
    pub target: Target,
    pub run: Option<Run>,
    pub tab: Tab,
    pub selected_seq: Option<u64>,
    pub tool_details: Option<u64>,
    pub return_focus: Option<String>,
}

#[derive(Debug, Default)]
pub struct Run {
    pub id: String,
    pub snapshot: Option<RunSnapshotSummary>,
    pub status: Status,
    pub message: String,
    pub error: Option<(&'static str, &'static str)>,
    pub tools: u32,
    pub events: Vec<SafeEvent>,
    /// Events dropped from the front once the list holds `MAX_EVENTS` (T15-F03).
    pub dropped_events: u32,
    /// The reply text reached `MAX_TEXT_BYTES` and the rest was dropped (T15-F04).
    pub message_truncated: bool,
    pub input: Option<u64>,
    pub output: Option<u64>,
    pub usage_source: Option<UsageSource>,
    pub started_at: Option<String>,
    start: Option<i64>,
    first_delta: Option<i64>,
    last_delta: Option<i64>,
    end: Option<i64>,
    last_seq: u64,
}

impl Run {
    pub fn apply(&mut self, envelope: &EventEnvelope) -> bool {
        if envelope.seq <= self.last_seq || (self.last_seq > 0 && self.id != envelope.run_id) {
            return false;
        }
        if matches!(
            self.status,
            Status::Completed | Status::Interrupted | Status::Failed
        ) && !matches!(envelope.event, Event::Usage { .. })
        {
            return false;
        }
        self.id = envelope.run_id.clone();
        self.last_seq = envelope.seq;
        let stamp = timestamp_us(&envelope.occurred_at);
        match &envelope.event {
            Event::RunStarted { snapshot, .. } => {
                self.snapshot = snapshot.clone();
                if self.start.is_none() {
                    self.start = stamp;
                    self.started_at = stamp.map(|_| envelope.occurred_at.clone());
                }
                self.status = Status::Running;
            }
            Event::MessageDelta { text } => {
                self.first_delta = self.first_delta.or(stamp);
                self.last_delta = stamp;
                let remaining = MAX_TEXT_BYTES.saturating_sub(self.message.len());
                // T15-F04: what does not fit is dropped, and the view says so.
                if text.len() > remaining {
                    self.message_truncated = true;
                }
                self.message
                    .push_str(&text[..text.floor_char_boundary(remaining.min(text.len()))]);
            }
            Event::Usage {
                input,
                output,
                source,
            } => {
                // Provider-reported usage is authoritative: a later estimate or unknown
                // must not overwrite it (T15-F02).
                if self.usage_source != Some(UsageSource::Provider)
                    || *source == UsageSource::Provider
                {
                    self.input = *input;
                    self.output = *output;
                    self.usage_source = Some(*source);
                }
            }
            Event::ToolStarted { .. } => self.tools = self.tools.saturating_add(1),
            Event::RunCompleted | Event::RunInterrupted | Event::RunFailed { .. } => {
                self.end = stamp;
                self.status = match &envelope.event {
                    Event::RunCompleted => Status::Completed,
                    Event::RunInterrupted => Status::Interrupted,
                    Event::RunFailed { error } => {
                        self.error = Some(safe_error(&error.code));
                        Status::Failed
                    }
                    _ => return false,
                };
            }
            _ => {}
        }
        if self.events.len() == MAX_EVENTS {
            self.events.remove(0);
            // T15-F03: the oldest event leaves the list; the Timeline and Raw tabs say how many.
            self.dropped_events = self.dropped_events.saturating_add(1);
        }
        self.events
            .push(SafeEvent::from(envelope, stamp, self.start));
        true
    }

    pub fn ttft_us(&self) -> Option<i64> {
        difference(self.first_delta, self.start)
    }

    /// First to last delta. T15-F05: a run with a single delta (or deltas in the same microsecond)
    /// has no stream time to show: 0 would read as an observed measurement ("0.000 ms"), so it is
    /// unknown.
    pub fn stream_us(&self) -> Option<i64> {
        difference(self.last_delta, self.first_delta).filter(|us| *us > 0)
    }

    pub fn total_us(&self) -> Option<i64> {
        difference(self.end, self.start)
    }

    pub fn usage(&self, value: Option<u64>) -> Reported<String> {
        if let (Some(UsageSource::Provider), Some(value)) = (self.usage_source, value) {
            Reported::Observed(value.to_string())
        } else {
            Reported::unknown(t("inspector.reason.usage"))
        }
    }
}

fn difference(end: Option<i64>, start: Option<i64>) -> Option<i64> {
    end?.checked_sub(start?).filter(|duration| *duration >= 0)
}

/// Metadata allowed on screen and in clipboard. Free-form strings have no trustworthy
/// credential boundary, so the viewer redacts the whole field before keeping a copy.
#[derive(Debug)]
pub struct SafeEvent {
    pub seq: u64,
    pub kind: &'static str,
    pub offset_us: Option<i64>,
    pub tool: Option<ToolEvent>,
    pub redactions: usize,
    pub json: String,
}

#[derive(Debug)]
pub struct ToolEvent {
    pub name: &'static str,
    /// The catalog key of the tool's state ([`TOOL_RUNNING`], [`TOOL_DONE`], [`TOOL_FAILED`]): the
    /// view asks for the words at every frame, so a change of language reaches a run already kept.
    pub status: &'static str,
    pub duration_ms: Option<u64>,
    pub summary_bytes: Option<usize>,
}

impl SafeEvent {
    fn from(envelope: &EventEnvelope, stamp: Option<i64>, start: Option<i64>) -> Self {
        let (kind, fields, redactions, tool) = match &envelope.event {
            Event::ProviderCapabilities { capabilities } => {
                ("provider.capabilities", json!(capabilities), 0, None)
            }
            Event::RunStarted { .. } => ("run.started", json!({"thread_id": REDACTED}), 1, None),
            Event::MessageDelta { .. } => ("message.delta", json!({"text": REDACTED}), 1, None),
            Event::ToolStarted {
                name,
                input_summary,
                ..
            } => {
                let tool = ToolEvent {
                    name: safe_tool_name(name),
                    status: TOOL_RUNNING,
                    duration_ms: None,
                    summary_bytes: input_summary.as_ref().map(String::len),
                };
                (
                    "tool.started",
                    json!({"name": tool.name, "tool_call_id": REDACTED,
                           "input_summary": input_summary.as_ref().map(|_| REDACTED)}),
                    1 + usize::from(tool.name == REDACTED) + usize::from(input_summary.is_some()),
                    Some(tool),
                )
            }
            Event::ToolFinished {
                name,
                ok,
                duration_ms,
                output_summary,
                ..
            } => {
                let tool = ToolEvent {
                    name: safe_tool_name(name),
                    status: if *ok { TOOL_DONE } else { TOOL_FAILED },
                    duration_ms: *duration_ms,
                    summary_bytes: output_summary.as_ref().map(String::len),
                };
                (
                    "tool.finished",
                    json!({"name": tool.name, "tool_call_id": REDACTED, "ok": ok, "duration_ms": duration_ms,
                           "output_summary": output_summary.as_ref().map(|_| REDACTED)}),
                    1 + usize::from(tool.name == REDACTED) + usize::from(output_summary.is_some()),
                    Some(tool),
                )
            }
            Event::Usage {
                input,
                output,
                source,
            } => (
                "usage",
                json!({"input": input, "output": output, "source": source}),
                0,
                None,
            ),
            Event::RunCompleted => ("run.completed", json!({}), 0, None),
            Event::RunInterrupted => ("run.interrupted", json!({}), 0, None),
            Event::RunFailed { error } => {
                let (code, _) = safe_error(&error.code);
                (
                    "run.failed",
                    json!({"error": {"code": code, "message": REDACTED, "retryable": error.retryable}}),
                    1 + usize::from(code != error.code),
                    None,
                )
            }
            Event::Unknown => ("unknown", json!({"payload": REDACTED}), 1, None),
        };
        let occurred_at = stamp.map(|_| &envelope.occurred_at);
        let safe: Value = json!({
            "seq": envelope.seq,
            "type": kind,
            "occurred_at": occurred_at,
            "event_id": REDACTED,
            "run_id": REDACTED,
            "fields": fields
        });
        Self {
            seq: envelope.seq,
            kind,
            offset_us: difference(stamp, start),
            tool,
            redactions: redactions + 2 + usize::from(stamp.is_none()),
            json: format!("{safe:#}"),
        }
    }
}

fn safe_tool_name(name: &str) -> &'static str {
    match name {
        "read_file" => "read_file",
        "run_tests" => "run_tests",
        _ => REDACTED,
    }
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Parse UTC event timestamps to microseconds. Calendar-day conversion uses the
/// Gregorian 400-year cycle, so differences also work across midnight and year boundaries.
pub fn timestamp_us(timestamp: &str) -> Option<i64> {
    if !is_rfc3339_utc(timestamp) || timestamp.len() > 30 {
        return None;
    }
    let number = |start, end| timestamp.get(start..end)?.parse::<i64>().ok();
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    if !(1..=12).contains(&month)
        || !(1..=days_in_month(year, month)).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    let fraction = if timestamp.len() > 20 {
        &timestamp[20..timestamp.len() - 1]
    } else {
        ""
    };
    let micros = format!("{fraction:0<6}").get(..6)?.parse::<i64>().ok()?;
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((((days * 24 + hour) * 60 + minute) * 60 + second) * 1_000_000 + micros)
}

#[cfg(test)]
mod tests {
    use emza_protocol::ErrorBody;

    use super::*;

    fn envelope(seq: u64, event: Event, at: &str) -> EventEnvelope {
        EventEnvelope {
            event_id: format!("e{seq}"),
            run_id: "r-1".into(),
            seq,
            occurred_at: at.into(),
            event,
        }
    }

    fn started(thread: &str) -> Event {
        Event::RunStarted {
            thread_id: thread.into(),
            snapshot: None,
        }
    }

    #[test]
    fn timestamp_rejects_impossible_calendar_dates() {
        assert_eq!(timestamp_us("2026-02-31T00:00:00Z"), None);
        assert_eq!(timestamp_us("2025-02-29T00:00:00Z"), None);
        assert_eq!(timestamp_us("2026-04-31T00:00:00Z"), None);
        assert_eq!(timestamp_us("2026-13-01T00:00:00Z"), None);
        assert_eq!(timestamp_us("2026-00-10T00:00:00Z"), None);
        assert!(timestamp_us("2024-02-29T00:00:00Z").is_some());
        assert!(timestamp_us("2026-12-31T23:59:59Z").is_some());
    }

    #[test]
    fn run_started_keeps_the_immutable_snapshot_for_the_overview() {
        let snapshot = RunSnapshotSummary {
            package_id: "emza/mock".into(),
            package_version: Some("0".into()),
            account_id: Some("acct-1".into()),
            model_id: Some("model-a".into()),
            bot_name: "Planner".into(),
        };
        let mut run = Run::default();
        assert!(run.apply(&envelope(
            1,
            Event::RunStarted {
                thread_id: "t".into(),
                snapshot: Some(snapshot.clone()),
            },
            "2026-12-01T09:00:00Z",
        )));
        assert_eq!(run.snapshot, Some(snapshot));
    }

    #[test]
    fn duplicate_run_started_does_not_reset_the_clock() {
        let mut run = Run::default();
        assert!(run.apply(&envelope(1, started("t"), "2026-12-01T09:00:00Z")));
        assert!(run.apply(&envelope(2, started("t"), "2026-12-01T09:00:10Z")));
        assert!(run.apply(&envelope(3, Event::RunCompleted, "2026-12-01T09:00:12Z")));
        assert_eq!(run.started_at.as_deref(), Some("2026-12-01T09:00:00Z"));
        assert_eq!(run.total_us(), Some(12_000_000));
    }

    #[test]
    fn late_usage_cannot_downgrade_provider_numbers() {
        let mut run = Run::default();
        run.apply(&envelope(1, started("t"), "2026-12-01T09:00:00Z"));
        run.apply(&envelope(
            2,
            Event::Usage {
                input: Some(10),
                output: Some(5),
                source: UsageSource::Provider,
            },
            "2026-12-01T09:00:01Z",
        ));
        run.apply(&envelope(3, Event::RunCompleted, "2026-12-01T09:00:02Z"));
        run.apply(&envelope(
            4,
            Event::Usage {
                input: Some(99),
                output: Some(99),
                source: UsageSource::Estimate,
            },
            "2026-12-01T09:00:03Z",
        ));
        assert_eq!(run.input, Some(10));
        assert_eq!(run.output, Some(5));
        assert_eq!(run.usage_source, Some(UsageSource::Provider));

        let mut estimate_first = Run::default();
        estimate_first.apply(&envelope(1, started("t"), "2026-12-01T09:00:00Z"));
        estimate_first.apply(&envelope(
            2,
            Event::Usage {
                input: Some(1),
                output: Some(1),
                source: UsageSource::Estimate,
            },
            "2026-12-01T09:00:01Z",
        ));
        estimate_first.apply(&envelope(
            3,
            Event::Usage {
                input: Some(7),
                output: Some(3),
                source: UsageSource::Provider,
            },
            "2026-12-01T09:00:02Z",
        ));
        assert_eq!(estimate_first.input, Some(7));
        assert_eq!(estimate_first.output, Some(3));
        assert_eq!(estimate_first.usage_source, Some(UsageSource::Provider));
    }

    #[test]
    fn failed_run_never_shows_the_wire_message_or_an_unknown_code() {
        let mut run = Run::default();
        run.apply(&envelope(
            1,
            Event::RunFailed {
                error: ErrorBody {
                    code: "Bearer abc123 /Users/demo/.ssh".into(),
                    message: "secret detail".into(),
                    retryable: false,
                },
            },
            "2026-12-01T09:00:00Z",
        ));
        assert_eq!(run.error, Some(("unknown_error", "The run hit an error.")));
        let json = &run.events[0].json;
        assert!(!json.contains("Bearer"));
        assert!(!json.contains("/Users/demo"));
        assert!(!json.contains("secret detail"));

        let mut known = Run::default();
        known.apply(&envelope(
            1,
            Event::RunFailed {
                error: ErrorBody {
                    code: "timeout".into(),
                    message: "late".into(),
                    retryable: true,
                },
            },
            "2026-12-01T09:00:00Z",
        ));
        assert_eq!(known.error, Some(("timeout", "The run timed out.")));
    }

    fn delta(seq: u64, text: &str) -> EventEnvelope {
        envelope(
            seq,
            Event::MessageDelta { text: text.into() },
            &format!("2026-12-01T09:00:{:02}Z", (seq / 100).min(59)),
        )
    }

    /// T15-F03: the list holds the last 256 events; the number dropped from the front is counted.
    #[test]
    fn t15_f03_dropped_events_are_counted() {
        let mut run = Run::default();
        assert!(run.apply(&envelope(1, started("t"), "2026-12-01T09:00:00Z")));
        for seq in 2..=300 {
            run.apply(&delta(seq, "x"));
        }
        assert_eq!(run.events.len(), 256);
        assert_eq!(run.dropped_events, 300 - 256);
        assert_eq!(run.events[0].seq, 45, "the 44 oldest are gone");
    }

    /// T15-F04: the reply text stops at 64 KiB and says it was cut.
    #[test]
    fn t15_f04_reply_truncation_is_flagged() {
        let mut run = Run::default();
        run.apply(&envelope(1, started("t"), "2026-12-01T09:00:00Z"));
        run.apply(&delta(2, &"a".repeat(60 * 1024)));
        assert!(!run.message_truncated, "under the cap");
        run.apply(&delta(3, &"b".repeat(10 * 1024)));
        assert!(run.message_truncated);
        assert_eq!(run.message.len(), 64 * 1024);
    }

    /// T15-F05: one delta gives no stream time: 0 ms would read as an observed measurement.
    #[test]
    fn t15_f05_a_single_delta_has_no_stream_time() {
        let mut run = Run::default();
        run.apply(&envelope(1, started("t"), "2026-12-01T09:00:00Z"));
        run.apply(&envelope(
            2,
            Event::MessageDelta {
                text: "một".into()
            },
            "2026-12-01T09:00:01Z",
        ));
        assert_eq!(run.stream_us(), None);
        assert!(run.ttft_us().is_some(), "the first token time is real");
        run.apply(&envelope(
            3,
            Event::MessageDelta { text: "hai".into() },
            "2026-12-01T09:00:03Z",
        ));
        assert_eq!(run.stream_us(), Some(2_000_000));
    }
}
