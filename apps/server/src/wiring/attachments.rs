//! The daemon's side of attachments (contract 12, ADR-0025): the limits, how names are cleaned,
//! the open uploads and the stored files, and what happens to a run that carries files.
//!
//! The files live in `<database file>.attachments/` (one root per database, so two databases in
//! one directory never touch each other's files), `0700`. A client never gives the daemon a path:
//! it sends bytes, and the only path pieces are ids and hashes the daemon made itself.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use emza_domain::ids::{AttachmentId, UploadId};
use emza_protocol::{
    ATTACHMENT_CHECKSUM_MISMATCH, ATTACHMENT_CHUNK_MAX_BYTES, ATTACHMENT_DEFAULT_MAX_BYTES,
    ATTACHMENT_DEFAULT_MAX_PER_MESSAGE, ATTACHMENT_EMPTY, ATTACHMENT_MAX_PER_MESSAGE_CEILING,
    ATTACHMENT_MEDIA_TYPE_MAX_BYTES, ATTACHMENT_NAME_MAX_BYTES, ATTACHMENT_TOO_LARGE,
    ATTACHMENTS_UNSUPPORTED, AttachmentLimits, AttachmentSummary, INVALID_ATTACHMENT,
    INVALID_ATTACHMENT_NAME, INVALID_UPLOAD, INVALID_UPLOAD_DATA, INVALID_UPLOAD_OFFSET,
    TOO_MANY_ATTACHMENTS, TOO_MANY_UPLOADS, UPLOAD_EXCEEDS_SIZE, UPLOAD_INCOMPLETE, UploadTicket,
};
use emza_storage::BlobStore;
use emza_transport::RunStarted;
use unicode_normalization::UnicodeNormalization;

use super::*;

/// How many uploads may be open at once.
const MAX_OPEN_UPLOADS: usize = 16;
/// An open upload nothing was appended to for this long is dropped (its client went away).
const IDLE_UPLOAD: Duration = Duration::from_secs(10 * 60);
/// The expired files are looked for at most this often (and at start-up).
const SWEEP_EVERY: Duration = Duration::from_secs(60);
/// The largest `EMZA_ATTACH_MAX_BYTES`: 1 GiB.
const MAX_BYTES_CEILING: u64 = 1 << 30;
const TTL_FLOOR_SECONDS: u64 = 60;
const TTL_CEILING_SECONDS: u64 = 30 * 24 * 60 * 60;

/// What the daemon takes as attachments, from the environment (`EMZA_ATTACH_MAX_BYTES`,
/// `EMZA_ATTACH_MAX_FILES`, `EMZA_ATTACH_TTL_SECONDS`); anything else is the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttachmentConfig {
    /// Largest file, in bytes.
    pub max_bytes: u64,
    /// Most files on one message.
    pub max_per_message: u32,
    /// How long a stored file that is on no message is kept.
    pub ttl: Duration,
}

impl Default for AttachmentConfig {
    fn default() -> Self {
        Self {
            max_bytes: ATTACHMENT_DEFAULT_MAX_BYTES,
            max_per_message: ATTACHMENT_DEFAULT_MAX_PER_MESSAGE,
            ttl: Duration::from_secs(24 * 60 * 60),
        }
    }
}

impl AttachmentConfig {
    /// Read at process start-up. A value that is not a number in range is a start-up failure (exit
    /// 78, said in one sentence), never a silent default: a limit nobody meant is worse than none.
    pub fn from_env() -> Result<Self, ErrorBody> {
        Self::from_lookup(|name| std::env::var_os(name))
    }

    fn from_lookup(get: impl Fn(&str) -> Option<OsString>) -> Result<Self, ErrorBody> {
        let number = |name: &str, min: u64, max: u64| -> Result<Option<u64>, ErrorBody> {
            let Some(raw) = get(name) else {
                return Ok(None);
            };
            raw.to_str()
                .and_then(|text| text.parse::<u64>().ok())
                .filter(|value| (min..=max).contains(value))
                .map(Some)
                .ok_or_else(|| {
                    failure(
                        "invalid_request",
                        &format!("{name} must be a whole number from {min} to {max}"),
                        false,
                    )
                })
        };
        let defaults = Self::default();
        Ok(Self {
            max_bytes: number("EMZA_ATTACH_MAX_BYTES", 1, MAX_BYTES_CEILING)?
                .unwrap_or(defaults.max_bytes),
            max_per_message: number(
                "EMZA_ATTACH_MAX_FILES",
                1,
                u64::from(ATTACHMENT_MAX_PER_MESSAGE_CEILING),
            )?
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or(defaults.max_per_message),
            ttl: number(
                "EMZA_ATTACH_TTL_SECONDS",
                TTL_FLOOR_SECONDS,
                TTL_CEILING_SECONDS,
            )?
            .map_or(defaults.ttl, Duration::from_secs),
        })
    }

