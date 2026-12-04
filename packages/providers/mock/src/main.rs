//! Usage: `EMZA_CHANNEL=dev|test [EMZA_MOCK_SCENARIO=NAME] emza-providers-mock [--scenario NAME] [--clock real|fake]`
//! Exit codes: 0 ok / 64 bad arguments / 70 internal / 78 channel not allowed.
//!
//! stdin: `HostCommand` JSON lines. stdout: `Hello`, then `ProviderEvent` JSON lines.
//! `--clock fake`: virtual time moves only on `{"type":"tick","ms":N}` (fully deterministic).
//! `--clock real` (default): events are paced by wall time; interrupt wakes the wait at once.

use emza_providers_mock::{CHANNEL_ENV, Engine, Output, Scenario, channel_allows_mock, hello};
use emza_sdk::HostCommand;
use std::io::{BufRead, Write};
use std::process::ExitCode;
use std::sync::mpsc;
use std::time::{Duration, Instant};

struct Args {
    scenario: Scenario,
    fake: bool,
}

fn parse_args() -> Result<Args, String> {
    // The daemon starts the mock from the registry (R2-44) and hands it nothing but its allowlisted environment:
    // `EMZA_MOCK_SCENARIO` is the default scenario, `--scenario` overrides it, `usage` when neither is given.
    let mut scenario = match std::env::var("EMZA_MOCK_SCENARIO") {
        Ok(v) => Scenario::parse(&v).ok_or_else(|| {
            let all: Vec<_> = Scenario::ALL.iter().map(|s| s.name()).collect();
            format!(
                "unknown scenario {v:?} in EMZA_MOCK_SCENARIO; one of {}",
                all.join(", ")
            )
        })?,
        Err(_) => Scenario::Usage,
    };
    let mut fake = false;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--scenario" => {
                let v = it.next().ok_or("--scenario needs a value")?;
                scenario = Scenario::parse(&v).ok_or_else(|| {
                    let all: Vec<_> = Scenario::ALL.iter().map(|s| s.name()).collect();
                    format!("unknown scenario {v:?}; one of {}", all.join(", "))
                })?;
            }
            "--clock" => match it.next().as_deref() {
                Some("fake") => fake = true,
                Some("real") => fake = false,
                _ => return Err("--clock takes real|fake".to_owned()),
            },
            other => return Err(format!("unknown argument {other:?}")),
        }
    }
    Ok(Args { scenario, fake })
}

fn emit(out: &mut impl Write, o: &Output) -> std::io::Result<()> {
    for e in &o.events {
        let line = serde_json::to_string(e).map_err(std::io::Error::other)?;
        writeln!(out, "{line}")?;
    }
    out.flush()
}

fn parse_cmd(line: &str) -> Option<HostCommand> {
    serde_json::from_str(line).ok()
}

fn run(args: &Args) -> std::io::Result<u8> {
    let mut out = std::io::stdout().lock();
    let h = serde_json::to_string(&hello(args.scenario)).map_err(std::io::Error::other)?;
    writeln!(out, "{h}")?;
    out.flush()?;

    let mut engine = Engine::new(args.scenario);
    if args.fake {
        let mut now = 0u64;
        for line in std::io::stdin().lock().lines() {
            let line = line?;
            let Some(cmd) = parse_cmd(&line) else {
                continue;
            };
            let o = match cmd {
                HostCommand::Tick { ms } => {
                    now += ms;
                    engine.poll(now)
                }
                other => engine.on_command(other, now),
            };
            emit(&mut out, &o)?;
            if let Some(code) = o.exit {
                return Ok(code);
            }
            if o.shutdown {
                break;
            }
        }
        return Ok(0);
    }

    let (tx, rx) = mpsc::channel::<HostCommand>();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Some(cmd) = parse_cmd(&line)
                && tx.send(cmd).is_err()
            {
                break;
            }
        }
    });
    let t0 = Instant::now();
    let now = || u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX);
    loop {
        let o = engine.poll(now());
        emit(&mut out, &o)?;
        if let Some(code) = o.exit {
            return Ok(code);
        }
        let wait = match engine.next_due() {
            Some(due) => Duration::from_millis(due.saturating_sub(now())),
            None => Duration::from_secs(3600),
        };
        match rx.recv_timeout(wait) {
            Ok(cmd) => {
                let o = engine.on_command(cmd, now());
                emit(&mut out, &o)?;
                if let Some(code) = o.exit {
                    return Ok(code);
                }
                if o.shutdown {
                    return Ok(0);
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            // Host closed stdin: it dropped us. Stop quietly.
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(0),
        }
    }
}

fn main() -> ExitCode {
    let channel = std::env::var(CHANNEL_ENV).ok();
    if !channel_allows_mock(channel.as_deref()) {
        eprintln!(
            "E_CHANNEL: the mock provider runs only when {CHANNEL_ENV}=dev or test (ADR-0015 #7)"
        );
        return ExitCode::from(78);
    }
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("E_USAGE: {e}");
            return ExitCode::from(64);
        }
    };
    match run(&args) {
        Ok(code) => ExitCode::from(code),
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("E_INTERNAL: {e}");
            ExitCode::from(70)
        }
    }
}
