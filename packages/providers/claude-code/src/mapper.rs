//! One run's lines to SDK events, and the end of the run to exactly one terminal event.
//! Pure: no process, no clock of its own (the caller gives `now_ms`), so fixtures drive it.

use crate::parser::{self, Event, ParseError, ResultInfo, SESSION_NOT_FOUND, Summary};
use emza_sdk::{ProviderErrorKind, ProviderEvent, UsageSource};

/// Largest text one `Delta` line carries (the stdio line limit is 64 KiB).
pub const MAX_DELTA_BYTES: usize = 16 * 1024;
const MAX_TOOL_NAME_CHARS: usize = 64;
const MAX_OPEN_TOOLS: usize = 64;
const UNKNOWN_TOOL: &str = "unknown";

/// How the child ended, as far as the caller knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Exit {
    /// `None` when killed by a signal or not known.
    pub code: Option<i32>,
}

/// Why a run failed: the fixed code and the typed kind. Nothing the CLI wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Failure {
    pub code: &'static str,
    pub kind: ProviderErrorKind,
}

impl Failure {
    const fn of(kind: ProviderErrorKind) -> Self {
        Self {
            code: kind.code(),
            kind,
        }
    }

    pub const fn retryable(self) -> bool {
        matches!(
            self.kind,
            ProviderErrorKind::RateLimited | ProviderErrorKind::Network
        )
    }
}

/// Decide whether a finished run succeeded and, if not, the kind.
///
/// `auth_required` is the only kind with a stable signal here, and even that one is matched on text
/// (`Not logged in`, plan M3 4.1 and R2): it needs `is_error` plus either `terminal_reason ==
/// api_error` or the assistant message's `error == authentication_failed`. A failure that matches
/// nothing is `unknown`: it is not retried blindly and the account is not assumed signed in.
/// `rate_limited` and `billing` come only from `api_error_status` 429 and 402, which is documentation
/// of HTTP, not something seen from this CLI (`DocsOnly`).
///
/// # Errors
/// The [`Failure`] when the run did not complete.
pub fn classify(summary: &Summary, exit: Exit, stderr: &str) -> Result<(), Failure> {
    if summary.too_long {
        return Err(Failure {
            code: "line_too_long",
            kind: ProviderErrorKind::Unknown,
        });
    }
    let stderr_says_missing_session = stderr.contains(SESSION_NOT_FOUND);
    match &summary.result {
        Some(result) if !result.is_error => Ok(()),
        Some(result) => Err(Failure::of(error_kind(
            summary,
            result,
            stderr_says_missing_session,
        ))),
        None if stderr_says_missing_session => Err(Failure::of(ProviderErrorKind::SessionNotFound)),
        None if stderr.contains("unknown option") => {
            Err(Failure::of(ProviderErrorKind::CliUnsupportedVersion))
        }
        // The stream ended with no `result`: the CLI exited (or crashed) first.
        None => {
            let _ = exit;
            Err(Failure::of(ProviderErrorKind::CliExited))
        }
    }
}

fn error_kind(
    summary: &Summary,
    result: &ResultInfo,
    stderr_says_missing_session: bool,
) -> ProviderErrorKind {
    if stderr_says_missing_session || result.errors.iter().any(|e| e.contains(SESSION_NOT_FOUND)) {
        return ProviderErrorKind::SessionNotFound;
    }
    let by_text =
        summary.saw_not_logged_in && result.terminal_reason.as_deref() == Some("api_error");
    let by_field = summary.assistant_error.as_deref() == Some("authentication_failed");
    if by_text || by_field {
        return ProviderErrorKind::AuthRequired;
    }
    match result.api_error_status {
        Some(429) => ProviderErrorKind::RateLimited,
        Some(402) => ProviderErrorKind::Billing,
        _ => ProviderErrorKind::Unknown,
    }
}

/// Source label of the usage of a successful run (ADR-0002: `total_cost_usd` is a client-side
/// estimate). Without that number the tokens, if any, are the provider's own; with neither it is
/// `Unknown`.
pub fn usage_source(result: &ResultInfo) -> UsageSource {
    if result.total_cost_usd.is_some() {
        UsageSource::Estimate
    } else if result.input_tokens.is_some() || result.output_tokens.is_some() {
        UsageSource::Provider
    } else {
        UsageSource::Unknown
    }
}

