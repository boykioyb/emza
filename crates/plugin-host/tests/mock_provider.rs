//! M2-T05 acceptance. The actual T04 mock executable is driven over SDK stdio.
#![allow(clippy::expect_used)]

use emza_application::{
    ports::Support,
    provider::{ProviderSession, SessionEvent, UsageSource},
};
use emza_plugin_host::{HostError, PluginHost, SDK_PROTOCOL_VERSION, SpawnSpec};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

const WAIT: Duration = Duration::from_secs(5);

fn mock_bin() -> &'static Path {
    static BIN: OnceLock<PathBuf> = OnceLock::new();
    BIN.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        // Use a distinct Cargo target directory so the test cannot wait on its own build lock.
        let target = root.join("target/plugin-host-mock-test");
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
            .expect("run cargo build");
        assert!(status.success(), "building the mock provider failed");
        target.join("debug").join(format!(
            "emza-providers-mock{}",
            std::env::consts::EXE_SUFFIX
        ))
    })
}

fn spec(scenario: &str) -> SpawnSpec {
    let mut spec = SpawnSpec::new(mock_bin());
    spec.args = ["--scenario", scenario, "--clock", "fake"]
        .into_iter()
        .map(Into::into)
        .collect();
    spec.env = vec![("EMZA_CHANNEL".into(), "test".into())];
    spec
}

fn collect(host: &mut PluginHost) -> Vec<SessionEvent> {
    let mut events = Vec::new();
    while let Some(event) = host.next(WAIT) {
        let terminal = matches!(
            event,
            SessionEvent::Completed | SessionEvent::Failed(_) | SessionEvent::Interrupted
        );
        events.push(event);
        if terminal || events.len() == 64 {
            break;
        }
    }
    events
}

#[test]
fn hello_and_stream_use_the_sdk_and_preserve_tool_and_usage_details() {
    let mut host = PluginHost::spawn(&spec("usage")).expect("spawn mock");
    assert_eq!(host.hello().sdk, SDK_PROTOCOL_VERSION);
    assert_eq!(host.capabilities().interrupt, Support::Supported);
    assert_eq!(host.capabilities().resume, Support::Unknown);

    host.start("run-usage", "hi").expect("start");
    assert_eq!(host.next(WAIT), Some(SessionEvent::Started));
    assert!(
        host.next(Duration::ZERO).is_none(),
        "fake clock has not advanced"
    );
    host.tick(2_000).expect("advance provider clock");
    let events = collect(&mut host);
    let text: String = events
        .iter()
        .filter_map(|event| match event {
            SessionEvent::Delta(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(text, "Hello");
    assert!(events.contains(&SessionEvent::ToolStarted {
        name: "Read".to_owned()
    }));
    assert!(events.contains(&SessionEvent::ToolFinished {
        name: "Read".to_owned(),
        duration_ms: Some(40),
        ok: true
    }));
    assert!(events.contains(&SessionEvent::Usage {
        input: Some(12),
        output: Some(2),
        source: UsageSource::Provider,
    }));
    assert_eq!(events.last(), Some(&SessionEvent::Completed));
}

#[test]
fn absent_usage_stays_absent_on_consecutive_runs() {
    let mut host = PluginHost::spawn(&spec("no_usage")).expect("spawn mock");
    for id in ["run-first", "run-second"] {
        host.start(id, "hi").expect("start");
        assert_eq!(host.next(WAIT), Some(SessionEvent::Started));
        host.tick(2_000).expect("advance provider clock");
        let events = collect(&mut host);
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, SessionEvent::Usage { .. }))
        );
        assert_eq!(events.last(), Some(&SessionEvent::Completed));
    }
}

#[test]
fn oversized_encoded_command_does_not_start_a_run() {
    let mut host = PluginHost::spawn(&spec("usage")).expect("spawn mock");
    let input = "\n".repeat(40 * 1024);
    assert!(
        matches!(host.start("run-too-big", &input), Err(error) if error.code == "invalid_input")
    );
    assert!(host.next(Duration::ZERO).is_none());
    host.start("run-valid", "hi")
        .expect("valid run can still start");
    assert_eq!(host.next(WAIT), Some(SessionEvent::Started));
}

