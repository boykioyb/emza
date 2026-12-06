//! The decisions of the supervisor, as pure functions of what it observed and when. Nothing here
//! starts a process, reads a clock or opens a socket: time is passed in, so every rule can be
//! driven by a script (R2-13) without waiting for it.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use emza_protocol::{Health, HealthPhase, ProviderHealth};

use crate::config::Config;

/// How a daemon process ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Code(i32),
    Signal(i32),
}

/// What the supervisor does about an exit (ADR-0019, section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The daemon stopped on request: the supervisor is done too.
    Stopped,
    /// A restart cannot fix this: report and stop, with the daemon's own code.
    NoRestart { code: u8 },
    /// A crash: restart with backoff and count it toward the breaker.
    Crash,
}

/// The exit-code table. Codes: 0 stopped; 64 usage, 69 no home, 73 cannot create socket or use the
/// database path, 75 another instance, 78 configuration or local state: never restarted. 70
/// (invariant, accept loop, storage wedge), 101 (panic), any signal, and any code the table does
/// not know are crashes.
pub fn classify(exit: Exit) -> Verdict {
    match exit {
        Exit::Code(0) => Verdict::Stopped,
        Exit::Code(code @ (64 | 69 | 73 | 75 | 78)) => Verdict::NoRestart {
            // The match above only admits values that fit.
            code: u8::try_from(code).unwrap_or(70),
        },
        Exit::Code(_) | Exit::Signal(_) => Verdict::Crash,
    }
}

/// Why the supervisor killed a daemon that was still running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Health got no answer `unresponsive_polls` times in a row.
    Unresponsive,
    /// Nothing listened on the socket long after the spawn.
    NeverBound,
    /// The worker has not gone round its loop for longer than `stall_after`.
    Stalled,
    /// `starting` for longer than `start_timeout`.
    StartedTooLong,
    /// `provider=down` for longer than `provider_down_grace`.
    ProviderDown,
    /// `draining` for much longer than a clean stop takes.
    DrainingTooLong,
}

impl Reason {
    /// A fixed word for the log.
    pub fn name(self) -> &'static str {
        match self {
            Reason::Unresponsive => "unresponsive",
            Reason::NeverBound => "never_bound",
            Reason::Stalled => "stalled",
            Reason::StartedTooLong => "started_too_long",
            Reason::ProviderDown => "provider_down",
            Reason::DrainingTooLong => "draining_too_long",
        }
    }
}

/// One probe, as the judge sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Observation {
    Health(Health),
    /// Nobody listens on the socket.
    Unreachable,
    /// Connected, and no answer in time, or an answer that is not one.
    NoAnswer,
    /// A daemon that predates `system.health`: it cannot be judged by it.
    Unsupported,
    /// The daemon answered "busy", even on its reserved connection: alive, loaded.
    Refused,
}

/// Judges one daemon process from its first probe to its last.
#[derive(Debug)]
pub struct Judge {
    spawned: Instant,
    unresponsive_polls: u32,
    stall_after: Duration,
    start_timeout: Duration,
    bind_timeout: Duration,
    provider_down_grace: Duration,
    drain_limit: Duration,
    failures: u32,
    seen_health: bool,
    ready_since: Option<Instant>,
    down_since: Option<Instant>,
    draining_since: Option<Instant>,
}

impl Judge {
    pub fn new(cfg: &Config, spawned: Instant) -> Self {
        Self {
            spawned,
            unresponsive_polls: cfg.unresponsive_polls,
            stall_after: cfg.stall_after,
            start_timeout: cfg.start_timeout,
            bind_timeout: cfg.bind_timeout,
            provider_down_grace: cfg.provider_down_grace,
            // A clean stop closes the store and reaps the provider: seconds. Three times the
            // grace the supervisor itself gives it is far beyond that.
            drain_limit: cfg.stop_grace.saturating_mul(3),
            failures: 0,
            seen_health: false,
            ready_since: None,
            down_since: None,
            draining_since: None,
        }
    }

