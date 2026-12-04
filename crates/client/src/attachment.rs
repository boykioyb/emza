//! Uploading one file as an attachment (contract 12), sans-IO like the rest of the client.
//!
//! An [`AttachmentUpload`] owns the bytes of one file and walks the daemon through
//! `attachment.begin`, a window of `attachment.chunk` frames, and `attachment.finish`. The UI
//! calls [`AttachmentUpload::drive`] every frame (it sends what can be sent and never blocks) and
//! hands every reply from [`Client::take_replies`] to [`AttachmentUpload::accept`], which says
//! whether it was one of its own:
//!
//! ```text
//! let mut upload = AttachmentUpload::new("báo cáo.pdf", Some("application/pdf"), bytes);
//! loop {
//!     upload.drive(&mut client)?;                       // sends begin, chunks, finish
//!     for reply in client.take_replies() {
//!         if !upload.accept(&reply) { /* not ours: the UI's own */ }
//!     }
//!     match upload.status() {
//!         UploadStatus::Done(attachment) => break,      // attachment.attachment_id goes to run.start
//!         UploadStatus::Failed(why) => break,           // why.code, why.message
//!         _ => {}
//!     }
//! }
//! ```
//!
//! The hash the daemon checks is computed here, chunk by chunk as the chunks are sent, so a file
//! of 20 MiB costs a little each frame and nothing at construction. A dropped link fails the
//! upload (the acks in flight are gone and the daemon's session is not worth resuming); make a
//! new one. What the daemon keeps of the abandoned session it drops on its own.

use crate::{Client, ClientError, Transport, chunk_cost};
use emza_protocol::{
    ATTACHMENT_CHUNK_MAX_BYTES, AttachmentSummary, Reply, Sha256Hasher, error_code,
};
use std::collections::VecDeque;

/// Chunks sent before the first of them is acked. A UI that polls once a frame would otherwise
/// move one chunk per frame: 32 KiB at 60 Hz is 2 MB/s, 10 s for the largest file. Eight in
/// flight is 256 KiB, far below what a socket buffers.
pub const UPLOAD_WINDOW: usize = 8;

/// `UploadFailure::code` when the link dropped during the upload. Raised by the client, never
/// sent by a daemon (like [`error_code::UNSUPPORTED`]).
pub const UPLOAD_LINK_LOST: &str = "link_lost";

/// Why an upload did not finish: the daemon's own error (its code and sentence, so the UI can
/// say "attachment too large" in its own words), `unsupported` for a daemon that predates
/// attachments, or [`UPLOAD_LINK_LOST`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadFailure {
    pub code: String,
    pub message: String,
}

/// Where an upload stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadStatus {
    /// `confirmed` bytes of `total` are on the daemon (0 until the first chunk is acked); the
    /// progress bar of the chip.
    InProgress {
        confirmed: u64,
        total: u64,
    },
    /// The daemon stored the file and checked its hash: its `attachment_id` goes into
    /// [`Client::start_run_with`].
    Done(AttachmentSummary),
    Failed(UploadFailure),
    /// [`AttachmentUpload::cancel`] was called before the upload finished.
    Cancelled,
}

#[derive(Debug)]
enum Phase {
    /// Nothing sent yet.
    New,
    /// `begin` sent, its ack awaited.
    Begun {
        request_id: String,
    },
    /// Chunks are being sent and acked.
    Sending,
    /// `finish` sent, its ack awaited.
    Finishing {
        request_id: String,
    },
    Done(AttachmentSummary),
    Failed(UploadFailure),
    Cancelled,
}

/// One file on its way to the daemon. See the module documentation.
#[derive(Debug)]
pub struct AttachmentUpload {
    name: String,
    media_type: Option<String>,
    data: Vec<u8>,
    phase: Phase,
    upload_id: Option<String>,
    /// Raw bytes per chunk: the smaller of the daemon's and the protocol's limit.
    chunk_bytes: usize,
    /// Bytes put into chunk frames so far (the next chunk's offset).
    sent: u64,
    /// Bytes the daemon has confirmed.
    confirmed: u64,
    /// Chunks sent and not yet acked, as (request id, offset after the chunk).
    in_flight: VecDeque<(String, u64)>,
    hasher: Sha256Hasher,
    /// The hash sent with `finish`, once it was.
    final_hash: Option<String>,
    /// `Client::link_drops` when the upload began: a different value means the link dropped.
    link_drops: u64,
    /// A failed upload's open session was asked to cancel (once).
    abandoned: bool,
    /// Requests whose reply is the upload's but carries nothing to act on (`cancel`).
    ignored: Vec<String>,
}

