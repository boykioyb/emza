//! Contract 12, client side: uploading a file in windowed chunks, what the daemon's refusals and
//! a daemon older than attachments look like, and `start_run_with`.
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns
use emza_client::*;
use emza_protocol::{
    ATTACHMENT_CHUNK_MAX_BYTES, AckResult, AttachmentSummary, Command, ErrorBody, MAX_FRAME_BYTES,
    Reply, ThreadCommand, UploadTicket, decode_chunk, error_code, sha256_hex,
};
use std::collections::{BTreeMap, VecDeque};

/// A daemon in a box: answers what the client sends the way the real one does, and remembers
/// everything it was sent.
#[derive(Debug, Default)]
struct Daemon {
    replies: VecDeque<Reply>,
    /// Every frame sent, serialized, and the commands themselves.
    frames: Vec<String>,
    commands: Vec<ThreadCommand>,
    runs: Vec<Command>,
    uploads: BTreeMap<String, (String, u64, Vec<u8>)>,
    stored: Vec<(AttachmentSummary, Vec<u8>)>,
    chunk_bytes: u32,
    /// `Some(code, message)`: refuse the n-th command (0-based) of this kind with that.
    refuse: Option<(&'static str, usize, &'static str)>,
    seen: BTreeMap<&'static str, usize>,
    /// Answer every `attachment.*` like a daemon that predates them.
    old: bool,
    /// Store another file than the one sent.
    liar: bool,
    drop_link: bool,
    /// Acks held back until `release()`: lets a test see the window fill.
    hold: bool,
    held: Vec<Reply>,
    /// Echo for `run.start` with attachments: what to say instead of the truth.
    echo: Option<Option<Vec<AttachmentSummary>>>,
}

impl Daemon {
    fn new() -> Self {
        Self {
            chunk_bytes: ATTACHMENT_CHUNK_MAX_BYTES as u32,
            ..Self::default()
        }
    }

    fn answer(&mut self, reply: Reply) {
        if self.hold && matches!(&reply, Reply::Ack { result, .. } if result.received.is_some()) {
            self.held.push(reply);
        } else {
            self.replies.push_back(reply);
        }
    }

    fn release(&mut self) {
        self.replies.extend(self.held.drain(..));
        self.hold = false;
    }

    fn error(rid: &str, message: &str) -> Reply {
        Reply::Error {
            request_id: Some(rid.to_owned()),
            error: ErrorBody {
                code: error_code::INVALID_REQUEST.to_owned(),
                message: message.to_owned(),
                retryable: false,
            },
        }
    }

    fn ack(rid: &str, result: AckResult) -> Reply {
        Reply::Ack {
            request_id: rid.to_owned(),
            result,
        }
    }

