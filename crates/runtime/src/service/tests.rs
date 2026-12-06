use std::cell::Cell;
use std::collections::BTreeMap;

use emza_application::ports::{Author, StoredMessage, ThreadSummary};
use emza_domain::ids::{GroupId, MessageId};

use super::*;

#[derive(Default)]
struct Repository {
    /// Attachments that exist and are on no message.
    free: Vec<StoredAttachment>,
    runs: BTreeMap<RunId, (ThreadId, RunState)>,
    events: Vec<StoredEvent>,
    fail_append: bool,
    fail_state: bool,
}

impl ThreadRepository for Repository {
    fn create_group(&mut self, _: &GroupId, _: &str) -> Result<(), PortError> {
        unreachable!()
    }
    fn create_thread(&mut self, _: &GroupId, _: &ThreadId, _: &str) -> Result<(), PortError> {
        unreachable!()
    }
    fn create_child_thread(
        &mut self,
        _: &GroupId,
        _: &ThreadId,
        _: &ThreadId,
        _: &str,
    ) -> Result<(), PortError> {
        unreachable!()
    }
    fn list_threads(&self, _: &GroupId, _: u32) -> Result<Vec<ThreadSummary>, PortError> {
        unreachable!()
    }
    fn append_message(&mut self, _: &ThreadId, _: Author, _: &str) -> Result<MessageId, PortError> {
        unreachable!()
    }
    fn list_messages(
        &self,
        _: &ThreadId,
        _: Option<&MessageId>,
        _: u32,
    ) -> Result<Vec<StoredMessage>, PortError> {
        unreachable!()
    }

    fn create_run(&mut self, thread: &ThreadId, run: &RunId, _: &str) -> Result<(), PortError> {
        if self.runs.contains_key(run) {
            return Err(error("E_ALREADY_EXISTS", "run already exists", false));
        }
        self.runs
            .insert(run.clone(), (thread.clone(), RunState::Queued));
        Ok(())
    }

    fn create_run_with_attachments(
        &mut self,
        thread: &ThreadId,
        run: &RunId,
        text: &str,
        attachments: &[AttachmentId],
        _: i64,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        let mut found = Vec::new();
        for id in attachments {
            let attachment = self
                .free
                .iter()
                .find(|a| &a.id == id)
                .ok_or_else(|| error("E_INVALID_ATTACHMENT", "invalid attachment", false))?;
            found.push(attachment.clone());
        }
        self.create_run(thread, run, text)?;
        self.free.retain(|a| !found.iter().any(|f| f.id == a.id));
        Ok(found)
    }

    fn create_run_with_snapshot(
        &mut self,
        thread: &ThreadId,
        run: &RunId,
        user_text: &str,
        attachments: &[AttachmentId],
        max_age_ms: i64,
        _snapshot: &emza_application::session::NewRunSnapshot,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        self.create_run_with_attachments(thread, run, user_text, attachments, max_age_ms)
    }

    fn record_run_state(&mut self, run: &RunId, state: RunState) -> Result<(), PortError> {
        if std::mem::take(&mut self.fail_state) {
            return Err(error("E_STORAGE", "state unavailable", true));
        }
        self.runs.get_mut(run).ok_or_else(internal)?.1 = state;
        Ok(())
    }

    fn run_state(&self, thread: &ThreadId, run: &RunId) -> Result<RunState, PortError> {
        self.runs
            .get(run)
            .filter(|(owner, _)| owner == thread)
            .map(|(_, state)| *state)
            .ok_or_else(internal)
    }

    fn append_run_event(&mut self, event: &StoredEvent) -> Result<(), PortError> {
        if std::mem::take(&mut self.fail_append) {
            return Err(error("E_STORAGE", "event unavailable", true));
        }
        assert!(
            !self
                .events
                .iter()
                .any(|e| e.run == event.run && e.seq == event.seq)
        );
        self.events.push(event.clone());
        Ok(())
    }

    fn replay_run_events(
        &self,
        thread: &ThreadId,
        run: &RunId,
        since_seq: Option<u64>,
        _: u32,
    ) -> Result<Vec<StoredEvent>, PortError> {
        self.run_state(thread, run)?;
        Ok(self
            .events
            .iter()
            .filter(|e| &e.run == run && since_seq.is_none_or(|seq| e.seq > seq))
            .cloned()
            .collect())
    }
}