    /// How long the daemon has been `ready` without a break; `None` if it is not.
    pub fn ready_for(&self, now: Instant) -> Option<Duration> {
        self.ready_since
            .map(|since| now.saturating_duration_since(since))
    }

    /// Takes one probe. `Some(reason)` means: this daemon must be stopped.
    pub fn observe(&mut self, now: Instant, observation: Observation) -> Option<Reason> {
        match observation {
            Observation::Health(health) => {
                self.failures = 0;
                self.seen_health = true;
                self.judge_health(now, &health)
            }
            Observation::Unreachable => {
                // Before the bind it is expected. Afterwards it is a daemon whose accept loop is
                // gone: count it like silence.
                if now.saturating_duration_since(self.spawned) < self.bind_timeout {
                    return None;
                }
                self.silence()
            }
            Observation::NoAnswer => self.silence(),
            Observation::Unsupported | Observation::Refused => None,
        }
    }

    fn silence(&mut self) -> Option<Reason> {
        self.failures = self.failures.saturating_add(1);
        self.ready_since = None;
        (self.failures >= self.unresponsive_polls).then_some(if self.seen_health {
            Reason::Unresponsive
        } else {
            Reason::NeverBound
        })
    }

    fn judge_health(&mut self, now: Instant, health: &Health) -> Option<Reason> {
        match health.phase {
            HealthPhase::Starting => {
                self.ready_since = None;
                (now.saturating_duration_since(self.spawned) > self.start_timeout)
                    .then_some(Reason::StartedTooLong)
            }
            HealthPhase::Ready => {
                self.ready_since.get_or_insert(now);
                self.draining_since = None;
                let stalled = health
                    .last_tick_age_ms
                    .is_some_and(|age| Duration::from_millis(age) > self.stall_after);
                if stalled {
                    return Some(Reason::Stalled);
                }
                if health.provider == ProviderHealth::Down {
                    let since = *self.down_since.get_or_insert(now);
                    if now.saturating_duration_since(since) >= self.provider_down_grace {
                        return Some(Reason::ProviderDown);
                    }
                } else {
                    self.down_since = None;
                }
                None
            }
            HealthPhase::Draining => {
                self.ready_since = None;
                let since = *self.draining_since.get_or_insert(now);
                (now.saturating_duration_since(since) > self.drain_limit)
                    .then_some(Reason::DrainingTooLong)
            }
            // A phase this build does not know: a newer daemon. Do not judge what we cannot read.
            HealthPhase::Unknown => None,
        }
    }
}

/// Exponential backoff with jitter and a cap, counted over consecutive crashes.
#[derive(Debug)]
pub struct Backoff {
    base: Duration,
    cap: Duration,
    attempt: u32,
}

impl Backoff {
    pub fn new(cfg: &Config) -> Self {
        Self {
            base: cfg.backoff_base,
            cap: cfg.backoff_cap,
            attempt: 0,
        }
    }

    /// The wait before the next start. `jitter` is in `[0, 1)`: the delay is scaled to 80..120%
    /// of the exponential step, so two supervisors (or two restarts) do not move in lockstep.
    pub fn next_delay(&mut self, jitter: f64) -> Duration {
        let step = self
            .base
            .saturating_mul(2u32.saturating_pow(self.attempt.min(30)))
            .min(self.cap);
        self.attempt = self.attempt.saturating_add(1);
        step.mul_f64(0.8 + 0.4 * jitter.clamp(0.0, 1.0))
    }

    /// The daemon ran well for long enough: the next crash is a first one again.
    pub fn reset(&mut self) {
        self.attempt = 0;
    }
}

/// Counts crashes in a sliding window and says when there are too many (`crash_loop`).
#[derive(Debug)]
pub struct Breaker {
    max: u32,
    window: Duration,
    crashes: VecDeque<Instant>,
}

impl Breaker {
    pub fn new(cfg: &Config) -> Self {
        Self {
            max: cfg.max_crashes,
            window: cfg.crash_window,
            crashes: VecDeque::new(),
        }
    }

