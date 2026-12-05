//! What the daemon knows about itself while it runs, for `system.health` (contract 13, ADR-0019),
//! and the exit code it ends with.
//!
//! Everything here is an atomic. The worker writes it on every round of its loop; the health reply
//! reads it. Nothing in this file waits for the worker, so a worker that is blocked (a provider
//! write that waits for its timeout, a long migration) can be told apart from one that is stuck:
//! the reply still comes, and `last_tick_age_ms` grows.
//!
//! Counters are independent of each other and nothing is derived from two of them at once, so
//! relaxed ordering is enough: a reader may see a phase a moment before a number that goes with
//! it, never a torn value.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::time::Instant;

use emza_protocol::{Health, HealthPhase, ProviderHealth, ProviderSessionHealth};

const STARTING: u8 = 0;
const READY: u8 = 1;
const DRAINING: u8 = 2;

const PROVIDER_UNKNOWN: u8 = 0;
const PROVIDER_UP: u8 = 1;
const PROVIDER_DOWN: u8 = 2;

/// The daemon's live state. Built when the process starts (phase `starting`); shared between the
/// worker thread, the connection threads that answer `system.health`, and `main`.
#[derive(Debug)]
pub struct DaemonState {
    started: Instant,
    phase: AtomicU8,
    admitting: AtomicBool,
    provider: AtomicU8,
    /// The provider broke the protocol (an event the run could not take back). Sticky until the
    /// daemon restarts: its session is in a state the daemon cannot repair (no respawn in M2).
    provider_tainted: AtomicBool,
    /// Schema version of the open database; 0 until it is open (versions start at 1).
    schema_version: AtomicU32,
    queue_depth: AtomicU32,
    session_rows: [AtomicU64; 4],
    session_rows_omitted: AtomicU32,
    /// 0 until the worker exists (the capacity is never 0).
    queue_capacity: AtomicU32,
    /// Milliseconds since `started` of the worker's last round, plus one; 0 before the first.
    tick_ms: AtomicU64,
    /// Failed runs in a row because of the provider (reset by a completed run). Only for the log.
    provider_failures: AtomicU32,
    /// Exit code the process must end with; 0 while none was decided.
    exit_code: AtomicU8,
    /// The worker must leave its loop: shutdown signal, supervisor gone, or a failure.
    shutdown: AtomicBool,
}

impl Default for DaemonState {
    fn default() -> Self {
        Self::new()
    }
}

