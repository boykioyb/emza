//! Deterministic run engine: no threads, no I/O, no clock of its own. The caller supplies `now`
//! (real or fake milliseconds) and gets the events due by then. This is what makes every
//! scenario reproducible and testable without sleeping.

use crate::scenario::{Scenario, Step};
use emza_protocol::Sha256Hasher;
use emza_sdk::{
    ATTACHMENT_READ_MAX_BYTES, AttachmentInfo, HostCommand, LoginState, ProviderErrorKind,
    ProviderEvent, Support, UsageSource, decode_bytes,
};
use std::collections::VecDeque;

/// What the engine asks its caller to do after a call.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Output {
    pub events: Vec<ProviderEvent>,
    /// `Some(code)`: write the events, then exit the process abruptly with this code.
    pub exit: Option<u8>,
    /// `true`: the host asked for a clean shutdown.
    pub shutdown: bool,
}

/// Number of attachment chunk requests the mock keeps in flight. Sequential request/response
/// round-trips dominate large-file reads; eight 32 KiB requests bound the pipeline to 256 KiB.
const READ_PIPELINE: usize = 8;

fn fill_read_window(reading: &mut Reading, run_id: &str, now: u64, out: &mut Output) {
    let Some(file) = reading.files.get(reading.index) else {
        return;
    };
    while reading.inflight < READ_PIPELINE && !reading.eof_requested {
        let offset = reading.next_request_offset;
        out.events.push(read_request(run_id, now, file, offset));
        reading.inflight += 1;
        if offset >= file.size {
            reading.eof_requested = true;
        } else {
            reading.next_request_offset = file
                .size
                .min(offset.saturating_add(ATTACHMENT_READ_MAX_BYTES as u64));
        }
    }
}

/// The files of the message being read, one chunk at a time, before the scenario plays.
#[derive(Debug)]
struct Reading {
    files: Vec<AttachmentInfo>,
    /// Index of the file being read.
    index: usize,
    /// Bytes of that file read so far.
    offset: u64,
    /// Offset of the next read request. Reads are pipelined, so this is ahead of `offset`.
    next_request_offset: u64,
    /// Read requests sent but not yet answered. The host answers in request order.
    inflight: usize,
    /// Whether the terminating empty read at `size` has been requested.
    eof_requested: bool,
    hasher: Sha256Hasher,
    /// One line per file finished: its name, size and shortened hash, as read.
    lines: Vec<String>,
    /// The scenario to play once everything is read.
    script: VecDeque<(u64, Step)>,
}

#[derive(Debug)]
struct Active {
    run_id: String,
    started_at: u64,
    pending: VecDeque<(u64, Step)>,
    tool_started_at: Option<u64>,
    reading: Option<Reading>,
}

#[derive(Debug)]
pub struct Engine {
    scenario: Scenario,
    active: Option<Active>,
    /// Runs started so far (picks the turn of the `demo` scenario).
    turns: usize,
}

impl Engine {
    pub fn new(scenario: Scenario) -> Self {
        Self {
            scenario,
            active: None,
            turns: 0,
        }
    }

    /// Time (same unit as `now`) at which the next step is due, if a run is active.
    pub fn next_due(&self) -> Option<u64> {
        self.active
            .as_ref()
            .and_then(|a| a.pending.front().map(|(due, _)| a.started_at + due))
    }