struct Provider {
    support: Support,
    starts: Vec<String>,
    /// Runs started with attachments: the run and the ids the provider was told about.
    attached_starts: Vec<(String, Vec<String>)>,
    option_starts: Vec<(String, StartOptions)>,
    attachments: Support,
    interrupts: usize,
    events: VecDeque<SessionEvent>,
    interrupt_error: Option<PortError>,
}

impl ProviderSession for Provider {
    fn capabilities(&self) -> SessionCapabilities {
        SessionCapabilities {
            interrupt: self.support,
            steer: Support::Unknown,
            queue: Support::Unknown,
            resume: Support::Unsupported,
            attachments: self.attachments,
        }
    }

    fn start(&mut self, run_id: &str, _: &str) -> Result<(), PortError> {
        self.starts.push(run_id.to_owned());
        Ok(())
    }

    fn start_with_attachments(
        &mut self,
        run_id: &str,
        _: &str,
        attachments: &[AttachmentRef],
        source: Arc<dyn AttachmentSource>,
    ) -> Result<(), PortError> {
        // The source works: the first file's first byte is readable through it.
        let first = attachments.first().expect("a run with attachments");
        assert_eq!(source.read(first, 0, 1).expect("readable"), b"x");
        self.attached_starts.push((
            run_id.to_owned(),
            attachments.iter().map(|a| a.id.clone()).collect(),
        ));
        Ok(())
    }

    fn start_with_options(
        &mut self,
        run_id: &str,
        text: &str,
        options: &StartOptions,
        attachments: &[AttachmentRef],
        source: Arc<dyn AttachmentSource>,
    ) -> Result<(), PortError> {
        if options.is_empty() {
            return self.start_with_attachments(run_id, text, attachments, source);
        }
        self.option_starts
            .push((run_id.to_owned(), options.clone()));
        Ok(())
    }

    fn interrupt(&mut self) -> Result<(), PortError> {
        self.interrupts += 1;
        self.interrupt_error.take().map_or(Ok(()), Err)
    }

    fn next(&mut self, wait: Duration) -> Option<SessionEvent> {
        assert_eq!(wait, Duration::ZERO);
        self.events.pop_front()
    }
}

#[derive(Default)]
struct Clock(Cell<i64>);

impl RunClock for Clock {
    fn now(&self) -> Timestamp {
        let offset_ms = self.0.get();
        self.0.set(offset_ms + 1);
        Timestamp {
            at_ms: 1_796_115_600_000 + offset_ms,
            occurred_at: format!("2026-12-01T09:00:00.{offset_ms:03}Z"),
        }
    }
}

struct Encoder;

impl RunEventEncoder for Encoder {
    fn encode(&self, envelope: &RunEnvelope) -> Result<String, PortError> {
        Ok(format!("{}:{}", envelope.event_id, envelope.event.kind()))
    }
}

type Service = RunService<Repository, Provider, Clock, Encoder>;

fn service(capacity: usize, support: Support) -> Service {
    RunService::new(
        Repository::default(),
        Provider {
            support,
            starts: Vec::new(),
            attached_starts: Vec::new(),
            option_starts: Vec::new(),
            attachments: Support::Unknown,
            interrupts: 0,
            events: VecDeque::new(),
            interrupt_error: None,
        },
        Clock::default(),
        Encoder,
        NonZeroUsize::new(capacity).unwrap(),
    )
}

fn thread() -> ThreadId {
    ThreadId::parse("t-1").unwrap()
}
fn run() -> RunId {
    RunId::parse("r-1").unwrap()
}

fn admit(service: &mut Service) {
    service
        .start(thread(), run(), "fixture".to_owned())
        .unwrap();
}

fn dispatch(service: &mut Service) -> RunEnvelope {
    let envelope = service.advance().unwrap().unwrap();
    assert!(matches!(envelope.event, RunOutput::Capabilities(_)));
    assert!(service.advance().unwrap().is_none());
    envelope
}

fn emit(service: &mut Service, event: SessionEvent) -> RunEnvelope {
    service.provider.events.push_back(event);
    service.advance().unwrap().unwrap()
}

fn state(service: &Service) -> RunState {
    service.repository().run_state(&thread(), &run()).unwrap()
}