/// State of one run.
#[derive(Debug)]
pub struct RunMapper {
    run_id: String,
    bound: bool,
    /// Text of the current message already went out as partial deltas.
    partial_in_message: bool,
    /// Tool uses seen and not yet answered: id, name, `at_ms` of the start.
    open_tools: Vec<(String, String, u64)>,
    finished: bool,
    pub summary: Summary,
}

impl RunMapper {
    pub fn new(run_id: &str) -> Self {
        Self {
            run_id: run_id.to_owned(),
            bound: false,
            partial_in_message: false,
            open_tools: Vec::new(),
            finished: false,
            summary: Summary::default(),
        }
    }

    pub fn started(&self, now_ms: u64) -> ProviderEvent {
        ProviderEvent::Started {
            run_id: self.run_id.clone(),
            at_ms: now_ms,
        }
    }

    /// Feed one stdout line. Blank lines are ignored.
    pub fn feed(&mut self, line: &str, now_ms: u64) -> Vec<ProviderEvent> {
        if self.finished || self.summary.too_long || line.trim().is_empty() {
            return Vec::new();
        }
        match parser::parse_line(line) {
            Err(error) => {
                self.summary.record_error(error);
                Vec::new()
            }
            Ok(event) => {
                self.summary.record(&event);
                self.map(&event, now_ms)
            }
        }
    }

    /// Feed a typed failure of the reader (a line the reader refused to hold).
    pub fn feed_error(&mut self, error: ParseError) {
        self.summary.record_error(error);
    }

    fn map(&mut self, event: &Event, now_ms: u64) -> Vec<ProviderEvent> {
        let mut out = Vec::new();
        match event {
            Event::Init { session_id, .. } => self.bind(session_id, now_ms, &mut out),
            Event::Partial { text_delta } => {
                if let Some(text) = text_delta.as_deref().filter(|t| !t.is_empty()) {
                    self.partial_in_message = true;
                    self.deltas(text, now_ms, &mut out);
                }
            }
            Event::Assistant {
                text,
                tools,
                synthetic,
                ..
            } => {
                // The synthetic message is the CLI's own error text; it is classified, not shown.
                if !*synthetic {
                    if !self.partial_in_message && !text.is_empty() {
                        self.deltas(text, now_ms, &mut out);
                    }
                    for tool in tools {
                        let name = bounded_name(&tool.name);
                        if self.open_tools.len() < MAX_OPEN_TOOLS {
                            self.open_tools
                                .push((tool.id.clone(), name.clone(), now_ms));
                        }
                        out.push(ProviderEvent::ToolStarted {
                            run_id: self.run_id.clone(),
                            at_ms: now_ms,
                            tool: name,
                        });
                    }
                }
                self.partial_in_message = false;
            }
            Event::User { results } => {
                for result in results {
                    let at = self
                        .open_tools
                        .iter()
                        .position(|(id, _, _)| *id == result.tool_use_id);
                    let (tool, duration_ms) = match at {
                        Some(i) => {
                            let (_, name, started) = self.open_tools.remove(i);
                            (name, Some(now_ms.saturating_sub(started)))
                        }
                        None => (UNKNOWN_TOOL.to_owned(), None),
                    };
                    out.push(ProviderEvent::ToolFinished {
                        run_id: self.run_id.clone(),
                        at_ms: now_ms,
                        tool,
                        duration_ms,
                        ok: !result.is_error,
                    });
                }
            }
            Event::Result(info) => {
                if let Some(id) = info.session_id.as_deref() {
                    self.bind(id, now_ms, &mut out);
                }
            }
            Event::System { .. } | Event::Unknown { .. } => {}
        }
        out
    }

    fn bind(&mut self, session_id: &str, now_ms: u64, out: &mut Vec<ProviderEvent>) {
        if self.bound || session_id.is_empty() || !valid_native_session(session_id) {
            return;
        }
        self.bound = true;
        out.push(ProviderEvent::SessionBound {
            run_id: self.run_id.clone(),
            at_ms: now_ms,
            native_session: session_id.to_owned(),
        });
    }

