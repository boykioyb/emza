//! In-process daemon wiring tests using the six T04 scenarios over local stdio.

use super::{ProviderConfig, Wiring};
use emza_protocol::{Event, EventEnvelope, UsageSource, error_code, is_rfc3339_utc};
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Every thread of the listing, following the pages like a client does (what `thread_list`
/// returned before it was paged).
fn list_all(
    backend: &impl emza_transport::Backend,
    group: Option<&str>,
) -> Vec<emza_transport::ThreadDto> {
    let mut all = Vec::new();
    let mut before: Option<String> = None;
    loop {
        let page = backend
            .thread_list(group, before.as_deref(), 256)
            .expect("list page");
        before = page.entries.last().map(|e| e.next_before.clone());
        let more = page.more;
        all.extend(page.into_threads());
        if !more {
            return all;
        }
        assert!(all.len() <= 100_000, "paging never ends");
    }
}

const GROUP: &str = "group-wiring";
const THREAD: &str = "thread-wiring";
const WAIT: Duration = Duration::from_secs(5);

fn mock_binary() -> &'static Path {
    static BINARY: OnceLock<PathBuf> = OnceLock::new();
    BINARY.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        // Build offline from the same sources as the workspace. A separate target directory
        // avoids taking the lock of the outer Cargo test invocation.
        let target = root.join("target/server-wiring-mock-test");
        let status = Command::new(env!("CARGO"))
            .args([
                "build",
                "--quiet",
                "--locked",
                "--offline",
                "-p",
                "emza-providers-mock",
            ])
            .arg("--target-dir")
            .arg(&target)
            .current_dir(root)
            .status()
            .expect("build the T04 mock executable");
        assert!(status.success(), "T04 mock build failed: {status}");
        target.join("debug").join(format!(
            "emza-providers-mock{}",
            std::env::consts::EXE_SUFFIX
        ))
    })
}

struct TestDb(PathBuf);

impl TestDb {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        for _ in 0..32 {
            let number = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!("emza-wiring-{}-{number}", std::process::id());
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test database directory: {error}"),
            }
        }
        panic!("could not allocate a unique test database directory");
    }

    fn open(&self, scenario: &str) -> Wiring {
        let args: Vec<OsString> = ["--scenario", scenario, "--clock", "real"]
            .into_iter()
            .map(Into::into)
            .collect();
        let config = ProviderConfig::new("test", "mock", mock_binary().to_owned(), args)
            .expect("allow the mock in the test channel");
        let mut wiring = Wiring::open(&self.0.join("daemon.sqlite"), config, NonZeroUsize::MIN)
            .expect("open wiring with a local SQLite database");
        // These tests start the mock directly rather than through the dev/test package registry.
        // Give that direct test shape the same account exception the mock manifest declares.
        wiring.provider_needs_account = false;
        wiring
    }

    fn open_shell_descendant_fixture(&self, pid_file: &Path) -> Wiring {
        let script = r#"/bin/sleep 600 &
echo $! > '@PID@'
printf '%s\n' '{"sdk":1,"provider":"shell-fixture","capabilities":{"interrupt":"unknown","steer":"unknown","queue":"unknown","resume":"unknown","usage":"unknown"}}'
exec /bin/cat > /dev/null
"#
        .replace("@PID@", &pid_file.display().to_string());
        let args: Vec<OsString> = ["-c", &script, "provider-fixture"]
            .into_iter()
            .map(Into::into)
            .collect();
        let config = ProviderConfig::new("test", "shell-fixture", PathBuf::from("/bin/sh"), args)
            .expect("direct shell fixture");
        let mut wiring = Wiring::open(&self.0.join("daemon.sqlite"), config, NonZeroUsize::MIN)
            .expect("open wiring with the shell fixture");
        wiring.provider_needs_account = false;
        wiring
    }
}