#[test]
fn provider_failure_keeps_safe_code_and_classification() {
    let mut host = PluginHost::spawn(&spec("error")).expect("spawn mock");
    host.start("run-error", "hi").expect("start");
    host.tick(2_000).expect("advance provider clock");
    let events = collect(&mut host);
    assert!(matches!(events.last(), Some(SessionEvent::Failed(error))
        if error.code == "provider_quota" && error.message == "provider quota reached" && !error.retryable));
}

#[test]
fn crash_fails_only_the_active_provider() {
    let mut crashed = PluginHost::spawn(&spec("disconnect")).expect("spawn disconnect mock");
    let mut healthy = PluginHost::spawn(&spec("usage")).expect("spawn healthy mock");
    crashed.start("run-crash", "hi").expect("start");
    healthy.start("run-healthy", "hi").expect("start");
    crashed.tick(2_000).expect("advance provider clock");
    healthy.tick(2_000).expect("advance provider clock");

    assert!(
        matches!(collect(&mut crashed).last(), Some(SessionEvent::Failed(error))
        if error.code == "provider_failed" && error.retryable)
    );
    assert!(crashed.child_id().is_none());
    assert!(
        crashed.next(Duration::ZERO).is_none(),
        "terminal update is delivered once"
    );
    assert_eq!(collect(&mut healthy).last(), Some(&SessionEvent::Completed));
}

#[test]
fn interrupt_ack_ends_the_run() {
    let mut host = PluginHost::spawn(&spec("slow")).expect("spawn mock");
    host.start("run-interrupt", "hi").expect("start");
    assert_eq!(host.next(WAIT), Some(SessionEvent::Started));
    host.interrupt().expect("write interrupt");
    assert_eq!(host.next(WAIT), Some(SessionEvent::Interrupted));
    assert!(host.next(Duration::ZERO).is_none());
}

#[test]
fn unsupported_interrupt_leaves_run_active() {
    let mut host = PluginHost::spawn(&spec("no_interrupt")).expect("spawn mock");
    assert_eq!(host.capabilities().interrupt, Support::Unsupported);
    host.start("run-cannot-interrupt", "hi").expect("start");
    assert_eq!(host.next(WAIT), Some(SessionEvent::Started));
    host.interrupt().expect("write interrupt");
    assert_eq!(host.next(WAIT), Some(SessionEvent::InterruptUnsupported));
    host.tick(2_000).expect("advance provider clock");
    assert_eq!(collect(&mut host).last(), Some(&SessionEvent::Completed));
}

