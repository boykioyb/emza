//! `emza-server`: local daemon composition root.
//!
//! Usage: `emza-server [--socket PATH] [--lifeline-stdin] [--version]`
//! Socket default: `$EMZA_SOCKET`, else `$HOME/.emza/run/emza.sock` (dir `0700`, socket `0600`).
//! `--lifeline-stdin`: stdin is the read end of a pipe whose write end the supervisor holds; end of
//! file on it (the supervisor died, even by SIGKILL) stops the daemon as SIGTERM does (ADR-0019).
//! Without the flag stdin is never read.
//!
//! Exit codes (ADR-0019, the table a supervisor applies): 0 stopped / 64 bad arguments / 69 no
//! home directory / 73 cannot create the socket or use the database path / 75 another daemon
//! already running (or the database lock is held) / 78 configuration or local state a restart
//! cannot fix (a provider that cannot be configured; an `EMZA_ATTACH_*` limit that is not a number
//! in range; a database written by a newer version of Emza, which is left untouched and reported
//! in one sentence) / 70 a broken invariant, the accept loop, a storage failure while running, any
//! other failure to start.
//!
//! Order of start (ADR-0019): configuration, database path, database lock, bind the socket (health
//! says `starting`; other commands wait for `ready`), open and migrate the store, start the
//! provider (health says `ready`).
//! Stop with SIGTERM/SIGINT: health says `draining`, the process exits and the socket is removed.

mod wiring;

use emza_telemetry as telemetry;
use emza_transport::{BindError, Level, Log};
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

struct StderrLog;

impl Log for StderrLog {
    fn log(&self, level: Level, msg: &str, fields: &[(&str, String)]) {
        let l = match level {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        };
        if level == Level::Debug && std::env::var_os("EMZA_LOG_DEBUG").is_none() {
            return;
        }
        telemetry::emit(l, msg, fields);
    }
}

/// What the command line asked for.
struct Args {
    socket: PathBuf,
    lifeline_stdin: bool,
}

fn parse_args(args: &[String]) -> Result<Args, (u8, String)> {
    let mut it = args.iter();
    let mut explicit: Option<PathBuf> = None;
    let mut lifeline_stdin = false;
    while let Some(a) = it.next() {
        match a.as_str() {
            "--socket" => {
                let v = it.next().ok_or((64, "--socket needs a path".to_owned()))?;
                explicit = Some(PathBuf::from(v));
            }
            "--lifeline-stdin" => lifeline_stdin = true,
            other => return Err((64, format!("unknown argument {other:?}"))),
        }
    }
    if let Some(p) = explicit.or_else(|| std::env::var_os("EMZA_SOCKET").map(PathBuf::from)) {
        return Ok(Args {
            socket: p,
            lifeline_stdin,
        });
    }
    let home = std::env::var_os("HOME").ok_or((69, "HOME is not set; pass --socket".to_owned()))?;
    Ok(Args {
        socket: PathBuf::from(home).join(".emza/run/emza.sock"),
        lifeline_stdin,
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version") {
        println!(
            "emza-server {} protocol {} sdk {} schema {}",
            env!("CARGO_PKG_VERSION"),
            emza_protocol::PROTO_VERSION,
            emza_plugin_host::SDK_PROTOCOL_VERSION,
            emza_storage::SCHEMA_VERSION
        );
        return ExitCode::SUCCESS;
    }
    // Block the shutdown signals before any other thread exists, so every thread inherits the mask
    // and only the dedicated waiter below receives them (no unsafe handler needed).
    let shutdown = shutdown_signals();
    let Args {
        socket: path,
        lifeline_stdin,
    } = match parse_args(&args) {
        Ok(a) => a,
        Err((code, msg)) => {
            eprintln!("E_USAGE: {msg}");
            return ExitCode::from(code);
        }
    };
    let log: Arc<dyn Log> = Arc::new(StderrLog);
    // Configuration, database path, database lock. Nothing is served yet and no socket exists.
    let daemon = match wiring::backend() {
        Ok(daemon) => daemon,
        Err((code, message)) => {
            eprintln!("{message}");
            return ExitCode::from(code);
        }
    };
    // Bind before the store is opened: while it migrates, `system.health` already answers
    // `starting` instead of "connection refused".
    let server = match emza_transport::bind(&path, daemon.backend(), Arc::clone(&log)) {
        Ok(s) => s,
        Err(e) => {
            log.log(Level::Error, "cannot start", &[("error", e.to_string())]);
            return ExitCode::from(match e {
                BindError::AlreadyRunning(_) => 75,
                _ => 73,
            });
        }
    };
    let stop = server.stop_handle();
    if let Some(set) = shutdown {
        let (to_stop, to_drain, wlog) = (stop.clone(), daemon.clone(), Arc::clone(&log));
        let spawned = std::thread::Builder::new()
            .name("emza-signals".to_owned())
            .spawn(move || {
                if let Ok(signal) = set.wait() {
                    wlog.log(
                        Level::Info,
                        "shutdown requested",
                        &[("signal", format!("{signal:?}"))],
                    );
                    to_drain.begin_draining();
                    to_stop.stop();
                }
            });
        if spawned.is_err() {
            log.log(Level::Warn, "signal waiter not started", &[]);
        }
    }
    if lifeline_stdin {
        let (to_stop, to_drain, wlog) = (stop.clone(), daemon.clone(), Arc::clone(&log));
        let spawned = std::thread::Builder::new()
            .name("emza-lifeline".to_owned())
            .spawn(move || {
                wait_for_end_of_stdin();
                wlog.log(Level::Info, "supervisor gone, stopping", &[]);
                to_drain.begin_draining();
                to_stop.stop();
            });
        if spawned.is_err() {
            // Without the thread the daemon would outlive its supervisor: refuse to run so.
            log.log(Level::Error, "lifeline not started", &[]);
            daemon.begin_draining();
            stop.stop();
        }
    }
    {
        let stop = stop.clone();
        daemon.start(move || stop.stop());
    }
    let served = server.serve();
    // The accept loop is over: the worker closes the store, reaps the provider, frees the lock.
    let code = daemon.finish();
    if let Err(e) = served {
        log.log(
            Level::Error,
            "accept loop failed",
            &[("error", e.to_string())],
        );
        return ExitCode::from(if code == 0 { 70 } else { code });
    }
    ExitCode::from(code)
}

/// Blocks until stdin reaches end of file or fails: the write end of the lifeline pipe is gone.
fn wait_for_end_of_stdin() {
    let mut stdin = std::io::stdin().lock();
    let mut sink = [0u8; 64];
    loop {
        match stdin.read(&mut sink) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
    }
}

/// Blocks SIGTERM/SIGINT/SIGHUP in the calling thread (inherited by threads spawned later) and
/// returns the set to `wait` on. `None` if the mask could not be installed: the daemon then
/// keeps the default signal behaviour (killed by the signal) rather than failing to start.
fn shutdown_signals() -> Option<nix::sys::signal::SigSet> {
    use nix::sys::signal::{SigSet, Signal};
    let mut set = SigSet::empty();
    for signal in [Signal::SIGTERM, Signal::SIGINT, Signal::SIGHUP] {
        set.add(signal);
    }
    set.thread_block().ok().map(|()| set)
}