    fn deltas(&self, text: &str, now_ms: u64, out: &mut Vec<ProviderEvent>) {
        let mut rest = text;
        while !rest.is_empty() {
            let mut cut = rest.len().min(MAX_DELTA_BYTES);
            while !rest.is_char_boundary(cut) {
                cut -= 1;
            }
            let (head, tail) = rest.split_at(cut);
            out.push(ProviderEvent::Delta {
                run_id: self.run_id.clone(),
                at_ms: now_ms,
                text: head.to_owned(),
            });
            rest = tail;
        }
    }

    /// The end of the run: exactly one terminal event (after `Usage` on success). Calling it again
    /// returns nothing.
    pub fn finish(
        &mut self,
        exit: Exit,
        stderr: &str,
        interrupted: bool,
        now_ms: u64,
    ) -> Vec<ProviderEvent> {
        if self.finished {
            return Vec::new();
        }
        self.finished = true;
        let run_id = self.run_id.clone();
        if interrupted {
            return vec![ProviderEvent::Interrupted {
                run_id,
                at_ms: now_ms,
            }];
        }
        match classify(&self.summary, exit, stderr) {
            Ok(()) => {
                let mut out = Vec::new();
                if let Some(result) = &self.summary.result {
                    out.push(ProviderEvent::Usage {
                        run_id: run_id.clone(),
                        at_ms: now_ms,
                        input: result.input_tokens,
                        output: result.output_tokens,
                        source: usage_source(result),
                    });
                }
                out.push(ProviderEvent::Completed {
                    run_id,
                    at_ms: now_ms,
                });
                out
            }
            Err(failure) => vec![failed(&run_id, failure, now_ms)],
        }
    }
}

/// A `Failed` event with the fixed sentence of its kind.
pub fn failed(run_id: &str, failure: Failure, now_ms: u64) -> ProviderEvent {
    ProviderEvent::Failed {
        run_id: run_id.to_owned(),
        at_ms: now_ms,
        code: failure.code.to_owned(),
        message: failure.kind.message().to_owned(),
        retryable: failure.retryable(),
        kind: Some(failure.kind),
    }
}

/// A `Failed` for a fault that has a code of its own and no CLI kind (bad option, busy, env).
pub fn failed_plain(run_id: &str, code: &str, message: &str, now_ms: u64) -> ProviderEvent {
    ProviderEvent::Failed {
        run_id: run_id.to_owned(),
        at_ms: now_ms,
        code: code.to_owned(),
        message: message.to_owned(),
        retryable: false,
        kind: None,
    }
}

