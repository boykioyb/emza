//! Wire protocol P10: newline-delimited JSON frames (POC; ADR-0004 candidate is gRPC, not decided here).
use serde::{Deserialize, Serialize};

pub const PROTO_VERSION: u32 = 1;
pub const MAX_FRAME: usize = 64 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Req {
    Hello {
        min: u32,
        max: u32,
    },
    /// `key` = idempotency key: the same key never creates a second job.
    StartJob {
        key: String,
        ticks: u64,
        interval_ms: u64,
    },
    /// Replay events with cursor > `after`, then stream live.
    Subscribe {
        after: u64,
    },
    Status,
    Ping {
        n: u64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Event {
    pub cursor: u64,
    pub job: String,
    pub kind: String, // "tick" | "done"
    pub tick: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JobInfo {
    pub key: String,
    pub ticks_done: u64,
    pub ticks_total: u64,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Resp {
    HelloOk {
        version: u32,
        epoch: u64,
        principal: String,
    },
    JobStarted {
        key: String,
        created: bool,
    },
    Event(Event),
    /// Requested cursor is older than the retained log: client must resync from a snapshot.
    Gap {
        requested_after: u64,
        oldest: u64,
        latest: u64,
    },
    /// Requested cursor is newer than anything the daemon has: wrong epoch / stale client state.
    /// The client must drop its cursor and resync from a `status` snapshot; never treated as caught up.
    FutureCursor {
        requested_after: u64,
        latest: u64,
        epoch: u64,
    },
    CaughtUp {
        cursor: u64,
    },
    Status {
        epoch: u64,
        latest: u64,
        oldest: u64,
        jobs: Vec<JobInfo>,
        requests_total: u64,
        tls_rejected: u64,
    },
    Pong {
        n: u64,
    },
    Error {
        code: String,
    },
}
