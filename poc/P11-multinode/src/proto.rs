use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Wire protocol version; a mismatch is refused explicitly (node exit 76).
pub const PROTO_VER: u32 = 1;

/// Enrollment channel: TLS (server auth only) — the node has no cert yet.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EnrollReq {
    #[serde(default)]
    pub ver: u32,
    pub token: String,
    pub node_id: String,
    pub caps: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum EnrollResp {
    Ok { cert: Vec<u8>, key: Vec<u8> },
    Error { code: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JobSpec {
    pub id: String,
    pub requires: Vec<String>,
    pub work_ms: u64,
    pub units: u64,
    pub account: String,
}

/// Node channel: mTLS. Identity = the client certificate, not a field in the message.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum NodeReq {
    Heartbeat {
        #[serde(default)]
        ver: u32,
        seq: u64,
        /// cumulative usage per account, as measured by the node (replaced, never added, by the control plane)
        usage: BTreeMap<String, u64>,
        known_jobs: Vec<String>,
        finished_jobs: Vec<String>,
    },
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum NodeResp {
    HbOk { assign: Vec<JobSpec> },
    Error { code: String },
}

/// Admin channel: UDS 0600 (same-uid), used by tests/operator.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum AdminReq {
    IssueToken { ttl_ms: u64 },
    AssignJob { job: JobSpec },
    Revoke { node_id: String },
    Status,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NodeInfo {
    pub id: String,
    /// "online" | "unavailable" | "revoked"
    pub state: String,
    pub caps: Vec<String>,
    pub hb_count: u64,
    pub last_hb_age_ms: u64,
    pub unavailable_at_ns: Option<u64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JobInfo {
    pub id: String,
    pub node: String,
    /// "assigned" | "done" | "orphaned" (node unavailable/revoked before finishing; NOT rescheduled — P12)
    pub state: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum AdminResp {
    Token { token: String },
    Assigned { node: String, created: bool },
    NoNode { reason: String },
    Revoked { revoke_ts_ns: u64 },
    Status(Box<StatusInfo>),
    Error { code: String },
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct StatusInfo {
    pub nodes: Vec<NodeInfo>,
    pub jobs: Vec<JobInfo>,
    /// account -> sum over nodes of the latest cumulative usage each node reported
    pub quota: BTreeMap<String, u64>,
    pub enroll_ok: u64,
    pub enroll_rejected: u64,
    pub handshake_rejected: u64,
    pub requests_total: u64,
    pub revoke_ts_ns: u64,
    pub first_reject_after_revoke_ns: u64,
}
