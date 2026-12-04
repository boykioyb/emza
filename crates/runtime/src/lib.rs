//! Daemon-owned run orchestration. Wire conversion is injected at the composition boundary.

mod service;

pub use emza_domain::run::{RunEvent, RunState};
pub use service::{
    MAX_TEXT_JSON_BYTES, RunClock, RunEnvelope, RunEventEncoder, RunOutput, RunService, Timestamp,
    json_escaped_len,
};
