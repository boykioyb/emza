//! Command line and thresholds. Every number here is PROVISIONAL (ADR-0019, section 6): nothing
//! was measured under real load yet, so each one can be changed by a flag without a rebuild.

use std::path::PathBuf;
use std::time::Duration;

/// A worker can be blocked, legitimately, for up to 30 s (a write to the provider that waits for
/// its timeout) plus 5 s (SQLite `busy_timeout`). A threshold under this would have the supervisor
/// kill a daemon that is only waiting. ADR-0019, section 6.
pub const STALL_FLOOR: Duration = Duration::from_secs(35);

#[derive(Debug, Clone)]
pub struct Config {
    pub socket: PathBuf,
    /// The daemon executable. Only this process is ever started; nothing is adopted.
    pub daemon: PathBuf,
    /// Time between two health probes.
    pub poll: Duration,
    /// Deadline of one probe (connect and read).
    pub probe_timeout: Duration,
    /// Probes in a row that get no answer before the daemon is called unresponsive.
    pub unresponsive_polls: u32,
    /// Largest `last_tick_age_ms` of a `ready` daemon.
    pub stall_after: Duration,
    /// Longest `starting` (a long migration is legitimate; beyond this the daemon is stuck).
    pub start_timeout: Duration,
    /// How long after the spawn nobody may listen on the socket yet.
    pub bind_timeout: Duration,
    /// How long `provider=down` may last before the daemon is restarted.
    pub provider_down_grace: Duration,
    pub backoff_base: Duration,
    pub backoff_cap: Duration,
    /// A daemon that stayed `ready` this long was a good run: the backoff starts over.
    pub stable_after: Duration,
    /// This many crashes within `crash_window` stop the restarting (`crash_loop`).
    pub max_crashes: u32,
    pub crash_window: Duration,
    /// Wait after SIGTERM before the process group is killed.
    pub stop_grace: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            socket: PathBuf::new(),
            daemon: PathBuf::new(),
            poll: Duration::from_secs(5),
            probe_timeout: Duration::from_secs(3),
            unresponsive_polls: 8,
            stall_after: Duration::from_secs(45),
            start_timeout: Duration::from_secs(300),
            bind_timeout: Duration::from_secs(30),
            provider_down_grace: Duration::from_secs(60),
            backoff_base: Duration::from_secs(1),
            backoff_cap: Duration::from_secs(60),
            stable_after: Duration::from_secs(60),
            max_crashes: 5,
            crash_window: Duration::from_secs(300),
            stop_grace: Duration::from_secs(10),
        }
    }
}

const USAGE: &str = "usage: emza-supervisor [--socket PATH] [--daemon PATH] [--poll-ms N] \
[--probe-timeout-ms N] [--unresponsive-polls N] [--stall-ms N] [--start-timeout-ms N] \
[--bind-timeout-ms N] [--provider-down-ms N] [--backoff-base-ms N] [--backoff-cap-ms N] \
[--stable-ms N] [--max-crashes N] [--crash-window-ms N] [--stop-grace-ms N] [--unsafe-thresholds] \
[--version]";

/// What the command line asked for.
#[derive(Debug)]
pub enum Parsed {
    Run(Box<Config>),
    Version,
}

