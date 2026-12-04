//! P02 POC adapter: Claude Code headless (`-p --output-format stream-json`) -> typed events.
//! Only flags present in `claude --help` of the pinned version (2.1.322) are emitted. Unknown event
//! types are preserved (`Event::Unknown`), never dropped silently and never a panic.
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub const MAX_LINE: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Init {
        session_id: String,
        model: String,
        version: String,
        api_key_source: String,
    },
    /// system events other than init (status, compact_boundary, ...), kept with their subtype.
    System {
        subtype: String,
        raw: Value,
    },
    /// `stream_event` partial chunk (only with --include-partial-messages). Text delta extracted if present.
    Partial {
        text_delta: Option<String>,
    },
    Assistant {
        text: String,
        synthetic: bool,
    },
    Result {
        is_error: bool,
        terminal_reason: Option<String>,
        result: String,
        session_id: String,
        local_command: Option<String>,
    },
    Unknown(Value),
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    TooLong,
    NotJson(String),
    NotObject,
}

pub fn parse_line(line: &str) -> Result<Event, ParseError> {
    if line.len() > MAX_LINE {
        return Err(ParseError::TooLong);
    }
    let v: Value = serde_json::from_str(line).map_err(|e| ParseError::NotJson(e.to_string()))?;
    let o = v.as_object().ok_or(ParseError::NotObject)?;
    let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    Ok(match (s("type").as_str(), s("subtype").as_str()) {
        ("system", "init") => Event::Init {
            session_id: s("session_id"),
            model: s("model"),
            version: s("claude_code_version"),
            api_key_source: s("apiKeySource"),
        },
        ("system", sub) => Event::System {
            subtype: sub.to_string(),
            raw: v.clone(),
        },
        ("stream_event", _) => Event::Partial {
            text_delta: o
                .get("event")
                .and_then(|e| e.pointer("/delta/text"))
                .and_then(Value::as_str)
                .map(String::from),
        },
        ("assistant", _) => {
            let m = o.get("message");
            let text = m
                .and_then(|m| m.get("content"))
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|b| b.get("text").and_then(Value::as_str))
                        .collect::<Vec<_>>()
                        .join("")
                })
                .unwrap_or_default();
            let synthetic =
                m.and_then(|m| m.get("model")).and_then(Value::as_str) == Some("<synthetic>");
            Event::Assistant { text, synthetic }
        }
        ("result", _) => Event::Result {
            is_error: o.get("is_error").and_then(Value::as_bool).unwrap_or(false),
            terminal_reason: o
                .get("terminal_reason")
                .and_then(Value::as_str)
                .map(String::from),
            result: s("result"),
            session_id: s("session_id"),
            local_command: o
                .get("local_command")
                .and_then(Value::as_str)
                .map(String::from),
        },
        _ => Event::Unknown(v),
    })
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Ok {
        text: String,
    },
    /// Observed on 2.1.322 when logged out: result.is_error + terminal_reason "api_error" + text "Not logged in".
    /// No machine-readable code exists in the output (api_error_status is null) => text match is the only signal.
    AuthRequired {
        message: String,
    },
    ApiError {
        message: String,
    },
    /// `--resume <id>` with unknown id (observed 2.1.322): exit 1, stderr "No conversation found ..."; stdout is empty in
    /// `json` mode and a single `result` (subtype error_during_execution, is_error) in `stream-json` mode.
    SessionNotFound,
    Interrupted,
    /// stream ended without a result event
    Truncated,
    Failed {
        exit: Option<i32>,
        stderr: String,
    },
}

#[derive(Default, Debug)]
pub struct Summary {
    pub session_id: Option<String>,
    pub api_key_source: Option<String>,
    pub version: Option<String>,
    pub partial_text: String,
    pub assistant_text: Vec<String>,
    pub compact_boundary: bool,
    pub unknown_events: usize,
    pub bad_lines: usize,
    pub result: Option<Event>,
    pub events: usize,
}

impl Summary {
    pub fn feed(&mut self, line: &str) {
        match parse_line(line) {
            Err(_) => self.bad_lines += 1,
            Ok(e) => {
                self.events += 1;
                match &e {
                    Event::Init {
                        session_id,
                        version,
                        api_key_source,
                        ..
                    } => {
                        self.session_id = Some(session_id.clone());
                        self.version = Some(version.clone());
                        self.api_key_source = Some(api_key_source.clone());
                    }
                    Event::System { subtype, .. } if subtype == "compact_boundary" => {
                        self.compact_boundary = true
                    }
                    Event::Partial {
                        text_delta: Some(t),
                    } => self.partial_text.push_str(t),
                    Event::Assistant { text, .. } => self.assistant_text.push(text.clone()),
                    Event::Unknown(_) => self.unknown_events += 1,
                    Event::Result { .. } => self.result = Some(e.clone()),
                    _ => {}
                }
            }
        }
    }
    pub fn outcome(&self, exit: Option<i32>, stderr: &str, interrupted: bool) -> Outcome {
        if interrupted {
            return Outcome::Interrupted;
        }
        if stderr.contains("No conversation found with session ID") {
            return Outcome::SessionNotFound;
        }
        match &self.result {
            Some(Event::Result {
                is_error: false,
                result,
                ..
            }) => Outcome::Ok {
                text: result.clone(),
            },
            Some(Event::Result {
                is_error: true,
                terminal_reason,
                result,
                ..
            }) => {
                let synthetic_login = self
                    .assistant_text
                    .iter()
                    .chain(std::iter::once(result))
                    .any(|t| t.contains("Not logged in"));
                if terminal_reason.as_deref() == Some("api_error") && synthetic_login {
                    Outcome::AuthRequired {
                        message: result.clone(),
                    }
                } else {
                    Outcome::ApiError {
                        message: result.clone(),
                    }
                }
            }
            _ if exit == Some(0) => Outcome::Truncated,
            _ => Outcome::Failed {
                exit,
                stderr: stderr.chars().take(500).collect(),
            },
        }
    }
}