impl Drop for TestDb {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn start(wiring: &mut Wiring) -> String {
    wiring.create_group(GROUP, "Group").expect("create group");
    wiring
        .create_thread(GROUP, THREAD, "Thread")
        .expect("create thread");
    wiring.start(THREAD, "hello wiring").expect("start the run")
}

fn terminal(event: &Event) -> bool {
    matches!(
        event,
        Event::RunCompleted | Event::RunInterrupted | Event::RunFailed { .. }
    )
}

fn drive_until(
    wiring: &mut Wiring,
    run_id: &str,
    observed: &mut Vec<EventEnvelope>,
    stop: impl Fn(&Event) -> bool,
) {
    let deadline = Instant::now() + WAIT;
    while Instant::now() < deadline {
        if let Some(envelope) = wiring.advance().expect("advance the running daemon") {
            let reached = stop(&envelope.event);
            assert_eq!(envelope.run_id, run_id);
            assert_eq!(envelope.seq, observed.len() as u64 + 1);
            assert!(is_rfc3339_utc(&envelope.occurred_at));
            observed.push(envelope);
            if reached {
                return;
            }
            assert!(!terminal(&observed.last().expect("just pushed").event));
            assert!(observed.len() < 64, "mock produced too many events");
        } else {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    panic!(
        "timed out waiting for {run_id} after {} events",
        observed.len()
    );
}

fn assert_completed(events: &[EventEnvelope]) {
    assert_eq!(
        events.last().map(|envelope| &envelope.event),
        Some(&Event::RunCompleted)
    );
}

#[test]
fn usage_persists_ordered_events_and_replays_only_after_cursor() {
    let db = TestDb::new();
    let mut wiring = db.open("usage");
    let run_id = start(&mut wiring);
    let mut events = Vec::new();

    drive_until(
        &mut wiring,
        &run_id,
        &mut events,
        |event| matches!(event, Event::RunStarted { thread_id, .. } if thread_id == THREAD),
    );
    let cursor = events.last().expect("started was observed").seq;
    assert_eq!(
        wiring.replay(&run_id, None).expect("replay the prefix"),
        events
    );

    // The daemon continues advancing with no subscriber. The caller retrieves the suffix
    // from the recorded cursor after the terminal event has been committed.
    drive_until(&mut wiring, &run_id, &mut events, terminal);
    assert_completed(&events);
    assert!(events.iter().any(|envelope| {
        envelope.event
            == Event::Usage {
                input: Some(12),
                output: Some(2),
                source: UsageSource::Provider,
            }
    }));
    let tool_started = events.iter().find_map(|envelope| match &envelope.event {
        Event::ToolStarted { tool_call_id, .. } => Some(tool_call_id),
        _ => None,
    });
    assert!(tool_started.is_some());
    assert!(events.iter().any(|envelope| matches!(
        &envelope.event,
        Event::ToolFinished { tool_call_id, ok: true, duration_ms: Some(40), .. }
            if Some(tool_call_id) == tool_started
    )));
    assert_eq!(
        events
            .iter()
            .map(|envelope| &envelope.event_id)
            .collect::<HashSet<_>>()
            .len(),
        events.len()
    );

    drop(wiring);
    let reopened = db.open("usage");
    let replayed = reopened
        .replay(&run_id, Some(cursor))
        .expect("replay committed events from reopened SQLite");
    assert_eq!(replayed, events[cursor as usize..]);
    assert!(
        reopened
            .replay(&run_id, events.last().map(|event| event.seq))
            .expect("replay at terminal cursor")
            .is_empty()
    );
}

#[test]
fn no_usage_completes_without_fabricating_token_counts() {
    let db = TestDb::new();
    let mut wiring = db.open("no_usage");
    let run_id = start(&mut wiring);
    let mut events = Vec::new();
    drive_until(&mut wiring, &run_id, &mut events, terminal);
    assert_completed(&events);
    assert!(
        events
            .iter()
            .all(|envelope| !matches!(envelope.event, Event::Usage { .. }))
    );
}

#[test]
fn provider_error_keeps_partial_output_and_persists_the_failure() {
    let db = TestDb::new();
    let mut wiring = db.open("error");
    let run_id = start(&mut wiring);
    let mut events = Vec::new();
    drive_until(&mut wiring, &run_id, &mut events, terminal);
    assert!(
        events
            .iter()
            .any(|envelope| matches!(envelope.event, Event::MessageDelta { .. }))
    );
    assert!(matches!(
        &events.last().expect("terminal event").event,
        Event::RunFailed { error }
            if error.code == "provider_quota" && !error.retryable && !error.message.is_empty()
    ));
    assert_eq!(
        wiring.replay(&run_id, None).expect("replay failed run"),
        events
    );
}

#[test]
fn slow_run_interrupt_is_emitted_only_after_provider_ack() {
    let db = TestDb::new();
    let mut wiring = db.open("slow");
    let run_id = start(&mut wiring);
    let mut events = Vec::new();
    drive_until(&mut wiring, &run_id, &mut events, |event| {
        matches!(event, Event::MessageDelta { .. })
    });

    wiring
        .interrupt(&run_id)
        .expect("send the interrupt command");
    assert_eq!(
        wiring
            .replay(&run_id, None)
            .expect("replay before consuming the provider ack"),
        events
    );
    drive_until(&mut wiring, &run_id, &mut events, terminal);
    assert_eq!(
        events.last().map(|envelope| &envelope.event),
        Some(&Event::RunInterrupted)
    );
}

#[test]
fn disconnected_provider_process_becomes_a_retryable_failure() {
    let db = TestDb::new();
    let mut wiring = db.open("disconnect");
    let run_id = start(&mut wiring);
    let mut events = Vec::new();
    drive_until(&mut wiring, &run_id, &mut events, terminal);

    assert!(matches!(
        &events.last().expect("terminal event").event,
        Event::RunFailed { error } if error.code == error_code::PROVIDER_FAILED && error.retryable
    ));
    assert_eq!(
        wiring.replay(&run_id, None).expect("replay after exit"),
        events
    );
}

#[test]
fn unsupported_interrupt_is_rejected_and_the_run_completes() {
    let db = TestDb::new();
    let mut wiring = db.open("no_interrupt");
    let run_id = start(&mut wiring);
    let mut events = Vec::new();
    drive_until(&mut wiring, &run_id, &mut events, |event| {
        matches!(event, Event::RunStarted { .. })
    });

    assert!(matches!(
        &events[0].event,
        Event::ProviderCapabilities { capabilities } if !capabilities.interrupt
    ));
    let error = wiring
        .interrupt(&run_id)
        .expect_err("interrupt unsupported");
    assert_eq!(error.code, error_code::INTERRUPT_UNSUPPORTED);
    drive_until(&mut wiring, &run_id, &mut events, terminal);
    assert_completed(&events);
}

#[test]
fn production_channel_refuses_mock_provider_configuration() {
    assert!(ProviderConfig::new("stable", "mock", PathBuf::from("/unused"), Vec::new()).is_err());
}

#[test]
fn worker_drives_runs_without_a_subscriber_and_pages_the_recorded_suffix() {
    use super::worker::test_backend;
    use emza_transport::Backend;

    let db = TestDb::new();
    let config = ProviderConfig::new(
        "test",
        "mock",
        mock_binary().to_owned(),
        ["--scenario", "usage"].map(OsString::from).to_vec(),
    )
    .unwrap();
    let backend = test_backend(db.0.join("worker.sqlite"), config).unwrap();

    let thread = backend
        .thread_create(GROUP, None, "Daemon-owned thread")
        .unwrap();
    // The ack of a create is the card the feed shows (contract 10); the flat list keeps its
    // old, smaller shape.
    assert_eq!((thread.run_count, thread.child_count), (Some(0), Some(0)));
    assert!(thread.created_at.is_some() && thread.last_run_state.is_none());
    let flat = emza_transport::ThreadDto {
        created_at: None,
        last_activity_at: None,
        run_count: None,
        child_count: None,
        ..thread.clone()
    };
    assert_eq!(list_all(&backend, None), std::slice::from_ref(&flat));
    assert_eq!(list_all(&backend, Some(GROUP)), std::slice::from_ref(&flat));
    assert!(list_all(&backend, Some("other-group")).is_empty());
    let run = backend
        .run_start(&thread.thread_id, "hello worker")
        .unwrap();
    let deadline = Instant::now() + WAIT;
    loop {
        let page = backend.run_events(&run, None, 1).unwrap();
        assert!(page.events.len() <= 1);
        if page.last_seq >= 2 {
            assert_eq!(page.events[0].seq, 1);
            let last = backend
                .run_events(&run, Some(page.last_seq - 1), 1)
                .unwrap();
            if matches!(last.events[0].event, Event::RunCompleted) {
                assert_eq!(backend.run_last_seq(&run).unwrap(), last.last_seq);
                assert!(
                    backend
                        .run_events(&run, Some(last.last_seq), 1)
                        .unwrap()
                        .events
                        .is_empty()
                );
                break;
            }
        }
        assert!(Instant::now() < deadline, "worker did not finish the run");
        std::thread::sleep(Duration::from_millis(5));
    }

    let (_, inner) = run.split_once(':').unwrap();
    let wrong_scope = format!("other-thread:{inner}");
    assert_eq!(
        backend.run_last_seq(&wrong_scope).unwrap_err().code,
        error_code::INVALID_REQUEST
    );
}

#[test]
fn utc_envelope_handles_calendar_and_millisecond_boundaries() {
    use super::{MAX_UTC_MILLIS, MIN_UTC_MILLIS, format_utc};
    for (millis, value) in [
        (MIN_UTC_MILLIS, "0000-01-01T00:00:00.000Z"),
        (-1, "1969-12-31T23:59:59.999Z"),
        (0, "1970-01-01T00:00:00.000Z"),
        (951_782_400_007, "2000-02-29T00:00:00.007Z"),
        (MAX_UTC_MILLIS, "9999-12-31T23:59:59.999Z"),
    ] {
        assert_eq!(format_utc(millis), value);
    }
}

fn lookup(pairs: &[(&'static str, &'static str)]) -> impl Fn(&str) -> Option<OsString> + use<> {
    let map: Vec<(String, OsString)> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), OsString::from(*v)))
        .collect();
    move |name| map.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())
}