    pub fn limits(&self) -> AttachmentLimits {
        AttachmentLimits {
            max_bytes: self.max_bytes,
            max_per_message: self.max_per_message,
            chunk_bytes: ATTACHMENT_CHUNK_MAX_BYTES as u32,
        }
    }

    fn max_age_ms(&self) -> i64 {
        i64::try_from(self.ttl.as_millis()).unwrap_or(i64::MAX)
    }
}

/// Where the files of the database at `db` live.
pub(super) fn root_of(db: &Path) -> PathBuf {
    let mut root = db.as_os_str().to_owned();
    root.push(".attachments");
    PathBuf::from(root)
}

/// The open uploads, the stored files, and the limits: everything the daemon keeps for
/// attachments besides the rows.
#[derive(Debug)]
pub(super) struct Attachments {
    pub(super) config: AttachmentConfig,
    pub(super) blobs: BlobStore,
    last_sweep: Instant,
}

impl Attachments {
    pub(super) fn open(root: &Path, config: AttachmentConfig) -> Result<Self, ErrorBody> {
        let blobs = BlobStore::open(root, MAX_OPEN_UPLOADS).map_err(wire_error)?;
        Ok(Self {
            config,
            blobs,
            last_sweep: Instant::now(),
        })
    }
}

/// A name and nothing else, or `None` when nothing is left: NFC; only what follows the last `/` or
/// `\`; no control or invisible formatting characters (a right-to-left override is how a name that
/// ends in `.exe` is made to read `.txt`); trimmed; not made of dots only; at most
/// [`ATTACHMENT_NAME_MAX_BYTES`], cut at a character boundary.
pub(super) fn clean_name(name: &str) -> Option<String> {
    let name: String = name.nfc().collect();
    let last = name.rsplit(['/', '\\']).next().unwrap_or("");
    let mut cleaned: String = last
        .chars()
        .filter(|c| !c.is_control() && !is_invisible_format(*c))
        .collect();
    cleaned = cleaned.trim().to_owned();
    while cleaned.len() > ATTACHMENT_NAME_MAX_BYTES {
        cleaned.pop();
    }
    let cleaned = cleaned.trim().to_owned();
    (!cleaned.is_empty() && !cleaned.chars().all(|c| c == '.')).then_some(cleaned)
}

/// Characters of the Unicode "format" class that change how text reads without showing: zero-width
/// marks, bidirectional controls and isolates, the byte order mark.
fn is_invisible_format(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
        | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{206f}' | '\u{feff}')
}

/// `type/subtype` in lower case when it is well formed (RFC 6838 restricted names, no
/// parameters) and short enough; anything else is dropped, not refused: it is a hint.
pub(super) fn clean_media_type(media_type: Option<&str>) -> Option<String> {
    let text = media_type?.trim();
    if text.is_empty() || text.len() > ATTACHMENT_MEDIA_TYPE_MAX_BYTES {
        return None;
    }
    let name_ok = |part: &str| {
        part.chars()
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric())
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "!#$&^_.+-".contains(c))
    };
    let (kind, subtype) = text.split_once('/')?;
    (name_ok(kind) && name_ok(subtype)).then(|| text.to_ascii_lowercase())
}

fn refused(sentence: &str) -> ErrorBody {
    failure("invalid_request", sentence, false)
}

pub(super) fn attachment_dto(
    stored: emza_application::ports::StoredAttachment,
) -> AttachmentSummary {
    AttachmentSummary {
        attachment_id: stored.id.to_string(),
        name: stored.name,
        size: stored.size,
        media_type: stored.media_type,
        sha256: stored.sha256,
    }
}

impl Wiring {
    pub(super) fn attachment_limits(&self) -> AttachmentLimits {
        self.attachments.config.limits()
    }