#[test]
fn orders_and_persists_events_without_any_subscriber() {
    let mut service = service(1, Support::Supported);
    admit(&mut service);
    let first = dispatch(&mut service);
    let started = emit(&mut service, SessionEvent::Started);
    let delta = emit(&mut service, SessionEvent::Delta("xin chào".to_owned()));
    let tool = emit(
        &mut service,
        SessionEvent::ToolStarted {
            name: "read".to_owned(),
        },
    );
    let done = emit(
        &mut service,
        SessionEvent::ToolFinished {
            name: "read".to_owned(),
            ok: true,
            duration_ms: None,
        },
    );
    let usage = emit(
        &mut service,
        SessionEvent::Usage {
            input: None,
            output: None,
            source: UsageSource::Unknown,
        },
    );
    assert_eq!(
        usage.event,
        RunOutput::Usage {
            input: None,
            output: None,
            source: UsageSource::Unknown
        }
    );
    assert!(matches!(tool.event, RunOutput::ToolStarted { ref id, .. } if id == "tool-4"));
    assert!(
        matches!(done.event, RunOutput::ToolFinished { ref id, duration_ms: None, .. } if id == "tool-4")
    );
    assert!(service.advance().unwrap().is_none());
    assert_eq!(state(&service), RunState::Streaming);

    let completed = emit(&mut service, SessionEvent::Completed);
    let replay = service
        .repository()
        .replay_run_events(&thread(), &run(), Some(1), 256)
        .unwrap();
    assert_eq!(replay.len(), 6);
    for (index, event) in [first, started, delta, tool, done, usage, completed]
        .iter()
        .enumerate()
    {
        let seq = index as u64 + 1;
        assert_eq!(event.seq, seq);
        assert_eq!(event.event_id, format!("r-1:{seq}"));
        assert_eq!(
            event.timestamp.occurred_at,
            format!("2026-12-01T09:00:00.{index:03}Z")
        );
        if index > 0 {
            assert_eq!(replay[index - 1].seq, seq);
            assert_eq!(replay[index - 1].kind, event.event.kind());
            assert_eq!(replay[index - 1].at_ms, event.timestamp.at_ms);
        }
    }
    assert_eq!(state(&service), RunState::Completed);
}

#[test]
fn requires_ack_and_never_sends_duplicate_interrupt() {
    let mut service = service(1, Support::Supported);
    admit(&mut service);
    dispatch(&mut service);
    emit(&mut service, SessionEvent::Started);
    service.provider.events.push_back(SessionEvent::Interrupted);
    assert_eq!(
        service.advance().unwrap_err().code,
        "invalid_provider_event"
    );
    assert!(
        service
            .interrupt(&ThreadId::parse("other").unwrap(), &run())
            .is_err()
    );
    service.interrupt(&thread(), &run()).unwrap();
    service.interrupt(&thread(), &run()).unwrap();
    assert_eq!(service.provider.interrupts, 1);
    assert!(service.advance().unwrap().is_none());
    assert_eq!(state(&service), RunState::Interrupting);
    emit(&mut service, SessionEvent::Delta("in flight".to_owned()));
    assert_eq!(state(&service), RunState::Interrupting);
    assert_eq!(
        emit(&mut service, SessionEvent::Interrupted).event,
        RunOutput::Interrupted
    );
    assert_eq!(state(&service), RunState::Interrupted);
}

#[test]
fn completion_can_win_the_interrupt_race() {
    let mut service = service(1, Support::Supported);
    admit(&mut service);
    dispatch(&mut service);
    service.interrupt(&thread(), &run()).unwrap();
    assert_eq!(
        emit(&mut service, SessionEvent::Completed).event,
        RunOutput::Completed
    );
    assert_eq!(state(&service), RunState::Completed);
}

#[test]
fn handles_unsupported_interrupt_without_ending_run() {
    let mut unknown = service(1, Support::Unknown);
    admit(&mut unknown);
    dispatch(&mut unknown);
    assert_eq!(
        unknown.interrupt(&thread(), &run()).unwrap_err().code,
        "interrupt_unsupported"
    );
    assert_eq!(unknown.provider.interrupts, 0);

    let mut service = service(1, Support::Supported);
    admit(&mut service);
    dispatch(&mut service);
    emit(
        &mut service,
        SessionEvent::Delta("before interrupt".to_owned()),
    );
    service.interrupt(&thread(), &run()).unwrap();
    service
        .provider
        .events
        .push_back(SessionEvent::InterruptUnsupported);
    assert!(service.advance().unwrap().is_none());
    assert_eq!(service.advance().unwrap_err().code, "interrupt_unsupported");
    assert_eq!(state(&service), RunState::Streaming);
    assert_eq!(
        emit(&mut service, SessionEvent::Completed).event,
        RunOutput::Completed
    );
}