    /// Handle one command at time `now`, then emit everything already due.
    pub fn on_command(&mut self, cmd: HostCommand, now: u64) -> Output {
        let mut out = Output::default();
        match cmd {
            HostCommand::Start {
                run_id,
                attachments,
                model,
                resume,
                ..
            } => {
                let expected_resume = (self.scenario == Scenario::Resume && self.turns > 0)
                    .then(|| format!("native-{}", self.turns - 1));
                let wrong_resume = self.scenario == Scenario::Resume && resume != expected_resume;
                let bad_options = model.is_some()
                    || wrong_resume
                    || (self.scenario != Scenario::Resume && resume.is_some());
                if bad_options {
                    // Outside the explicit resume fixture the mock has no models and no sessions:
                    // it says so instead of starting a run that ignores what was asked. A wrong
                    // handle in the resume fixture is the explicit `session_not_found` control.
                    out.events.push(ProviderEvent::Failed {
                        run_id,
                        at_ms: now,
                        code: "E_OPTIONS_UNSUPPORTED".to_owned(),
                        message: "unsupported or incorrect model/resume handle".to_owned(),
                        retryable: false,
                        kind: wrong_resume.then_some(ProviderErrorKind::SessionNotFound),
                    });
                } else if self.active.is_some() {
                    out.events.push(ProviderEvent::Failed {
                        run_id,
                        at_ms: now,
                        code: "E_BUSY".to_owned(),
                        message: "a run is already active".to_owned(),
                        retryable: true,
                        kind: None,
                    });
                } else {
                    let mut script: VecDeque<(u64, Step)> =
                        self.scenario.script_for_turn(self.turns).into();
                    self.turns += 1;
                    let reading = (!attachments.is_empty()).then(|| {
                        // The run starts now; the scenario plays after the files are read.
                        if matches!(script.front(), Some((_, Step::Started))) {
                            script.pop_front();
                        }
                        out.events.push(ProviderEvent::Started {
                            run_id: run_id.clone(),
                            at_ms: now,
                        });
                        let mut reading = Reading {
                            files: attachments,
                            index: 0,
                            offset: 0,
                            next_request_offset: 0,
                            inflight: 0,
                            eof_requested: false,
                            hasher: Sha256Hasher::new(),
                            lines: Vec::new(),
                            script: std::mem::take(&mut script),
                        };
                        fill_read_window(&mut reading, &run_id, now, &mut out);
                        reading
                    });
                    if self.scenario == Scenario::Resume {
                        out.events.push(ProviderEvent::SessionBound {
                            run_id: run_id.clone(),
                            at_ms: now,
                            native_session: format!("native-{}", self.turns - 1),
                        });
                    }
                    self.active = Some(Active {
                        run_id,
                        started_at: now,
                        pending: script,
                        tool_started_at: None,
                        reading,
                    });
                }
            }
            HostCommand::Interrupt { run_id } => match &self.active {
                Some(a) if a.run_id == run_id => {
                    if self.scenario.can_interrupt() {
                        // Steps due at or before `now` are real history; the rest is dropped.
                        self.drain(now, &mut out);
                        out.events
                            .push(ProviderEvent::Interrupted { run_id, at_ms: now });
                        self.active = None;
                        return out;
                    }
                    out.events
                        .push(ProviderEvent::InterruptUnsupported { run_id, at_ms: now });
                }
                _ => out.events.push(ProviderEvent::Failed {
                    run_id,
                    at_ms: now,
                    code: "E_UNKNOWN_RUN".to_owned(),
                    message: "no such active run".to_owned(),
                    retryable: false,
                    kind: None,
                }),
            },
            // The mock has no account and no models: it says `unsupported`, never a made-up list.
            HostCommand::ReadAccount { request_id } => {
                out.events.push(ProviderEvent::AccountStatus {
                    request_id,
                    at_ms: now,
                    support: Support::Unsupported,
                    login: LoginState::Unknown,
                    error: None,
                });
            }
            HostCommand::ListModels { request_id } => {
                out.events.push(ProviderEvent::ModelList {
                    request_id,
                    at_ms: now,
                    support: Support::Unsupported,
                    source: None,
                    fetched_at_ms: None,
                    models: Vec::new(),
                    error: None,
                });
            }
            HostCommand::AttachmentData {
                run_id,
                attachment_id,
                offset,
                data,
            } => self.on_attachment_data(&run_id, &attachment_id, offset, &data, now, &mut out),
            HostCommand::AttachmentUnavailable {
                run_id,
                attachment_id,
            } => self.on_attachment_unavailable(&run_id, &attachment_id, now, &mut out),
            HostCommand::Tick { .. } => {}
            HostCommand::Shutdown => {
                out.shutdown = true;
                return out;
            }
        }
        self.drain(now, &mut out);
        out
    }

    /// Emit everything due by `now` (call after time advanced).
    pub fn poll(&mut self, now: u64) -> Output {
        let mut out = Output::default();
        self.drain(now, &mut out);
        out
    }

    fn drain(&mut self, now: u64, out: &mut Output) {
        let Some(a) = self.active.as_mut() else {
            return;
        };
        while let Some((due, _)) = a.pending.front() {
            let due_abs = a.started_at + *due;
            if due_abs > now {
                break;
            }
            let Some((_, step)) = a.pending.pop_front() else {
                break;
            };
            let run_id = a.run_id.clone();
            let at_ms = due_abs;
            match step {
                Step::Started => out.events.push(ProviderEvent::Started { run_id, at_ms }),
                Step::Delta(text) => out.events.push(ProviderEvent::Delta {
                    run_id,
                    at_ms,
                    text,
                }),
                Step::ToolStarted(tool) => {
                    a.tool_started_at = Some(at_ms);
                    out.events.push(ProviderEvent::ToolStarted {
                        run_id,
                        at_ms,
                        tool,
                    });
                }
                Step::ToolFinished { tool, duration_ms } => {
                    let measured = a.tool_started_at.take().map(|s| at_ms - s);
                    out.events.push(ProviderEvent::ToolFinished {
                        run_id,
                        at_ms,
                        tool,
                        duration_ms: measured.or(Some(duration_ms)),
                        ok: true,
                    });
                }
                Step::Usage { input, output } => out.events.push(ProviderEvent::Usage {
                    run_id,
                    at_ms,
                    input: Some(input),
                    output: Some(output),
                    source: UsageSource::Provider,
                }),
                Step::Completed => {
                    out.events.push(ProviderEvent::Completed { run_id, at_ms });
                    a.pending.clear();
                }
                Step::Failed {
                    code,
                    message,
                    retryable,
                } => {
                    out.events.push(ProviderEvent::Failed {
                        run_id,
                        at_ms,
                        code,
                        message,
                        retryable,
                        kind: None,
                    });
                    a.pending.clear();
                }
                Step::Exit(code) => {
                    out.exit = Some(code);
                    a.pending.clear();
                    return;
                }
            }
        }
        if a.pending.is_empty() && a.reading.is_none() {
            self.active = None;
        }
    }

