//! Contract 12 at the daemon: uploads, stored files, how they go onto a run, what the mock
//! provider reads back, history, limits, restarts. Real SQLite, real files, the real mock.

use super::*;
use emza_protocol::{
    AttachmentLimits, AttachmentSummary, ErrorBody, Event, EventEnvelope, sha256_hex,
};
use emza_transport::{Backend, RunEnd};
use std::os::unix::fs::PermissionsExt;

use super::super::AttachmentConfig;

impl TestDb {
    fn attach_db(&self) -> PathBuf {
        self.0.join("attach.sqlite")
    }

    fn attach_backend(&self, scenario: &str, attach: AttachmentConfig) -> impl Backend {
        let config = ProviderConfig::new(
            "test",
            "mock",
            mock_binary().to_owned(),
            ["--scenario", scenario].map(OsString::from).to_vec(),
        )
        .expect("allow the mock in the test channel");
        super::super::worker::test_backend_with(self.attach_db(), config, attach)
            .expect("open a daemon backend")
    }

    /// Where this database keeps its files.
    fn files(&self) -> PathBuf {
        super::super::attachments::root_of(&self.attach_db())
    }
}

fn refused<T: std::fmt::Debug>(result: Result<T, ErrorBody>) -> (String, String, bool) {
    let e = result.expect_err("expected a refusal");
    (e.code, e.message, e.retryable)
}

fn said(sentence: &str) -> (String, String, bool) {
    ("invalid_request".to_owned(), sentence.to_owned(), false)
}

/// Uploads `bytes` in chunks of `chunk` and finishes: the attachment as stored.
fn upload(backend: &impl Backend, name: &str, bytes: &[u8], chunk: usize) -> AttachmentSummary {
    let ticket = backend
        .attachment_begin(name, bytes.len() as u64, Some("application/octet-stream"))
        .expect("begin");
    let mut offset = 0u64;
    for piece in bytes.chunks(chunk) {
        offset = backend
            .attachment_chunk(&ticket.upload_id, offset, piece)
            .expect("chunk");
    }
    assert_eq!(offset, bytes.len() as u64);
    backend
        .attachment_finish(&ticket.upload_id, &sha256_hex(bytes))
        .expect("finish")
}