impl AttachmentUpload {
    /// An upload of `bytes` as a file called `name`. Nothing is sent until [`Self::drive`]. An
    /// empty `bytes` fails at the first `drive` with the daemon's own "attachment is empty": the
    /// client does not second-guess what the daemon accepts (use `AttachmentLimits::allows`
    /// beforehand to colour the chip).
    pub fn new(name: &str, media_type: Option<&str>, bytes: Vec<u8>) -> Self {
        Self {
            name: name.to_owned(),
            media_type: media_type.map(str::to_owned),
            data: bytes,
            phase: Phase::New,
            upload_id: None,
            chunk_bytes: ATTACHMENT_CHUNK_MAX_BYTES,
            sent: 0,
            confirmed: 0,
            in_flight: VecDeque::new(),
            hasher: Sha256Hasher::new(),
            final_hash: None,
            link_drops: 0,
            abandoned: false,
            ignored: Vec::new(),
        }
    }

    /// Size of the file in bytes.
    pub fn size(&self) -> u64 {
        self.data.len() as u64
    }

    /// The name given at construction (the daemon stores its own cleaned form: read it from the
    /// finished [`AttachmentSummary`]).
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn status(&self) -> UploadStatus {
        match &self.phase {
            Phase::Done(attachment) => UploadStatus::Done(attachment.clone()),
            Phase::Failed(why) => UploadStatus::Failed(why.clone()),
            Phase::Cancelled => UploadStatus::Cancelled,
            _ => UploadStatus::InProgress {
                confirmed: self.confirmed,
                total: self.size(),
            },
        }
    }

    /// Bytes put into chunk frames so far (0 for an upload the daemon refused at `begin`).
    pub fn bytes_sent(&self) -> u64 {
        self.sent
    }

    /// Whether the upload has ended, one way or another.
    pub fn is_finished(&self) -> bool {
        matches!(
            self.phase,
            Phase::Done(_) | Phase::Failed(_) | Phase::Cancelled
        )
    }

    /// Sends whatever can be sent now, and returns the status. Never blocks. `Err` is a client
    /// that is disconnected: the upload then fails with [`UPLOAD_LINK_LOST`] (so the status says
    /// so too) and a later call returns the same `Err`.
    pub fn drive<T: Transport>(
        &mut self,
        client: &mut Client<T>,
    ) -> Result<UploadStatus, ClientError> {
        if self.is_finished() {
            // An upload that failed with its session still open on the daemon lets it go, once.
            if matches!(self.phase, Phase::Failed(_)) && !self.abandoned {
                self.abandoned = true;
                if let Some(upload_id) = self.upload_id.clone()
                    && let Ok(request_id) = client.send_attachment_cancel(&upload_id)
                {
                    self.ignored.push(request_id);
                }
            }
            return Ok(self.status());
        }
        if !matches!(self.phase, Phase::New) && client.link_drops() != self.link_drops {
            self.fail(
                UPLOAD_LINK_LOST,
                "the connection to the daemon was lost during the upload",
            );
            return Err(ClientError::Disconnected);
        }
        let step = self.step(client);
        if step.is_err() {
            self.fail(
                UPLOAD_LINK_LOST,
                "the connection to the daemon was lost during the upload",
            );
        }
        step.map(|()| self.status())
    }

    fn step<T: Transport>(&mut self, client: &mut Client<T>) -> Result<(), ClientError> {
        match &self.phase {
            Phase::New => {
                self.link_drops = client.link_drops();
                let request_id = client.send_attachment_begin(
                    &self.name,
                    self.size(),
                    self.media_type.as_deref(),
                )?;
                self.phase = Phase::Begun { request_id };
            }
            Phase::Sending => {
                let Some(upload_id) = self.upload_id.clone() else {
                    return Ok(());
                };
                while self.in_flight.len() < UPLOAD_WINDOW && self.sent < self.size() {
                    let from = usize::try_from(self.sent).unwrap_or(usize::MAX);
                    let to = from.saturating_add(self.chunk_bytes).min(self.data.len());
                    let Some(bytes) = self.data.get(from..to) else {
                        break;
                    };
                    // The budget is the client's, shared by every upload it carries: when it is
                    // spent this upload waits for a later frame, and so do the others.
                    if client.chunk_budget_left() < chunk_cost(bytes.len()) {
                        break;
                    }
                    let request_id = client.send_attachment_chunk(&upload_id, self.sent, bytes)?;
                    self.hasher.update(bytes);
                    self.sent = to as u64;
                    self.in_flight.push_back((request_id, self.sent));
                }
                if self.sent == self.size() && self.in_flight.is_empty() {
                    let sha256 = std::mem::take(&mut self.hasher).finish_hex();
                    let request_id = client.send_attachment_finish(&upload_id, &sha256)?;
                    self.final_hash = Some(sha256);
                    self.phase = Phase::Finishing { request_id };
                }
            }
            Phase::Begun { .. } | Phase::Finishing { .. } => {}
            Phase::Done(_) | Phase::Failed(_) | Phase::Cancelled => {}
        }
        Ok(())
    }

