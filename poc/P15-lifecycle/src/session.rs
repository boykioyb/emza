//! Session supervisor: each session is a worker process. Idle sessions are suspended (state snapshot, then the process
//! exits so its memory is returned to the OS); the next use resumes them from the snapshot. A registry on disk lets a
//! new supervisor kill workers whose supervisor died (orphans). The clock is injected so the 15-minute rule is testable.
use crate::sys;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

/// Candidate idle threshold from the checklist (">15m"); configurable per supervisor.
pub const DEFAULT_IDLE: Duration = Duration::from_secs(15 * 60);

pub struct Session {
    child: Option<(Child, ChildStdin, BufReader<ChildStdout>)>,
    state: PathBuf,
    pub last_active: Instant,
}

pub struct Supervisor {
    pub dir: PathBuf,
    pub idle_after: Duration,
    pub worker_bin: PathBuf,
    pub mem_mb: u64,
    pub ignore_eof: bool,
    sessions: HashMap<String, Session>,
}

#[derive(Debug)]
pub enum Err {
    Io(String),
    Protocol(String),
}
fn io<E: std::fmt::Display>(e: E) -> Err {
    Err::Io(e.to_string())
}

impl Supervisor {
    pub fn new(dir: &Path, worker_bin: &Path, mem_mb: u64) -> Self {
        std::fs::create_dir_all(dir.join("registry")).unwrap();
        std::fs::create_dir_all(dir.join("state")).unwrap();
        Self {
            dir: dir.into(),
            idle_after: DEFAULT_IDLE,
            worker_bin: worker_bin.into(),
            mem_mb,
            ignore_eof: false,
            sessions: HashMap::new(),
        }
    }

    fn spawn(&self, name: &str) -> Result<(Child, ChildStdin, BufReader<ChildStdout>), Err> {
        let mut c = Command::new(&self.worker_bin)
            .arg(self.dir.join("state").join(format!("{name}.state")))
            .env("P15_MEM_MB", self.mem_mb.to_string())
            .env("P15_IGNORE_EOF", if self.ignore_eof { "1" } else { "0" })
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(io)?;
        let (i, o) = (c.stdin.take().unwrap(), c.stdout.take().unwrap());
        let mut r = BufReader::new(o);
        let mut l = String::new();
        r.read_line(&mut l).map_err(io)?; // worker prints READY after allocating + loading state
        if l.trim() != "READY" {
            return Err(Err::Protocol(format!("worker said {l:?}")));
        }
        let reg = format!(
            "{{\"name\":\"{name}\",\"worker\":{},\"supervisor\":{},\"lstart\":\"{}\"}}",
            c.id(),
            std::process::id(),
            sys::start_time(c.id()).unwrap_or_default()
        );
        std::fs::write(self.dir.join("registry").join(format!("{name}.json")), reg).map_err(io)?;
        Ok((c, i, r))
    }

    /// Start (or resume from snapshot) a session; returns the worker pid.
    pub fn open(&mut self, name: &str, now: Instant) -> Result<u32, Err> {
        if let Some(s) = self.sessions.get_mut(name)
            && let Some((c, ..)) = &s.child
        {
            s.last_active = now;
            return Ok(c.id());
        }
        let child = self.spawn(name)?;
        let pid = child.0.id();
        let state = self.dir.join("state").join(format!("{name}.state"));
        self.sessions.insert(
            name.into(),
            Session {
                child: Some(child),
                state,
                last_active: now,
            },
        );
        Ok(pid)
    }

    /// Send a command to a session (resuming it if suspended); returns the worker reply line.
    pub fn call(&mut self, name: &str, cmd: &str, now: Instant) -> Result<String, Err> {
        self.open(name, now)?;
        let s = self.sessions.get_mut(name).unwrap();
        s.last_active = now;
        let (_, i, r) = s.child.as_mut().unwrap();
        writeln!(i, "{cmd}").map_err(io)?;
        let mut l = String::new();
        r.read_line(&mut l).map_err(io)?;
        Ok(l.trim().to_string())
    }

    pub fn pid(&self, name: &str) -> Option<u32> {
        self.sessions.get(name)?.child.as_ref().map(|c| c.0.id())
    }
    pub fn is_suspended(&self, name: &str) -> bool {
        self.sessions.get(name).is_some_and(|s| s.child.is_none())
    }
    pub fn state_file(&self, name: &str) -> Option<&Path> {
        self.sessions.get(name).map(|s| s.state.as_path())
    }

    /// Suspend one session: ask the worker to snapshot, wait for it to exit, drop the registry entry.
    pub fn suspend(&mut self, name: &str) -> Result<(), Err> {
        let s = self
            .sessions
            .get_mut(name)
            .ok_or_else(|| Err::Protocol("unknown session".into()))?;
        let Some((mut c, mut i, mut r)) = s.child.take() else {
            return Ok(());
        };
        writeln!(i, "snapshot").map_err(io)?;
        let mut l = String::new();
        r.read_line(&mut l).map_err(io)?;
        if l.trim() != "saved" {
            return Err(Err::Protocol(format!("snapshot reply {l:?}")));
        }
        drop(i);
        c.wait().map_err(io)?;
        let _ = std::fs::remove_file(self.dir.join("registry").join(format!("{name}.json")));
        Ok(())
    }

    /// Suspend every running session idle for more than `idle_after` at `now`. Returns the suspended names.
    pub fn tick(&mut self, now: Instant) -> Vec<String> {
        let idle: Vec<String> = self
            .sessions
            .iter()
            .filter(|(_, s)| {
                s.child.is_some() && now.saturating_duration_since(s.last_active) > self.idle_after
            })
            .map(|(n, _)| n.clone())
            .collect();
        idle.into_iter()
            .filter(|n| self.suspend(n).is_ok())
            .collect()
    }

    /// Stop every worker (end of run). Does not snapshot.
    pub fn shutdown(&mut self) {
        for (n, s) in self.sessions.iter_mut() {
            if let Some((mut c, ..)) = s.child.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            let _ = std::fs::remove_file(self.dir.join("registry").join(format!("{n}.json")));
        }
    }
}

/// Kill workers recorded in the registry whose supervisor is gone. A worker is only killed if its pid still has the
/// recorded start time (pid reuse guard). Returns the killed pids.
pub fn sweep_orphans(dir: &Path) -> Vec<u32> {
    let mut killed = vec![];
    let Ok(rd) = std::fs::read_dir(dir.join("registry")) else {
        return killed;
    };
    for e in rd.flatten() {
        let txt = std::fs::read_to_string(e.path()).unwrap_or_default();
        let num = |k: &str| -> Option<u32> {
            let i = txt.find(&format!("\"{k}\":"))? + k.len() + 3;
            txt[i..].split([',', '}']).next()?.trim().parse().ok()
        };
        let lstart = txt
            .split("\"lstart\":\"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .unwrap_or("");
        let (Some(w), Some(sup)) = (num("worker"), num("supervisor")) else {
            continue;
        };
        if sys::alive(sup) {
            continue; // supervisor still there: not an orphan
        }
        if sys::start_time(w).as_deref() == Some(lstart) {
            sys::signal(w, "-KILL");
            killed.push(w);
        }
        let _ = std::fs::remove_file(e.path());
    }
    killed
}
