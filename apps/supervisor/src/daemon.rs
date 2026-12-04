//! The one daemon process this supervisor started, and nothing else.
//!
//! Everything that can kill goes through [`Running`], which holds the `Child`: a signal is only
//! ever sent to the process group the supervisor made for it, and only while the leader has not
//! been reaped, so the pid cannot have been reused (ADR-0019, section 5). No kill by name, no pid
//! read from a file, no daemon adopted from before.

use std::io::PipeWriter;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, kill, killpg};
use nix::unistd::Pid;

use crate::config::Config;
use crate::policy::Exit;

/// A daemon this supervisor started and has not yet reaped.
#[derive(Debug)]
pub struct Running {
    child: Child,
    /// The write end of the lifeline pipe. The daemon holds the read end as its stdin and stops
    /// when this closes, which the kernel does when the supervisor dies, even by SIGKILL.
    _lifeline: PipeWriter,
}

/// How an exit status reads for the policy table.
pub fn exit_of(status: ExitStatus) -> Exit {
    match (status.code(), status.signal()) {
        (Some(code), _) => Exit::Code(code),
        (None, Some(signal)) => Exit::Signal(signal),
        // Neither: a stop or continue is not an exit; treat as the crash it would otherwise hide.
        (None, None) => Exit::Signal(0),
    }
}

/// Starts the daemon in a process group of its own, with the lifeline as stdin. Its stderr is the
/// supervisor's stderr (the daemon's log lines are already redacted by the daemon).
pub fn spawn(cfg: &Config) -> std::io::Result<Running> {
    let (reader, writer) = std::io::pipe()?;
    let child = Command::new(&cfg.daemon)
        .arg("--socket")
        .arg(&cfg.socket)
        .arg("--lifeline-stdin")
        .stdin(Stdio::from(reader))
        .process_group(0)
        .spawn()?;
    Ok(Running {
        child,
        _lifeline: writer,
    })
}

impl Running {
    /// `Some` once the daemon has ended (and is reaped); `None` while it runs.
    pub fn try_wait(&mut self) -> std::io::Result<Option<Exit>> {
        Ok(self.child.try_wait()?.map(exit_of))
    }

    /// Asks for a clean stop (SIGTERM), waits up to `grace`, then kills the process group and
    /// waits for the leader. Always returns once the daemon is gone and reaped.
    pub fn stop(mut self, grace: Duration) -> Exit {
        let Ok(pid) = i32::try_from(self.child.id()).map(Pid::from_raw) else {
            return self.reap();
        };
        // Not reaped yet (we hold the Child), so `pid` is still ours.
        let _ = kill(pid, Signal::SIGTERM);
        let deadline = Instant::now() + grace;
        loop {
            match self.child.try_wait() {
                Ok(Some(status)) => return exit_of(status),
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(25));
                }
                Ok(None) | Err(_) => break,
            }
        }
        // The group is the one `process_group(0)` made: its id is the leader's pid, and the
        // leader is still unreaped, so the id cannot belong to anyone else.
        let _ = killpg(pid, Signal::SIGKILL);
        self.reap()
    }

    fn reap(&mut self) -> Exit {
        let _ = self.child.kill();
        match self.child.wait() {
            Ok(status) => exit_of(status),
            Err(_) => Exit::Signal(0),
        }
    }
}
