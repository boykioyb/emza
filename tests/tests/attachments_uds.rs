//! Contract 12 with the real client over a real Unix socket: a 20 MiB file (the limit) goes up in
//! 640 chunks without a frame over the limit, a file over the limit is refused before a byte is
//! sent, and the attachment goes onto a run once.
#![allow(clippy::expect_used, clippy::panic)]

use emza_client::uds::UdsTransport;
use emza_client::{AttachmentUpload, Client, UploadStatus};
use emza_protocol::{AckResult, AttachmentLimits, Reply, sha256_hex};
use emza_transport::memory::MemoryBackend;
use emza_transport::{Backend, NullLog, Server, bind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Daemon {
    server: Arc<Server>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Daemon {
    fn start(path: &Path, backend: Arc<dyn Backend>) -> Self {
        let server = Arc::new(bind(path, backend, Arc::new(NullLog)).expect("bind"));
        let s2 = Arc::clone(&server);
        let thread = Some(std::thread::spawn(move || {
            s2.serve().expect("serve");
        }));
        Self { server, thread }
    }
    fn kill(mut self) {
        self.server.stop_handle().stop();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn sock(tag: &str) -> PathBuf {
    PathBuf::from(format!(
        "/tmp/emza-h-att-{}-{tag}/s.sock",
        std::process::id()
    ))
}

/// What a UI does every frame: drive the upload, hand it the replies, until it ends.
fn upload(c: &mut Client<UdsTransport>, mut up: AttachmentUpload) -> (UploadStatus, usize, u64) {
    let t0 = Instant::now();
    let mut rounds = 0;
    while !up.is_finished() {
        up.drive(c).expect("connected");
        rounds += 1;
        c.poll(u64::try_from(t0.elapsed().as_millis()).expect("ms"));
        for reply in c.take_replies() {
            assert!(up.accept(&reply), "{reply:?}");
        }
        assert!(
            t0.elapsed() < Duration::from_secs(60),
            "the upload is too slow"
        );
        // A UI polls once a frame: 60 Hz.
        std::thread::sleep(Duration::from_millis(16));
    }
    (up.status(), rounds, up.bytes_sent())
}

fn reply_of(c: &mut Client<UdsTransport>, rid: &str) -> Reply {
    let t0 = Instant::now();
    loop {
        c.poll(0);
        for reply in c.take_replies() {
            let id = match &reply {
                Reply::Ack { request_id, .. } => Some(request_id.as_str()),
                Reply::Error { request_id, .. } => request_id.as_deref(),
            };
            if id == Some(rid) {
                return reply;
            }
        }
        assert!(t0.elapsed() < Duration::from_secs(5), "no answer to {rid}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn a_file_of_the_largest_size_goes_up_over_a_real_socket_and_onto_a_run() {
    let path = sock("max");
    let backend = Arc::new(MemoryBackend::new(0, Duration::from_millis(1)));
    let thread = backend
        .thread_create("g1", None, "t")
        .expect("thread")
        .thread_id;
    let d = Daemon::start(&path, backend);
    let mut c = Client::new(UdsTransport::connect(&path).expect("connect"));

    let rid = c.attachment_limits().expect("limits");
    let Reply::Ack { result, .. } = reply_of(&mut c, &rid) else {
        panic!("limits refused");
    };
    let limits = result.attachment_limits.expect("limits");
    assert_eq!(limits, AttachmentLimits::default());

    let data: Vec<u8> = (0..limits.max_bytes as usize)
        .map(|i| (i * 131 % 251) as u8)
        .collect();
    let (status, rounds, sent) = upload(
        &mut c,
        AttachmentUpload::new("lớn.bin", Some("application/octet-stream"), data.clone()),
    );
    let UploadStatus::Done(stored) = status else {
        panic!("{status:?}");
    };
    assert_eq!(stored.size, 20 * 1024 * 1024);
    assert_eq!(stored.sha256, sha256_hex(&data));
    assert_eq!(stored.name, "lớn.bin");
    assert_eq!(sent, 20 * 1024 * 1024);
    println!("20 MiB in {rounds} frames at 60 Hz");
    // 640 chunks through a window of 8 are 80 frames at best; one chunk per frame would be 640
    // (10 s at 60 Hz). Allow for a slow machine, not for one chunk per frame.
    assert!(
        rounds < 300,
        "{rounds} frames at 60 Hz for the largest file"
    );

    // Onto a run: the ack echoes it; a second use of the same attachment is refused.
    let rid = c
        .start_run_with(
            &thread,
            "xem file",
            std::slice::from_ref(&stored.attachment_id),
        )
        .expect("start");
    match reply_of(&mut c, &rid) {
        Reply::Ack {
            result:
                AckResult {
                    run_id: Some(_),
                    attachments: Some(list),
                    ..
                },
            ..
        } => assert_eq!(list, vec![stored.clone()]),
        other => panic!("{other:?}"),
    }
    let rid = c
        .start_run_with(&thread, "lại", &[stored.attachment_id])
        .expect("start");
    match reply_of(&mut c, &rid) {
        Reply::Error { error, .. } => assert_eq!(error.message, "invalid attachment"),
        other => panic!("{other:?}"),
    }
    d.kill();
    let _ = std::fs::remove_dir_all(path.parent().expect("dir"));
}

#[test]
fn a_file_over_the_limit_is_refused_before_a_byte_is_sent() {
    let path = sock("over");
    let backend = Arc::new(MemoryBackend::new(0, Duration::from_millis(1)));
    let d = Daemon::start(&path, backend);
    let mut c = Client::new(UdsTransport::connect(&path).expect("connect"));
    let too_big = vec![1u8; 20 * 1024 * 1024 + 1];
    let (status, _rounds, sent) = upload(&mut c, AttachmentUpload::new("quá lớn", None, too_big));
    match status {
        UploadStatus::Failed(why) => assert_eq!(
            (why.code.as_str(), why.message.as_str()),
            ("invalid_request", "attachment too large")
        ),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        sent, 0,
        "refused at the begin: not one byte was put in a chunk"
    );
    d.kill();
    let _ = std::fs::remove_dir_all(path.parent().expect("dir"));
}

/// A daemon that takes its time over every chunk, like a busy one or a socket with small
/// buffers: the bytes the client has sent and nobody has read yet pile up on its side.
struct SlowChunks(MemoryBackend);

impl Backend for SlowChunks {
    fn health(&self) -> emza_protocol::Health {
        self.0.health()
    }
    fn thread_list(
        &self,
        group_id: Option<&str>,
        before: Option<&str>,
        limit: usize,
    ) -> Result<emza_transport::backend::ThreadListPage, emza_protocol::ErrorBody> {
        self.0.thread_list(group_id, before, limit)
    }
    fn thread_create(
        &self,
        group_id: &str,
        parent_id: Option<&str>,
        title: &str,
    ) -> Result<emza_transport::ThreadDto, emza_protocol::ErrorBody> {
        self.0.thread_create(group_id, parent_id, title)
    }
    fn run_start(&self, thread_id: &str, text: &str) -> Result<String, emza_protocol::ErrorBody> {
        self.0.run_start(thread_id, text)
    }
    fn run_interrupt(&self, run_id: &str) -> Result<(), emza_protocol::ErrorBody> {
        self.0.run_interrupt(run_id)
    }
    fn run_last_seq(&self, run_id: &str) -> Result<u64, emza_protocol::ErrorBody> {
        self.0.run_last_seq(run_id)
    }
    fn thread_history(
        &self,
        thread_id: &str,
        before: Option<&str>,
        limit: usize,
    ) -> Result<emza_protocol::ThreadHistory, emza_protocol::ErrorBody> {
        self.0.thread_history(thread_id, before, limit)
    }
    fn run_events(
        &self,
        run_id: &str,
        since_seq: Option<u64>,
        limit: usize,
    ) -> Result<emza_transport::RunEvents, emza_protocol::ErrorBody> {
        self.0.run_events(run_id, since_seq, limit)
    }
    fn attachment_limits(&self) -> Result<AttachmentLimits, emza_protocol::ErrorBody> {
        self.0.attachment_limits()
    }
    fn attachment_begin(
        &self,
        name: &str,
        size: u64,
        media_type: Option<&str>,
    ) -> Result<emza_protocol::UploadTicket, emza_protocol::ErrorBody> {
        self.0.attachment_begin(name, size, media_type)
    }
    fn attachment_chunk(
        &self,
        upload_id: &str,
        offset: u64,
        data: &[u8],
    ) -> Result<u64, emza_protocol::ErrorBody> {
        std::thread::sleep(Duration::from_millis(6));
        self.0.attachment_chunk(upload_id, offset, data)
    }
    fn attachment_finish(
        &self,
        upload_id: &str,
        sha256: &str,
    ) -> Result<emza_protocol::AttachmentSummary, emza_protocol::ErrorBody> {
        self.0.attachment_finish(upload_id, sha256)
    }
    fn attachment_cancel(&self, upload_id: &str) -> Result<(), emza_protocol::ErrorBody> {
        self.0.attachment_cancel(upload_id)
    }
}

#[test]
fn ten_files_dragged_in_at_once_all_go_up_over_one_connection_without_dropping_it() {
    // The S4 limit: ten files, each driven every frame by the same UI loop. Their windows add up:
    // the link must not be asked to carry more unanswered bytes than the transport holds.
    let path = sock("ten");
    let backend = Arc::new(SlowChunks(MemoryBackend::new(0, Duration::from_millis(1))));
    let d = Daemon::start(&path, backend);
    let mut c = Client::new(UdsTransport::connect(&path).expect("connect"));
    let mut files: Vec<(Vec<u8>, AttachmentUpload)> = (0..10)
        .map(|n| {
            let data: Vec<u8> = (0..3 * 1024 * 1024 + n * 1000)
                .map(|i| ((i + n) * 17 % 251) as u8)
                .collect();
            let up = AttachmentUpload::new(&format!("tệp {n}.bin"), None, data.clone());
            (data, up)
        })
        .collect();
    let t0 = Instant::now();
    let mut frames = 0;
    let mut peak = 0;
    while files.iter().any(|(_, up)| !up.is_finished()) {
        for (_, up) in &mut files {
            up.drive(&mut c).expect("the link is still up");
        }
        peak = peak.max(c.attachment_bytes_in_flight());
        c.poll(u64::try_from(t0.elapsed().as_millis()).expect("ms"));
        for reply in c.take_replies() {
            assert!(
                files.iter_mut().any(|(_, up)| up.accept(&reply)),
                "a reply nobody owns: {reply:?}"
            );
        }
        frames += 1;
        assert!(frames < 4_000, "too slow: {frames} frames");
        std::thread::sleep(Duration::from_millis(16));
    }
    assert_eq!(c.link_drops(), 0, "the connection never dropped");
    for (data, up) in &files {
        let UploadStatus::Done(stored) = up.status() else {
            panic!("{:?}", up.status());
        };
        assert_eq!(stored.sha256, sha256_hex(data));
    }
    // The unanswered bytes stayed below what the transport's outbox allows (1 MiB), with room
    // for the frames of everything else the client says.
    assert!(
        peak <= emza_client::ATTACHMENT_SEND_BUDGET_BYTES,
        "{peak} bytes unanswered at the peak"
    );
    println!(
        "10 files, {} MiB, {frames} frames at 60 Hz, peak {peak} bytes unanswered",
        30
    );
    d.kill();
    let _ = std::fs::remove_dir_all(path.parent().expect("dir"));
}