impl DaemonState {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
            phase: AtomicU8::new(STARTING),
            admitting: AtomicBool::new(false),
            provider: AtomicU8::new(PROVIDER_UNKNOWN),
            provider_tainted: AtomicBool::new(false),
            schema_version: AtomicU32::new(0),
            queue_depth: AtomicU32::new(0),
            session_rows: std::array::from_fn(|_| AtomicU64::new(0)),
            session_rows_omitted: AtomicU32::new(0),
            queue_capacity: AtomicU32::new(0),
            tick_ms: AtomicU64::new(0),
            provider_failures: AtomicU32::new(0),
            exit_code: AtomicU8::new(0),
            shutdown: AtomicBool::new(false),
        }
    }

    fn elapsed_ms(&self) -> u64 {
        u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// The store is open and the provider was started: the daemon serves commands.
    pub fn set_ready(&self, schema_version: u32, queue_capacity: u32) {
        self.schema_version.store(schema_version, Ordering::Relaxed);
        self.queue_capacity.store(queue_capacity, Ordering::Relaxed);
        self.tick();
        self.admitting.store(true, Ordering::Relaxed);
        self.phase.store(READY, Ordering::Relaxed);
    }

    pub fn is_starting(&self) -> bool {
        self.phase.load(Ordering::Relaxed) == STARTING
    }

    pub fn is_ready(&self) -> bool {
        self.phase.load(Ordering::Relaxed) == READY
    }

    /// Stops admitting runs and says so. Idempotent. The worker leaves its loop at its next round.
    pub fn begin_draining(&self) {
        self.admitting.store(false, Ordering::Relaxed);
        self.phase.store(DRAINING, Ordering::Relaxed);
        self.shutdown.store(true, Ordering::Relaxed);
    }

    /// [`DaemonState::begin_draining`] because of a failure: the process will exit with `code`
    /// (the first code decided wins, so a later cleanup cannot hide the cause).
    pub fn fail(&self, code: u8) {
        let _ = self
            .exit_code
            .compare_exchange(0, code, Ordering::Relaxed, Ordering::Relaxed);
        self.begin_draining();
    }

    pub fn exit_code(&self) -> u8 {
        self.exit_code.load(Ordering::Relaxed)
    }

    pub fn shutdown_requested(&self) -> bool {
        self.shutdown.load(Ordering::Relaxed)
    }

    /// The worker went round its loop.
    pub fn tick(&self) {
        self.tick_ms
            .store(self.elapsed_ms().saturating_add(1), Ordering::Relaxed);
    }

    /// What the worker publishes each round: how many runs it holds and whether the provider can
    /// still take one (`None`: the session cannot tell).
    pub fn publish(
        &self,
        queue_depth: usize,
        provider_alive: Option<bool>,
        session_rows: &[ProviderSessionHealth],
    ) {
        self.queue_depth.store(
            u32::try_from(queue_depth).unwrap_or(u32::MAX),
            Ordering::Relaxed,
        );
        for (index, slot) in self.session_rows.iter().enumerate() {
            let packed = session_rows.get(index).map_or(0, |row| {
                u64::from(row.alive)
                    | 2
                    | (u64::from(row.active_runs.min(255)) << 8)
                    | (u64::from(row.queued_runs) << 32)
            });
            slot.store(packed, Ordering::Relaxed);
        }
        self.session_rows_omitted.store(
            u32::try_from(session_rows.len().saturating_sub(self.session_rows.len()))
                .unwrap_or(u32::MAX),
            Ordering::Relaxed,
        );
        self.provider.store(
            match provider_alive {
                Some(true) => PROVIDER_UP,
                Some(false) => PROVIDER_DOWN,
                None => PROVIDER_UNKNOWN,
            },
            Ordering::Relaxed,
        );
    }

    /// The provider broke the protocol: it is down until the daemon restarts.
    pub fn taint_provider(&self) {
        self.provider_tainted.store(true, Ordering::Relaxed);
    }

    /// A run ended because of the provider. Returns how many in a row.
    pub fn provider_failed_a_run(&self) -> u32 {
        self.provider_failures
            .fetch_add(1, Ordering::Relaxed)
            .saturating_add(1)
    }

    pub fn provider_completed_a_run(&self) {
        self.provider_failures.store(0, Ordering::Relaxed);
    }

    /// The report of `system.health`. A number that is not known yet is absent, not 0.
    pub fn snapshot(&self) -> Health {
        let phase = match self.phase.load(Ordering::Relaxed) {
            READY => HealthPhase::Ready,
            DRAINING => HealthPhase::Draining,
            _ => HealthPhase::Starting,
        };
        let capacity = self.queue_capacity.load(Ordering::Relaxed);
        let tick = self.tick_ms.load(Ordering::Relaxed);
        let schema = self.schema_version.load(Ordering::Relaxed);
        let provider = if self.provider_tainted.load(Ordering::Relaxed) {
            ProviderHealth::Down
        } else {
            match self.provider.load(Ordering::Relaxed) {
                PROVIDER_UP => ProviderHealth::Up,
                PROVIDER_DOWN => ProviderHealth::Down,
                _ => ProviderHealth::Unknown,
            }
        };
        let uptime_ms = self.elapsed_ms();
        let provider_sessions = self
            .session_rows
            .iter()
            .enumerate()
            .map(|(index, slot)| {
                let packed = slot.load(Ordering::Relaxed);
                let alive = packed & 1 != 0;
                (
                    ProviderSessionHealth {
                        id: format!("s-{}", index + 1),
                        status: Some(if alive {
                            ProviderHealth::Up
                        } else {
                            ProviderHealth::Down
                        }),
                        alive,
                        active_runs: ((packed >> 8) & 0xff) as u32,
                        queued_runs: (packed >> 32) as u32,
                    },
                    packed,
                )
            })
            .take_while(|(_, packed)| packed & 2 != 0)
            .map(|(row, _)| row)
            .collect();
        Health {
            protocol: emza_protocol::PROTO_VERSION.to_owned(),
            daemon_version: env!("CARGO_PKG_VERSION").to_owned(),
            schema_version: (schema != 0).then_some(schema),
            phase,
            admitting: self.admitting.load(Ordering::Relaxed),
            provider,
            queue_depth: (capacity != 0).then(|| self.queue_depth.load(Ordering::Relaxed)),
            queue_capacity: (capacity != 0).then_some(capacity),
            last_tick_age_ms: (tick != 0).then(|| uptime_ms.saturating_sub(tick - 1)),
            provider_sessions,
            provider_sessions_omitted: self.session_rows_omitted.load(Ordering::Relaxed),
            uptime_ms,
        }
    }
}
