//! `emza-supervisor`: the parent process of the local daemon (ADR-0019).
//!
//! Usage: `emza-supervisor [--socket PATH] [--daemon PATH] [thresholds...] [--version]`
//!
//! It starts `emza-server` in a process group of its own, polls `system.health` over the daemon's
//! socket, and restarts the daemon by its exit code: a crash (70, 101, a signal), or a daemon it
//! judged stuck, is restarted with backoff and jitter; a code a restart cannot fix (64, 69, 73, 75,
//! 78) ends the supervisor with the same code; too many crashes in a window open the breaker
//! (`crash_loop`, exit 70). It never adopts a daemon that was already running (75 is only
//! reported) and only ever signals the process group it made.
//!
//! Exit codes: 0 stopped on request (SIGTERM/INT/HUP, or the daemon stopped cleanly); the
//! daemon's own 64/69/73/75/78; 70 `crash_loop`; 71 the daemon could not be started; 64 bad
//! arguments; 69 no HOME. Logs carry codes and fixed words only: no paths, no environment.
//!
//! Stop with SIGTERM: the daemon gets SIGTERM, then (after `--stop-grace-ms`) SIGKILL on its group.
//! If the supervisor itself dies, the daemon stops by itself (its stdin is a pipe this process
//! holds the other end of).

mod config;
mod daemon;
mod policy;
mod supervise;

use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use config::Parsed;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cfg = match config::parse(&args) {
        Ok(Parsed::Run(cfg)) => *cfg,
        Ok(Parsed::Version) => {
            println!(
                "emza-supervisor {} protocol {}",
                env!("CARGO_PKG_VERSION"),
                emza_protocol::PROTO_VERSION
            );
            return ExitCode::SUCCESS;
        }
        Err((code, message)) => {
            eprintln!("E_USAGE: {message}");
            return ExitCode::from(code);
        }
    };
    // Block the shutdown signals before any other thread exists, so every thread inherits the mask
    // and only the waiter below receives them (no unsafe handler needed).
    let stop = Arc::new(AtomicBool::new(false));
    if let Some(set) = shutdown_signals() {
        let stop = Arc::clone(&stop);
        let spawned = std::thread::Builder::new()
            .name("emza-supervisor-signals".to_owned())
            .spawn(move || {
                if let Ok(signal) = set.wait() {
                    emza_telemetry::emit(
                        "INFO",
                        "shutdown requested",
                        &[("signal", format!("{signal:?}"))],
                    );
                    stop.store(true, Ordering::SeqCst);
                }
            });
        if spawned.is_err() {
            emza_telemetry::emit("WARN", "signal waiter not started", &[]);
        }
    }
    ExitCode::from(supervise::run(&cfg, &stop))
}

/// Blocks SIGTERM/SIGINT/SIGHUP in the calling thread (inherited by threads spawned later) and
/// returns the set to `wait` on. `None` if the mask could not be installed: the supervisor then
/// keeps the default signal behaviour (killed by the signal; the lifeline still stops the daemon).
fn shutdown_signals() -> Option<nix::sys::signal::SigSet> {
    use nix::sys::signal::{SigSet, Signal};
    let mut set = SigSet::empty();
    for signal in [Signal::SIGTERM, Signal::SIGINT, Signal::SIGHUP] {
        set.add(signal);
    }
    set.thread_block().ok().map(|()| set)
}
