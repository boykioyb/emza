//! Maps recorded P02 (Claude Code stream-json) and P03 (Codex app-server JSONL) fixtures to
//! provider-neutral items. Unknown line types are skipped and counted, never fatal.

use serde_json::Value;

/// One replayable item taken from a recorded fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Delta(String),
    /// Terminal marker seen in the recording (`result` / `turn/completed`).
    End {
        interrupted: bool,
    },
}

/// Result of mapping one fixture file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Replay {
    pub items: Vec<Item>,
    /// Lines that parsed as JSON but are not mapped (init, assistant summary, unknown kinds).
    pub skipped: usize,
    /// Lines that were not valid JSON.
    pub invalid: usize,
}

/// P02: `stream_event/content_block_delta/text_delta` becomes a delta; `result` ends the run.
pub fn from_claude_stream(raw: &str) -> Replay {
    let mut out = Replay::default();
    for line in raw.lines().filter(|l| !l.trim().is_empty()) {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            out.invalid += 1;
            continue;
        };
        match v.get("type").and_then(Value::as_str) {
            Some("stream_event") => {
                let text = v
                    .pointer("/event/delta/text")
                    .and_then(Value::as_str)
                    .filter(|_| {
                        v.pointer("/event/delta/type").and_then(Value::as_str) == Some("text_delta")
                    });
                match text {
                    Some(t) => out.items.push(Item::Delta(t.to_owned())),
                    None => out.skipped += 1,
                }
            }
            Some("result") => out.items.push(Item::End { interrupted: false }),
            _ => out.skipped += 1,
        }
    }
    out
}

/// P03: `receive` lines with `item/agentMessage/delta` become deltas; `turn/completed` ends it.
pub fn from_codex_jsonl(raw: &str) -> Replay {
    let mut out = Replay::default();
    for line in raw.lines().filter(|l| !l.trim().is_empty()) {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            out.invalid += 1;
            continue;
        };
        let Some(rx) = v.get("receive") else {
            out.skipped += 1;
            continue;
        };
        match rx.get("method").and_then(Value::as_str) {
            Some("item/agentMessage/delta") => {
                match rx.pointer("/params/delta").and_then(Value::as_str) {
                    Some(t) => out.items.push(Item::Delta(t.to_owned())),
                    None => out.skipped += 1,
                }
            }
            Some("turn/completed") => {
                let interrupted = rx.pointer("/params/turn/status").and_then(Value::as_str)
                    == Some("interrupted");
                out.items.push(Item::End { interrupted });
            }
            _ => out.skipped += 1,
        }
    }
    out
}

/// Fixtures compiled into the binary so the mock needs no files at runtime.
pub const P02_STREAM: &str = include_str!("../fixtures/p02-claude-stream.jsonl");
pub const P02_LONG: &str = include_str!("../fixtures/p02-claude-long.jsonl");
pub const P03_STREAM_INTERRUPT: &str = include_str!("../fixtures/p03-codex-stream-interrupt.jsonl");