/// Everything a run emits, until it ends.
fn events_of(backend: &impl Backend, run: &str) -> Vec<EventEnvelope> {
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut all: Vec<EventEnvelope> = Vec::new();
    loop {
        let since = all.last().map(|e| e.seq);
        let page = backend.run_events(run, since, 256).expect("events");
        all.extend(page.events);
        if page.end != RunEnd::Running && all.last().is_some_and(|e| e.seq == page.last_seq) {
            return all;
        }
        assert!(Instant::now() < deadline, "the run never ended");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn text_of(events: &[EventEnvelope]) -> String {
    events
        .iter()
        .filter_map(|e| match &e.event {
            Event::MessageDelta { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

fn thread(backend: &impl Backend) -> String {
    backend
        .thread_create("g-attach", None, "t")
        .expect("thread")
        .thread_id
}

#[test]
fn a_file_goes_up_onto_a_run_and_the_mock_says_what_it_read() {
    let db = TestDb::new();
    let backend = db.attach_backend("demo", AttachmentConfig::default());
    let thread = thread(&backend);
    let big: Vec<u8> = (0..70_000u32).map(|n| (n % 253) as u8).collect();
    let small = b"hello".to_vec();
    let a = upload(&backend, "../../etc/báo cáo.bin", &big, 32 * 1024);
    let b = upload(&backend, "chào.txt", &small, 32 * 1024);
    assert_eq!(a.name, "báo cáo.bin", "a name, never a path");
    assert_eq!((a.size, a.sha256.clone()), (70_000, sha256_hex(&big)));
    assert!(a.attachment_id.starts_with("a-") && a.attachment_id.len() == 34);
    assert_eq!(a.media_type.as_deref(), Some("application/octet-stream"));

    let started = backend
        .run_start_attached(
            &thread,
            "xem hai file",
            &[b.attachment_id.clone(), a.attachment_id.clone()],
        )
        .expect("start");
    assert_eq!(
        started
            .attachments
            .iter()
            .map(|x| x.name.as_str())
            .collect::<Vec<_>>(),
        ["chào.txt", "báo cáo.bin"],
        "in the order asked"
    );
    let events = events_of(&backend, &started.run_id);
    let said = text_of(&events);
    let sha8 = |bytes: &[u8]| sha256_hex(bytes)[..8].to_owned();
    assert!(said.starts_with("Đã nhận 2 tệp:\n"), "{said}");
    assert!(
        said.contains(&format!("- chào.txt: 5 byte, sha256 {}", sha8(&small))),
        "{said}"
    );
    assert!(
        said.contains(&format!("- báo cáo.bin: 70000 byte, sha256 {}", sha8(&big))),
        "{said}"
    );
    assert!(!said.contains("KHÔNG"), "{said}");
    assert!(matches!(
        events.last().map(|e| &e.event),
        Some(Event::RunCompleted)
    ));
    // `demo` says it reads files; the event log says so too.
    assert!(events.iter().any(|e| matches!(
        &e.event,
        Event::ProviderCapabilities { capabilities } if capabilities.attachments == Some(true)
    )));

    // The history of the thread shows them on that message, and a message without has none.
    let plain = backend.run_start(&thread, "không file").expect("plain run");
    events_of(&backend, &plain);
    let history = backend.thread_history(&thread, None, 10).expect("history");
    let run = history
        .runs
        .iter()
        .find(|r| r.run_id == started.run_id)
        .expect("run");
    assert_eq!(run.attachments, started.attachments);
    let none = history
        .runs
        .iter()
        .find(|r| r.run_id == plain)
        .expect("plain");
    assert!(none.attachments.is_empty());
}

#[test]
fn a_provider_that_never_said_gets_the_files_and_the_event_log_says_unknown() {
    let db = TestDb::new();
    let backend = db.attach_backend("usage", AttachmentConfig::default());
    let thread = thread(&backend);
    let file = upload(&backend, "f.txt", b"hello", 1024);
    let started = backend
        .run_start_attached(&thread, "xem", &[file.attachment_id])
        .expect("start");
    let events = events_of(&backend, &started.run_id);
    assert!(
        events.iter().any(|e| matches!(
            &e.event,
            Event::ProviderCapabilities { capabilities } if capabilities.attachments.is_none()
        )),
        "unknown is absent on the wire, not false"
    );
    assert!(text_of(&events).contains("- f.txt: 5 byte, sha256 2cf24dba"));
}

#[test]
fn the_limits_are_the_configured_ones_and_checked_before_a_byte_is_written() {
    let db = TestDb::new();
    let attach = AttachmentConfig {
        max_bytes: 100,
        max_per_message: 2,
        ..AttachmentConfig::default()
    };
    let backend = db.attach_backend("usage", attach);
    let thread = thread(&backend);
    assert_eq!(
        backend.attachment_limits().expect("limits"),
        AttachmentLimits {
            max_bytes: 100,
            max_per_message: 2,
            chunk_bytes: 32_768
        }
    );
    assert_eq!(
        refused(backend.attachment_begin("f", 0, None)),
        said("attachment is empty")
    );
    assert_eq!(
        refused(backend.attachment_begin("f", 101, None)),
        said("attachment too large")
    );
    assert_eq!(
        refused(backend.attachment_begin("f", u64::MAX, None)),
        said("attachment too large")
    );
    // Nothing was opened or written by the refusals.
    assert!(
        fs::read_dir(db.files().join("uploads"))
            .expect("uploads")
            .next()
            .is_none(),
        "no part file"
    );
    backend
        .attachment_begin("f", 100, None)
        .expect("exactly the limit");
    // Too many files on one message, before anything else about them is looked at.
    let ids: Vec<String> = ["a-1", "a-2", "a-3"].map(str::to_owned).to_vec();
    assert_eq!(
        refused(backend.run_start_attached(&thread, "x", &ids)),
        said("too many attachments")
    );
}

#[test]
fn every_way_an_upload_can_be_wrong_is_one_fixed_sentence() {
    let db = TestDb::new();
    let backend = db.attach_backend("usage", AttachmentConfig::default());
    // Names: nothing left after cleaning.
    for name in ["", "  ", "dir/", "..", "\u{7}", "\u{202e}"] {
        assert_eq!(
            refused(backend.attachment_begin(name, 10, None)),
            said("invalid attachment name"),
            "{name:?}"
        );
    }
    let ticket = backend.attachment_begin("f", 10, None).expect("begin");
    let up = ticket.upload_id.as_str();
    // Chunks: an upload that is not open, however the id is spelled; then the data; the offset; the size.
    for ghost in ["u-nope", "", "bad id!", "../x", "a-b"] {
        assert_eq!(
            refused(backend.attachment_chunk(ghost, 0, b"x")),
            said("invalid upload"),
            "{ghost:?}"
        );
        assert_eq!(
            refused(backend.attachment_finish(ghost, &sha256_hex(b"x"))),
            said("invalid upload"),
            "{ghost:?}"
        );
    }
    let too_long = vec![0u8; 32 * 1024 + 1];
    assert_eq!(
        refused(backend.attachment_chunk(up, 0, &too_long)),
        said("invalid upload data")
    );
    assert_eq!(backend.attachment_chunk(up, 0, b"abc").expect("good"), 3);
    assert_eq!(
        refused(backend.attachment_chunk(up, 0, b"abc")),
        said("invalid upload offset")
    );
    assert_eq!(
        refused(backend.attachment_chunk(up, 9, b"abc")),
        said("invalid upload offset")
    );
    assert_eq!(
        refused(backend.attachment_chunk(up, 3, b"12345678")),
        said("upload exceeds its declared size")
    );
    assert_eq!(
        refused(backend.attachment_finish(up, &sha256_hex(b"abc"))),
        said("upload is incomplete")
    );
    assert_eq!(
        backend.attachment_chunk(up, 3, b"defghij").expect("rest"),
        10
    );
    // A hash that is not the file's: the upload is dropped and nothing is stored.
    assert_eq!(
        refused(backend.attachment_finish(up, "nope")),
        said("attachment checksum mismatch")
    );
    assert_eq!(
        refused(backend.attachment_finish(up, &sha256_hex(b"abcdefghij"))),
        said("invalid upload")
    );
    let stored: Vec<_> = walk(&db.files().join("blobs"));
    assert!(stored.is_empty(), "nothing was stored: {stored:?}");
    // Cancel is idempotent, for any id.
    let other = backend.attachment_begin("g", 5, None).expect("begin");
    backend.attachment_cancel(&other.upload_id).expect("cancel");
    backend.attachment_cancel(&other.upload_id).expect("again");
    backend.attachment_cancel("never-was").expect("nothing");
    backend.attachment_cancel("bad id!").expect("not an id");
    assert_eq!(
        refused(backend.attachment_chunk(&other.upload_id, 0, b"x")),
        said("invalid upload")
    );
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                out.extend(walk(&entry.path()));
            } else {
                out.push(entry.path());
            }
        }
    }
    out
}

#[test]
fn an_attachment_that_cannot_be_attached_is_one_sentence_and_no_run_starts() {
    let db = TestDb::new();
    let backend = db.attach_backend("usage", AttachmentConfig::default());
    let thread = thread(&backend);
    let file = upload(&backend, "f.txt", b"hello", 1024);
    for ids in [
        vec!["a-ghost".to_owned()],
        vec!["bad id!".to_owned()],
        vec![file.attachment_id.clone(), file.attachment_id.clone()],
        vec![file.attachment_id.clone(), "a-ghost".to_owned()],
    ] {
        assert_eq!(
            refused(backend.run_start_attached(&thread, "x", &ids)),
            said("invalid attachment"),
            "{ids:?}"
        );
    }
    assert!(
        backend
            .thread_history(&thread, None, 10)
            .expect("history")
            .runs
            .is_empty(),
        "no run"
    );
    // The file is still free for a good attempt, once; then it is on that message for good.
    let started = backend
        .run_start_attached(&thread, "x", std::slice::from_ref(&file.attachment_id))
        .expect("the good attempt");
    events_of(&backend, &started.run_id);
    assert_eq!(
        refused(backend.run_start_attached(&thread, "y", &[file.attachment_id])),
        said("invalid attachment")
    );
    // An unknown thread is what it is for a plain run too.
    let plain = refused(backend.run_start("t-nope", "x"));
    let file2 = upload(&backend, "g.txt", b"hello", 1024);
    assert_eq!(
        refused(backend.run_start_attached("t-nope", "x", &[file2.attachment_id])),
        plain
    );
}

#[test]
fn what_a_dead_daemon_left_open_is_gone_and_a_stored_file_is_still_there_and_attachable() {
    let db = TestDb::new();
    let (kept, thread_id) = {
        let backend = db.attach_backend("usage", AttachmentConfig::default());
        let thread = thread(&backend);
        let open = backend.attachment_begin("half", 100, None).expect("begin");
        backend
            .attachment_chunk(&open.upload_id, 0, b"half of it")
            .expect("half");
        let kept = upload(&backend, "kept.txt", b"hello", 1024);
        assert_eq!(
            walk(&db.files().join("uploads")).len(),
            1,
            "the open upload's part file"
        );
        // A blob nothing points at, as a crash between the rename and the row would leave.
        let stray = sha256_hex(b"stray");
        let dir = db.files().join("blobs").join(&stray[..2]);
        fs::create_dir_all(&dir).expect("dir");
        fs::write(dir.join(&stray), b"stray").expect("stray blob");
        // The daemon dies here: backend dropped, no cancel, no finish.
        (kept, (thread, open.upload_id))
    };
    let backend = db.attach_backend("usage", AttachmentConfig::default());
    assert!(
        walk(&db.files().join("uploads")).is_empty(),
        "the open upload was removed"
    );
    assert_eq!(
        refused(backend.attachment_chunk(&thread_id.1, 10, b"more")),
        said("invalid upload"),
        "and cannot be continued"
    );
    let blobs = walk(&db.files().join("blobs"));
    assert_eq!(
        blobs.len(),
        1,
        "the stray blob is gone, the kept one stays: {blobs:?}"
    );
    assert!(blobs[0].ends_with(&kept.sha256));
    // The stored file survives the restart and goes onto a message.
    let started = backend
        .run_start_attached(&thread_id.0, "xem", &[kept.attachment_id])
        .expect("attach after the restart");
    assert!(text_of(&events_of(&backend, &started.run_id)).contains("- kept.txt: 5 byte"));
}

#[test]
fn an_unattached_file_that_is_too_old_cannot_be_attached_and_is_gone_with_its_blob_at_the_next_start()
 {
    let db = TestDb::new();
    let short = AttachmentConfig {
        ttl: Duration::from_millis(700), // long enough that a loaded machine still attaches in time
        ..AttachmentConfig::default()
    };
    let (old, thread_id, blob) = {
        let backend = db.attach_backend("usage", short);
        let thread = thread(&backend);
        let file = upload(&backend, "old.txt", b"hello", 1024);
        let kept = upload(&backend, "kept.txt", b"world", 1024);
        let started = backend
            .run_start_attached(&thread, "keep", std::slice::from_ref(&kept.attachment_id))
            .expect("attached in time");
        events_of(&backend, &started.run_id);
        std::thread::sleep(Duration::from_millis(900));
        // Too old for a message, even before anything has swept it.
        assert_eq!(
            refused(backend.run_start_attached(
                &thread,
                "late",
                std::slice::from_ref(&file.attachment_id)
            )),
            said("invalid attachment")
        );
        (file.attachment_id.clone(), thread, file.sha256)
    };
    assert!(
        db.files()
            .join("blobs")
            .join(&blob[..2])
            .join(&blob)
            .exists()
    );
    let backend = db.attach_backend("usage", short);
    assert!(
        !db.files()
            .join("blobs")
            .join(&blob[..2])
            .join(&blob)
            .exists(),
        "the expired file's blob went at start"
    );
    assert_eq!(
        refused(backend.run_start_attached(&thread_id, "again", &[old])),
        said("invalid attachment")
    );
    // The file that is on a message is never expired, however old.
    let history = backend
        .thread_history(&thread_id, None, 10)
        .expect("history");
    assert_eq!(history.runs[0].attachments.len(), 1);
    assert_eq!(history.runs[0].attachments[0].name, "kept.txt");
}

#[test]
fn the_files_are_private_and_two_databases_in_one_directory_do_not_share_them() {
    let db = TestDb::new();
    let backend = db.attach_backend("usage", AttachmentConfig::default());
    let file = upload(&backend, "f.txt", b"hello", 1024);
    let mode = |p: &Path| fs::metadata(p).expect("metadata").permissions().mode() & 0o777;
    let blob = db
        .files()
        .join("blobs")
        .join(&file.sha256[..2])
        .join(&file.sha256);
    assert_eq!(mode(&blob), 0o600);
    for dir in [
        db.files(),
        db.files().join("uploads"),
        db.files().join("blobs"),
        blob.parent().expect("dir").to_path_buf(),
    ] {
        assert_eq!(mode(&dir), 0o700, "{}", dir.display());
    }
    // A second database beside the first has a root of its own: its start-up sweep cannot touch
    // the first one's blob even though no row of *its* database points at it.
    let other = ProviderConfig::new(
        "test",
        "mock",
        mock_binary().to_owned(),
        ["--scenario", "usage"].map(OsString::from).to_vec(),
    )
    .expect("config");
    let second = super::super::worker::test_backend(db.0.join("other.sqlite"), other)
        .expect("a second daemon on another database");
    assert!(blob.exists(), "the first database's file is untouched");
    drop(second);
    assert!(db.0.join("other.sqlite.attachments").exists());
}

#[test]
fn history_pages_carry_the_attachments_of_every_run_in_order() {
    let db = TestDb::new();
    let backend = db.attach_backend("usage", AttachmentConfig::default());
    let thread = thread(&backend);
    let mut expected = Vec::new();
    for n in 0..3 {
        let one = upload(
            &backend,
            &format!("một{n}.txt"),
            format!("a{n}").as_bytes(),
            1024,
        );
        let two = upload(
            &backend,
            &format!("hai{n}.txt"),
            format!("b{n}").as_bytes(),
            1024,
        );
        let started = backend
            .run_start_attached(
                &thread,
                "x",
                &[two.attachment_id.clone(), one.attachment_id.clone()],
            )
            .expect("start");
        events_of(&backend, &started.run_id);
        expected.push((started.run_id, vec![two.name, one.name]));
    }
    let history = backend.thread_history(&thread, None, 10).expect("history");
    assert_eq!(history.runs.len(), 3);
    for (run_id, names) in expected {
        let run = history
            .runs
            .iter()
            .find(|r| r.run_id == run_id)
            .expect("run");
        assert_eq!(
            run.attachments
                .iter()
                .map(|a| a.name.clone())
                .collect::<Vec<_>>(),
            names,
            "the order they were attached in"
        );
    }
}

#[test]
fn the_largest_file_goes_through_the_daemon_and_is_read_by_the_provider_in_seconds() {
    // 20 MiB: 640 chunks up, 640 reads by the mock. The daemon polls its provider every 10 ms, so
    // reads must not cost a poll each (that would be 6.4 s on top of the upload).
    let db = TestDb::new();
    let backend = db.attach_backend("usage", AttachmentConfig::default());
    let thread = thread(&backend);
    let size = 20 * 1024 * 1024usize;
    let bytes: Vec<u8> = (0..size).map(|n| ((n * 31) % 251) as u8).collect();
    let up_from = Instant::now();
    let file = upload(&backend, "lớn.bin", &bytes, 32 * 1024);
    let uploaded = up_from.elapsed();
    let run_from = Instant::now();
    let started = backend
        .run_start_attached(&thread, "xem", &[file.attachment_id])
        .expect("start");
    let events = events_of(&backend, &started.run_id);
    let read_back = run_from.elapsed();
    println!("20 MiB: uploaded in {uploaded:?}, read back by the provider in {read_back:?}");
    let said = text_of(&events);
    assert!(
        said.contains(&format!(
            "- lớn.bin: 20971520 byte, sha256 {}",
            &sha256_hex(&bytes)[..8]
        )),
        "{said}"
    );
    assert!(!said.contains("KHÔNG"), "{said}");
    assert!(read_back < Duration::from_secs(10), "{read_back:?}");
}
