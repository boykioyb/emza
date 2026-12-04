//! Usage: `emza-providers-codex --codex-bin /absolute/path/to/codex` with `CODEX_HOME` set to the
//! account's profile directory (the host injects it). `EMZA_CODEX_BIN` names the binary when the
//! flag is absent.
//! Exit codes: 0 ok / 70 internal / 78 configuration refused (`E_CONFIG: <code>` on stderr).
//!
//! stdin: `HostCommand` JSON lines. stdout: `Hello`, then `ProviderEvent` JSON lines. The CLI runs
//! as `codex app-server --strict-config --listen stdio://` with an environment built from a list.
//! Its stderr is thrown away: it is not read, so it cannot fill a pipe and it cannot leak.

use emza_providers_codex::adapter::{Action, Adapter, hello};
use emza_providers_codex::config::{self, CODEX_ARGS, Launch};
use emza_providers_codex::frame::{FrameError, LineReader};
use emza_sdk::{HostCommand, ProviderErrorKind};
use std::io::{BufReader, Write};
use std::process::{Child, ChildStdin, Command, ExitCode, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

enum Msg {
    Host(HostCommand),
    HostEof,
    Codex(String),
    CodexBad(FrameError),
    CodexEof,
}

struct Io {
    stdin: Option<ChildStdin>,
    out: std::io::Stdout,
    /// The CLI's stdin broke while we wrote: it is gone, the adapter must hear about it.
    codex_lost: bool,
}

impl Io {
    fn apply(&mut self, actions: Vec<Action>) -> std::io::Result<()> {
        for action in actions {
            match action {
                Action::Send(line) => {
                    if let Some(stdin) = self.stdin.as_mut() {
                        let written = stdin
                            .write_all(line.as_str().as_bytes())
                            .and_then(|()| stdin.write_all(b"\n"))
                            .and_then(|()| stdin.flush());
                        if written.is_err() {
                            self.stdin = None;
                            self.codex_lost = true;
                        }
                    } else {
                        self.codex_lost = true;
                    }
                }
                Action::Emit(event) => {
                    let line = serde_json::to_string(&event).map_err(std::io::Error::other)?;
                    let mut out = self.out.lock();
                    writeln!(out, "{line}")?;
                    out.flush()?;
                }
                Action::Diag(text) => eprintln!("{text}"),
                Action::CloseCodex => self.stdin = None,
            }
        }
        Ok(())
    }
}

fn spawn(launch: &Launch) -> std::io::Result<Child> {
    Command::new(&launch.bin)
        .args(CODEX_ARGS)
        .env_clear()
        .envs(launch.env.iter().cloned())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
}

fn reap(mut child: Child) {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => return,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(25)),
            Ok(None) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn run(launch: &Launch) -> std::io::Result<u8> {
    let mut io = Io {
        stdin: None,
        out: std::io::stdout(),
        codex_lost: false,
    };
    let line = serde_json::to_string(&hello()).map_err(std::io::Error::other)?;
    {
        let mut out = io.out.lock();
        writeln!(out, "{line}")?;
        out.flush()?;
    }

    let t0 = Instant::now();
    let now = || u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX);
    let (tx, rx) = mpsc::channel::<Msg>();

    let mut child = None;
    let mut adapter;
    match spawn(launch) {
        Ok(mut c) => {
            io.stdin = c.stdin.take();
            if let Some(stdout) = c.stdout.take() {
                let tx = tx.clone();
                std::thread::spawn(move || {
                    let mut reader = LineReader::new(BufReader::new(stdout));
                    while let Some(item) = reader.next_line() {
                        let msg = match item {
                            Ok(line) => Msg::Codex(line),
                            Err(e) => Msg::CodexBad(e),
                        };
                        if tx.send(msg).is_err() {
                            return;
                        }
                    }
                    let _ = tx.send(Msg::CodexEof);
                });
            }
            child = Some(c);
            let (a, first) = Adapter::start(now());
            adapter = a;
            io.apply(first)?;
        }
        Err(_) => {
            eprintln!("the codex binary could not be started");
            adapter = Adapter::dead(ProviderErrorKind::CliExited);
        }
    }
    {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let mut reader = LineReader::new(BufReader::new(std::io::stdin()));
            while let Some(item) = reader.next_line() {
                let Ok(line) = item else { continue };
                if let Ok(command) = serde_json::from_str::<HostCommand>(&line)
                    && tx.send(Msg::Host(command)).is_err()
                {
                    return;
                }
            }
            let _ = tx.send(Msg::HostEof);
        });
    }
    drop(tx);

    loop {
        io.apply(adapter.poll(now()))?;
        if io.codex_lost {
            io.codex_lost = false;
            io.apply(adapter.on_eof(now()))?;
        }
        let wait = match adapter.next_deadline() {
            Some(due) => Duration::from_millis(due.saturating_sub(now())),
            None => Duration::from_secs(3600),
        };
        match rx.recv_timeout(wait) {
            Ok(Msg::Host(command)) => {
                let shutdown = matches!(command, HostCommand::Shutdown);
                io.apply(adapter.on_command(command, now()))?;
                if shutdown {
                    break;
                }
            }
            Ok(Msg::HostEof) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Ok(Msg::Codex(line)) => io.apply(adapter.on_line(&line, now()))?,
            Ok(Msg::CodexBad(e)) => io.apply(adapter.on_bad_line(e))?,
            Ok(Msg::CodexEof) => io.apply(adapter.on_eof(now()))?,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
    io.stdin = None;
    if let Some(child) = child {
        reap(child);
    }
    Ok(0)
}

fn main() -> ExitCode {
    let launch = match config::resolve(std::env::args_os().skip(1), |name| std::env::var_os(name)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("E_CONFIG: {}", e.code());
            return ExitCode::from(78);
        }
    };
    if let Err(e) = config::ensure_profile_config(&launch.home) {
        eprintln!("E_CONFIG: {}", e.code());
        return ExitCode::from(78);
    }
    match run(&launch) {
        Ok(code) => ExitCode::from(code),
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(_) => {
            eprintln!("E_INTERNAL: output failed");
            ExitCode::from(70)
        }
    }
}