#[test]
fn stable_channel_without_provider_names_the_real_cause() {
    // Wiring 57-66 used to say "mock provider requires dev or test" here, which hid the cause.
    let error = ProviderConfig::from_lookup(lookup(&[])).unwrap_err();
    assert_eq!(error.code, error_code::INVALID_REQUEST);
    assert!(
        error.message.contains("EMZA_PROVIDER is not set"),
        "{}",
        error.message
    );
    assert!(error.message.contains("`stable`"), "{}", error.message);
    assert!(
        !error.message.contains("mock provider requires"),
        "{}",
        error.message
    );
}

#[test]
fn explicit_mock_on_stable_is_refused_as_disabled() {
    let error = ProviderConfig::from_lookup(lookup(&[("EMZA_PROVIDER", "mock")])).unwrap_err();
    assert_eq!(error.code, "provider_disabled");
    assert!(error.message.contains("dev or test"), "{}", error.message);
}

#[test]
fn dev_and_test_default_to_mock_and_other_providers_need_a_program() {
    assert!(ProviderConfig::from_lookup(lookup(&[("EMZA_CHANNEL", "test")])).is_ok());
    assert!(ProviderConfig::from_lookup(lookup(&[("EMZA_CHANNEL", "dev")])).is_ok());
    let error = ProviderConfig::from_lookup(lookup(&[("EMZA_PROVIDER", "codex")])).unwrap_err();
    assert!(
        error.message.contains("EMZA_PROVIDER_PROGRAM"),
        "{}",
        error.message
    );
}

