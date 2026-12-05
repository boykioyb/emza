//! `system.health` (contract 13, ADR-0019): what a daemon says about itself to its supervisor.
//!
//! One request, one reply, nothing else. The reply is built from numbers the daemon keeps in
//! atomics, never from the command inbox of its worker: a worker that is busy (a long migration,
//! a provider write that waits for its timeout) must still be told apart from one that is stuck,
//! and that is only possible if the answer does not wait for the worker.
//!
//! Rules of the reply:
//! - **Unknown is explicit.** A number the daemon does not have yet (the schema version before the
//!   database is open, the queue before the worker exists) is absent, never `0`. `provider` has a
//!   wire value for it, [`ProviderHealth::Unknown`].
//! - **Nothing private.** No path, no environment, no text of a run, no provider name: a reply
//!   that fits in [`HEALTH_MAX_BYTES`] cannot hold them.
//! - **Additive.** A field added later is optional; a client ignores fields it does not know, and a
//!   `phase` or `provider` it does not know decodes to the `Unknown` variant instead of failing.

use serde::{Deserialize, Serialize};

/// Largest encoded [`Health`] a daemon may send, in bytes. The reply is a status line, not a
/// report: a supervisor polls it every few seconds and must be able to read it from a socket that
/// is under load.
pub const HEALTH_MAX_BYTES: usize = 1024;

/// Commands of the `system.*` family, a type of their own so that the UI's exhaustive matches on
/// [`crate::ThreadCommand`] and [`crate::Command`] do not change (contract 13).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", tag = "type")]
pub enum SystemCommand {
    /// What the daemon says about itself (ADR-0019). The `ack` carries `health` (`AckResult`). It
    /// is answered from numbers the daemon keeps in atomics, so it comes while the worker is busy
    /// or the daemon is still starting, and the daemon keeps room for it when every ordinary
    /// connection is taken. A daemon that predates it answers `invalid_request` "unknown command
    /// type".
    #[serde(rename = "system.health")]
    Health { request_id: String },
}

strict_tag!(SystemCommand);

/// Where the daemon is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthPhase {
    /// The socket is bound and the database lock is held; the store is opening or migrating and
    /// the provider is not started. `system.health` is answered at once; any other command waits
    /// for `ready` for a bounded time and is then refused as retryable (the wait is the daemon's
    /// to choose; a client must treat "not ready" as retryable).
    Starting,
    /// The store is open and the provider was started: commands are served.
    Ready,
    /// Stopping (a shutdown signal, or a failure the daemon is about to exit on). No new run is
    /// admitted.
    Draining,
    /// A phase this build does not know (a newer daemon).
    #[serde(other)]
    Unknown,
}

/// Whether the provider process can take a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderHealth {
    /// The provider process is there and was not seen to misbehave.
    Up,
    /// The provider process is gone, or broke the protocol: runs fail until the daemon restarts.
    Down,
    /// Not known: not started yet, or the provider cannot tell.
    #[serde(other)]
    Unknown,
}

/// One pooled provider session, deliberately without package/account identity: account names,
/// profile paths and environment never belong in health (ADR-0029).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderSessionHealth {
    /// Short daemon-local row id (`s-1`…), never an account, package, path or provider name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// Session-local provider state. Kept optional only so older additive rows still decode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<ProviderHealth>,
    pub alive: bool,
    pub active_runs: u32,
    pub queued_runs: u32,
}

fn zero(value: &u32) -> bool {
    *value == 0
}

/// The reply of `system.health`. Fields are only ever added, as optional ones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    /// Protocol namespace and major version the daemon speaks ([`crate::PROTO_VERSION`]).
    pub protocol: String,
    /// Version of the daemon build (`CARGO_PKG_VERSION`).
    pub daemon_version: String,
    /// Schema version of the open database; absent until it is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<u32>,
    pub phase: HealthPhase,
    /// Whether a new run would be admitted now. False while starting and draining, and after a
    /// failure the daemon will exit on.
    pub admitting: bool,
    pub provider: ProviderHealth,
    /// Runs waiting or running; absent until the worker exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue_depth: Option<u32>,
    /// Most runs the daemon holds at once; absent until the worker exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue_capacity: Option<u32>,
    /// Milliseconds since the worker last went round its loop; absent until its first round. A
    /// worker that is blocked (not slow: blocked) makes this grow while the reply still comes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_tick_age_ms: Option<u64>,
    /// Per-session rows, capped at the daemon-wide session cap. No account/package identity.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provider_sessions: Vec<ProviderSessionHealth>,
    /// How many live session rows were omitted by the row cap.
    #[serde(default, skip_serializing_if = "zero")]
    pub provider_sessions_omitted: u32,
    /// Milliseconds since the daemon process started (monotonic clock).
    pub uptime_ms: u64,
}

impl Health {
    /// A daemon that has just started and knows nothing yet: what a backend with no instruments
    /// of its own may say about itself without inventing a number.
    #[must_use]
    pub fn starting(daemon_version: &str, uptime_ms: u64) -> Self {
        Self {
            protocol: crate::PROTO_VERSION.to_owned(),
            daemon_version: daemon_version.to_owned(),
            schema_version: None,
            phase: HealthPhase::Starting,
            admitting: false,
            provider: ProviderHealth::Unknown,
            queue_depth: None,
            queue_capacity: None,
            last_tick_age_ms: None,
            provider_sessions: Vec::new(),
            provider_sessions_omitted: 0,
            uptime_ms,
        }
    }
}
