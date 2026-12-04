//! Attachments of the composers (Lô 18, contract 12, ADR-0025): the files a message goes with, from
//! "Đính kèm", a drop or a pasted image, down to the ids `Client::start_run_with` takes.
//!
//! One [`Attach`] is the list of one composer (a thread's, or a group feed's). It is plain state:
//! `chat::live` owns the client, so it is `Live` that, every poll, reads the files that finished
//! reading ([`Attach::poll`]), drives every upload ([`Attach::drive`]) and offers every reply of the
//! daemon to every upload ([`Attach::accept`]) before it handles the reply itself; an ack of a chunk
//! that nobody took would be a stray reply and its upload would stand still (the contract's first
//! rule).
//!
//! What the rules are, in one place:
//! - nothing is offered, and no id is ever sent, until `attachment.limits` answered on this
//!   connection ([`Support::Limits`]). A daemon that predates attachments ignores `attachment_ids`
//!   and starts the run without the files: that run cannot be undone, so the probe is the only guard;
//! - a file over the largest size, an empty one, and every file past the most per message get a red
//!   chip *before* a byte is read or sent, and block Gửi until removed with ✕;
//! - Gửi waits until every chip is [`Stage::Done`] ([`Attach::send_ready`]);
//! - once a run has started its files belong to that message, whether or not it then failed: a retry
//!   uploads them again from their [`Source`]. A start the daemon refused (no run exists) gives the
//!   files back, with the same ids unless the daemon said the id is not valid any more.
//!
//! A file is read on a worker thread of its own (up to 20 MiB; the window must not stall on a slow
//! disk), a handle the list owns and joins once the thread has answered.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread::JoinHandle;

use emza_client::{AttachmentUpload, Client, Transport, UploadFailure, UploadStatus};
use emza_design_system::components::{AttachmentChip, AttachmentState};
use emza_protocol::{AttachmentLimits, AttachmentSummary, Reply};

use crate::i18n::{t, t_args};

// The reasons below are catalog keys, not text: they are kept in state (an error line, a red card) and
// said in the language the screen has when it draws them (`t`), so a change of language shows in them.

/// "Đính kèm" and its tooltip while the daemon said it takes no attachments (the key of the sentence).
pub(crate) const UNSUPPORTED: &str = "attach.reason.unsupported";
/// While nobody knows yet (not connected, or `attachment.limits` is not answered): not "no".
pub(crate) const UNKNOWN: &str = "attach.reason.unknown";
/// The line under the cards while the provider never said whether it reads attachments
/// (`capabilities.attachments` absent): the files can still be sent.
pub(crate) const PROVIDER_MAYBE: &str = "attach.composer.provider_maybe";
/// A provider that said it takes none (`Some(false)`): the daemon would refuse the message.
pub(crate) const PROVIDER_NO: &str = "attach.reason.provider_no";
/// Why Gửi waits while a chip is still going up.
pub(crate) const WAIT_UPLOAD: &str = "attach.reason.wait_upload";
/// Why Gửi waits while a chip is red.
pub(crate) const FIX_CHIPS: &str = "attach.reason.fix_chips";
/// A file that could not be read, whatever the reason (the card's second line).
const UNREADABLE: &str = "attach.chip.unreadable";
/// A file with nothing in it.
const EMPTY_FILE: &str = "attach.chip.empty_file";

/// Most chips one composer shows, red ones included: a drop of a whole folder must not make a
/// thousand of them. Over it the whole drop is refused with a message, never cut silently.
const MAX_CHIPS: usize = 32;
/// Why a drop that would pass [`MAX_CHIPS`] took nothing.
pub(crate) const TOO_MANY_FILES: &str = "attach.reason.too_many_files";

/// A cancelled or failed upload is kept this many polls, so replies still owed to it are taken by it
/// (about five seconds at 60 Hz), then forgotten: a reply that comes later is a stray, which `Live`
/// ignores.
const ORPHAN_POLLS: u32 = 300;

/// What the daemon said about attachments on the connection that is up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Support {
    /// Not asked yet, or the link dropped since: nothing is offered and no id is sent.
    #[default]
    Unknown,
    /// `attachment.limits` answered `unsupported`: a daemon that predates contract 12.
    Unsupported,
    Limits(AttachmentLimits),
}