#[test]
fn provider_env_is_the_allowlist_not_the_parent_environment() {
    // T05-F02: SpawnSpec.env only ever holds allowlisted names, and the channel comes from config.
    let config = ProviderConfig::new("test", "mock", mock_binary().to_path_buf(), Vec::new())
        .expect("config");
    let names: Vec<String> = config
        .env
        .iter()
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect();
    for name in &names {
        // On `test` the dev/test knobs may be there too (R2-44); on any other channel they never are
        // (`provider_env_of_stable_never_carries_a_dev_test_knob`).
        assert!(
            emza_plugin_host::env::ALLOWED_ENV.contains(&name.as_str())
                || emza_plugin_host::env::DEV_TEST_ENV.contains(&name.as_str()),
            "{name} is not allowlisted"
        );
    }
    assert_eq!(
        config
            .env
            .iter()
            .filter(|(k, _)| k == "EMZA_CHANNEL")
            .count(),
        1
    );
    assert!(
        config
            .env
            .iter()
            .any(|(k, v)| k == "EMZA_CHANNEL" && v == "test")
    );
}

#[test]
fn port_errors_go_through_the_shared_table() {
    let mapped = super::wire_error(emza_application::ports::PortError {
        code: "E_SQLITE_BUSY",
        message: "/Users/someone/.emza/db locked".to_owned(),
        retryable: true,
    });
    assert_eq!(
        (mapped.code.as_str(), mapped.message.as_str()),
        ("internal", "internal error")
    );
    let full = super::wire_error(emza_application::ports::PortError {
        code: "queue_full",
        message: "run queue is full".to_owned(),
        retryable: false,
    });
    assert_eq!((full.code.as_str(), full.retryable), ("queue_full", true));
}

mod accounts;
mod attachments;
mod feed;
mod packages;
mod projects;
mod t16c;
mod thread_list;