    fn handle(&mut self, cmd: ThreadCommand) {
        let (kind, rid) = match &cmd {
            ThreadCommand::AttachmentLimits { request_id } => ("limits", request_id.clone()),
            ThreadCommand::AttachmentBegin { request_id, .. } => ("begin", request_id.clone()),
            ThreadCommand::AttachmentChunk { request_id, .. } => ("chunk", request_id.clone()),
            ThreadCommand::AttachmentFinish { request_id, .. } => ("finish", request_id.clone()),
            ThreadCommand::AttachmentCancel { request_id, .. } => ("cancel", request_id.clone()),
            other => panic!("not an attachment command: {other:?}"),
        };
        let n = {
            let n = self.seen.entry(kind).or_insert(0);
            *n += 1;
            *n - 1
        };
        self.commands.push(cmd.clone());
        if self.old {
            return self.answer(Self::error(&rid, "unknown command type"));
        }
        if let Some((k, at, message)) = self.refuse
            && k == kind
            && at == n
        {
            return self.answer(Self::error(&rid, message));
        }
        let reply = match cmd {
            ThreadCommand::AttachmentLimits { .. } => Self::ack(
                &rid,
                AckResult {
                    attachment_limits: Some(Default::default()),
                    ..AckResult::default()
                },
            ),
            ThreadCommand::AttachmentBegin { name, size, .. } => {
                let id = format!("u-{:032x}", self.uploads.len() + 1);
                self.uploads.insert(id.clone(), (name, size, Vec::new()));
                Self::ack(
                    &rid,
                    AckResult {
                        upload: Some(UploadTicket {
                            upload_id: id,
                            chunk_bytes: self.chunk_bytes,
                        }),
                        ..AckResult::default()
                    },
                )
            }
            ThreadCommand::AttachmentChunk {
                upload_id,
                offset,
                data,
                ..
            } => {
                let bytes = decode_chunk(&data).expect("the client sends canonical base64");
                assert!(!bytes.is_empty() && bytes.len() <= self.chunk_bytes as usize);
                match self.uploads.get_mut(&upload_id) {
                    None => Self::error(&rid, "invalid upload"),
                    Some((_, _, got)) if got.len() as u64 != offset => {
                        Self::error(&rid, "invalid upload offset")
                    }
                    Some((_, _, got)) => {
                        got.extend_from_slice(&bytes);
                        Self::ack(
                            &rid,
                            AckResult {
                                received: Some(got.len() as u64),
                                ..AckResult::default()
                            },
                        )
                    }
                }
            }
            ThreadCommand::AttachmentFinish {
                upload_id, sha256, ..
            } => match self.uploads.remove(&upload_id) {
                None => Self::error(&rid, "invalid upload"),
                Some((_, size, got)) if got.len() as u64 != size => {
                    Self::error(&rid, "upload is incomplete")
                }
                Some((_, _, got)) if sha256_hex(&got) != sha256 => {
                    Self::error(&rid, "attachment checksum mismatch")
                }
                Some((name, size, got)) => {
                    let stored = AttachmentSummary {
                        attachment_id: format!("a-{:032x}", self.stored.len() + 1),
                        name,
                        size: if self.liar { size + 1 } else { size },
                        media_type: None,
                        sha256: sha256_hex(&got),
                    };
                    self.stored.push((stored.clone(), got));
                    Self::ack(
                        &rid,
                        AckResult {
                            attachment: Some(stored),
                            ..AckResult::default()
                        },
                    )
                }
            },
            ThreadCommand::AttachmentCancel { upload_id, .. } => {
                self.uploads.remove(&upload_id);
                Self::ack(&rid, AckResult::default())
            }
            _ => unreachable!(),
        };
        self.answer(reply);
    }
}

impl Transport for Daemon {
    fn send(&mut self, cmd: Command) -> Result<(), TransportError> {
        self.frames
            .push(serde_json::to_string(&cmd).expect("encode"));
        if let Command::RunStart {
            request_id,
            attachment_ids,
            ..
        } = &cmd
        {
            let truth: Vec<AttachmentSummary> = attachment_ids
                .iter()
                .filter_map(|id| {
                    self.stored
                        .iter()
                        .find(|(a, _)| &a.attachment_id == id)
                        .map(|(a, _)| a.clone())
                })
                .collect();
            let echoed = match self.echo.clone() {
                Some(forced) => forced,
                None if attachment_ids.is_empty() => None,
                None => Some(truth),
            };
            self.replies.push_back(Self::ack(
                request_id,
                AckResult {
                    run_id: Some("t-1:r-1".to_owned()),
                    attachments: echoed,
                    ..AckResult::default()
                },
            ));
        }
        self.runs.push(cmd);
        Ok(())
    }
    fn try_recv(&mut self) -> Result<Option<emza_protocol::EventEnvelope>, TransportError> {
        if std::mem::take(&mut self.drop_link) {
            return Err(TransportError);
        }
        Ok(None)
    }
    fn reconnect(&mut self) -> Result<(), TransportError> {
        Ok(())
    }
    fn send_thread(&mut self, cmd: ThreadCommand) -> Result<(), TransportError> {
        self.frames
            .push(serde_json::to_string(&cmd).expect("encode"));
        self.handle(cmd);
        Ok(())
    }
    fn take_replies(&mut self) -> Vec<Reply> {
        self.replies.drain(..).collect()
    }
}

/// Runs the loop a UI runs: drive, poll, hand the replies over. Returns the number of rounds.
fn run(upload: &mut AttachmentUpload, client: &mut Client<Daemon>) -> usize {
    for round in 1..=10_000 {
        upload.drive(client).expect("connected");
        client.poll(0);
        for reply in client.take_replies() {
            assert!(
                upload.accept(&reply),
                "a reply that is not the upload's: {reply:?}"
            );
        }
        if upload.is_finished() {
            return round;
        }
    }
    panic!("the upload never finished: {:?}", upload.status());
}