impl Support {
    pub(crate) fn limits(self) -> Option<AttachmentLimits> {
        match self {
            Self::Limits(limits) => Some(limits),
            Self::Unknown | Self::Unsupported => None,
        }
    }

    /// The reason "Đính kèm" is off (a catalog key), or `None` when it works.
    pub(crate) fn reason_off(self) -> Option<&'static str> {
        match self {
            Self::Limits(_) => None,
            Self::Unsupported => Some(UNSUPPORTED),
            Self::Unknown => Some(UNKNOWN),
        }
    }
}

/// Where a file's bytes come from, kept so they can be sent again (a retry, an expired id).
#[derive(Debug, Clone)]
pub(crate) enum Source {
    Path(PathBuf),
    /// A pasted image: it has no path, only its PNG.
    Image(Arc<[u8]>),
}

/// A file of a message that was sent, as the transcript and the retry need it.
#[derive(Debug, Clone)]
pub(crate) struct SentFile {
    pub name: String,
    pub size: u64,
    /// The daemon's id; `None` for a file of a history page (nothing but its name and size is known).
    pub id: Option<String>,
    /// `None` for a history file: it cannot be uploaded again.
    pub source: Option<Source>,
}

/// Where one chip stands.
#[derive(Debug)]
enum Stage {
    /// The worker thread is reading the file.
    Reading(Read),
    Uploading(Box<AttachmentUpload>),
    Done(AttachmentSummary),
    /// Over the largest size: red, nothing was read.
    TooLarge(Over),
    /// Past the most files of a message: red, nothing was read; it goes on when there is room.
    OverCount,
    /// The file could not be read, or the upload failed: red, with the reason (a catalog key).
    Failed(&'static str),
    /// Goes up as soon as the daemon has said what it takes: a file that came back to the composer
    /// while the link was down, or whose upload the link cut.
    Waiting,
}

/// How far over the largest size a file is, kept as numbers: the words are made when the card is
/// drawn, in the language it has then.
#[derive(Debug, Clone, Copy)]
enum Over {
    /// The size is known: "25 MB, quá 20 MB".
    By { size: u64, max: u64 },
    /// It grew since `metadata` and only the limit is known: "Quá 20 MB".
    Past { max: u64 },
}

impl Over {
    fn text(self) -> String {
        match self {
            Self::By { size, max } => too_large(size, max),
            Self::Past { max } => t_args("attach.chip.over_max", &[("max", &size_text(max))]),
        }
    }
}

#[derive(Debug)]
struct Item {
    key: u64,
    /// What the chip says: the file's name, then the daemon's cleaned name once it is stored.
    name: String,
    size: u64,
    source: Source,
    stage: Stage,
}

/// The reader of one file: the answer comes through a channel of one place, the handle is joined.
#[derive(Debug)]
struct Read {
    rx: Receiver<Result<Vec<u8>, ReadError>>,
    handle: Option<JoinHandle<()>>,
}

#[derive(Debug)]
enum ReadError {
    TooLarge(u64),
    /// The reason, a catalog key.
    Io(&'static str),
}

/// A removed or finished-badly upload, kept for the replies it is still owed.
#[derive(Debug)]
struct Orphan {
    upload: Box<AttachmentUpload>,
    cancelled: bool,
    polls: u32,
}

/// The attachments of one composer.
#[derive(Debug, Default)]
pub(crate) struct Attach {
    items: Vec<Item>,
    next_key: u64,
    orphans: Vec<Orphan>,
    /// What the daemon said on this connection: `Live` copies it here every poll.
    pub(crate) support: Support,
    /// A drag with files is over the composer (the frame says "Thả tệp để đính kèm").
    pub(crate) dropping: bool,
}

impl Attach {
    pub(crate) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    /// Files chosen with the dialog or dropped. `Err` is why nothing was taken (no support yet), as a
    /// catalog key.
    pub(crate) fn add_paths(&mut self, paths: Vec<PathBuf>) -> Result<(), &'static str> {
        let Some(limits) = self.support.limits() else {
            return Err(self.support.reason_off().unwrap_or(UNKNOWN));
        };
        if self.items.len() + paths.len() > MAX_CHIPS {
            return Err(TOO_MANY_FILES);
        }
        for path in paths {
            let name = name_of(&path);
            let size = std::fs::metadata(&path).map(|meta| (meta.is_file(), meta.len()));
            let (size, refusal) = match size {
                Ok((true, size)) => (size, None),
                Ok((false, _)) => (0, Some(Stage::Failed("attach.chip.not_a_file"))),
                Err(error) => (0, Some(Stage::Failed(io_reason(&error)))),
            };
            self.push(name, size, Source::Path(path), refusal, limits);
        }
        Ok(())
    }