    /// Records a crash at `now`. `true`: the breaker is open, stop restarting.
    pub fn record(&mut self, now: Instant) -> bool {
        self.crashes.push_back(now);
        while self
            .crashes
            .front()
            .is_some_and(|at| now.saturating_duration_since(*at) > self.window)
        {
            self.crashes.pop_front();
        }
        u32::try_from(self.crashes.len()).unwrap_or(u32::MAX) >= self.max
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emza_protocol::{HealthPhase, ProviderHealth};

    fn cfg() -> Config {
        Config {
            socket: "sock".into(),
            daemon: "daemon".into(),
            poll: Duration::from_millis(10),
            probe_timeout: Duration::from_millis(5),
            unresponsive_polls: 3,
            stall_after: Duration::from_millis(100),
            start_timeout: Duration::from_millis(200),
            bind_timeout: Duration::from_millis(50),
            provider_down_grace: Duration::from_millis(80),
            backoff_base: Duration::from_millis(100),
            backoff_cap: Duration::from_millis(250),
            stable_after: Duration::from_millis(500),
            max_crashes: 3,
            crash_window: Duration::from_millis(1_000),
            stop_grace: Duration::from_millis(20),
        }
    }

    fn health(phase: HealthPhase, provider: ProviderHealth, tick_age_ms: Option<u64>) -> Health {
        let mut health = Health::starting("test", 0);
        health.phase = phase;
        health.provider = provider;
        health.last_tick_age_ms = tick_age_ms;
        health
    }

    #[test]
    fn exit_classification_matches_the_restart_table() {
        assert_eq!(classify(Exit::Code(0)), Verdict::Stopped);
        for code in [64, 69, 73, 75, 78] {
            assert_eq!(
                classify(Exit::Code(code)),
                Verdict::NoRestart {
                    code: u8::try_from(code).expect("small exit code")
                }
            );
        }
        for exit in [
            Exit::Code(70),
            Exit::Code(101),
            Exit::Code(1),
            Exit::Signal(9),
        ] {
            assert_eq!(classify(exit), Verdict::Crash);
        }
    }

    #[test]
    fn backoff_is_exponential_jittered_capped_and_reset() {
        let cfg = cfg();
        let mut backoff = Backoff::new(&cfg);
        assert_eq!(backoff.next_delay(0.0), Duration::from_millis(80));
        assert_eq!(backoff.next_delay(1.0), Duration::from_millis(240));
        assert_eq!(backoff.next_delay(0.5), Duration::from_millis(250));
        backoff.reset();
        assert_eq!(backoff.next_delay(0.5), Duration::from_millis(100));
    }

    #[test]
    fn breaker_opens_only_for_enough_crashes_inside_the_window() {
        let cfg = cfg();
        let start = Instant::now();
        let mut breaker = Breaker::new(&cfg);
        assert!(!breaker.record(start));
        assert!(!breaker.record(start + Duration::from_millis(10)));
        assert!(breaker.record(start + Duration::from_millis(20)));

        let mut sparse = Breaker::new(&cfg);
        assert!(!sparse.record(start));
        assert!(!sparse.record(start + Duration::from_millis(1_001)));
        assert!(!sparse.record(start + Duration::from_millis(2_002)));
    }

    #[test]
    fn silence_before_bind_is_ignored_then_reported_as_never_bound() {
        let cfg = cfg();
        let start = Instant::now();
        let mut judge = Judge::new(&cfg, start);
        assert_eq!(
            judge.observe(start + Duration::from_millis(10), Observation::Unreachable),
            None
        );
        for n in 1..3 {
            let now = start + Duration::from_millis(50 + n);
            assert_eq!(judge.observe(now, Observation::Unreachable), None);
        }
        assert_eq!(
            judge.observe(start + Duration::from_millis(54), Observation::Unreachable),
            Some(Reason::NeverBound)
        );
    }

    #[test]
    fn silence_after_health_is_unresponsive_and_a_good_probe_resets_the_count() {
        let cfg = cfg();
        let start = Instant::now();
        let mut judge = Judge::new(&cfg, start);
        let ready = health(HealthPhase::Ready, ProviderHealth::Up, Some(0));
        assert_eq!(
            judge.observe(start, Observation::Health(ready.clone())),
            None
        );
        assert_eq!(
            judge.observe(start + Duration::from_millis(1), Observation::NoAnswer),
            None
        );
        assert_eq!(
            judge.observe(start + Duration::from_millis(2), Observation::Health(ready)),
            None
        );
        assert_eq!(
            judge.observe(start + Duration::from_millis(3), Observation::NoAnswer),
            None
        );
        assert_eq!(
            judge.observe(start + Duration::from_millis(4), Observation::NoAnswer),
            None
        );
        assert_eq!(
            judge.observe(start + Duration::from_millis(5), Observation::NoAnswer),
            Some(Reason::Unresponsive)
        );
    }

    #[test]
    fn stalled_tick_and_provider_down_have_their_own_deadlines() {
        let cfg = cfg();
        let start = Instant::now();
        let mut stalled = Judge::new(&cfg, start);
        assert_eq!(
            stalled.observe(
                start + Duration::from_millis(1),
                Observation::Health(health(HealthPhase::Ready, ProviderHealth::Up, Some(101)))
            ),
            Some(Reason::Stalled)
        );

        let mut down = Judge::new(&cfg, start);
        let down_health = health(HealthPhase::Ready, ProviderHealth::Down, Some(0));
        assert_eq!(
            down.observe(start, Observation::Health(down_health.clone())),
            None
        );
        assert_eq!(
            down.observe(
                start + Duration::from_millis(79),
                Observation::Health(down_health.clone())
            ),
            None
        );
        assert_eq!(
            down.observe(
                start + Duration::from_millis(80),
                Observation::Health(down_health)
            ),
            Some(Reason::ProviderDown)
        );

        let mut recovers = Judge::new(&cfg, start);
        assert_eq!(
            recovers.observe(
                start,
                Observation::Health(health(HealthPhase::Ready, ProviderHealth::Down, Some(0)))
            ),
            None
        );
        assert_eq!(
            recovers.observe(
                start + Duration::from_millis(70),
                Observation::Health(health(HealthPhase::Ready, ProviderHealth::Up, Some(0)))
            ),
            None
        );
        assert_eq!(
            recovers.observe(
                start + Duration::from_millis(150),
                Observation::Health(health(HealthPhase::Ready, ProviderHealth::Down, Some(0)))
            ),
            None
        );
    }

    #[test]
    fn starting_and_draining_are_not_judged_before_their_deadlines() {
        let cfg = cfg();
        let start = Instant::now();
        let mut starting = Judge::new(&cfg, start);
        let boot = health(HealthPhase::Starting, ProviderHealth::Unknown, None);
        assert_eq!(
            starting.observe(
                start + Duration::from_millis(200),
                Observation::Health(boot.clone())
            ),
            None
        );
        assert_eq!(
            starting.observe(
                start + Duration::from_millis(201),
                Observation::Health(boot)
            ),
            Some(Reason::StartedTooLong)
        );

        let mut draining = Judge::new(&cfg, start);
        let drain = health(HealthPhase::Draining, ProviderHealth::Up, Some(0));
        assert_eq!(
            draining.observe(start, Observation::Health(drain.clone())),
            None
        );
        assert_eq!(
            draining.observe(
                start + Duration::from_millis(60),
                Observation::Health(drain.clone())
            ),
            None
        );
        assert_eq!(
            draining.observe(
                start + Duration::from_millis(61),
                Observation::Health(drain)
            ),
            Some(Reason::DrainingTooLong)
        );
    }

    #[test]
    fn unsupported_refused_and_unknown_health_are_not_fatal() {
        let cfg = cfg();
        let start = Instant::now();
        let mut judge = Judge::new(&cfg, start);
        for observation in [
            Observation::Unsupported,
            Observation::Refused,
            Observation::Health(health(HealthPhase::Unknown, ProviderHealth::Unknown, None)),
        ] {
            assert_eq!(
                judge.observe(start + Duration::from_secs(10_000), observation),
                None
            );
        }
    }
}