    /// Takes a reply if it answers one of this upload's requests (and returns `true`), applies it,
    /// and leaves any other reply alone (`false`). Replies of a finished upload are still taken
    /// when they are its own, so a late ack never reaches the UI as a stray.
    pub fn accept(&mut self, reply: &Reply) -> bool {
        let (request_id, outcome) = match reply {
            Reply::Ack { request_id, result } => (request_id, Ok(result)),
            Reply::Error {
                request_id: Some(request_id),
                error,
            } => (request_id, Err(error)),
            Reply::Error { .. } => return false,
        };
        if let Some(i) = self.ignored.iter().position(|id| id == request_id) {
            self.ignored.remove(i);
            return true;
        }
        if self.is_finished() {
            // Late answers of an upload that already ended (it failed on the first of them).
            let late = self.in_flight.iter().any(|(id, _)| id == request_id);
            self.in_flight.retain(|(id, _)| id != request_id);
            return late;
        }
        let ours = match &self.phase {
            Phase::Begun { request_id: id } | Phase::Finishing { request_id: id } => {
                id == request_id
            }
            Phase::Sending => self.in_flight.iter().any(|(id, _)| id == request_id),
            _ => false,
        };
        if !ours {
            return false;
        }
        match outcome {
            Err(error) => {
                self.fail(&error.code, &error.message);
            }
            Ok(result) => match &self.phase {
                Phase::Begun { .. } => match &result.upload {
                    Some(ticket) if ticket.chunk_bytes > 0 => {
                        self.chunk_bytes =
                            (ticket.chunk_bytes as usize).min(ATTACHMENT_CHUNK_MAX_BYTES);
                        self.upload_id = Some(ticket.upload_id.clone());
                        self.phase = Phase::Sending;
                    }
                    _ => self.fail(error_code::UNSUPPORTED, "the daemon did not open an upload"),
                },
                Phase::Sending => match self.in_flight.front() {
                    Some((id, end)) if id == request_id && result.received == Some(*end) => {
                        self.confirmed = *end;
                        self.in_flight.pop_front();
                    }
                    _ => self.fail(
                        error_code::UNSUPPORTED,
                        "the daemon lost track of the upload",
                    ),
                },
                Phase::Finishing { .. } => match &result.attachment {
                    Some(stored) if self.is_what_was_sent(stored) => {
                        self.phase = Phase::Done(stored.clone());
                    }
                    _ => self.fail(
                        error_code::UNSUPPORTED,
                        "the daemon stored a different file",
                    ),
                },
                _ => {}
            },
        }
        true
    }

    /// What the daemon stored must be what was sent: same size, and the hash this upload fed
    /// into its chunks (the daemon already checked it against the one it was given; this closes
    /// the loop for a daemon that stores something else under a good ack).
    fn is_what_was_sent(&self, stored: &AttachmentSummary) -> bool {
        stored.size == self.size() && self.final_hash.as_deref() == Some(stored.sha256.as_str())
    }

    /// Gives up. An open upload on the daemon is cancelled; one that finished or failed is left
    /// as it is (a finished attachment nobody attaches expires on its own). The status becomes
    /// [`UploadStatus::Cancelled`] unless it already ended.
    pub fn cancel<T: Transport>(&mut self, client: &mut Client<T>) {
        if self.is_finished() {
            return;
        }
        if let Some(upload_id) = self.upload_id.clone()
            && let Ok(request_id) = client.send_attachment_cancel(&upload_id)
        {
            self.ignored.push(request_id);
        }
        // The chunks already sent keep their place in `in_flight`: their answers (acks, or errors
        // once the upload is gone) are still this upload's and `accept` takes them.
        self.phase = Phase::Cancelled;
    }

    fn fail(&mut self, code: &str, message: &str) {
        self.phase = Phase::Failed(UploadFailure {
            code: code.to_owned(),
            message: message.to_owned(),
        });
    }
}