    /// A pasted image, named by the caller. `Err` as for [`Attach::add_paths`].
    pub(crate) fn add_image(&mut self, name: String, png: Arc<[u8]>) -> Result<(), &'static str> {
        let Some(limits) = self.support.limits() else {
            return Err(self.support.reason_off().unwrap_or(UNKNOWN));
        };
        if self.items.len() >= MAX_CHIPS {
            return Err(TOO_MANY_FILES);
        }
        let size = png.len() as u64;
        self.push(name, size, Source::Image(png), None, limits);
        Ok(())
    }

    /// Adds one chip, red at once when it cannot go (`refusal`, too many, too large, empty).
    fn push(
        &mut self,
        name: String,
        size: u64,
        source: Source,
        refusal: Option<Stage>,
        limits: AttachmentLimits,
    ) {
        let key = self.next_key;
        self.next_key += 1;
        let stage = match refusal {
            Some(stage) => stage,
            None if self.live_count() >= limits.max_per_message as usize => Stage::OverCount,
            None => start(&name, size, &source, limits),
        };
        self.items.push(Item {
            key,
            name,
            size,
            source,
            stage,
        });
    }

    /// Chips that count against the most files of a message: every one that is not waiting for room.
    fn live_count(&self) -> usize {
        self.items
            .iter()
            .filter(|item| !matches!(item.stage, Stage::OverCount))
            .count()
    }

    /// ✕ on a chip. An upload still going up is cancelled by the next [`Attach::drive`].
    pub(crate) fn remove(&mut self, key: u64) {
        let Some(at) = self.items.iter().position(|item| item.key == key) else {
            return;
        };
        let item = self.items.remove(at);
        if let Stage::Uploading(upload) = item.stage {
            self.orphans.push(Orphan {
                upload,
                cancelled: false,
                polls: 0,
            });
        }
        // Room again: the chips that waited for it go on, oldest first.
        let Some(limits) = self.support.limits() else {
            return;
        };
        let mut room = (limits.max_per_message as usize).saturating_sub(self.live_count());
        for item in &mut self.items {
            if room == 0 {
                break;
            }
            if matches!(item.stage, Stage::OverCount) {
                item.stage = start(&item.name, item.size, &item.source, limits);
                room -= 1;
            }
        }
    }

    /// Every chip goes (the composer was cleared, or the link was lost): uploads still going up are
    /// cancelled by the next [`Attach::drive`].
    #[cfg(test)]
    pub(crate) fn clear(&mut self) {
        for item in std::mem::take(&mut self.items) {
            if let Stage::Uploading(upload) = item.stage {
                self.orphans.push(Orphan {
                    upload,
                    cancelled: false,
                    polls: 0,
                });
            }
        }
    }

    /// Files that finished reading start uploading. Returns whether anything changed.
    pub(crate) fn poll(&mut self) -> bool {
        let limits = self.support.limits();
        let mut changed = false;
        for item in &mut self.items {
            if let (Stage::Waiting, Some(limits)) = (&item.stage, limits) {
                item.stage = start(&item.name, item.size, &item.source, limits);
                changed = true;
            }
            let Stage::Reading(read) = &mut item.stage else {
                continue;
            };
            let answer = match read.rx.try_recv() {
                Ok(answer) => answer,
                Err(TryRecvError::Empty) => continue,
                Err(TryRecvError::Disconnected) => Err(ReadError::Io(UNREADABLE)),
            };
            if let Some(handle) = read.handle.take() {
                let _ = handle.join();
            }
            changed = true;
            item.stage = match answer {
                Ok(bytes) => {
                    item.size = bytes.len() as u64;
                    match limits {
                        Some(limits) if !limits.allows(item.size) => Stage::TooLarge(Over::By {
                            size: item.size,
                            max: limits.max_bytes,
                        }),
                        _ => Stage::Uploading(Box::new(AttachmentUpload::new(
                            &item.name,
                            media_type(&item.name),
                            bytes,
                        ))),
                    }
                }
                Err(ReadError::TooLarge(max)) => {
                    // Grew since `metadata`: the size it has now is not known, only that it is over.
                    Stage::TooLarge(Over::Past { max })
                }
                Err(ReadError::Io(why)) => Stage::Failed(why),
            };
        }
        changed
    }