/// Flags this adapter may emit; each must exist in `claude --help` of the pinned version (checked in tests).
pub struct Spec {
    pub prompt: String,
    pub resume: Option<String>,
    pub fork_session: bool,
    pub session_id: Option<String>,
    pub partial: bool,
    pub no_persistence: bool,
}

impl Spec {
    pub fn args(&self) -> Vec<String> {
        let mut a: Vec<String> = vec![
            "-p".into(),
            self.prompt.clone(),
            "--output-format".into(),
            "stream-json".into(),
            "--verbose".into(),
        ];
        if self.partial {
            a.push("--include-partial-messages".into());
        }
        if let Some(r) = &self.resume {
            a.push("--resume".into());
            a.push(r.clone());
        }
        if self.fork_session {
            a.push("--fork-session".into());
        }
        if let Some(s) = &self.session_id {
            a.push("--session-id".into());
            a.push(s.clone());
        }
        if self.no_persistence {
            a.push("--no-session-persistence".into());
        }
        a
    }
}

/// Isolated environment: scrubbed env, private HOME and CLAUDE_CONFIG_DIR (no real login, no ANTHROPIC_* passthrough).
pub struct Isolation {
    pub root: PathBuf,
}
impl Isolation {
    pub fn new(tag: &str) -> Self {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();
        let root = PathBuf::from(format!("/tmp/p02-{}-{tag}-{n}", std::process::id()));
        for d in ["home", "cfg", "work"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        Isolation { root }
    }
    pub fn apply(&self, c: &mut Command) {
        c.env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", self.root.join("home"))
            .env("CLAUDE_CONFIG_DIR", self.root.join("cfg"))
            .env("TMPDIR", &self.root)
            .current_dir(self.root.join("work"));
    }
}
impl Drop for Isolation {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub struct Run {
    child: Child,
    pub summary: Summary,
    stderr_path: PathBuf,
    interrupted: bool,
}

impl Run {
    /// `program` is the pinned claude binary (or a mock script taking the same position).
    pub fn spawn(program: &Path, args: &[String], iso: &Isolation) -> std::io::Result<Run> {
        let mut c = Command::new(program);
        c.args(args);
        iso.apply(&mut c);
        let stderr_path = iso.root.join(format!("stderr-{}", std::process::id()));
        c.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(std::fs::File::create(&stderr_path)?);
        Ok(Run {
            child: c.spawn()?,
            summary: Summary::default(),
            stderr_path,
            interrupted: false,
        })
    }
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Read lines until EOF or `stop_after` events. Returns when the stream ends.
    pub fn pump(&mut self, stop_after: Option<usize>, on_event: &mut dyn FnMut(&Summary)) {
        let out = self.child.stdout.take().expect("stdout");
        let mut r = BufReader::new(out);
        let mut line = String::new();
        loop {
            line.clear();
            match r.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    self.summary.feed(line.trim_end());
                    on_event(&self.summary);
                    if stop_after.is_some_and(|n| self.summary.events >= n) {
                        self.child.stdout = Some(r.into_inner());
                        return;
                    }
                }
            }
        }
    }

    /// Interrupt = SIGINT, then SIGKILL after `grace`. Returns elapsed until the process is gone.
    /// (Control-protocol interrupt is NOT used: it is not documented in `--help`.)
    pub fn interrupt(&mut self, grace: Duration) -> Duration {
        let t0 = Instant::now();
        self.interrupted = true;
        let _ = Command::new("kill")
            .args(["-INT", &self.child.id().to_string()])
            .status();
        while t0.elapsed() < grace {
            if let Ok(Some(_)) = self.child.try_wait() {
                return t0.elapsed();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        t0.elapsed()
    }

    pub fn finish(mut self) -> (Option<i32>, String, Summary, bool) {
        let st = self.child.wait().ok().and_then(|s| s.code());
        let err = std::fs::read_to_string(&self.stderr_path).unwrap_or_default();
        (st, err, self.summary, self.interrupted)
    }
}