/// A session id the host may keep and give back: short, plain characters, never starts with `-`.
pub fn valid_native_session(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && !id.starts_with('-')
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn bounded_name(name: &str) -> String {
    if name.is_empty() {
        return UNKNOWN_TOOL.to_owned();
    }
    name.chars()
        .filter(|c| !c.is_control())
        .take(MAX_TOOL_NAME_CHARS)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNAUTH: &str = include_str!("../fixtures/stream/real-unauth.jsonl");
    const NOTFOUND: &str = include_str!("../fixtures/stream/real-resume-notfound.jsonl");
    const NOTFOUND_STDERR: &str =
        include_str!("../fixtures/stream/real-resume-notfound.stderr.txt");
    const TURN: &str = include_str!("../fixtures/stream/doc-text-turn.jsonl");

    fn run(text: &str, exit: Option<i32>, stderr: &str, interrupted: bool) -> Vec<ProviderEvent> {
        let mut m = RunMapper::new("r1");
        let mut events = Vec::new();
        for (i, line) in text.lines().enumerate() {
            events.extend(m.feed(line, i as u64));
        }
        events.extend(m.finish(Exit { code: exit }, stderr, interrupted, 99));
        events
    }

    fn failure_of(events: &[ProviderEvent]) -> (String, Option<ProviderErrorKind>, bool) {
        match events.last().expect("terminal") {
            ProviderEvent::Failed {
                code,
                kind,
                retryable,
                ..
            } => (code.clone(), *kind, *retryable),
            other => panic!("not failed: {other:?}"),
        }
    }

    #[test]
    fn logged_out_is_auth_required_with_a_fixed_message() {
        let events = run(UNAUTH, Some(1), "", false);
        let (code, kind, retryable) = failure_of(&events);
        assert_eq!(kind, Some(ProviderErrorKind::AuthRequired));
        assert_eq!(code, "auth_required");
        assert!(!retryable);
        let ProviderEvent::Failed { message, .. } = events.last().unwrap() else {
            panic!();
        };
        assert!(
            !message.contains("Not logged in"),
            "CLI text must not be forwarded"
        );
        // No text from the synthetic message reaches the user as a delta.
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, ProviderEvent::Delta { .. }))
        );
    }

    #[test]
    fn logged_out_stream_binds_its_session_once_before_the_terminal_event() {
        let events = run(UNAUTH, Some(1), "", false);
        let bound: Vec<_> = events
            .iter()
            .filter(|e| matches!(e, ProviderEvent::SessionBound { .. }))
            .collect();
        assert_eq!(bound.len(), 1);
        assert!(matches!(events[0], ProviderEvent::SessionBound { .. }));
    }

    #[test]
    fn not_logged_in_text_alone_without_error_context_is_not_auth_required() {
        let line = r#"{"type":"result","subtype":"success","is_error":true,"terminal_reason":"model_error","result":"Not logged in","session_id":"s1"}"#;
        let events = run(line, Some(1), "", false);
        assert_eq!(failure_of(&events).1, Some(ProviderErrorKind::Unknown));
    }

    #[test]
    fn not_logged_in_with_api_error_reason_is_auth_required_even_without_the_assistant_field() {
        let line = r#"{"type":"result","subtype":"success","is_error":true,"terminal_reason":"api_error","result":"Not logged in · Please run /login","session_id":"s1"}"#;
        assert_eq!(
            failure_of(&run(line, Some(1), "", false)).1,
            Some(ProviderErrorKind::AuthRequired)
        );
    }

    #[test]
    fn unknown_session_is_session_not_found_from_stream_and_from_stderr() {
        let events = run(NOTFOUND, Some(1), "", false);
        assert_eq!(
            failure_of(&events).1,
            Some(ProviderErrorKind::SessionNotFound)
        );
        // stdout empty (json mode), stderr only.
        let events = run("", Some(1), NOTFOUND_STDERR, false);
        assert_eq!(
            failure_of(&events).1,
            Some(ProviderErrorKind::SessionNotFound)
        );
    }

    #[test]
    fn a_successful_turn_maps_to_started_deltas_tools_usage_completed() {
        let events = run(TURN, Some(0), "", false);
        let kinds: Vec<&str> = events
            .iter()
            .map(|e| match e {
                ProviderEvent::SessionBound { .. } => "bound",
                ProviderEvent::Delta { .. } => "delta",
                ProviderEvent::ToolStarted { .. } => "tool_started",
                ProviderEvent::ToolFinished { .. } => "tool_finished",
                ProviderEvent::Usage { .. } => "usage",
                ProviderEvent::Completed { .. } => "completed",
                other => panic!("unexpected {other:?}"),
            })
            .collect();
        // The assistant text repeats the partial deltas, so it is not sent a second time.
        assert_eq!(
            kinds,
            [
                "bound",
                "delta",
                "delta",
                "tool_started",
                "tool_finished",
                "usage",
                "completed"
            ]
        );
        let ProviderEvent::Usage {
            source,
            input,
            output,
            ..
        } = &events[events.len() - 2]
        else {
            panic!();
        };
        assert_eq!(*source, UsageSource::Estimate);
        assert_eq!((*input, *output), (Some(10), Some(5)));
        let ProviderEvent::ToolFinished { tool, ok, .. } = &events[4] else {
            panic!();
        };
        assert_eq!(tool, "Read");
        assert!(*ok);
    }

    #[test]
    fn without_partial_messages_the_assistant_text_is_the_delta() {
        let text = r#"{"type":"system","subtype":"init","session_id":"s1"}
{"type":"assistant","message":{"model":"m","content":[{"type":"text","text":"Xin chào"}]}}
{"type":"result","is_error":false,"result":"Xin chào","session_id":"s1"}"#;
        let events = run(text, Some(0), "", false);
        let ProviderEvent::Delta { text, .. } = &events[1] else {
            panic!("{events:?}");
        };
        assert_eq!(text, "Xin chào");
    }

    #[test]
    fn missing_cost_is_a_none_usage_with_unknown_source_not_zero() {
        let text = r#"{"type":"result","is_error":false,"result":"x","session_id":"s1"}"#;
        let events = run(text, Some(0), "", false);
        assert!(events.iter().any(|e| matches!(
            e,
            ProviderEvent::Usage {
                input: None,
                output: None,
                source: UsageSource::Unknown,
                ..
            }
        )));
    }

    #[test]
    fn a_stream_that_ends_without_a_result_is_cli_exited() {
        let events = run(
            r#"{"type":"system","subtype":"init","session_id":"s1"}"#,
            Some(0),
            "",
            false,
        );
        assert_eq!(failure_of(&events).1, Some(ProviderErrorKind::CliExited));
        let events = run("", Some(137), "", false);
        assert_eq!(failure_of(&events).1, Some(ProviderErrorKind::CliExited));
    }

    #[test]
    fn an_unrecognised_option_is_cli_unsupported_version() {
        let events = run("", Some(1), "error: unknown option '--foo'\n", false);
        assert_eq!(
            failure_of(&events).1,
            Some(ProviderErrorKind::CliUnsupportedVersion)
        );
    }

    #[test]
    fn interrupt_wins_over_everything_and_there_is_one_terminal_event() {
        let mut m = RunMapper::new("r1");
        let out = m.finish(Exit { code: None }, "", true, 5);
        assert_eq!(
            out,
            [ProviderEvent::Interrupted {
                run_id: "r1".into(),
                at_ms: 5
            }]
        );
        assert!(m.finish(Exit { code: Some(0) }, "", false, 6).is_empty());
    }

    #[test]
    fn too_long_line_fails_the_run_with_a_typed_code() {
        let mut m = RunMapper::new("r1");
        m.feed_error(ParseError::TooLong);
        assert!(
            m.feed(r#"{"type":"result","is_error":false}"#, 1)
                .is_empty()
        );
        let out = m.finish(Exit { code: None }, "", false, 2);
        let (code, kind, _) = failure_of(&out);
        assert_eq!(code, "line_too_long");
        assert_eq!(kind, Some(ProviderErrorKind::Unknown));
    }

    #[test]
    fn non_json_lines_are_counted_and_do_not_stop_the_run() {
        let mut m = RunMapper::new("r1");
        assert!(m.feed("warning: something", 1).is_empty());
        m.feed(
            r#"{"type":"result","is_error":false,"result":"ok","session_id":"s1"}"#,
            2,
        );
        assert_eq!(m.summary.bad_lines, 1);
        let out = m.finish(Exit { code: Some(0) }, "", false, 3);
        assert!(matches!(out.last(), Some(ProviderEvent::Completed { .. })));
    }

    #[test]
    fn api_error_status_maps_only_429_and_402() {
        for (status, kind) in [
            (429, ProviderErrorKind::RateLimited),
            (402, ProviderErrorKind::Billing),
            (500, ProviderErrorKind::Unknown),
        ] {
            let line = format!(
                r#"{{"type":"result","is_error":true,"terminal_reason":"api_error","api_error_status":{status},"result":"x","session_id":"s1"}}"#
            );
            assert_eq!(failure_of(&run(&line, Some(1), "", false)).1, Some(kind));
        }
        let (_, _, retryable) = failure_of(&run(
            r#"{"type":"result","is_error":true,"api_error_status":429,"result":"x"}"#,
            Some(1),
            "",
            false,
        ));
        assert!(retryable);
    }

    #[test]
    fn long_text_is_split_on_char_boundaries_under_the_line_limit() {
        let big = "é".repeat(MAX_DELTA_BYTES);
        let line = format!(
            r#"{{"type":"stream_event","event":{{"type":"content_block_delta","delta":{{"type":"text_delta","text":"{big}"}}}}}}"#
        );
        let mut m = RunMapper::new("r1");
        let events = m.feed(&line, 1);
        assert!(events.len() >= 2);
        let mut joined = String::new();
        for e in &events {
            let ProviderEvent::Delta { text, .. } = e else {
                panic!()
            };
            assert!(text.len() <= MAX_DELTA_BYTES);
            joined.push_str(text);
        }
        assert_eq!(joined, big);
    }

    #[test]
    fn session_ids_that_look_like_flags_are_not_bound() {
        let mut m = RunMapper::new("r1");
        let out = m.feed(
            r#"{"type":"system","subtype":"init","session_id":"--model"}"#,
            1,
        );
        assert!(out.is_empty());
    }
}