    /// Sends what can be sent of every upload, once a poll: the chips that went up, failed or were
    /// cancelled change their stage. Never blocks. Returns whether anything changed.
    pub(crate) fn drive<T: Transport>(&mut self, client: &mut Client<T>) -> bool {
        let mut changed = false;
        for item in &mut self.items {
            let Stage::Uploading(upload) = &mut item.stage else {
                continue;
            };
            // `Err` is a client that is not connected: the upload fails with `link_lost` and its
            // status says so, the same as on an `Ok`.
            let status = upload.drive(client).unwrap_or_else(|_| upload.status());
            let next = match status {
                UploadStatus::InProgress { .. } => None,
                UploadStatus::Done(summary) => Some(Stage::Done(summary)),
                // The link was cut: the bytes are still here, the file goes up again once it is back.
                UploadStatus::Failed(failure) if failure.code == emza_client::UPLOAD_LINK_LOST => {
                    Some(Stage::Waiting)
                }
                UploadStatus::Failed(failure) => Some(Stage::Failed(why_failed(&failure))),
                UploadStatus::Cancelled => Some(Stage::Failed("attach.chip.cancelled")),
            };
            if let Some(next) = next {
                if let Stage::Done(summary) = &next {
                    item.name.clone_from(&summary.name);
                    item.size = summary.size;
                }
                item.stage = next;
                changed = true;
            }
        }
        // An upload that is going up changes with every ack: the chip's percent is read from it when
        // the view is built, so the poll says something changed for as long as one goes.
        changed |= self
            .items
            .iter()
            .any(|item| matches!(item.stage, Stage::Uploading(_)));
        for orphan in &mut self.orphans {
            orphan.polls += 1;
            if orphan.cancelled {
                // A failed upload lets its open session go on its first drive.
                let _ = orphan.upload.drive(client);
            } else {
                orphan.upload.cancel(client);
                orphan.cancelled = true;
            }
        }
        self.orphans.retain(|orphan| orphan.polls < ORPHAN_POLLS);
        changed
    }

    /// Offers one reply of the daemon to every upload of the list: `true` when one of them took it.
    pub(crate) fn accept(&mut self, reply: &Reply) -> bool {
        let mut taken = false;
        for item in &mut self.items {
            if let Stage::Uploading(upload) = &mut item.stage {
                taken |= upload.accept(reply);
            }
        }
        for orphan in &mut self.orphans {
            taken |= orphan.upload.accept(reply);
        }
        taken
    }

    /// Something is going on that needs the poll to keep coming: a file is being read, an upload is
    /// going up, or a removed one is still being cancelled.
    pub(crate) fn busy(&self) -> bool {
        !self.orphans.is_empty()
            || self.items.iter().any(|item| {
                matches!(
                    item.stage,
                    Stage::Reading(_) | Stage::Uploading(_) | Stage::Waiting
                )
            })
    }

    /// A file is being read or going up right now: the poll should come every frame (the client
    /// sends one window of chunks per poll, so the poll's rate is the upload's speed).
    pub(crate) fn flowing(&self) -> bool {
        self.items
            .iter()
            .any(|item| matches!(item.stage, Stage::Reading(_) | Stage::Uploading(_)))
    }

    /// Whether the files let the message go: every chip is stored. No chip at all is fine; any chip
    /// needs the daemon to have said it takes them (no id is ever sent to one that did not).
    pub(crate) fn send_ready(&self) -> bool {
        self.items.is_empty()
            || (self.support.limits().is_some()
                && self
                    .items
                    .iter()
                    .all(|item| matches!(item.stage, Stage::Done(_))))
    }

