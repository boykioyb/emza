//! The loop: start the daemon, watch it, decide, start it again or stop.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use emza_client::HealthError;
use emza_telemetry::emit;

use crate::config::Config;
use crate::daemon::{self, Running};
use crate::policy::{Backoff, Breaker, Exit, Judge, Observation, Reason, Verdict, classify};

/// Supervisor exit codes (ADR-0019, section 7). The daemon's own codes pass through unchanged when
/// the daemon ended with one a restart cannot fix.
pub const EXIT_OK: u8 = 0;
/// `crash_loop`: the breaker opened.
pub const EXIT_CRASH_LOOP: u8 = 70;
/// The daemon could not be started at all (`EX_OSERR`).
pub const EXIT_CANNOT_SPAWN: u8 = 71;

/// How often the loop looks at the stop flag and the child (probes come less often).
const TICK: Duration = Duration::from_millis(100);

/// How a watch of one daemon process ended.
enum Watched {
    /// The supervisor was asked to stop; the daemon was stopped.
    StopRequested,
    /// The daemon ended by itself.
    Exited { exit: Exit, ready_for: Duration },
    /// The daemon was stopped by the supervisor because it was judged stuck.
    Killed {
        reason: Reason,
        exit: Exit,
        ready_for: Duration,
    },
}

/// Runs until asked to stop, until a daemon ends in a way a restart cannot fix, or until the
/// breaker opens. Returns the supervisor's exit code.
pub fn run(cfg: &Config, stop: &AtomicBool) -> u8 {
    let mut backoff = Backoff::new(cfg);
    let mut breaker = Breaker::new(cfg);
    let mut attempt: u32 = 0;
    loop {
        if stop.load(Ordering::SeqCst) {
            return EXIT_OK;
        }
        attempt = attempt.saturating_add(1);
        let daemon = match daemon::spawn(cfg) {
            Ok(daemon) => daemon,
            Err(error) => {
                emit(
                    "ERROR",
                    "cannot start the daemon",
                    &[("kind", format!("{:?}", error.kind()))],
                );
                return EXIT_CANNOT_SPAWN;
            }
        };
        emit(
            "INFO",
            "daemon started",
            &[("attempt", attempt.to_string())],
        );
        let (exit, ready_for, killed) = match watch(cfg, daemon, stop) {
            Watched::StopRequested => return EXIT_OK,
            Watched::Exited { exit, ready_for } => (exit, ready_for, None),
            Watched::Killed {
                reason,
                exit,
                ready_for,
            } => (exit, ready_for, Some(reason)),
        };
        match killed {
            Some(reason) => emit(
                "WARN",
                "daemon stopped by the supervisor",
                &[("reason", reason.name().to_owned())],
            ),
            None => emit("INFO", "daemon ended", &exit_fields(exit)),
        }
        // A daemon the supervisor killed ended by a signal, but the cause was its health: it is a
        // crash whatever the table says about the signal.
        let verdict = if killed.is_some() {
            Verdict::Crash
        } else {
            classify(exit)
        };
        match verdict {
            Verdict::Stopped => return EXIT_OK,
            Verdict::NoRestart { code } => {
                emit(
                    "ERROR",
                    "daemon ended with a code a restart cannot fix",
                    &[("exit", code.to_string())],
                );
                return code;
            }
            Verdict::Crash => {}
        }
        if breaker.record(Instant::now()) {
            emit(
                "ERROR",
                "crash_loop: too many crashes, not restarting",
                &[
                    ("max", cfg.max_crashes.to_string()),
                    ("window_ms", cfg.crash_window.as_millis().to_string()),
                ],
            );
            return EXIT_CRASH_LOOP;
        }
        if ready_for >= cfg.stable_after {
            backoff.reset();
        }
        let delay = backoff.next_delay(jitter());
        emit(
            "INFO",
            "restarting",
            &[("delay_ms", delay.as_millis().to_string())],
        );
        if sleep_unless_stopped(delay, stop) {
            return EXIT_OK;
        }
    }
}

fn exit_fields(exit: Exit) -> Vec<(&'static str, String)> {
    match exit {
        Exit::Code(code) => vec![("exit", code.to_string())],
        Exit::Signal(signal) => vec![("signal", signal.to_string())],
    }
}

/// Watches one daemon process until it ends, is judged stuck, or the supervisor is asked to stop.
fn watch(cfg: &Config, mut daemon: Running, stop: &AtomicBool) -> Watched {
    let spawned = Instant::now();
    let mut judge = Judge::new(cfg, spawned);
    let mut next_probe = spawned;
    let mut reported_unsupported = false;
    loop {
        if stop.load(Ordering::SeqCst) {
            let _ = daemon.stop(cfg.stop_grace);
            return Watched::StopRequested;
        }
        match daemon.try_wait() {
            Ok(Some(exit)) => {
                return Watched::Exited {
                    exit,
                    ready_for: judge.ready_for(Instant::now()).unwrap_or_default(),
                };
            }
            Ok(None) => {}
            Err(_) => {
                // Cannot even ask: end it rather than watch something we cannot see.
                let ready_for = judge.ready_for(Instant::now()).unwrap_or_default();
                let exit = daemon.stop(cfg.stop_grace);
                return Watched::Killed {
                    reason: Reason::Unresponsive,
                    exit,
                    ready_for,
                };
            }
        }
        let now = Instant::now();
        if now >= next_probe {
            let observation = probe(cfg);
            if matches!(observation, Observation::Unsupported) && !reported_unsupported {
                reported_unsupported = true;
                emit("WARN", "daemon predates system.health: not judged", &[]);
            }
            let after = Instant::now();
            let ready_for = judge.ready_for(after).unwrap_or_default();
            if let Some(reason) = judge.observe(after, observation) {
                let exit = daemon.stop(cfg.stop_grace);
                return Watched::Killed {
                    reason,
                    exit,
                    ready_for,
                };
            }
            next_probe = after + cfg.poll;
        }
        std::thread::sleep(TICK);
    }
}

fn probe(cfg: &Config) -> Observation {
    match emza_client::system_health(&cfg.socket, cfg.probe_timeout) {
        Ok(health) => Observation::Health(health),
        Err(HealthError::Unreachable(_)) => Observation::Unreachable,
        Err(HealthError::Timeout | HealthError::Protocol) => Observation::NoAnswer,
        Err(HealthError::Unsupported) => Observation::Unsupported,
        Err(HealthError::Refused(_)) => Observation::Refused,
    }
}

/// Sleeps `total`, waking to look at the stop flag. `true` if it was asked to stop meanwhile.
fn sleep_unless_stopped(total: Duration, stop: &AtomicBool) -> bool {
    let deadline = Instant::now() + total;
    while Instant::now() < deadline {
        if stop.load(Ordering::SeqCst) {
            return true;
        }
        std::thread::sleep(TICK.min(deadline.saturating_duration_since(Instant::now())));
    }
    stop.load(Ordering::SeqCst)
}

/// A number in `[0, 1)` from the operating system's random keys (`RandomState` is seeded by the
/// OS), so no crate is needed for the jitter of a restart delay.
fn jitter() -> f64 {
    let top31 = RandomState::new().build_hasher().finish() >> 33;
    f64::from(u32::try_from(top31).unwrap_or(0)) / f64::from(1u32 << 31)
}