    /// Looks after the files that are nobody's: drops uploads that went quiet, and (at most once a
    /// minute) the stored files nobody attached in time with the blobs only they used. Called on
    /// every attachment command and at start-up.
    pub(super) fn housekeeping(&mut self) {
        self.attachments.blobs.sweep_idle(IDLE_UPLOAD);
        if self.attachments.last_sweep.elapsed() < SWEEP_EVERY {
            return;
        }
        self.attachments.last_sweep = Instant::now();
        self.sweep_expired();
    }

    /// Drops the unattached files older than the limit, and the blobs no row points at any more.
    pub(super) fn sweep_expired(&mut self) {
        let max_age = self.attachments.config.max_age_ms();
        let Ok(expired) = self.repository_mut().expire_attachments(max_age) else {
            return;
        };
        for attachment in &expired {
            if let Ok(false) = self.repository().blob_in_use(&attachment.sha256) {
                self.attachments.blobs.remove(&attachment.sha256);
            }
        }
        if !expired.is_empty() {
            emza_telemetry::emit(
                "INFO",
                "unattached attachments expired",
                &[("files", expired.len().to_string())],
            );
        }
    }

    /// Opens an upload. The size comes first (before anything is written), then the name; no room
    /// for another open upload is the last thing refused.
    pub(super) fn attachment_begin(
        &mut self,
        name: &str,
        size: u64,
        media_type: Option<&str>,
    ) -> Result<UploadTicket, ErrorBody> {
        self.housekeeping();
        if size == 0 {
            return Err(refused(ATTACHMENT_EMPTY));
        }
        if size > self.attachments.config.max_bytes {
            return Err(refused(ATTACHMENT_TOO_LARGE));
        }
        let name = clean_name(name).ok_or_else(|| refused(INVALID_ATTACHMENT_NAME))?;
        let media_type = clean_media_type(media_type);
        let upload = UploadId::parse(&format!(
            "u-{}",
            random_id().map_err(|_| failure("internal", "could not allocate upload id", true))?
        ))
        .map_err(invalid_id)?;
        self.attachments
            .blobs
            .begin(&upload, &name, size, media_type.as_deref())
            .map_err(|error| match error.code {
                "E_TOO_MANY_UPLOADS" => refused(TOO_MANY_UPLOADS),
                _ => wire_error(error),
            })?;
        Ok(UploadTicket {
            upload_id: upload.to_string(),
            chunk_bytes: ATTACHMENT_CHUNK_MAX_BYTES as u32,
        })
    }

    /// The next bytes. In this order: is the upload open, is the chunk within the limit, is the
    /// offset exactly what was received, does the total stay within the declared size.
    pub(super) fn attachment_chunk(
        &mut self,
        upload_id: &str,
        offset: u64,
        data: &[u8],
    ) -> Result<u64, ErrorBody> {
        self.housekeeping();
        let upload = UploadId::parse(upload_id).map_err(|_| refused(INVALID_UPLOAD))?;
        if !self.attachments.blobs.is_open(&upload) {
            return Err(refused(INVALID_UPLOAD));
        }
        if data.len() > ATTACHMENT_CHUNK_MAX_BYTES {
            return Err(refused(INVALID_UPLOAD_DATA));
        }
        self.attachments
            .blobs
            .append(&upload, offset, data)
            .map_err(|error| match error.code {
                "E_INVALID_UPLOAD" => refused(INVALID_UPLOAD),
                "E_INVALID_OFFSET" => refused(INVALID_UPLOAD_OFFSET),
                "E_EXCEEDS_SIZE" => refused(UPLOAD_EXCEEDS_SIZE),
                _ => wire_error(error),
            })
    }