    /// Why Gửi waits because of the files (a catalog key), or `None` when they do not hold it.
    pub(crate) fn reason_waiting(&self) -> Option<&'static str> {
        if self.send_ready() {
            return None;
        }
        if self.items.iter().any(|item| {
            matches!(
                item.stage,
                Stage::TooLarge(_) | Stage::OverCount | Stage::Failed(_)
            )
        }) {
            return Some(FIX_CHIPS);
        }
        if self.support.limits().is_none() {
            return Some(self.support.reason_off().unwrap_or(UNKNOWN));
        }
        Some(WAIT_UPLOAD)
    }

    /// The ids of the stored files, in chip order (what `start_run_with` takes).
    #[cfg(test)]
    pub(crate) fn ids(&self) -> Vec<String> {
        self.items
            .iter()
            .filter_map(|item| match &item.stage {
                Stage::Done(summary) => Some(summary.attachment_id.clone()),
                _ => None,
            })
            .collect()
    }

    /// The files go with the message that is being sent: the chips leave the composer, whose
    /// message now owns them. Only stored files are taken.
    pub(crate) fn take_for_send(&mut self) -> Vec<SentFile> {
        let mut sent = Vec::new();
        self.items.retain_mut(|item| match &item.stage {
            Stage::Done(summary) => {
                sent.push(SentFile {
                    name: item.name.clone(),
                    size: item.size,
                    id: Some(summary.attachment_id.clone()),
                    source: Some(item.source.clone()),
                });
                false
            }
            _ => true,
        });
        sent
    }

    /// Files come back to the composer. `stored`: the daemon still has them under their ids (a start
    /// it refused, no run exists), so they stand as stored; else (`!stored`, a retry, an id that
    /// expired) each goes up again from its source. A file with no source is left out.
    pub(crate) fn restore(&mut self, files: Vec<SentFile>, stored: bool) {
        let limits = self.support.limits();
        for file in files {
            let Some(source) = file.source else {
                continue;
            };
            let key = self.next_key;
            self.next_key += 1;
            let stage = match file.id {
                Some(id) if stored => Stage::Done(AttachmentSummary {
                    attachment_id: id,
                    name: file.name.clone(),
                    size: file.size,
                    ..Default::default()
                }),
                _ => limits.map_or(Stage::Waiting, |limits| {
                    start(&file.name, file.size, &source, limits)
                }),
            };
            self.items.push(Item {
                key,
                name: file.name,
                size: file.size,
                source,
                stage,
            });
        }
    }

    /// The cards, with the key each ✕ and each element goes by. `provider`: what the provider said
    /// (`capabilities.attachments`): `Some(false)` makes a stored file a red card; `None` is unknown and
    /// leaves it as it is (the composer says once, under the cards, that it may not be read: [`Attach::provider_may_not_read`]).
    pub(crate) fn chips(&self, provider: Option<bool>) -> Vec<(u64, AttachmentChip)> {
        self.items
            .iter()
            .map(|item| (item.key, item.chip(provider)))
            .collect()
    }
}

impl Attach {
    /// Whether the composer owes the line "Provider có thể không đọc được tệp đính kèm" (Lô 18.1): once,
    /// under the cards, and only while a file is stored and the provider never said whether it reads
    /// attachments (`capabilities.attachments` absent). A provider that said no turns the cards red
    /// instead; one that said yes needs no line.
    pub(crate) fn provider_may_not_read(&self, provider: Option<bool>) -> bool {
        provider.is_none()
            && self
                .items
                .iter()
                .any(|item| matches!(item.stage, Stage::Done(_)))
    }
}

