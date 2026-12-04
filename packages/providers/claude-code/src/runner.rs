//! The stdio server: reads `HostCommand` lines, runs one `claude` turn at a time, writes events.
//!
//! One thread reads stdin, one pumps the child's stdout, one collects its stderr (only to decide a
//! failure kind; it is never forwarded). The main loop owns the run state and is the only writer
//! of stdout.

use crate::args::{self, EnvError, TurnSpec};
use crate::config::Config;
use crate::line::{Line, read_bounded_line};
use crate::mapper::{Exit, Failure, RunMapper, failed, failed_plain, valid_native_session};
use crate::parser::{MAX_LINE, ParseError};
use emza_sdk::{HostCommand, ProviderErrorKind, ProviderEvent};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// After an interrupt (SIGINT) the child gets this long before SIGKILL (PROVISIONAL, not measured
/// against the real CLI).
pub const INTERRUPT_GRACE: Duration = Duration::from_secs(5);
/// After stdout closes the child gets this long to exit before SIGKILL.
pub const POST_EOF_WAIT: Duration = Duration::from_secs(5);
/// Largest prompt put on the command line. A larger one is refused with a typed code instead of
/// failing inside `execve`.
pub const MAX_PROMPT_BYTES: usize = 120_000;
const MAX_STDERR_BYTES: usize = 8 * 1024;

enum Input {
    Cmd(HostCommand),
    StdinClosed,
    Out(Line),
    Done(Exit, String),
}

struct Active {
    run_id: String,
    child: Arc<Mutex<Child>>,
    mapper: RunMapper,
    interrupted: bool,
    kill_at: Option<Instant>,
}

struct Server<W: Write> {
    config: Config,
    out: W,
    t0: Instant,
    tx: Sender<Input>,
    active: Option<Active>,
}

/// Serve until `Shutdown`, stdin closing, or a write error.
///
/// # Errors
/// The error of writing to `out`.
pub fn serve<R, W>(config: Config, stdin: R, mut out: W) -> std::io::Result<()>
where
    R: BufRead + Send + 'static,
    W: Write,
{
    let (tx, rx) = mpsc::channel::<Input>();
    let hello = serde_json::to_string(&crate::hello()).map_err(std::io::Error::other)?;
    write_line(&mut out, &hello)?;
    let stdin_tx = tx.clone();
    thread::spawn(move || {
        let mut stdin = stdin;
        loop {
            match read_bounded_line(&mut stdin, MAX_LINE) {
                Ok(Line::Text(text)) => {
                    if let Ok(cmd) = serde_json::from_str::<HostCommand>(&text)
                        && stdin_tx.send(Input::Cmd(cmd)).is_err()
                    {
                        return;
                    }
                }
                Ok(Line::NotUtf8 | Line::TooLong) => {}
                Ok(Line::Eof) | Err(_) => {
                    let _ = stdin_tx.send(Input::StdinClosed);
                    return;
                }
            }
        }
    });
    let mut server = Server {
        config,
        out,
        t0: Instant::now(),
        tx,
        active: None,
    };
    server.run(&rx)
}