    /// Closes an upload and records the file. A hash that is not the file's drops the upload.
    pub(super) fn attachment_finish(
        &mut self,
        upload_id: &str,
        sha256: &str,
    ) -> Result<AttachmentSummary, ErrorBody> {
        self.housekeeping();
        let upload = UploadId::parse(upload_id).map_err(|_| refused(INVALID_UPLOAD))?;
        let finished =
            self.attachments
                .blobs
                .finish(&upload, sha256)
                .map_err(|error| match error.code {
                    "E_INVALID_UPLOAD" => refused(INVALID_UPLOAD),
                    "E_INCOMPLETE" => refused(UPLOAD_INCOMPLETE),
                    "E_CHECKSUM" => refused(ATTACHMENT_CHECKSUM_MISMATCH),
                    _ => wire_error(error),
                })?;
        let id = AttachmentId::parse(&format!(
            "a-{}",
            random_id().map_err(|_| failure(
                "internal",
                "could not allocate attachment id",
                true
            ))?
        ))
        .map_err(invalid_id)?;
        let stored = self
            .repository_mut()
            .create_attachment(
                &id,
                &finished.name,
                finished.size,
                finished.media_type.as_deref(),
                &finished.sha256,
            )
            .map_err(|error| {
                // No row will point at the blob: do not leave it (unless another row has it).
                if let Ok(false) = self.repository().blob_in_use(&finished.sha256) {
                    self.attachments.blobs.remove(&finished.sha256);
                }
                wire_error(error)
            })?;
        Ok(attachment_dto(stored))
    }

    /// Drops an open upload. One that is not there (or an id that is no id) is fine.
    pub(super) fn attachment_cancel(&mut self, upload_id: &str) -> Result<(), ErrorBody> {
        self.housekeeping();
        if let Ok(upload) = UploadId::parse(upload_id) {
            self.attachments.blobs.cancel(&upload);
        }
        Ok(())
    }