impl Item {
    fn chip(&self, provider: Option<bool>) -> AttachmentChip {
        let state = match &self.stage {
            Stage::Reading(_) | Stage::Waiting => AttachmentState::Uploading { percent: 0 },
            Stage::Uploading(upload) => AttachmentState::Uploading {
                percent: match upload.status() {
                    UploadStatus::InProgress { confirmed, total } if total > 0 => {
                        u8::try_from((confirmed.saturating_mul(100) / total).min(99)).unwrap_or(99)
                    }
                    _ => 0,
                },
            },
            // A provider that said no: the daemon would refuse the message, so the chip is red.
            Stage::Done(_) if provider == Some(false) => AttachmentState::Error {
                reason: t(PROVIDER_NO).to_owned(),
            },
            Stage::Done(_) => AttachmentState::Ready,
            Stage::TooLarge(over) => AttachmentState::TooLarge {
                detail: over.text(),
            },
            Stage::OverCount => AttachmentState::TooLarge {
                detail: t("attach.chip.over_count").to_owned(),
            },
            Stage::Failed(why) => AttachmentState::Error {
                reason: t(why).to_owned(),
            },
        };
        AttachmentChip {
            name: self.name.clone(),
            size: if self.size == 0 {
                String::new()
            } else {
                size_text(self.size)
            },
            state,
        }
    }
}

/// The first stage of a file that may go: red when it is too large or empty, a reader for a path,
/// an upload at once for an image that is already in memory.
fn start(name: &str, size: u64, source: &Source, limits: AttachmentLimits) -> Stage {
    if size == 0 && matches!(source, Source::Image(_)) {
        return Stage::Failed("attach.chip.empty_image");
    }
    if let Source::Path(_) = source
        && size == 0
    {
        // `metadata` said empty: nothing to read (the daemon refuses an empty attachment).
        return Stage::Failed(EMPTY_FILE);
    }
    if !limits.allows(size) {
        return Stage::TooLarge(Over::By {
            size,
            max: limits.max_bytes,
        });
    }
    match source {
        Source::Path(path) => read(path.clone(), limits.max_bytes),
        Source::Image(png) => Stage::Uploading(Box::new(AttachmentUpload::new(
            name,
            Some("image/png"),
            png.to_vec(),
        ))),
    }
}

/// Starts the worker thread that reads `path`; the chip is red at once when no thread can start.
fn read(path: PathBuf, max: u64) -> Stage {
    let (tx, rx) = mpsc::sync_channel(1);
    let handle = std::thread::Builder::new()
        .name("emza-attach-read".to_owned())
        .spawn(move || {
            let _ = tx.send(read_file(&path, max));
        });
    match handle {
        Ok(handle) => Stage::Reading(Read {
            rx,
            handle: Some(handle),
        }),
        Err(_) => Stage::Failed(UNREADABLE),
    }
}

/// The whole file, or why not. Never reads more than `max` + 1 bytes: a file that grew past the
/// limit since `metadata` is refused without being read to the end.
fn read_file(path: &Path, max: u64) -> Result<Vec<u8>, ReadError> {
    let file = std::fs::File::open(path).map_err(|error| ReadError::Io(io_reason(&error)))?;
    let mut bytes = Vec::new();
    file.take(max.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| ReadError::Io(io_reason(&error)))?;
    if bytes.len() as u64 > max {
        return Err(ReadError::TooLarge(max));
    }
    Ok(bytes)
}

/// Why a file could not be read: a catalog key.
fn io_reason(error: &std::io::Error) -> &'static str {
    match error.kind() {
        std::io::ErrorKind::NotFound => "attach.chip.not_found",
        std::io::ErrorKind::PermissionDenied => "attach.chip.no_permission",
        _ => UNREADABLE,
    }
}

fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(
        || t("attach.file.fallback_name").to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// The reason the daemon's refusal or the link's loss gives, as the catalog key of the words the
/// chip says.
fn why_failed(failure: &UploadFailure) -> &'static str {
    match failure.code.as_str() {
        emza_client::UPLOAD_LINK_LOST => "attach.chip.link_lost",
        emza_protocol::error_code::UNSUPPORTED => UNSUPPORTED,
        _ => match failure.message.as_str() {
            emza_protocol::ATTACHMENT_TOO_LARGE => "attach.chip.too_large_for_runtime",
            "attachment is empty" => EMPTY_FILE,
            "invalid attachment name" => "attach.chip.bad_name",
            "too many uploads" => "attach.chip.too_many_uploads",
            "attachment checksum mismatch" => "attach.chip.checksum",
            _ => "attach.chip.upload_failed",
        },
    }
}

/// "25 MB, quá 20 MB": the second line of a card too large. The size rounds up so a file of one byte
/// over still reads as over.
fn too_large(size: u64, max: u64) -> String {
    t_args(
        "attach.chip.too_large",
        &[("size", &size_text_up(size)), ("max", &size_text(max))],
    )
}

