//! Offline JSONL adapter for the locally generated Codex 0.167.0 protocol.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Value, json};

const MAX_LINE_BYTES: usize = 1024 * 1024;
const MAX_STREAM_BYTES: usize = 1024 * 1024;
const MAX_MESSAGE_ITEMS: usize = 128;
const AUTH_ERROR: &str = "codex account authentication required to read rate limits";

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    FrameTooLarge,
    InvalidFrame,
    MissingReply,
    MismatchedReply,
    MismatchedTurn,
    AlreadyFinished,
    StreamLimit,
    InvalidStatus,
    AuthRequired,
    Rpc(i64),
}

fn frame(line: &str) -> Result<Value, Error> {
    if line.len() > MAX_LINE_BYTES {
        return Err(Error::FrameTooLarge);
    }
    let value: Value = serde_json::from_str(line).map_err(|_| Error::InvalidFrame)?;
    if value.is_object() {
        Ok(value)
    } else {
        Err(Error::InvalidFrame)
    }
}

fn decode<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, Error> {
    serde_json::from_value(value).map_err(|_| Error::InvalidFrame)
}

/// Decode a reply matching the request ID. Known authentication errors are
/// version-specific. Unknown RPC failures retain the code only.
pub fn reply(id: u64, line: &str) -> Result<Value, Error> {
    decode_reply(id, frame(line)?)
}

fn decode_reply(id: u64, mut message: Value) -> Result<Value, Error> {
    if message["id"].as_u64() != Some(id) || message.get("method").is_some() {
        return Err(Error::MismatchedReply);
    }
    let result = message.get_mut("result").map(Value::take);
    let error = message.get_mut("error").map(Value::take);
    match (result, error) {
        (Some(result), None) => Ok(result),
        (None, Some(error)) => {
            let code = error["code"].as_i64().ok_or(Error::InvalidFrame)?;
            if code == -32600 && error["message"].as_str() == Some(AUTH_ERROR) {
                Err(Error::AuthRequired)
            } else {
                Err(Error::Rpc(code))
            }
        }
        _ => Err(Error::InvalidFrame),
    }
}

/// Read a single in-flight RPC reply across at most 64 JSONL frames.
/// Unsolicited notifications do not complete the request. Parallel replies
/// and server requests are outside this offline adapter's scope.
pub fn reply_from_lines<'a>(
    id: u64,
    lines: impl IntoIterator<Item = &'a str>,
) -> Result<Value, Error> {
    for line in lines.into_iter().take(64) {
        let message = frame(line)?;
        if message.get("id").is_none() && message["method"].is_string() {
            continue;
        }
        return decode_reply(id, message);
    }
    Err(Error::MissingReply)
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProviderCapabilities {
    pub image_generation: bool,
    pub web_search: bool,
}

pub fn capabilities_request(id: u64) -> Value {
    json!({"id": id, "method": "modelProvider/capabilities/read", "params": {}})
}

pub fn capabilities<'a>(
    id: u64,
    lines: impl IntoIterator<Item = &'a str>,
) -> Result<ProviderCapabilities, Error> {
    decode(reply_from_lines(id, lines)?)
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    InProgress,
    Completed,
    Interrupted,
    Failed,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Turn {
    pub id: String,
    pub status: Status,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TurnEvent {
    thread_id: String,
    turn: Turn,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Delta {
    thread_id: String,
    turn_id: String,
    item_id: String,
    delta: String,
}

/// Track one active turn. The caller supplies only server notifications.
pub struct Stream {
    thread_id: String,
    turn: Turn,
    items: BTreeMap<String, String>,
    bytes: usize,
}

impl Stream {
    /// Create a stream from a matching `turn/started` notification.
    pub fn start(line: &str) -> Result<Self, Error> {
        let mut message = frame(line)?;
        if message["method"] != "turn/started" || message.get("id").is_some() {
            return Err(Error::InvalidFrame);
        }
        let event: TurnEvent = decode(message["params"].take())?;
        if event.turn.status != Status::InProgress {
            return Err(Error::InvalidStatus);
        }
        Ok(Self {
            thread_id: event.thread_id,
            turn: event.turn,
            items: BTreeMap::new(),
            bytes: 0,
        })
    }

    pub fn status(&self) -> Status {
        self.turn.status
    }

    pub fn text(&self, item_id: &str) -> Option<&str> {
        self.items.get(item_id).map(String::as_str)
    }

    /// Return the interrupt request for this turn. Completion still comes
    /// from the terminal notification, even after a successful RPC reply.
    pub fn interrupt(&self, id: u64) -> Result<Value, Error> {
        if self.status() != Status::InProgress {
            return Err(Error::AlreadyFinished);
        }
        Ok(json!({
            "id": id, "method": "turn/interrupt",
            "params": {"threadId": self.thread_id, "turnId": self.turn.id},
        }))
    }

    /// Apply a delta or completion for this turn. Other notification types
    /// can be ignored safely. Messages with RPC IDs belong to the RPC handler.
    pub fn apply(&mut self, line: &str) -> Result<(), Error> {
        let mut message = frame(line)?;
        if message.get("id").is_some() {
            return Err(Error::InvalidFrame);
        }
        let method = message["method"].as_str().ok_or(Error::InvalidFrame)?;
        match method {
            "item/agentMessage/delta" => {
                let event: Delta = decode(message["params"].take())?;
                self.check_active(&event.thread_id, &event.turn_id)?;
                let mut bytes = self.bytes + event.delta.len();
                if !self.items.contains_key(&event.item_id) {
                    bytes += event.item_id.len();
                    if self.items.len() >= MAX_MESSAGE_ITEMS {
                        return Err(Error::StreamLimit);
                    }
                }
                if bytes > MAX_STREAM_BYTES {
                    return Err(Error::StreamLimit);
                }
                self.items
                    .entry(event.item_id)
                    .or_default()
                    .push_str(&event.delta);
                self.bytes = bytes;
            }
            "turn/completed" => {
                let event: TurnEvent = decode(message["params"].take())?;
                self.check_active(&event.thread_id, &event.turn.id)?;
                if event.turn.status == Status::InProgress {
                    return Err(Error::InvalidStatus);
                }
                self.turn = event.turn;
            }
            _ => {}
        }
        Ok(())
    }

    fn check_active(&self, thread_id: &str, turn_id: &str) -> Result<(), Error> {
        if self.thread_id != thread_id || self.turn.id != turn_id {
            return Err(Error::MismatchedTurn);
        }
        if self.status() != Status::InProgress {
            return Err(Error::AlreadyFinished);
        }
        Ok(())
    }
}

pub fn resume(id: u64, thread_id: &str) -> Value {
    json!({"id": id, "method": "thread/resume", "params": {"threadId": thread_id}})
}

#[derive(Debug, Deserialize)]
pub struct Thread {
    pub id: String,
    pub turns: Vec<Turn>,
}

pub fn resumed(id: u64, thread_id: &str, line: &str) -> Result<Thread, Error> {
    let mut result = reply(id, line)?;
    let thread: Thread = decode(result["thread"].take())?;
    if thread.id != thread_id {
        return Err(Error::MismatchedReply);
    }
    Ok(thread)
}