#[test]
fn mock_refuses_to_run_outside_dev_or_test() {
    let mut spec = spec("usage");
    spec.env = vec![("EMZA_CHANNEL".into(), "release".into())];
    assert!(matches!(
        PluginHost::spawn(&spec),
        Err(HostError::Handshake(_))
    ));
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::process::Stdio;
    use std::time::Instant;

    const HELLO: &str = r#"{"sdk":1,"provider":"shell-fixture","capabilities":{"interrupt":"unknown","steer":"unknown","queue":"unknown","resume":"unknown","usage":"unknown"}}"#;

    pub(super) fn shell(script: &str) -> SpawnSpec {
        let mut spec = SpawnSpec::new("/bin/sh");
        spec.args = vec!["-c".into(), script.into()];
        spec
    }

    fn assert_reaped(pid: u32) {
        let status = Command::new("/bin/kill")
            .args(["-0", &pid.to_string()])
            .stderr(Stdio::null())
            .status()
            .expect("test child existence");
        assert!(!status.success(), "provider child {pid} is still present");
    }

    #[test]
    fn rejects_incompatible_sdk_version() {
        let hello = HELLO.replace(r#""sdk":1"#, r#""sdk":999"#);
        let spec = shell(&format!("printf '%s\\n' '{hello}'; exec /bin/sleep 30"));
        assert!(matches!(
            PluginHost::spawn(&spec),
            Err(HostError::VersionMismatch {
                host: SDK_PROTOCOL_VERSION,
                provider: 999
            })
        ));
    }

    #[test]
    fn missing_hello_deadline_and_spawn_failure_are_reported() {
        let mut spec = shell("exec /bin/sleep 30");
        spec.hello_timeout = Duration::from_millis(200);
        let before = Instant::now();
        assert!(matches!(
            PluginHost::spawn(&spec),
            Err(HostError::Handshake(_))
        ));
        assert!(before.elapsed() < WAIT);
        assert!(matches!(
            PluginHost::spawn(&SpawnSpec::new("/nonexistent/emza-provider")),
            Err(HostError::Spawn(_))
        ));
    }

    #[test]
    fn env_allowlist_is_enforced_by_the_host() {
        assert!(
            std::env::var_os("CARGO").is_some(),
            "Cargo must set CARGO for the test"
        );
        let mut spec = shell(&format!(
            r#"test -z "${{CARGO+x}}" && test "$EMZA_ONLY" = expected && printf '%s\n' '{HELLO}'"#,
        ));
        spec.env = vec![("EMZA_ONLY".into(), "expected".into())];
        assert!(
            PluginHost::spawn(&spec).is_ok(),
            "fixture gates hello on actual child env"
        );
    }

    #[test]
    fn secret_env_is_dropped_by_the_daemon_allowlist() {
        // T05-F02: a caller that forwards its whole environment still cannot leak secrets.
        let offered = vec![
            ("AWS_SECRET_ACCESS_KEY".into(), "fake-secret".into()),
            ("OPENAI_API_KEY".into(), "fake-key".into()),
            ("EMZA_CHANNEL".into(), "test".into()),
        ];
        let mut spec = shell(&format!(
            r#"test -z "${{AWS_SECRET_ACCESS_KEY+x}}" && test -z "${{OPENAI_API_KEY+x}}" && test "$EMZA_CHANNEL" = test && printf '%s\n' '{HELLO}'"#,
        ));
        spec.env = emza_plugin_host::env::allowlisted(offered.clone());
        assert_eq!(spec.env.len(), 1);
        assert!(
            PluginHost::spawn(&spec).is_ok(),
            "child must not see secrets"
        );
        // Control: without the filter the same child does see them (the gate is real).
        spec.env = offered;
        assert!(PluginHost::spawn(&spec).is_err());
    }

    #[test]
    fn dropping_host_reaps_an_active_mock() {
        let mut host = PluginHost::spawn(&spec("slow")).expect("spawn mock");
        let pid = host.child_id().expect("provider pid");
        host.start("run-drop", "hi").expect("start");
        assert_eq!(host.next(WAIT), Some(SessionEvent::Started));
        drop(host);
        assert_reaped(pid);
    }

    #[test]
    fn idle_timeout_fails_run_and_reaps_mock() {
        let mut spec = spec("slow");
        spec.idle_timeout = Duration::from_millis(200);
        let mut host = PluginHost::spawn(&spec).expect("spawn mock");
        let pid = host.child_id().expect("provider pid");
        host.start("run-timeout", "hi").expect("start");
        assert_eq!(host.next(WAIT), Some(SessionEvent::Started));
        let before = Instant::now();
        assert!(matches!(host.next(WAIT), Some(SessionEvent::Failed(error))
            if error.code == "timeout" && error.retryable));
        assert!(before.elapsed() < WAIT);
        assert_reaped(pid);
        assert!(host.next(Duration::ZERO).is_none());
    }

    #[test]
    fn provider_that_never_reads_stdin_is_reaped_on_write_timeout() {
        let mut spec = shell(&format!("printf '%s\\n' '{HELLO}'; exec /bin/sleep 30"));
        spec.idle_timeout = Duration::from_millis(200);
        let mut host = PluginHost::spawn(&spec).expect("spawn silent fixture");
        let pid = host.child_id().expect("provider pid");
        let id = "r".repeat(32 * 1024);
        let mut sent = host.start(&id, "hi");
        for _ in 0..64 {
            if sent.is_err() {
                break;
            }
            sent = host.interrupt();
        }
        assert!(matches!(sent, Err(error) if error.code == "timeout"));
        assert_reaped(pid);
    }

    #[test]
    fn oversized_stdout_frame_fails_active_run_and_reaps_child() {
        let spec = shell(&format!(
            "printf '%s\\n' '{HELLO}'; read -r line && printf '%070000d\\n' 0; exec /bin/sleep 30"
        ));
        let mut host = PluginHost::spawn(&spec).expect("spawn oversized fixture");
        let pid = host.child_id().expect("provider pid");
        host.start("run-oversized", "hi").expect("start");
        assert!(matches!(host.next(WAIT), Some(SessionEvent::Failed(error))
            if error.code == "provider_failed" && !error.retryable));
        assert_reaped(pid);
    }
}

// ---- attachments (contract 12): bytes through the source, never a path -------------------------

mod attachments {
    use super::*;
    use emza_application::attachments::{AttachmentRef, AttachmentSource};
    use emza_application::ports::PortError;
    use std::sync::{Arc, Mutex};

    /// An in-memory "blob store" that remembers every read it served.
    #[derive(Default)]
    struct Files {
        files: Vec<(String, Vec<u8>)>,
        reads: Mutex<Vec<(String, u64, usize)>>,
        broken: bool,
        short_reads: bool,
    }

    impl AttachmentSource for Files {
        fn read(
            &self,
            attachment: &AttachmentRef,
            offset: u64,
            max: usize,
        ) -> Result<Vec<u8>, PortError> {
            self.reads
                .lock()
                .expect("lock")
                .push((attachment.id.clone(), offset, max));
            if self.broken {
                return Err(PortError {
                    code: "E_NOT_FOUND",
                    message: "attachment not found".to_owned(),
                    retryable: false,
                });
            }
            let (_, bytes) = self
                .files
                .iter()
                .find(|(id, _)| *id == attachment.id)
                .ok_or(PortError {
                    code: "E_NOT_FOUND",
                    message: "attachment not found".to_owned(),
                    retryable: false,
                })?;
            let from = usize::try_from(offset)
                .unwrap_or(usize::MAX)
                .min(bytes.len());
            let max = if self.short_reads { max.min(1) } else { max };
            let to = from.saturating_add(max).min(bytes.len());
            Ok(bytes[from..to].to_vec())
        }
    }

    fn reference(id: &str, name: &str, bytes: &[u8]) -> AttachmentRef {
        AttachmentRef {
            id: id.to_owned(),
            name: name.to_owned(),
            size: bytes.len() as u64,
            media_type: None,
            sha256: sha256(bytes),
        }
    }

    /// SHA-256 as the mock computes it, without this crate depending on a hash: the mock prints
    /// the first eight hex digits of what it read, and the test knows them for its fixtures.
    fn sha256(bytes: &[u8]) -> String {
        match bytes {
            b"hello" => "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
            _ => "0000000000000000000000000000000000000000000000000000000000000000",
        }
        .to_owned()
    }

    fn deltas(events: &[SessionEvent]) -> String {
        events
            .iter()
            .filter_map(|event| match event {
                SessionEvent::Delta(text) => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_mock_reads_a_file_through_the_source_and_says_what_it_read() {
        let files = Arc::new(Files {
            files: vec![("a-1".to_owned(), b"hello".to_vec())],
            ..Files::default()
        });
        let mut host = PluginHost::spawn(&spec("usage")).expect("spawn mock");
        host.start_with_attachments(
            "run-files",
            "xem",
            &[reference("a-1", "báo cáo.txt", b"hello")],
            files.clone(),
        )
        .expect("start");
        let mut events = vec![host.next(WAIT).expect("started")];
        // Serving the reads happens inside `next`; what comes back is the mock's introduction.
        events.push(host.next(WAIT).expect("what the mock read"));
        host.tick(5_000).expect("advance provider clock");
        events.extend(collect(&mut host));
        assert_eq!(events[0], SessionEvent::Started);
        let said = deltas(&events);
        assert!(
            said.starts_with("Đã nhận 1 tệp:\n- báo cáo.txt: 5 byte, sha256 2cf24dba"),
            "{said}"
        );
        assert!(!said.contains("KHÔNG"), "{said}");
        assert_eq!(events.last(), Some(&SessionEvent::Completed));
        // The host reads only the declared span; it can answer the empty end-of-file read itself.
        assert_eq!(
            *files.reads.lock().expect("lock"),
            vec![("a-1".to_owned(), 0, 5)]
        );
    }

    /// A file of `size` bytes that is never held in memory: the byte at `n` is `n % 251`.
    struct Synthetic {
        size: u64,
    }

    impl AttachmentSource for Synthetic {
        fn read(&self, _: &AttachmentRef, offset: u64, max: usize) -> Result<Vec<u8>, PortError> {
            let end = self.size.min(offset.saturating_add(max as u64));
            Ok((offset.min(end)..end).map(|n| (n % 251) as u8).collect())
        }
    }

    #[test]
    fn short_source_reads_are_joined_into_contiguous_chunks() {
        let files = Arc::new(Files {
            files: vec![("a-1".to_owned(), b"hello".to_vec())],
            short_reads: true,
            ..Files::default()
        });
        let mut host = PluginHost::spawn(&spec("usage")).expect("spawn mock");
        host.start_with_attachments(
            "run-short-reads",
            "xem",
            &[reference("a-1", "short.txt", b"hello")],
            files.clone(),
        )
        .expect("start");
        let mut events = vec![host.next(WAIT).expect("started")];
        events.push(host.next(WAIT).expect("what the mock read"));
        assert!(
            deltas(&events).starts_with(
                "Đã nhận 1 tệp:
- short.txt: 5 byte"
            ),
            "{}",
            deltas(&events)
        );
        assert!(
            files.reads.lock().expect("lock").len() > 2,
            "the fixture must exercise short reads"
        );
    }

    #[test]
    fn the_largest_file_is_read_without_waiting_a_poll_for_every_chunk() {
        // The daemon calls `next(ZERO)` once every 10 ms. One read per call is 640 calls for 20
        // MiB: 6.4 s. A streak of reads must be served in one call.
        let size: u64 = 20 * 1024 * 1024;
        let mut host = PluginHost::spawn(&spec("usage")).expect("spawn mock");
        host.start_with_attachments(
            "run-big",
            "xem",
            &[AttachmentRef {
                id: "a-1".to_owned(),
                name: "lớn.bin".to_owned(),
                size,
                media_type: None,
                sha256: "0".repeat(64),
            }],
            Arc::new(Synthetic { size }),
        )
        .expect("start");
        let begun = std::time::Instant::now();
        let mut events = Vec::new();
        while events.len() < 2 {
            assert!(
                begun.elapsed() < Duration::from_secs(20),
                "the reads are far too slow"
            );
            if let Some(event) = host.next(Duration::ZERO) {
                events.push(event);
            } else {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        let took = begun.elapsed();
        println!("20 MiB read through the host in {took:?}");
        assert!(
            deltas(&events).starts_with("Đã nhận 1 tệp:\n- lớn.bin: 20971520 byte"),
            "{}",
            deltas(&events)
        );
        assert!(
            took < Duration::from_secs(3),
            "{took:?}: one read per 10 ms poll would be 6.4 s"
        );
    }

    #[test]
    fn a_source_that_cannot_read_is_told_to_the_provider_as_unavailable_and_nothing_more() {
        let files = Arc::new(Files {
            broken: true,
            ..Files::default()
        });
        let mut host = PluginHost::spawn(&spec("usage")).expect("spawn mock");
        host.start_with_attachments(
            "run-broken",
            "xem",
            &[reference("a-1", "mất.txt", b"hello")],
            files,
        )
        .expect("start");
        let mut events = vec![host.next(WAIT).expect("started")];
        // Serving the reads happens inside `next`; what comes back is the mock's introduction.
        events.push(host.next(WAIT).expect("what the mock read"));
        host.tick(5_000).expect("advance provider clock");
        events.extend(collect(&mut host));
        let said = deltas(&events);
        assert!(said.contains("- mất.txt: không đọc được"), "{said}");
        assert!(
            !said.contains("not found") && !said.contains("E_NOT_FOUND"),
            "{said}"
        );
        assert_eq!(events.last(), Some(&SessionEvent::Completed));
    }

    #[test]
    fn a_message_without_files_starts_exactly_as_before_and_the_capability_is_reported() {
        let host = PluginHost::spawn(&spec("demo")).expect("spawn mock");
        assert_eq!(host.capabilities().attachments, Support::Supported);
        let host = PluginHost::spawn(&spec("usage")).expect("spawn mock");
        assert_eq!(
            host.capabilities().attachments,
            Support::Unknown,
            "a provider that never said is unknown, not unsupported"
        );
        let mut host = PluginHost::spawn(&spec("usage")).expect("spawn mock");
        host.start_with_attachments("run-plain", "hi", &[], Arc::new(Files::default()))
            .expect("start");
        assert_eq!(host.next(WAIT), Some(SessionEvent::Started));
        host.tick(2_000).expect("advance provider clock");
        let events = collect(&mut host);
        assert_eq!(deltas(&events), "Hello", "no introduction without files");
    }

    #[cfg(unix)]
    mod unix {
        use super::*;
        use crate::unix::shell;

        const HELLO_NO: &str = r#"{"sdk":1,"provider":"shell-fixture","capabilities":{"interrupt":"unknown","steer":"unknown","queue":"unknown","resume":"unknown","usage":"unknown","attachments":"unsupported"}}"#;
        const HELLO_OLD: &str = r#"{"sdk":1,"provider":"shell-fixture","capabilities":{"interrupt":"unknown","steer":"unknown","queue":"unknown","resume":"unknown","usage":"unknown"}}"#;

        #[test]
        fn a_provider_cannot_read_a_file_the_message_does_not_have() {
            // The provider asks for "a-other"; the host must answer "unavailable" and never touch
            // the source for it.
            let script = format!(
                r#"printf '%s\n' '{HELLO_OLD}'
read start
printf '%s\n' '{{"type":"started","run_id":"run-x","at_ms":0}}'
printf '%s\n' '{{"type":"read_attachment","run_id":"run-x","at_ms":1,"attachment_id":"a-other","offset":0,"len":10}}'
read answer
case "$answer" in
  *attachment_unavailable*) text=denied ;;
  *) text=leaked ;;
esac
printf '%s\n' "{{\"type\":\"delta\",\"run_id\":\"run-x\",\"at_ms\":2,\"text\":\"$text\"}}"
printf '%s\n' '{{"type":"completed","run_id":"run-x","at_ms":3}}'
"#
            );
            let files = Arc::new(Files {
                files: vec![("a-other".to_owned(), b"secret".to_vec())],
                ..Files::default()
            });
            let mut host = PluginHost::spawn(&shell(&script)).expect("spawn");
            host.start_with_attachments(
                "run-x",
                "xem",
                &[reference("a-1", "mine.txt", b"hello")],
                files.clone(),
            )
            .expect("start");
            let events = collect(&mut host);
            assert_eq!(deltas(&events), "denied");
            assert!(
                files.reads.lock().expect("lock").is_empty(),
                "the source was not asked"
            );
        }

        #[test]
        fn the_start_line_with_the_biggest_message_and_the_most_files_still_fits_a_line() {
            // The runtime admits 48 KiB of text after escaping (24 576 quotes) and a daemon may take
            // 16 attachments, each as long as it can be (a 255-byte name of quotes): the line the
            // provider is started with must not go over 64 KiB, or the run would fail at start
            // after it was written.
            let script = format!(
                "printf '%s\n' '{HELLO_OLD}'; read start; printf '%s\n' \"${{#start}}\" >/dev/null; \
                 printf '%s\n' '{{\"type\":\"started\",\"run_id\":\"run-w\",\"at_ms\":0}}'; \
                 printf '%s\n' '{{\"type\":\"completed\",\"run_id\":\"run-w\",\"at_ms\":1}}'"
            );
            let refs: Vec<AttachmentRef> = (0..16)
                .map(|i| AttachmentRef {
                    id: format!("a-{i:032x}"),
                    name: "\"".repeat(255),
                    size: 1_073_741_824,
                    media_type: Some(format!("a/{}", "b".repeat(125))),
                    sha256: "f".repeat(64),
                })
                .collect();
            let mut host = PluginHost::spawn(&shell(&script)).expect("spawn");
            host.start_with_attachments(
                &format!("r-{}", "f".repeat(32)),
                &"\"".repeat(24_576),
                &refs,
                Arc::new(Files::default()),
            )
            .expect("the start line fits");
        }

        #[test]
        fn a_read_is_bounded_whatever_length_the_provider_asks_for() {
            // The provider asks for a million bytes of a 100 000-byte file: it gets 32 KiB, which
            // is as much as one stdio line can carry, and the source is asked for no more.
            let script = format!(
                r#"printf '%s\n' '{HELLO_OLD}'
read start
printf '%s\n' '{{"type":"started","run_id":"run-b","at_ms":0}}'
printf '%s\n' '{{"type":"read_attachment","run_id":"run-b","at_ms":1,"attachment_id":"a-1","offset":0,"len":1000000}}'
read answer
printf '%s\n' "{{\"type\":\"delta\",\"run_id\":\"run-b\",\"at_ms\":2,\"text\":\"${{#answer}}\"}}"
printf '%s\n' '{{"type":"completed","run_id":"run-b","at_ms":3}}'
"#
            );
            let files = Arc::new(Files {
                files: vec![("a-1".to_owned(), vec![7u8; 100_000])],
                ..Files::default()
            });
            let mut host = PluginHost::spawn(&shell(&script)).expect("spawn");
            host.start_with_attachments(
                "run-b",
                "xem",
                &[reference("a-1", "lớn.bin", &[7u8; 100_000])],
                files.clone(),
            )
            .expect("start");
            let events = collect(&mut host);
            assert_eq!(
                *files.reads.lock().expect("lock"),
                vec![("a-1".to_owned(), 0, 32_768)],
                "the source was asked for 32 KiB, not a million"
            );
            // The line the provider received is the JSON of those bytes: well under 64 KiB.
            let length: usize = deltas(&events).parse().expect("a length");
            assert!(length > 43_000 && length < 64 * 1024, "{length}");
        }

        #[test]
        fn a_provider_that_said_it_cannot_take_attachments_is_not_given_any() {
            let script = format!("printf '%s\\n' '{HELLO_NO}'; exec /bin/sleep 30");
            let mut host = PluginHost::spawn(&shell(&script)).expect("spawn");
            assert_eq!(host.capabilities().attachments, Support::Unsupported);
            let failure = host
                .start_with_attachments(
                    "run-no",
                    "xem",
                    &[reference("a-1", "f", b"hello")],
                    Arc::new(Files::default()),
                )
                .expect_err("refused before anything is sent");
            assert_eq!(failure.code, "attachments_unsupported");
            assert_eq!(failure.message, "the provider cannot take attachments");
            // Nothing started: a plain run can still begin.
            assert!(host.start("run-plain", "hi").is_ok());
        }

        #[test]
        fn a_provider_that_never_said_gets_the_files_and_may_ignore_them() {
            // Unknown is not "no": the host sends the start with the attachments listed.
            let script = format!(
                r#"printf '%s\n' '{HELLO_OLD}'
read start
case "$start" in
  *'"attachments":[{{"attachment_id":"a-1"'*) text=listed ;;
  *) text=unlisted ;;
esac
printf '%s\n' '{{"type":"started","run_id":"run-u","at_ms":0}}'
printf '%s\n' "{{\"type\":\"delta\",\"run_id\":\"run-u\",\"at_ms\":1,\"text\":\"$text\"}}"
printf '%s\n' '{{"type":"completed","run_id":"run-u","at_ms":2}}'
"#
            );
            let mut host = PluginHost::spawn(&shell(&script)).expect("spawn");
            assert_eq!(host.capabilities().attachments, Support::Unknown);
            host.start_with_attachments(
                "run-u",
                "xem",
                &[reference("a-1", "f", b"hello")],
                Arc::new(Files::default()),
            )
            .expect("start");
            assert_eq!(deltas(&collect(&mut host)), "listed");
        }
    }
}

#[test]
fn the_mock_answers_account_and_models_with_unsupported_and_nothing_made_up() {
    use emza_application::provider::{AccountReport, ModelReport};
    let mut host = PluginHost::spawn(&spec("usage")).expect("spawn");
    assert_eq!(
        host.read_account(WAIT).expect("account"),
        AccountReport::unsupported()
    );
    assert_eq!(
        host.list_models(WAIT).expect("models"),
        ModelReport::unsupported()
    );
    // The provider is still usable afterwards.
    host.start("r1", "hi").expect("start");
    host.tick(5_000).expect("tick");
    assert!(collect(&mut host).contains(&SessionEvent::Completed));
}

#[test]
fn a_model_or_a_resume_handle_reaches_the_mock_which_refuses_it_with_a_fixed_failure() {
    use emza_application::provider::StartOptions;
    use std::sync::Arc;
    let mut host = PluginHost::spawn(&spec("usage")).expect("spawn");
    let options = StartOptions {
        model: Some("m-1".into()),
        resume: Some("native-fixture".into()),
    };
    host.start_with_options("r1", "hi", &options, &[], Arc::new(NoFiles))
        .expect("the host sends it");
    let events = collect(&mut host);
    assert!(
        matches!(events.as_slice(), [SessionEvent::Failed(e)] if e.code == "provider_failed" && !e.message.contains("mock")),
        "{events:?}"
    );
}

struct NoFiles;

impl emza_application::attachments::AttachmentSource for NoFiles {
    fn read(
        &self,
        _: &emza_application::attachments::AttachmentRef,
        _: u64,
        _: usize,
    ) -> Result<Vec<u8>, emza_application::ports::PortError> {
        Ok(Vec::new())
    }
}