    /// `run.start` with attachments: more than the limit is refused first, an id that is no id
    /// like one that is no attachment; the files go onto the message with the run, or none does.
    pub(super) fn start_attached(
        &mut self,
        thread_id: &str,
        text: &str,
        attachment_ids: &[String],
    ) -> Result<RunStarted, ErrorBody> {
        self.admitting()?;
        let thread = ThreadId::parse(thread_id).map_err(invalid_id)?;
        if attachment_ids.len() > self.attachments.config.max_per_message as usize {
            return Err(refused(TOO_MANY_ATTACHMENTS));
        }
        let ids = attachment_ids
            .iter()
            .map(|id| AttachmentId::parse(id))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| refused(INVALID_ATTACHMENT))?;
        let run =
            new_run_id().map_err(|_| failure("internal", "could not allocate run id", true))?;
        let handle = run_handle(&thread, &run);
        let max_age = self.attachments.config.max_age_ms();
        let placement = self.run_placement(&thread)?;
        let attached = self
            .pool
            .start(
                &placement.key,
                placement.account.as_ref(),
                thread,
                run,
                text.to_owned(),
                &ids,
                max_age,
                placement.snapshot.as_ref(),
                placement.options,
            )
            .map_err(|error| match error.code {
                "E_INVALID_ATTACHMENT" => refused(INVALID_ATTACHMENT),
                "attachments_unsupported" => refused(ATTACHMENTS_UNSUPPORTED),
                _ => wire_error(error),
            })?;
        Ok(RunStarted {
            run_id: handle,
            attachments: attached.into_iter().map(attachment_dto).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| OsString::from(v))
        }
    }

    #[test]
    fn the_defaults_are_the_documented_ones() {
        let config = AttachmentConfig::from_lookup(env(&[])).expect("defaults");
        assert_eq!(config, AttachmentConfig::default());
        assert_eq!(config.max_bytes, 20 * 1024 * 1024);
        assert_eq!(config.max_per_message, 10);
        assert_eq!(config.ttl, Duration::from_secs(86_400));
        assert_eq!(config.limits(), AttachmentLimits::default());
    }

    #[test]
    fn the_environment_sets_the_limits_and_a_bad_value_is_one_sentence_not_a_default() {
        let config = AttachmentConfig::from_lookup(env(&[
            ("EMZA_ATTACH_MAX_BYTES", "1048576"),
            ("EMZA_ATTACH_MAX_FILES", "3"),
            ("EMZA_ATTACH_TTL_SECONDS", "120"),
        ]))
        .expect("set");
        assert_eq!(
            (config.max_bytes, config.max_per_message, config.ttl),
            (1_048_576, 3, Duration::from_secs(120))
        );
        assert_eq!(config.limits().max_bytes, 1_048_576);
        for (name, bad) in [
            ("EMZA_ATTACH_MAX_BYTES", "0"),
            ("EMZA_ATTACH_MAX_BYTES", "1073741825"),
            ("EMZA_ATTACH_MAX_BYTES", "20MB"),
            ("EMZA_ATTACH_MAX_BYTES", "-1"),
            ("EMZA_ATTACH_MAX_BYTES", ""),
            ("EMZA_ATTACH_MAX_FILES", "0"),
            ("EMZA_ATTACH_MAX_FILES", "17"),
            ("EMZA_ATTACH_MAX_FILES", "100"),
            ("EMZA_ATTACH_TTL_SECONDS", "59"),
            ("EMZA_ATTACH_TTL_SECONDS", "2592001"),
        ] {
            let failure = AttachmentConfig::from_lookup(env(&[(name, bad)])).expect_err(bad);
            assert_eq!(failure.code, "invalid_request");
            assert!(failure.message.starts_with(name), "{}", failure.message);
            assert!(
                failure.message.contains("whole number from"),
                "{}",
                failure.message
            );
        }
        assert!(
            AttachmentConfig::from_lookup(env(&[("EMZA_ATTACH_MAX_BYTES", "1073741824")])).is_ok()
        );
    }

    #[test]
    fn a_name_is_only_a_name() {
        for (given, want) in [
            ("báo cáo.pdf", Some("báo cáo.pdf")),
            ("../../etc/passwd", Some("passwd")),
            ("C:\\Users\\demo\\bí mật.docx", Some("bí mật.docx")),
            ("a/b/c.txt", Some("c.txt")),
            ("  khoảng trắng.txt  ", Some("khoảng trắng.txt")),
            (".gitignore", Some(".gitignore")),
            ("tab\there\u{7}.txt", Some("tabhere.txt")),
            ("line\nbreak.txt", Some("linebreak.txt")),
            // NFD in, NFC out.
            ("Vie\u{323}\u{302}t.txt", Some("Vi\u{1ec7}t.txt")),
            // A right-to-left override cannot make `exe` read `txt`.
            ("invoice\u{202e}txt.exe", Some("invoicetxt.exe")),
            ("zero\u{200b}width\u{feff}.txt", Some("zerowidth.txt")),
            ("", None),
            ("   ", None),
            (".", None),
            ("..", None),
            ("...", None),
            ("dir/", None),
            ("dir\\", None),
            ("\u{0}\u{7}", None),
            ("\u{202e}\u{200b}", None),
        ] {
            assert_eq!(clean_name(given).as_deref(), want, "{given:?}");
        }
    }

    #[test]
    fn a_long_name_is_cut_at_the_limit_on_a_character_boundary() {
        let long = "ệ".repeat(200); // 3 bytes each: 600 bytes
        let cleaned = clean_name(&format!("{long}.txt")).expect("name");
        assert!(
            cleaned.len() <= ATTACHMENT_NAME_MAX_BYTES,
            "{}",
            cleaned.len()
        );
        assert!(
            cleaned.len() > ATTACHMENT_NAME_MAX_BYTES - 3,
            "cut as little as needed"
        );
        assert!(cleaned.chars().all(|c| c == 'ệ'), "whole characters only");
        let exact = "x".repeat(ATTACHMENT_NAME_MAX_BYTES);
        assert_eq!(clean_name(&exact).as_deref(), Some(exact.as_str()));
    }

    #[test]
    fn a_media_type_is_kept_when_well_formed_and_dropped_otherwise() {
        assert_eq!(
            clean_media_type(Some("application/pdf")).as_deref(),
            Some("application/pdf")
        );
        assert_eq!(
            clean_media_type(Some(" IMAGE/PNG ")).as_deref(),
            Some("image/png")
        );
        assert_eq!(
            clean_media_type(Some("application/vnd.api+json")).as_deref(),
            Some("application/vnd.api+json")
        );
        let long = format!("text/{}", "a".repeat(200));
        for bad in [
            None,
            Some(""),
            Some("pdf"),
            Some("/pdf"),
            Some("application/"),
            Some("text/plain; charset=utf-8"),
            Some("te xt/plain"),
            Some("text/pl\u{0}ain"),
            Some("tëxt/plain"),
            Some(long.as_str()),
        ] {
            assert_eq!(clean_media_type(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn the_files_of_a_database_live_beside_it_under_its_own_name() {
        assert_eq!(
            root_of(Path::new("/home/me/.emza/emza.sqlite")),
            PathBuf::from("/home/me/.emza/emza.sqlite.attachments")
        );
        assert_ne!(
            root_of(Path::new("/tmp/d/a.sqlite")),
            root_of(Path::new("/tmp/d/b.sqlite")),
            "two databases in one directory never share files"
        );
    }
}