#[test]
fn publishes_safe_failed_body_without_synthesizing_completion() {
    let mut service = service(1, Support::Supported);
    admit(&mut service);
    dispatch(&mut service);
    let failed = emit(
        &mut service,
        SessionEvent::Failed(error("timeout", "raw fixture payload", true)),
    );
    assert_eq!(
        failed.event,
        RunOutput::Failed(error("timeout", "provider did not answer in time", true))
    );
    assert_eq!(state(&service), RunState::Failed);
    assert!(
        service
            .repository
            .events
            .iter()
            .all(|e| e.kind != "run.completed")
    );
}

#[test]
fn typed_provider_failures_keep_their_codes_without_provider_text() {
    for (code, fixed) in [
        ("session_not_found", "the provider has no session to resume"),
        ("rate_limited", "the provider is rate limited"),
        ("billing", "the provider reported a billing problem"),
        ("network", "the provider could not reach its service"),
        (
            "cli_unsupported_version",
            "the provider CLI version is not supported",
        ),
        ("cli_exited", "the provider CLI exited"),
    ] {
        let mut service = service(1, Support::Supported);
        admit(&mut service);
        dispatch(&mut service);
        let failed = emit(
            &mut service,
            SessionEvent::Failed(error(code, "raw fixture path and stderr", true)),
        );
        assert_eq!(
            failed.event,
            RunOutput::Failed(error(code, fixed, true)),
            "{code}"
        );
    }
}

#[test]
fn rejects_queue_overflow_before_writing_and_dispatches_fifo() {
    let mut service = service(2, Support::Supported);
    admit(&mut service);
    dispatch(&mut service);
    let second = RunId::parse("r-2").unwrap();
    let rejected = RunId::parse("r-3").unwrap();
    service
        .start(thread(), second.clone(), "second".to_owned())
        .unwrap();
    let result = service
        .start(thread(), rejected.clone(), "third".to_owned())
        .unwrap_err();
    assert_eq!(result.code, "queue_full");
    assert!(result.retryable);
    assert!(
        service
            .repository()
            .run_state(&thread(), &rejected)
            .is_err()
    );
    emit(&mut service, SessionEvent::Completed);
    let first_event = dispatch(&mut service);
    assert_eq!(first_event.run, second);
    assert_eq!(first_event.seq, 1);
    assert_eq!(service.provider.starts, ["r-1", "r-2"]);
    service
        .start(thread(), rejected, "third".to_owned())
        .unwrap();
}

#[test]
fn retains_event_across_storage_failed_attempts_without_duplicate_append() {
    let mut service = service(1, Support::Supported);
    admit(&mut service);
    dispatch(&mut service);
    service.repository.fail_append = true;
    service.repository.fail_state = true;
    service.provider.events.push_back(SessionEvent::Completed);

    assert_eq!(service.advance().unwrap_err().code, "E_STORAGE");
    assert_eq!(service.repository.events.len(), 1);
    assert_eq!(service.advance().unwrap_err().code, "E_STORAGE");
    assert_eq!(service.repository.events.len(), 2);
    assert_eq!(state(&service), RunState::Starting);
    assert_eq!(
        service.advance().unwrap().unwrap().event,
        RunOutput::Completed
    );
    assert_eq!(service.repository.events.len(), 2);
    assert_eq!(state(&service), RunState::Completed);
}

#[test]
fn interrupt_send_failure_becomes_one_terminal_failure() {
    let mut service = service(1, Support::Supported);
    admit(&mut service);
    dispatch(&mut service);
    service.provider.interrupt_error = Some(error("E_PROVIDER_EXITED", "raw fixture", false));
    service.interrupt(&thread(), &run()).unwrap();
    assert!(matches!(
        service.advance().unwrap().unwrap().event,
        RunOutput::Failed(_)
    ));
    assert_eq!(state(&service), RunState::Failed);
    assert_eq!(service.provider.interrupts, 1);
}

