//! Thin wrappers over the system `ps` / `kill` (no libc crate, no new dependency).
use std::process::{Command, Stdio};

/// Resident set size in KiB as reported by `ps -o rss=`; `None` if the pid does not exist.
pub fn rss_kb(pid: u32) -> Option<u64> {
    let o = Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    String::from_utf8_lossy(&o.stdout).trim().parse().ok()
}

/// Process start time string (`ps -o lstart=`); identifies a process so a recycled pid is not mistaken for it.
pub fn start_time(pid: u32) -> Option<String> {
    let o = Command::new("ps")
        .args(["-o", "lstart=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
    (!s.is_empty()).then_some(s)
}

pub fn alive(pid: u32) -> bool {
    start_time(pid).is_some()
}

pub fn signal(pid: u32, sig: &str) -> bool {
    Command::new("kill")
        .args([sig, &pid.to_string()])
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn self_rss_kb() -> u64 {
    rss_kb(std::process::id()).unwrap_or(0)
}