const KIB: u64 = 1024;
const MIB: u64 = 1024 * KIB;

/// "340 KB", "1,2 MB", "20 MB": binary units, as the limit is set in them, one decimal at most.
pub(crate) fn size_text(bytes: u64) -> String {
    unit_text(bytes, false)
}

/// [`size_text`] rounding up, for the size that is over a limit.
fn size_text_up(bytes: u64) -> String {
    // A file over the limit must not read as equal to it ("20 MB > 20 MB"): round up.
    unit_text(bytes, true)
}

fn unit_text(bytes: u64, up: bool) -> String {
    if bytes < KIB {
        return format!("{bytes} B");
    }
    if bytes < MIB {
        let kb = if up {
            bytes.div_ceil(KIB)
        } else {
            (bytes + KIB / 2) / KIB
        };
        return format!("{kb} KB");
    }
    let tenths = if up {
        (bytes * 10).div_ceil(MIB)
    } else {
        (bytes * 10 + MIB / 2) / MIB
    };
    if tenths % 10 == 0 {
        format!("{} MB", tenths / 10)
    } else {
        format!("{},{} MB", tenths / 10, tenths % 10)
    }
}

/// The media type of a file by its name's extension: a hint for the provider, never trusted by the
/// daemon (it keeps it only when it is well formed). `None` when the extension says nothing.
fn media_type(name: &str) -> Option<&'static str> {
    let (_, ext) = name.rsplit_once('.')?;
    Some(match ext.to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "log" => "text/plain",
        "md" | "markdown" => "text/markdown",
        "csv" => "text/csv",
        "json" => "application/json",
        "html" | "htm" => "text/html",
        "xml" => "application/xml",
        "zip" => "application/zip",
        _ => return None,
    })
}

/// Evidence snaps (`EMZA_DEV_ATTACH`, debug builds): a composer with one chip of every kind, and the
/// files a sent message carries. Nothing here is a daemon's answer; no poll runs in a snap, so the
/// chips stay as they are made.
#[cfg(debug_assertions)]
impl Attach {
    /// `dropping`: a drag with files is over the composer.
    pub(crate) fn demo(dropping: bool) -> Self {
        let limits = AttachmentLimits::default();
        let mut list = Self {
            support: Support::Limits(limits),
            dropping,
            ..Self::default()
        };
        let stored = |id: &str, name: &str, size: u64| {
            Stage::Done(AttachmentSummary {
                attachment_id: id.to_owned(),
                name: name.to_owned(),
                size,
                ..Default::default()
            })
        };
        let rows = [
            (
                "Báo cáo quý 3.pdf",
                1_258_291,
                stored("a-1", "Báo cáo quý 3.pdf", 1_258_291),
            ),
            (
                "ảnh-chụp-màn-hình.png",
                348_160,
                stored("a-2", "ảnh-chụp-màn-hình.png", 348_160),
            ),
            (
                "doanh-thu-thang-12.xlsx",
                4_404_019,
                read(PathBuf::from("/nonexistent"), limits.max_bytes),
            ),
            (
                "video-hop-nhom.mov",
                26_214_400,
                Stage::TooLarge(Over::By {
                    size: 26_214_400,
                    max: limits.max_bytes,
                }),
            ),
            ("ghi-chu.txt", 0, Stage::Failed("Không tìm thấy tệp")),
        ];
        for (name, size, stage) in rows {
            let key = list.next_key;
            list.next_key += 1;
            list.items.push(Item {
                key,
                name: name.to_owned(),
                size,
                source: Source::Path(PathBuf::from(name)),
                stage,
            });
        }
        list
    }

    /// The files of a sent message in the snaps.
    pub(crate) fn demo_sent() -> Vec<SentFile> {
        [
            ("Báo cáo quý 3.pdf", 1_258_291),
            ("ảnh-chụp-màn-hình.png", 348_160),
        ]
        .into_iter()
        .map(|(name, size)| SentFile {
            name: name.to_owned(),
            size,
            id: None,
            source: None,
        })
        .collect()
    }
}

pub(crate) mod ui;

#[cfg(test)]
pub(crate) mod tests;