    /// The bytes the provider asked for: hash them, ask for the next chunk, and when the file
    /// ends (an empty answer) note what was read and go to the next file or play the scenario.
    fn on_attachment_data(
        &mut self,
        run_id: &str,
        attachment_id: &str,
        offset: u64,
        data: &str,
        now: u64,
        out: &mut Output,
    ) {
        let Some(active) = self.active.as_mut().filter(|a| a.run_id == run_id) else {
            return;
        };
        let Some(reading) = active.reading.as_mut() else {
            return;
        };
        let Some(file) = reading.files.get(reading.index) else {
            return;
        };
        if file.attachment_id != attachment_id || offset != reading.offset {
            return; // an answer to nothing asked for: ignored
        }
        let Some(bytes) = decode_bytes(data) else {
            self.read_failed(now, out);
            return;
        };
        reading.inflight = reading.inflight.saturating_sub(1);
        if !bytes.is_empty() {
            reading.hasher.update(&bytes);
            reading.offset += bytes.len() as u64;
            fill_read_window(reading, run_id, now, out);
            return;
        }
        // The end of the file: what was read is what the message said it was, or it is not.
        let hash = std::mem::take(&mut reading.hasher).finish_hex();
        let verdict = if reading.offset == file.size && hash == file.sha256 {
            ""
        } else {
            " (KHÔNG khớp với khai báo)"
        };
        reading.lines.push(format!(
            "- {}: {} byte, sha256 {}{verdict}",
            file.name,
            reading.offset,
            &hash[..8]
        ));
        self.next_file(now, out);
    }

    fn on_attachment_unavailable(
        &mut self,
        run_id: &str,
        attachment_id: &str,
        now: u64,
        out: &mut Output,
    ) {
        let Some(reading) = self
            .active
            .as_mut()
            .filter(|a| a.run_id == run_id)
            .and_then(|a| a.reading.as_mut())
        else {
            return;
        };
        let Some(file) = reading.files.get(reading.index) else {
            return;
        };
        if file.attachment_id != attachment_id {
            return;
        }
        reading
            .lines
            .push(format!("- {}: không đọc được", file.name));
        reading.hasher = Sha256Hasher::new();
        self.next_file(now, out);
    }

    /// Goes to the file after the one just finished, or says what was read and plays the
    /// scenario.
    fn next_file(&mut self, now: u64, out: &mut Output) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        let Some(reading) = active.reading.as_mut() else {
            return;
        };
        reading.index += 1;
        reading.offset = 0;
        reading.next_request_offset = 0;
        reading.inflight = 0;
        reading.eof_requested = false;
        if reading.files.get(reading.index).is_some() {
            fill_read_window(reading, &active.run_id, now, out);
            return;
        }
        let Some(done) = active.reading.take() else {
            return;
        };
        let intro = format!(
            "Đã nhận {} tệp:\n{}\n\n",
            done.files.len(),
            done.lines.join("\n")
        );
        let mut pending: VecDeque<(u64, Step)> = VecDeque::new();
        pending.push_back((0, Step::Delta(intro)));
        for (due, step) in done.script {
            pending.push_back((due.max(1), step));
        }
        active.started_at = now;
        active.pending = pending;
        self.drain(now, out);
    }

    /// A read that cannot go on (undecodable bytes): the file is reported as unreadable.
    fn read_failed(&mut self, now: u64, out: &mut Output) {
        let Some(reading) = self.active.as_mut().and_then(|a| a.reading.as_mut()) else {
            return;
        };
        if let Some(file) = reading.files.get(reading.index) {
            reading
                .lines
                .push(format!("- {}: không đọc được", file.name));
        }
        reading.hasher = Sha256Hasher::new();
        self.next_file(now, out);
    }
}

/// The request for the next chunk of `file` from `offset`.
fn read_request(run_id: &str, now: u64, file: &AttachmentInfo, offset: u64) -> ProviderEvent {
    ProviderEvent::ReadAttachment {
        run_id: run_id.to_owned(),
        at_ms: now,
        attachment_id: file.attachment_id.clone(),
        offset,
        len: ATTACHMENT_READ_MAX_BYTES as u32,
    }
}