#[test]
fn start_limit_counts_json_escaped_bytes_and_says_why() {
    // T07-F01: 30 000 quotes are 30 000 raw bytes but 60 000 once framed for the host.
    let mut service = service(4, Support::Supported);
    let quotes = "\"".repeat(30_000);
    let err = service
        .start(thread(), RunId::parse("r-q").unwrap(), quotes)
        .unwrap_err();
    assert_eq!(err.code, "invalid_request");
    assert!(err.message.contains("too large"), "{}", err.message);
    assert!(!err.retryable);
    assert!(
        service
            .repository()
            .run_state(&thread(), &RunId::parse("r-q").unwrap())
            .is_err()
    );
    // Exactly at the limit is accepted; one byte more is not.
    let at = "a".repeat(super::MAX_TEXT_JSON_BYTES);
    service
        .start(thread(), RunId::parse("r-ok").unwrap(), at)
        .unwrap();
    let over = "a".repeat(super::MAX_TEXT_JSON_BYTES + 1);
    assert_eq!(
        service
            .start(thread(), RunId::parse("r-over").unwrap(), over)
            .unwrap_err()
            .code,
        "invalid_request"
    );
    let empty = service
        .start(thread(), RunId::parse("r-e").unwrap(), "  ".to_owned())
        .unwrap_err();
    assert_eq!(empty.message, "message is empty");
}

// ---- attachments (contract 12) ----------------------------------------------------------------

/// A source whose every file starts with "x".
struct XSource;
impl AttachmentSource for XSource {
    fn read(&self, _: &AttachmentRef, offset: u64, max: usize) -> Result<Vec<u8>, PortError> {
        Ok(vec![b'x'; usize::from(offset == 0 && max > 0)])
    }
}

fn stored(id: &str, name: &str) -> StoredAttachment {
    StoredAttachment {
        id: AttachmentId::parse(id).unwrap(),
        name: name.to_owned(),
        size: 1,
        media_type: None,
        sha256: "ab".repeat(32),
        created_ms: 1,
    }
}

fn with_files(support: Support) -> Service {
    let mut service = service(2, Support::Supported);
    service.provider.attachments = support;
    service.repository.free = vec![stored("a-1", "một"), stored("a-2", "hai")];
    service.set_attachment_source(Arc::new(XSource));
    service
}

fn ids(list: &[&str]) -> Vec<AttachmentId> {
    list.iter()
        .map(|id| AttachmentId::parse(id).unwrap())
        .collect()
}

#[test]
fn a_run_with_attachments_tells_the_provider_which_files_and_gives_it_a_source() {
    for support in [Support::Supported, Support::Unknown] {
        let mut service = with_files(support);
        let attached = service
            .start_with_attachments(thread(), run(), "xem".to_owned(), &ids(&["a-2", "a-1"]), 1)
            .unwrap();
        assert_eq!(
            attached.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(),
            ["hai", "một"],
            "in the order asked"
        );
        dispatch(&mut service); // capabilities
        service.advance().unwrap(); // the start of the provider
        assert_eq!(
            service.provider.attached_starts,
            vec![("r-1".to_owned(), vec!["a-2".to_owned(), "a-1".to_owned()])],
            "{support:?}: a provider that never said is given the files too"
        );
        assert!(service.provider.starts.is_empty(), "not the plain start");
    }
}

#[test]
fn a_run_without_attachments_starts_the_plain_way_even_when_a_source_is_set() {
    let mut service = with_files(Support::Supported);
    service.start(thread(), run(), "chào".to_owned()).unwrap();
    dispatch(&mut service);
    service.advance().unwrap();
    assert_eq!(service.provider.starts, ["r-1"]);
    assert!(service.provider.attached_starts.is_empty());
}

#[test]
fn a_provider_that_said_it_cannot_take_attachments_refuses_before_anything_is_written() {
    let mut service = with_files(Support::Unsupported);
    let failure = service
        .start_with_attachments(thread(), run(), "xem".to_owned(), &ids(&["a-1"]), 1)
        .unwrap_err();
    assert_eq!(
        (failure.code, failure.message.as_str()),
        (
            "attachments_unsupported",
            "the provider cannot take attachments"
        )
    );
    assert!(service.repository.runs.is_empty(), "no run");
    assert_eq!(service.repository.free.len(), 2, "the files are still free");
    // The queue is not used up by a refusal.
    service.start(thread(), run(), "chào".to_owned()).unwrap();
}