/// Parses the command line. `Err((exit code, one sentence))`: 64 for anything wrong, 69 when there
/// is no `HOME` to default the socket from.
pub fn parse(args: &[String]) -> Result<Parsed, (u8, String)> {
    let mut cfg = Config::default();
    let mut socket: Option<PathBuf> = None;
    let mut daemon: Option<PathBuf> = None;
    let mut unsafe_thresholds = false;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .cloned()
                .ok_or_else(|| (64, format!("{name} needs a value; {USAGE}")))
        };
        match flag.as_str() {
            "--version" => return Ok(Parsed::Version),
            "--unsafe-thresholds" => unsafe_thresholds = true,
            "--socket" => socket = Some(PathBuf::from(value("--socket")?)),
            "--daemon" => daemon = Some(PathBuf::from(value("--daemon")?)),
            "--poll-ms" => cfg.poll = millis(flag, &value(flag)?)?,
            "--probe-timeout-ms" => cfg.probe_timeout = millis(flag, &value(flag)?)?,
            "--unresponsive-polls" => cfg.unresponsive_polls = count(flag, &value(flag)?)?,
            "--stall-ms" => cfg.stall_after = millis(flag, &value(flag)?)?,
            "--start-timeout-ms" => cfg.start_timeout = millis(flag, &value(flag)?)?,
            "--bind-timeout-ms" => cfg.bind_timeout = millis(flag, &value(flag)?)?,
            "--provider-down-ms" => cfg.provider_down_grace = millis(flag, &value(flag)?)?,
            "--backoff-base-ms" => cfg.backoff_base = millis(flag, &value(flag)?)?,
            "--backoff-cap-ms" => cfg.backoff_cap = millis(flag, &value(flag)?)?,
            "--stable-ms" => cfg.stable_after = millis(flag, &value(flag)?)?,
            "--max-crashes" => cfg.max_crashes = count(flag, &value(flag)?)?,
            "--crash-window-ms" => cfg.crash_window = millis(flag, &value(flag)?)?,
            "--stop-grace-ms" => cfg.stop_grace = millis(flag, &value(flag)?)?,
            other => return Err((64, format!("unknown argument {other:?}; {USAGE}"))),
        }
    }
    cfg.socket = match socket.or_else(|| std::env::var_os("EMZA_SOCKET").map(PathBuf::from)) {
        Some(path) => path,
        None => {
            let home = std::env::var_os("HOME")
                .ok_or((69, "HOME is not set; pass --socket".to_owned()))?;
            PathBuf::from(home).join(".emza/run/emza.sock")
        }
    };
    cfg.daemon = match daemon {
        Some(path) => path,
        None => std::env::current_exe()
            .map_err(|_| {
                (
                    64,
                    "cannot find the daemon next to this program; pass --daemon".to_owned(),
                )
            })?
            .with_file_name("emza-server"),
    };
    if !unsafe_thresholds {
        floor(&cfg)?;
    }
    Ok(Parsed::Run(Box::new(cfg)))
}

/// The thresholds that decide "stuck" may not go under what a healthy daemon can legitimately do.
fn floor(cfg: &Config) -> Result<(), (u8, String)> {
    let silent = cfg.poll.saturating_mul(cfg.unresponsive_polls);
    if silent < STALL_FLOOR || cfg.stall_after < STALL_FLOOR {
        return Err((
            64,
            "poll x unresponsive-polls and stall must each be at least 35 s: a daemon whose \
             worker waits on its provider is not stuck (ADR-0019); --unsafe-thresholds is for tests"
                .to_owned(),
        ));
    }
    Ok(())
}

fn millis(flag: &str, text: &str) -> Result<Duration, (u8, String)> {
    text.parse::<u64>()
        .ok()
        .filter(|ms| *ms > 0)
        .map(Duration::from_millis)
        .ok_or_else(|| {
            (
                64,
                format!("{flag} needs a whole number of milliseconds above 0"),
            )
        })
}

fn count(flag: &str, text: &str) -> Result<u32, (u8, String)> {
    text.parse::<u32>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| (64, format!("{flag} needs a whole number above 0")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(extra: &[&str]) -> Vec<String> {
        let mut args = vec![
            String::from("--socket"),
            String::from("sock"),
            String::from("--daemon"),
            String::from("daemon"),
        ];
        args.extend(extra.iter().map(|value| String::from(*value)));
        args
    }

    #[test]
    fn default_thresholds_pass_the_stall_floor() {
        assert!(matches!(parse(&args(&[])), Ok(Parsed::Run(_))));
    }

    #[test]
    fn unsafe_thresholds_are_rejected_without_the_explicit_test_flag() {
        let low = args(&["--poll-ms", "10", "--unresponsive-polls", "3"]);
        let (code, message) = parse(&low).expect_err("low silent threshold must be rejected");
        assert_eq!(code, 64);
        assert!(message.contains("35 s"), "{message}");

        let low = args(&[
            "--poll-ms",
            "10",
            "--unresponsive-polls",
            "3",
            "--stall-ms",
            "100",
            "--unsafe-thresholds",
        ]);
        assert!(matches!(parse(&low), Ok(Parsed::Run(_))));
    }

    #[test]
    fn malformed_numbers_and_unknown_flags_are_usage_errors() {
        for extra in [
            &["--poll-ms", "0"][..],
            &["--max-crashes", "x"][..],
            &["--unknown"][..],
        ] {
            let (code, _) = parse(&args(extra)).expect_err("invalid arguments must fail");
            assert_eq!(code, 64);
        }
    }
}