fn write_line<W: Write>(out: &mut W, json: &str) -> std::io::Result<()> {
    writeln!(out, "{json}")?;
    out.flush()
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<W: Write> Server<W> {
    fn now(&self) -> u64 {
        u64::try_from(self.t0.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn emit(&mut self, events: &[ProviderEvent]) -> std::io::Result<()> {
        for event in events {
            let json = serde_json::to_string(event).map_err(std::io::Error::other)?;
            write_line(&mut self.out, &json)?;
        }
        Ok(())
    }

    fn run(&mut self, rx: &Receiver<Input>) -> std::io::Result<()> {
        loop {
            let timeout = self
                .active
                .as_ref()
                .and_then(|a| a.kill_at)
                .map(|at| at.saturating_duration_since(Instant::now()));
            let input = match timeout {
                Some(t) => match rx.recv_timeout(t) {
                    Ok(input) => Some(input),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return Ok(()),
                },
                None => match rx.recv() {
                    Ok(input) => Some(input),
                    Err(_) => return Ok(()),
                },
            };
            let Some(input) = input else {
                self.kill_active();
                continue;
            };
            match input {
                Input::StdinClosed => {
                    self.kill_active();
                    return Ok(());
                }
                Input::Cmd(HostCommand::Shutdown) => {
                    self.kill_active();
                    return Ok(());
                }
                Input::Cmd(cmd) => self.command(cmd)?,
                Input::Out(line) => self.line(line)?,
                Input::Done(exit, stderr) => self.done(exit, &stderr)?,
            }
        }
    }

    fn command(&mut self, cmd: HostCommand) -> std::io::Result<()> {
        let now = self.now();
        match cmd {
            HostCommand::Start {
                run_id,
                text,
                attachments,
                model,
                resume,
            } => {
                let events = self.start(
                    &run_id,
                    &text,
                    !attachments.is_empty(),
                    model.as_deref(),
                    resume.as_deref(),
                );
                self.emit(&events)
            }
            HostCommand::Interrupt { run_id } => {
                self.interrupt(&run_id);
                Ok(())
            }
            HostCommand::ReadAccount { request_id } => {
                self.emit(&[crate::account_status(&request_id, now)])
            }
            HostCommand::ListModels { request_id } => {
                self.emit(&[crate::model_list(&self.config, &request_id, now)])
            }
            // Not meant for this package: no attachments, no fake clock, shutdown handled above.
            HostCommand::AttachmentData { .. }
            | HostCommand::AttachmentUnavailable { .. }
            | HostCommand::Tick { .. }
            | HostCommand::Shutdown => Ok(()),
        }
    }

    /// Validate, then spawn the turn. Returns the events to send now (`Started`, or one `Failed`).
    fn start(
        &mut self,
        run_id: &str,
        text: &str,
        has_attachments: bool,
        model: Option<&str>,
        resume: Option<&str>,
    ) -> Vec<ProviderEvent> {
        let now = self.now();
        let refuse = |code: &str, message: &str| vec![failed_plain(run_id, code, message, now)];
        if self.active.is_some() {
            return refuse("E_BUSY", "a run is already active");
        }
        if has_attachments {
            return refuse(
                "E_ATTACHMENTS_UNSUPPORTED",
                "this provider does not take attachments",
            );
        }
        if text.len() > MAX_PROMPT_BYTES || text.contains('\0') {
            return refuse("E_BAD_PROMPT", "the prompt cannot be given to the CLI");
        }
        if model.is_some_and(|m| !args::valid_model_id(m))
            || resume.is_some_and(|r| !valid_native_session(r))
        {
            return refuse(
                "E_BAD_OPTION",
                "the model or session is not a plain identifier",
            );
        }
        let env = match args::child_env(std::env::vars()) {
            Ok(env) => env,
            Err(EnvError::Forbidden(_)) => {
                return refuse(
                    "E_FORBIDDEN_ENV",
                    "the provider environment holds a credential name",
                );
            }
            Err(EnvError::NoProfile) => {
                return refuse(
                    "E_NO_ACCOUNT_PROFILE",
                    "no account profile directory was given",
                );
            }
        };
        let cli_exited = Failure {
            code: ProviderErrorKind::CliExited.code(),
            kind: ProviderErrorKind::CliExited,
        };
        let Some(bin) = self.config.usable_bin() else {
            return vec![failed(run_id, cli_exited, now)];
        };
        let argv = args::build_args(&TurnSpec {
            prompt: text,
            model,
            resume,
        });
        let spawned = Command::new(bin)
            .args(&argv)
            .env_clear()
            .envs(env)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        let mut child = match spawned {
            Ok(child) => child,
            Err(_) => return vec![failed(run_id, cli_exited, now)],
        };
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let child = Arc::new(Mutex::new(child));
        let mapper = RunMapper::new(run_id);
        let started = mapper.started(now);
        self.active = Some(Active {
            run_id: run_id.to_owned(),
            child: Arc::clone(&child),
            mapper,
            interrupted: false,
            kill_at: None,
        });
        pump(child, stdout, stderr, self.tx.clone());
        vec![started]
    }

    fn interrupt(&mut self, run_id: &str) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        if active.run_id != run_id || active.interrupted {
            return;
        }
        active.interrupted = true;
        active.kill_at = Some(Instant::now() + INTERRUPT_GRACE);
        sigint(&active.child);
    }

    fn kill_active(&mut self) {
        if let Some(active) = self.active.as_mut() {
            let _ = lock(&active.child).kill();
            active.kill_at = None;
        }
    }

    fn line(&mut self, line: Line) -> std::io::Result<()> {
        let now = self.now();
        let Some(active) = self.active.as_mut() else {
            return Ok(());
        };
        let events = match line {
            Line::Text(text) => active.mapper.feed(&text, now),
            Line::NotUtf8 => {
                active.mapper.feed_error(ParseError::NotJson);
                Vec::new()
            }
            Line::TooLong => {
                active.mapper.feed_error(ParseError::TooLong);
                // A line this large is a broken stream: stop the CLI; `Done` carries the failure.
                let _ = lock(&active.child).kill();
                Vec::new()
            }
            Line::Eof => Vec::new(),
        };
        self.emit(&events)
    }

    fn done(&mut self, exit: Exit, stderr: &str) -> std::io::Result<()> {
        let now = self.now();
        let Some(mut active) = self.active.take() else {
            return Ok(());
        };
        let events = active.mapper.finish(exit, stderr, active.interrupted, now);
        let s = &active.mapper.summary;
        // Counters only: no text from the CLI is logged.
        eprintln!(
            "claude-code turn ended: events={} unknown_events={} unknown_kinds={} bad_lines={} too_long={} exit={:?}",
            s.events,
            s.unknown_events,
            s.unknown_kinds.len(),
            s.bad_lines,
            s.too_long,
            exit.code
        );
        self.emit(&events)
    }
}

fn sigint(child: &Mutex<Child>) {
    let mut guard = lock(child);
    // Only while the child has not been reaped: a reaped pid may be someone else's by now.
    if matches!(guard.try_wait(), Ok(None)) {
        let _ = Command::new("kill")
            .arg("-INT")
            .arg(guard.id().to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

/// Own threads for one child: stdout lines go to the main loop, then `Done` with the exit and the
/// stderr tail once the child is gone.
fn pump(
    child: Arc<Mutex<Child>>,
    stdout: Option<impl Read + Send + 'static>,
    stderr: Option<impl Read + Send + 'static>,
    tx: Sender<Input>,
) {
    let stderr_buf = Arc::new(Mutex::new(Vec::<u8>::new()));
    let stderr_thread = stderr.map(|mut stderr| {
        let buf = Arc::clone(&stderr_buf);
        thread::spawn(move || {
            let mut chunk = [0u8; 1024];
            while let Ok(n) = stderr.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                let mut b = lock(&buf);
                // Keep the head: the first lines say why a CLI stopped.
                let room = MAX_STDERR_BYTES.saturating_sub(b.len());
                b.extend_from_slice(&chunk[..n.min(room)]);
            }
        })
    });
    thread::spawn(move || {
        if let Some(stdout) = stdout {
            let mut reader = BufReader::new(stdout);
            loop {
                match read_bounded_line(&mut reader, MAX_LINE) {
                    Ok(Line::Eof) | Err(_) => break,
                    Ok(line) => {
                        if tx.send(Input::Out(line)).is_err() {
                            return;
                        }
                    }
                }
            }
        }
        let deadline = Instant::now() + POST_EOF_WAIT;
        let code = loop {
            let status = lock(&child).try_wait();
            match status {
                Ok(Some(status)) => break status.code(),
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
                Ok(None) => {
                    let _ = lock(&child).kill();
                    let _ = lock(&child).wait();
                    break None;
                }
                Err(_) => break None,
            }
        };
        if let Some(handle) = &stderr_thread {
            let until = Instant::now() + Duration::from_millis(200);
            while !handle.is_finished() && Instant::now() < until {
                thread::sleep(Duration::from_millis(5));
            }
        }
        let tail = String::from_utf8_lossy(&lock(&stderr_buf)).into_owned();
        let _ = tx.send(Input::Done(Exit { code }, tail));
    });
}