#[test]
fn without_a_source_attachments_are_refused_rather_than_started_unreadable() {
    let mut service = service(2, Support::Supported);
    service.repository.free = vec![stored("a-1", "một")];
    let failure = service
        .start_with_attachments(thread(), run(), "xem".to_owned(), &ids(&["a-1"]), 1)
        .unwrap_err();
    assert_eq!(failure.code, "attachments_unsupported");
    assert!(service.repository.runs.is_empty());
}

#[test]
fn an_attachment_that_cannot_be_attached_leaves_no_run_and_keeps_its_place_in_the_queue() {
    let mut service = with_files(Support::Supported);
    let failure = service
        .start_with_attachments(
            thread(),
            run(),
            "xem".to_owned(),
            &ids(&["a-1", "ghost"]),
            1,
        )
        .unwrap_err();
    assert_eq!(failure.code, "E_INVALID_ATTACHMENT");
    assert!(service.repository.runs.is_empty());
    assert_eq!(service.repository.free.len(), 2);
    service.start(thread(), run(), "a".to_owned()).unwrap();
    service
        .start(thread(), RunId::parse("r-2").unwrap(), "b".to_owned())
        .unwrap();
    assert_eq!(
        service
            .start(thread(), RunId::parse("r-3").unwrap(), "c".to_owned())
            .unwrap_err()
            .code,
        "queue_full",
        "capacity 2: the refused one took none of it"
    );
}

#[test]
fn model_resume_and_native_session_binding_cross_the_runtime_boundary() {
    let mut service = service(2, Support::Unsupported);
    let snapshot = emza_application::session::NewRunSnapshot {
        package_id: "emza/mock".to_owned(),
        package_version: Some("0".to_owned()),
        account_id: Some("acct-1".to_owned()),
        model_id: Some("model-1".to_owned()),
        bot_name: "Leader".to_owned(),
        membership_id: Some("mem-1".to_owned()),
    };
    let options = StartOptions {
        model: Some("model-1".to_owned()),
        resume: Some("native-before".to_owned()),
    };
    service
        .start_with_snapshot_options(
            thread(),
            run(),
            "hello".to_owned(),
            &[],
            0,
            Some(&snapshot),
            options.clone(),
        )
        .expect("admit");
    service.advance().expect("capabilities");
    service.advance().expect("provider start");
    assert_eq!(
        service.provider.option_starts,
        vec![("r-1".to_owned(), options)]
    );

    service
        .provider
        .events
        .push_back(SessionEvent::SessionBound {
            native_session: "native-after".to_owned(),
        });
    assert!(service.advance().expect("session bound").is_none());
    assert_eq!(
        service.take_session_binding(),
        Some((thread(), "mem-1".to_owned(), "native-after".to_owned()))
    );
    assert_eq!(service.take_session_binding(), None);
}

#[test]
fn session_not_found_marks_the_native_binding_for_removal() {
    let mut service = service(2, Support::Unsupported);
    let snapshot = emza_application::session::NewRunSnapshot {
        package_id: "emza/mock".to_owned(),
        package_version: Some("0".to_owned()),
        account_id: Some("acct-1".to_owned()),
        model_id: None,
        bot_name: "Leader".to_owned(),
        membership_id: Some("mem-1".to_owned()),
    };
    service
        .start_with_snapshot_options(
            thread(),
            run(),
            "hello".to_owned(),
            &[],
            0,
            Some(&snapshot),
            StartOptions {
                model: None,
                resume: Some("native-stale".to_owned()),
            },
        )
        .expect("admit");
    service.advance().expect("capabilities");
    service.advance().expect("provider start");
    service
        .provider
        .events
        .push_back(SessionEvent::Failed(error(
            "session_not_found",
            "the provider has no session to resume",
            false,
        )));
    let event = service.advance().expect("failure").expect("terminal event");
    assert!(matches!(event.event, RunOutput::Failed(_)));
    assert_eq!(
        service.take_session_invalidation(),
        Some((thread(), "mem-1".to_owned()))
    );
    assert_eq!(service.take_session_invalidation(), None);
}