fn bytes(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i * 31 % 251) as u8).collect()
}

fn chunk_commands(daemon: &Daemon) -> Vec<(u64, usize)> {
    daemon
        .commands
        .iter()
        .filter_map(|c| match c {
            ThreadCommand::AttachmentChunk { offset, data, .. } => {
                Some((*offset, decode_chunk(data).expect("base64").len()))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_file_goes_up_in_chunks_and_finishes_with_the_hash_the_daemon_checked() {
    let data = bytes(100_000);
    let mut client = Client::new(Daemon::new());
    let mut upload = AttachmentUpload::new(
        "báo cáo.bin",
        Some("application/octet-stream"),
        data.clone(),
    );
    assert_eq!(upload.size(), 100_000);
    assert_eq!(
        upload.status(),
        UploadStatus::InProgress {
            confirmed: 0,
            total: 100_000
        }
    );
    run(&mut upload, &mut client);
    let UploadStatus::Done(stored) = upload.status() else {
        panic!("{:?}", upload.status());
    };
    assert_eq!(stored.sha256, sha256_hex(&data));
    assert_eq!(stored.size, 100_000);
    let daemon = client.transport_mut();
    assert_eq!(daemon.stored.len(), 1);
    assert_eq!(daemon.stored[0].1, data, "every byte arrived, in order");
    // 100 000 bytes in 32 KiB chunks: 32768 + 32768 + 32768 + 1696, offsets contiguous.
    let chunks = chunk_commands(daemon);
    assert_eq!(
        chunks,
        vec![
            (0, 32_768),
            (32_768, 32_768),
            (65_536, 32_768),
            (98_304, 1_696)
        ]
    );
    // The first frame is the begin (name, size, type); the last the finish.
    assert!(matches!(
        &daemon.commands[0],
        ThreadCommand::AttachmentBegin { name, size: 100_000, media_type: Some(t), .. }
            if name == "báo cáo.bin" && t == "application/octet-stream"
    ));
    assert!(matches!(
        daemon.commands.last(),
        Some(ThreadCommand::AttachmentFinish { sha256, .. }) if *sha256 == sha256_hex(&data)
    ));
    // Every frame, with its JSON, is far inside the frame limit.
    for frame in &daemon.frames {
        assert!(
            frame.len() < MAX_FRAME_BYTES - 20_000,
            "{} bytes",
            frame.len()
        );
    }
}

#[test]
fn up_to_a_window_of_chunks_is_in_flight_before_the_first_ack_and_progress_follows_the_acks() {
    let mut daemon = Daemon::new();
    daemon.hold = true;
    let mut client = Client::new(daemon);
    let total = 20 * ATTACHMENT_CHUNK_MAX_BYTES;
    let mut upload = AttachmentUpload::new("big", None, bytes(total));
    // begin
    upload.drive(&mut client).expect("drive");
    client.poll(0);
    for reply in client.take_replies() {
        assert!(upload.accept(&reply));
    }
    // The window fills and no more is sent while the acks are held back.
    upload.drive(&mut client).expect("drive");
    upload.drive(&mut client).expect("drive again");
    assert_eq!(chunk_commands(client.transport_mut()).len(), UPLOAD_WINDOW);
    assert_eq!(
        upload.status(),
        UploadStatus::InProgress {
            confirmed: 0,
            total: total as u64
        }
    );
    // The acks come: progress moves and the next chunks go out.
    client.transport_mut().release();
    client.poll(0);
    for reply in client.take_replies() {
        assert!(upload.accept(&reply));
    }
    assert_eq!(
        upload.status(),
        UploadStatus::InProgress {
            confirmed: (UPLOAD_WINDOW * ATTACHMENT_CHUNK_MAX_BYTES) as u64,
            total: total as u64
        }
    );
    upload.drive(&mut client).expect("drive");
    assert_eq!(
        chunk_commands(client.transport_mut()).len(),
        2 * UPLOAD_WINDOW
    );
    run(&mut upload, &mut client);
    assert!(matches!(upload.status(), UploadStatus::Done(_)));
}

#[test]
fn the_chunk_size_is_the_daemons_when_smaller_and_the_protocols_when_larger() {
    for (told, expect) in [
        (1_000u32, 1_000usize),
        (u32::MAX, ATTACHMENT_CHUNK_MAX_BYTES),
    ] {
        let mut daemon = Daemon::new();
        daemon.chunk_bytes = told.min(ATTACHMENT_CHUNK_MAX_BYTES as u32);
        let mut client = Client::new(daemon);
        let mut upload = AttachmentUpload::new("f", None, bytes(70_000));
        // Make the daemon *say* `told` even though it enforces its own: only the client matters.
        upload.drive(&mut client).expect("begin");
        client.poll(0);
        let replies = client.take_replies();
        for reply in replies {
            let reply = match reply {
                Reply::Ack {
                    request_id,
                    mut result,
                } => {
                    if let Some(ticket) = result.upload.as_mut() {
                        ticket.chunk_bytes = told;
                    }
                    Reply::Ack { request_id, result }
                }
                other => other,
            };
            assert!(upload.accept(&reply));
        }
        run(&mut upload, &mut client);
        let largest = chunk_commands(client.transport_mut())
            .iter()
            .map(|(_, len)| *len)
            .max()
            .expect("chunks");
        assert_eq!(largest, expect, "told {told}");
        assert!(matches!(upload.status(), UploadStatus::Done(_)));
    }
}

#[test]
fn a_refused_begin_ends_the_upload_in_the_daemons_words_and_nothing_else_is_sent() {
    let mut daemon = Daemon::new();
    daemon.refuse = Some(("begin", 0, "attachment too large"));
    let mut client = Client::new(daemon);
    let mut upload = AttachmentUpload::new("big", None, bytes(10));
    run(&mut upload, &mut client);
    assert_eq!(
        upload.status(),
        UploadStatus::Failed(UploadFailure {
            code: "invalid_request".into(),
            message: "attachment too large".into()
        })
    );
    upload.drive(&mut client).expect("still connected");
    assert_eq!(
        client.transport_mut().commands.len(),
        1,
        "no chunk, no cancel: nothing was opened"
    );
}

#[test]
fn a_refused_chunk_fails_the_upload_and_the_open_session_is_cancelled_once() {
    let mut daemon = Daemon::new();
    daemon.refuse = Some(("chunk", 1, "invalid upload offset"));
    let mut client = Client::new(daemon);
    let mut upload = AttachmentUpload::new("f", None, bytes(10 * ATTACHMENT_CHUNK_MAX_BYTES));
    run(&mut upload, &mut client);
    assert_eq!(
        upload.status(),
        UploadStatus::Failed(UploadFailure {
            code: "invalid_request".into(),
            message: "invalid upload offset".into()
        })
    );
    // The chunks sent behind the refused one come back as errors too; they are the upload's.
    for _ in 0..3 {
        upload.drive(&mut client).expect("drive");
        client.poll(0);
        for reply in client.take_replies() {
            assert!(upload.accept(&reply), "{reply:?}");
        }
    }
    let cancels = client
        .transport_mut()
        .commands
        .iter()
        .filter(|c| matches!(c, ThreadCommand::AttachmentCancel { .. }))
        .count();
    assert_eq!(cancels, 1);
    assert!(
        client.transport_mut().uploads.is_empty(),
        "the daemon dropped it"
    );
    assert!(client.transport_mut().stored.is_empty());
}

#[test]
fn a_refused_finish_is_the_daemons_sentence_and_keeps_nothing() {
    let mut daemon = Daemon::new();
    daemon.refuse = Some(("finish", 0, "attachment checksum mismatch"));
    let mut client = Client::new(daemon);
    let mut upload = AttachmentUpload::new("f", None, bytes(5));
    run(&mut upload, &mut client);
    assert!(matches!(
        upload.status(),
        UploadStatus::Failed(UploadFailure { message, .. }) if message == "attachment checksum mismatch"
    ));
    assert!(client.transport_mut().stored.is_empty());
}

#[test]
fn a_daemon_that_predates_attachments_is_unsupported_for_every_attachment_call() {
    let mut daemon = Daemon::new();
    daemon.old = true;
    let mut client = Client::new(daemon);
    let mut upload = AttachmentUpload::new("f", None, bytes(5));
    run(&mut upload, &mut client);
    assert_eq!(
        upload.status(),
        UploadStatus::Failed(UploadFailure {
            code: error_code::UNSUPPORTED.into(),
            message: "the daemon does not take attachments".into()
        })
    );
    let rid = client.attachment_limits().expect("limits");
    client.poll(0);
    let replies = client.take_replies();
    match replies.as_slice() {
        [Reply::Error { request_id, error }] => {
            assert_eq!(request_id.as_deref(), Some(rid.as_str()));
            assert_eq!(
                (error.code.as_str(), error.message.as_str()),
                (
                    error_code::UNSUPPORTED,
                    "the daemon does not take attachments"
                )
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn attachment_limits_passes_the_daemons_answer_through() {
    let mut client = Client::new(Daemon::new());
    let rid = client.attachment_limits().expect("limits");
    client.poll(0);
    match client.take_replies().as_slice() {
        [Reply::Ack { request_id, result }] => {
            assert_eq!(request_id, &rid);
            let limits = result.attachment_limits.expect("limits");
            assert!(limits.allows(1) && !limits.allows(limits.max_bytes + 1));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_dropped_link_fails_the_upload_it_was_carrying() {
    let mut daemon = Daemon::new();
    daemon.hold = true; // the chunks are in flight, unanswered, when the link goes
    let mut client = Client::new(daemon);
    let mut upload = AttachmentUpload::new("f", None, bytes(20 * ATTACHMENT_CHUNK_MAX_BYTES));
    // Begin, ack, and the first chunks out.
    for _ in 0..3 {
        upload.drive(&mut client).expect("drive");
        client.poll(0);
        for reply in client.take_replies() {
            upload.accept(&reply);
        }
    }
    assert!(!upload.is_finished());
    client.transport_mut().drop_link = true;
    client.poll(10);
    assert_eq!(client.link_drops(), 1);
    assert_eq!(upload.drive(&mut client), Err(ClientError::Disconnected));
    assert!(matches!(
        upload.status(),
        UploadStatus::Failed(UploadFailure { code, .. }) if code == UPLOAD_LINK_LOST
    ));
}

#[test]
fn a_daemon_that_stores_another_file_than_the_one_sent_is_not_believed() {
    let mut daemon = Daemon::new();
    daemon.liar = true;
    let mut client = Client::new(daemon);
    let mut upload = AttachmentUpload::new("f", None, bytes(100));
    run(&mut upload, &mut client);
    assert!(matches!(
        upload.status(),
        UploadStatus::Failed(UploadFailure { code, .. }) if code == error_code::UNSUPPORTED
    ));
}

#[test]
fn cancelling_before_anything_is_sent_sends_nothing_and_during_the_upload_cancels_the_session() {
    let mut client = Client::new(Daemon::new());
    let mut upload = AttachmentUpload::new("f", None, bytes(10));
    upload.cancel(&mut client);
    assert_eq!(upload.status(), UploadStatus::Cancelled);
    assert!(client.transport_mut().commands.is_empty());

    let mut client = Client::new(Daemon::new());
    let mut upload = AttachmentUpload::new("f", None, bytes(5 * ATTACHMENT_CHUNK_MAX_BYTES));
    for _ in 0..2 {
        upload.drive(&mut client).expect("drive");
        client.poll(0);
        for reply in client.take_replies() {
            assert!(upload.accept(&reply));
        }
    }
    upload.cancel(&mut client);
    assert_eq!(upload.status(), UploadStatus::Cancelled);
    assert!(
        client.transport_mut().uploads.is_empty(),
        "the daemon dropped the session"
    );
    client.poll(0);
    for reply in client.take_replies() {
        assert!(
            upload.accept(&reply),
            "a late answer is the upload's: {reply:?}"
        );
    }
    // Nothing more goes out after a cancel.
    let before = client.transport_mut().frames.len();
    upload.drive(&mut client).expect("drive");
    assert_eq!(client.transport_mut().frames.len(), before);
}

#[test]
fn a_reply_that_is_not_the_uploads_is_left_alone() {
    let mut client = Client::new(Daemon::new());
    let mut upload = AttachmentUpload::new("f", None, bytes(5));
    upload.drive(&mut client).expect("begin");
    let stranger = Reply::Ack {
        request_id: "req-999".into(),
        result: AckResult::default(),
    };
    assert!(!upload.accept(&stranger));
    let no_id = Reply::Error {
        request_id: None,
        error: ErrorBody {
            code: "invalid_request".into(),
            message: "frame is not valid JSON".into(),
            retryable: false,
        },
    };
    assert!(!upload.accept(&no_id));
}

fn stored(id: &str) -> AttachmentSummary {
    AttachmentSummary {
        attachment_id: id.into(),
        name: id.into(),
        size: 1,
        sha256: sha256_hex(b"x"),
        ..Default::default()
    }
}

fn deliver(client: &mut Client<Daemon>) -> Vec<Reply> {
    client.poll(0);
    client.take_replies()
}

#[test]
fn start_run_with_sends_the_ids_and_an_empty_list_is_start_run() {
    let mut client = Client::new(Daemon::new());
    client
        .start_run_with("t-1", "xem", &["a-1".to_owned(), "a-2".to_owned()])
        .expect("start");
    client
        .start_run_with("t-1", "không có", &[])
        .expect("start");
    client.start_run("t-1", "không có").expect("start");
    let frames = client.transport_mut().frames.clone();
    assert!(
        frames[0].contains(r#""attachment_ids":["a-1","a-2"]"#),
        "{}",
        frames[0]
    );
    assert!(!frames[1].contains("attachment"), "{}", frames[1]);
    assert_eq!(
        frames[1].replace("req-2", "req-3"),
        frames[2],
        "no ids is the frame start_run makes"
    );
}

#[test]
fn the_echo_of_a_run_start_with_attachments_must_list_exactly_the_ids_in_order() {
    let ids = ["a-1".to_owned(), "a-2".to_owned()];
    // The truth: passes through untouched, run tracked.
    let mut daemon = Daemon::new();
    daemon.echo = Some(Some(vec![stored("a-1"), stored("a-2")]));
    let mut client = Client::new(daemon);
    let rid = client.start_run_with("t-1", "x", &ids).expect("start");
    match deliver(&mut client).as_slice() {
        [Reply::Ack { request_id, result }] => {
            assert_eq!(request_id, &rid);
            assert_eq!(result.attachments.as_ref().map(Vec::len), Some(2));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(client.tracked_runs(), 1, "the run is followed");

    // No echo (a daemon before attachments), a short echo, another order, another id: unsupported.
    for forced in [
        None,
        Some(vec![stored("a-1")]),
        Some(vec![stored("a-2"), stored("a-1")]),
        Some(vec![stored("a-1"), stored("a-3")]),
        Some(Vec::new()),
    ] {
        let mut daemon = Daemon::new();
        daemon.echo = Some(forced.clone());
        let mut client = Client::new(daemon);
        client.start_run_with("t-1", "x", &ids).expect("start");
        match deliver(&mut client).as_slice() {
            [Reply::Error { error, .. }] => assert_eq!(
                (error.code.as_str(), error.message.as_str()),
                (
                    error_code::UNSUPPORTED,
                    "the daemon does not support attachments"
                ),
                "{forced:?}"
            ),
            other => panic!("{forced:?}: {other:?}"),
        }
        assert_eq!(client.tracked_runs(), 0, "{forced:?}");
    }
}

#[test]
fn a_run_start_the_daemon_refuses_keeps_its_own_sentence() {
    let mut client = Client::new(Daemon::new());
    let rid = client
        .start_run_with("t-1", "x", &["a-ghost".to_owned()])
        .expect("start");
    client.transport_mut().replies.clear();
    client
        .transport_mut()
        .replies
        .push_back(Daemon::error(&rid, "invalid attachment"));
    match deliver(&mut client).as_slice() {
        [Reply::Error { error, .. }] => assert_eq!(
            (error.code.as_str(), error.message.as_str()),
            ("invalid_request", "invalid attachment")
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_run_start_without_attachments_is_not_vetted_for_them() {
    let mut client = Client::new(Daemon::new());
    client.start_run("t-1", "thường").expect("start");
    match deliver(&mut client).as_slice() {
        [Reply::Ack { result, .. }] => assert!(result.attachments.is_none()),
        other => panic!("{other:?}"),
    }
    assert_eq!(client.tracked_runs(), 1);
}

#[test]
fn uploads_share_one_budget_of_unanswered_bytes_and_all_of_them_finish() {
    // Ten files at once, the daemon answering only when told to: what is on the wire unanswered
    // never goes over the budget, however many uploads are driven.
    let mut daemon = Daemon::new();
    daemon.hold = true;
    let mut client = Client::new(daemon);
    let mut uploads: Vec<AttachmentUpload> = (0..10)
        .map(|n| {
            AttachmentUpload::new(
                &format!("f{n}"),
                None,
                bytes(2 * ATTACHMENT_CHUNK_MAX_BYTES * 10),
            )
        })
        .collect();
    let mut peak = 0;
    for round in 0..2_000 {
        for upload in &mut uploads {
            upload.drive(&mut client).expect("connected");
        }
        peak = peak.max(client.attachment_bytes_in_flight());
        assert!(
            client.attachment_bytes_in_flight() <= ATTACHMENT_SEND_BUDGET_BYTES,
            "round {round}"
        );
        // The daemon answers every other round.
        if round % 2 == 1 {
            client.transport_mut().release();
            client.transport_mut().hold = true;
        }
        client.poll(0);
        for reply in client.take_replies() {
            assert!(
                uploads.iter_mut().any(|u| u.accept(&reply)),
                "a reply nobody owns: {reply:?}"
            );
        }
        if uploads.iter().all(AttachmentUpload::is_finished) {
            break;
        }
    }
    assert!(
        uploads
            .iter()
            .all(|u| matches!(u.status(), UploadStatus::Done(_))),
        "{:?}",
        uploads
            .iter()
            .map(AttachmentUpload::status)
            .collect::<Vec<_>>()
    );
    assert!(peak > 0, "the budget was used");
    assert!(peak <= ATTACHMENT_SEND_BUDGET_BYTES);
    assert_eq!(
        client.attachment_bytes_in_flight(),
        0,
        "everything answered, nothing charged"
    );
    // One upload alone still gets its whole window out at once: the budget costs it nothing.
    let mut client = Client::new(Daemon::new());
    client.transport_mut().hold = true;
    let mut upload = AttachmentUpload::new("solo", None, bytes(20 * ATTACHMENT_CHUNK_MAX_BYTES));
    upload.drive(&mut client).expect("begin");
    client.poll(0);
    for reply in client.take_replies() {
        assert!(upload.accept(&reply));
    }
    upload.drive(&mut client).expect("window");
    assert_eq!(chunk_commands(client.transport_mut()).len(), UPLOAD_WINDOW);
}

#[test]
fn the_budget_is_given_back_when_a_chunk_is_refused_and_when_the_link_drops() {
    let mut daemon = Daemon::new();
    daemon.refuse = Some(("chunk", 0, "invalid upload offset"));
    daemon.hold = false;
    let mut client = Client::new(daemon);
    let mut upload = AttachmentUpload::new("f", None, bytes(3 * ATTACHMENT_CHUNK_MAX_BYTES));
    run(&mut upload, &mut client);
    assert!(matches!(upload.status(), UploadStatus::Failed(_)));
    // The refused chunk and the two behind it were answered (errors): nothing stays charged.
    for _ in 0..2 {
        upload.drive(&mut client).expect("drive");
        client.poll(0);
        for reply in client.take_replies() {
            assert!(upload.accept(&reply));
        }
    }
    assert_eq!(client.attachment_bytes_in_flight(), 0);

    let mut daemon = Daemon::new();
    daemon.hold = true;
    let mut client = Client::new(daemon);
    let mut upload = AttachmentUpload::new("f", None, bytes(20 * ATTACHMENT_CHUNK_MAX_BYTES));
    for _ in 0..3 {
        upload.drive(&mut client).expect("drive");
        client.poll(0);
        for reply in client.take_replies() {
            upload.accept(&reply);
        }
    }
    assert!(client.attachment_bytes_in_flight() > 0);
    client.transport_mut().drop_link = true;
    client.poll(10);
    assert_eq!(
        client.attachment_bytes_in_flight(),
        0,
        "the acks in flight are gone, and so is their charge"
    );
}
