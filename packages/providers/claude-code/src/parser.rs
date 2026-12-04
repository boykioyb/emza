//! Claude Code `stream-json` lines to typed events.
//!
//! Copied selectively from `poc/P02-claude-code/src/lib.rs` (not imported: ADR-0015 #3). What is
//! observed (O) on CLI 2.1.322 while logged out is the shape of `system/init`, `system/status`, the
//! synthetic `assistant` message and `result`. Shapes of `stream_event` deltas, `tool_use` and
//! `tool_result` blocks are documentation only (D): they follow the public message format and have
//! not been seen from a real run (plan M3 4.1, risk R1). Unknown event types are kept and counted,
//! never a panic. Text that comes from the CLI is used only to decide a kind; it is never forwarded.

use serde_json::Value;
use std::collections::BTreeMap;

/// Largest accepted line, in bytes (P02).
pub const MAX_LINE: usize = 4 * 1024 * 1024;
/// How many distinct unknown event types a run remembers.
pub const MAX_UNKNOWN_KINDS: usize = 16;

/// A line that is not an event. Typed, so the caller can count or fail on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// Longer than [`MAX_LINE`].
    TooLong,
    /// Not valid JSON.
    NotJson,
    /// Valid JSON but not an object.
    NotObject,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolUse {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolResult {
    pub tool_use_id: String,
    pub is_error: bool,
}

/// The final `result` line.
#[derive(Debug, Clone, PartialEq)]
pub struct ResultInfo {
    pub is_error: bool,
    pub subtype: String,
    pub terminal_reason: Option<String>,
    pub result: String,
    pub session_id: Option<String>,
    /// `errors` array of an `error_during_execution` result (observed for an unknown session).
    pub errors: Vec<String>,
    /// Client-side estimate, not a bill (ADR-0002). `None` when the line has no number.
    pub total_cost_usd: Option<f64>,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub api_error_status: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Init {
        session_id: String,
        model: String,
        version: String,
    },
    /// `system` events other than `init` (status, compact_boundary, ...).
    System {
        subtype: String,
    },
    /// `stream_event` chunk (`--include-partial-messages`); the text delta when it has one.
    Partial {
        text_delta: Option<String>,
    },
    Assistant {
        text: String,
        tools: Vec<ToolUse>,
        /// `message.model == "<synthetic>"`: the CLI wrote it, the model did not.
        synthetic: bool,
        /// Top-level `error` field (observed `authentication_failed` when logged out).
        error: Option<String>,
    },
    User {
        results: Vec<ToolResult>,
    },
    Result(ResultInfo),
    /// An event type this adapter does not know; the type name is kept.
    Unknown {
        kind: String,
    },
}

/// Parse one line.
///
/// # Errors
/// [`ParseError`] for a line that is too long, not JSON, or not an object.
pub fn parse_line(line: &str) -> Result<Event, ParseError> {
    if line.len() > MAX_LINE {
        return Err(ParseError::TooLong);
    }
    let value: Value = serde_json::from_str(line).map_err(|_| ParseError::NotJson)?;
    let object = value.as_object().ok_or(ParseError::NotObject)?;
    let text = |key: &str| {
        object
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    let kind = text("type");
    let subtype = text("subtype");
    Ok(match (kind.as_str(), subtype.as_str()) {
        ("system", "init") => Event::Init {
            session_id: text("session_id"),
            model: text("model"),
            version: text("claude_code_version"),
        },
        ("system", other) => Event::System {
            subtype: other.to_owned(),
        },
        ("stream_event", _) => {
            let event = object.get("event");
            let is_delta = event.and_then(|e| e.get("type")).and_then(Value::as_str)
                == Some("content_block_delta");
            Event::Partial {
                text_delta: if is_delta {
                    event
                        .and_then(|e| e.pointer("/delta/text"))
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                } else {
                    None
                },
            }
        }
        ("assistant", _) => {
            let message = object.get("message");
            let blocks = message
                .and_then(|m| m.get("content"))
                .and_then(Value::as_array);
            let mut text = String::new();
            let mut tools = Vec::new();
            for block in blocks.into_iter().flatten() {
                match block.get("type").and_then(Value::as_str) {
                    Some("text") => {
                        if let Some(t) = block.get("text").and_then(Value::as_str) {
                            text.push_str(t);
                        }
                    }
                    Some("tool_use") => tools.push(ToolUse {
                        id: str_of(block, "id"),
                        name: str_of(block, "name"),
                    }),
                    _ => {}
                }
            }
            Event::Assistant {
                text,
                tools,
                synthetic: message.and_then(|m| m.get("model")).and_then(Value::as_str)
                    == Some("<synthetic>"),
                error: object
                    .get("error")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            }
        }
        ("user", _) => {
            let blocks = object
                .get("message")
                .and_then(|m| m.get("content"))
                .and_then(Value::as_array);
            let results = blocks
                .into_iter()
                .flatten()
                .filter(|b| b.get("type").and_then(Value::as_str) == Some("tool_result"))
                .map(|b| ToolResult {
                    tool_use_id: str_of(b, "tool_use_id"),
                    is_error: b.get("is_error").and_then(Value::as_bool).unwrap_or(false),
                })
                .collect();
            Event::User { results }
        }
        ("result", _) => Event::Result(ResultInfo {
            is_error: object
                .get("is_error")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            subtype,
            terminal_reason: object
                .get("terminal_reason")
                .and_then(Value::as_str)
                .map(str::to_owned),
            result: text("result"),
            session_id: object
                .get("session_id")
                .and_then(Value::as_str)
                .map(str::to_owned),
            errors: object
                .get("errors")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            total_cost_usd: object.get("total_cost_usd").and_then(Value::as_f64),
            input_tokens: value.pointer("/usage/input_tokens").and_then(Value::as_u64),
            output_tokens: value
                .pointer("/usage/output_tokens")
                .and_then(Value::as_u64),
            api_error_status: object.get("api_error_status").and_then(Value::as_i64),
        }),
        _ => Event::Unknown { kind },
    })
}

fn str_of(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

/// What a run has seen so far. Counters and the few facts that decide a failure kind.
#[derive(Debug, Default, Clone)]
pub struct Summary {
    pub session_id: Option<String>,
    pub cli_version: Option<String>,
    pub events: usize,
    /// Events of a type this adapter does not know, in total.
    pub unknown_events: usize,
    /// First [`MAX_UNKNOWN_KINDS`] distinct unknown types with their counts.
    pub unknown_kinds: BTreeMap<String, usize>,
    /// Lines that were not events (not JSON, not an object).
    pub bad_lines: usize,
    pub too_long: bool,
    pub result: Option<ResultInfo>,
    /// `error` of the last assistant message that had one.
    pub assistant_error: Option<String>,
    /// A synthetic assistant message (or the result) said `Not logged in`.
    pub saw_not_logged_in: bool,
}

pub const NOT_LOGGED_IN: &str = "Not logged in";
pub const SESSION_NOT_FOUND: &str = "No conversation found with session ID";

impl Summary {
    /// Record a parsed event.
    pub fn record(&mut self, event: &Event) {
        self.events += 1;
        match event {
            Event::Init {
                session_id,
                version,
                ..
            } => {
                if !session_id.is_empty() {
                    self.session_id = Some(session_id.clone());
                }
                if !version.is_empty() {
                    self.cli_version = Some(version.clone());
                }
            }
            Event::Assistant {
                text,
                synthetic,
                error,
                ..
            } => {
                if error.is_some() {
                    self.assistant_error.clone_from(error);
                }
                if *synthetic && text.contains(NOT_LOGGED_IN) {
                    self.saw_not_logged_in = true;
                }
            }
            Event::Result(info) => {
                if info.result.contains(NOT_LOGGED_IN) {
                    self.saw_not_logged_in = true;
                }
                self.result = Some(info.clone());
            }
            Event::Unknown { kind } => {
                self.unknown_events += 1;
                if self.unknown_kinds.contains_key(kind)
                    || self.unknown_kinds.len() < MAX_UNKNOWN_KINDS
                {
                    let name: String = kind.chars().take(48).collect();
                    *self.unknown_kinds.entry(name).or_insert(0) += 1;
                }
            }
            Event::System { .. } | Event::Partial { .. } | Event::User { .. } => {}
        }
    }

    pub fn record_error(&mut self, error: ParseError) {
        match error {
            ParseError::TooLong => self.too_long = true,
            ParseError::NotJson | ParseError::NotObject => self.bad_lines += 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNAUTH: &str = include_str!("../fixtures/stream/real-unauth.jsonl");
    const NOTFOUND: &str = include_str!("../fixtures/stream/real-resume-notfound.jsonl");
    const TURN: &str = include_str!("../fixtures/stream/doc-text-turn.jsonl");

    fn summarize(text: &str) -> Summary {
        let mut s = Summary::default();
        for line in text.lines() {
            match parse_line(line) {
                Ok(e) => s.record(&e),
                Err(e) => s.record_error(e),
            }
        }
        s
    }

    #[test]
    fn real_logged_out_stream_has_the_observed_shape() {
        let s = summarize(UNAUTH);
        assert_eq!(s.cli_version.as_deref(), Some("2.1.322"));
        assert!(s.session_id.is_some());
        assert_eq!(s.bad_lines, 0);
        assert!(s.saw_not_logged_in);
        assert_eq!(s.assistant_error.as_deref(), Some("authentication_failed"));
        let r = s.result.expect("result");
        assert!(r.is_error);
        assert_eq!(r.terminal_reason.as_deref(), Some("api_error"));
        assert_eq!(r.api_error_status, None);
    }

    #[test]
    fn real_unknown_session_result_carries_its_errors() {
        let s = summarize(NOTFOUND);
        let r = s.result.expect("result");
        assert!(r.is_error);
        assert_eq!(r.subtype, "error_during_execution");
        assert!(r.errors.iter().any(|e| e.contains(SESSION_NOT_FOUND)));
    }

    #[test]
    fn unknown_events_are_kept_and_counted_not_dropped() {
        let s = summarize(TURN);
        assert_eq!(s.unknown_events, 2);
        assert_eq!(
            s.unknown_kinds.get("future_event_kind_we_do_not_know"),
            Some(&2)
        );
        assert_eq!(s.bad_lines, 0);
    }

    #[test]
    fn partial_text_and_tool_blocks_parse() {
        let mut deltas = Vec::new();
        let mut tools = Vec::new();
        let mut results = Vec::new();
        for line in TURN.lines() {
            match parse_line(line).expect("line") {
                Event::Partial {
                    text_delta: Some(t),
                } => deltas.push(t),
                Event::Assistant { tools: t, .. } => tools.extend(t),
                Event::User { results: r } => results.extend(r),
                _ => {}
            }
        }
        assert_eq!(deltas, ["Hel", "lo"]);
        assert_eq!(tools[0].name, "Read");
        assert_eq!(results[0].tool_use_id, tools[0].id);
        assert!(!results[0].is_error);
    }

    #[test]
    fn cost_and_tokens_are_none_when_absent_never_zero() {
        let Event::Result(r) =
            parse_line(r#"{"type":"result","is_error":false,"result":"x"}"#).unwrap()
        else {
            panic!("not a result");
        };
        assert_eq!(r.total_cost_usd, None);
        assert_eq!(r.input_tokens, None);
        assert_eq!(r.output_tokens, None);
    }

    #[test]
    fn bad_lines_are_typed() {
        assert_eq!(parse_line("not json"), Err(ParseError::NotJson));
        assert_eq!(parse_line("[1,2]"), Err(ParseError::NotObject));
        assert_eq!(parse_line("42"), Err(ParseError::NotObject));
        let big = " ".repeat(MAX_LINE + 1);
        assert_eq!(parse_line(&big), Err(ParseError::TooLong));
    }

    #[test]
    fn a_line_of_exactly_the_cap_is_not_too_long() {
        let mut line = String::from(r#"{"type":"x","pad":""#);
        let tail = r#""}"#;
        line.push_str(&"a".repeat(MAX_LINE - line.len() - tail.len()));
        line.push_str(tail);
        assert_eq!(line.len(), MAX_LINE);
        assert!(matches!(parse_line(&line), Ok(Event::Unknown { .. })));
    }

    #[test]
    fn unknown_kinds_are_capped() {
        let mut s = Summary::default();
        for i in 0..(MAX_UNKNOWN_KINDS + 10) {
            s.record(&Event::Unknown {
                kind: format!("k{i}"),
            });
        }
        assert_eq!(s.unknown_events, MAX_UNKNOWN_KINDS + 10);
        assert_eq!(s.unknown_kinds.len(), MAX_UNKNOWN_KINDS);
    }
}
