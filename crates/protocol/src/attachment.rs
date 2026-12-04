//! Attachments (contract 12, ADR-0025): files that travel with a user message.
//!
//! The bytes always go over the wire, in chunks, never as a path: a pasted image has no path, a
//! remote node cannot see the desktop's files, and the daemon has no business reading arbitrary
//! folders of the user. One upload is one open session on the daemon:
//!
//! ```text
//! attachment.limits                         -> attachment_limits {max_bytes, max_per_message, chunk_bytes}
//! attachment.begin {name, size, media_type?} -> upload {upload_id, chunk_bytes}
//! attachment.chunk {upload_id, offset, data} -> received            (data is base64, offset is exact)
//! attachment.finish {upload_id, sha256}      -> attachment {attachment_id, name, size, media_type?, sha256}
//! attachment.cancel {upload_id}              -> (empty ack)
//! run.start {..., attachment_ids}            -> run_id + attachments (the echo)
//! thread.history                             -> runs[].attachments
//! ```
//!
//! Every frame, JSON around the base64 included, stays under [`crate::MAX_FRAME_BYTES`]:
//! [`ATTACHMENT_CHUNK_MAX_BYTES`] raw bytes is 43 692 base64 characters, which leaves more than 20
//! KiB for the rest of the frame.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Largest number of raw bytes one `attachment.chunk` may carry. The daemon refuses a larger one
/// and tells the client its own limit in [`UploadTicket::chunk_bytes`]; a client never needs more
/// than that, and the largest frame it can make is 43 692 characters of base64 plus its JSON.
pub const ATTACHMENT_CHUNK_MAX_BYTES: usize = 32 * 1024;

/// Default largest file, in bytes (20 MiB). The daemon's own limit is
/// [`AttachmentLimits::max_bytes`]; configuring it changes nothing in the protocol.
pub const ATTACHMENT_DEFAULT_MAX_BYTES: u64 = 20 * 1024 * 1024;

/// Default largest number of attachments on one message.
pub const ATTACHMENT_DEFAULT_MAX_PER_MESSAGE: u32 = 10;

/// The most attachments a daemon may be configured to take on one message. It is a limit of the
/// frame, not of taste: one attachment is at most about 812 bytes of JSON (a 255-byte name made
/// of quotes escapes to 510), and the same list rides in three frames of at most 64 KiB: the ack
/// of `run.start`, a `thread.history` page that holds this message (48 KiB of text and the list),
/// and the line the provider is started with (the same 48 KiB and the list). With this many
/// attachments the worst case of each still fits (`attachments_wire` tests build them); with 24
/// it would not.
pub const ATTACHMENT_MAX_PER_MESSAGE_CEILING: u32 = 16;

/// Largest stored name, in bytes after the daemon cleaned it (NFC, no control characters, no
/// path). The daemon cuts a longer one at a character boundary.
pub const ATTACHMENT_NAME_MAX_BYTES: usize = 255;

/// Largest accepted `media_type`, in bytes. A longer or malformed one is dropped, not refused: the
/// type is a hint the file does not depend on.
pub const ATTACHMENT_MEDIA_TYPE_MAX_BYTES: usize = 127;

/// Length of a SHA-256 in lowercase hex.
pub const SHA256_HEX_LEN: usize = 64;

/// `attachment.begin` with a declared size over the limit.
pub const ATTACHMENT_TOO_LARGE: &str = "attachment too large";
/// `attachment.begin` with a declared size of zero (an empty file is not an attachment).
pub const ATTACHMENT_EMPTY: &str = "attachment is empty";
/// `attachment.begin` whose name is nothing once the daemon has cleaned it.
pub const INVALID_ATTACHMENT_NAME: &str = "invalid attachment name";
/// `attachment.begin` while the daemon already holds as many open uploads as it allows.
pub const TOO_MANY_UPLOADS: &str = "too many uploads";
/// `attachment.chunk`, `attachment.finish`: an upload id that is not an open upload (never was,
/// finished, cancelled, expired, or lost with a restart). The caller learns nothing more.
pub const INVALID_UPLOAD: &str = "invalid upload";
/// `attachment.chunk` whose `offset` is not exactly the number of bytes received so far.
pub const INVALID_UPLOAD_OFFSET: &str = "invalid upload offset";
/// `attachment.chunk` whose data is not base64, is empty, or is longer than the chunk limit.
pub const INVALID_UPLOAD_DATA: &str = "invalid upload data";
/// `attachment.chunk` that would go past the size the upload declared.
pub const UPLOAD_EXCEEDS_SIZE: &str = "upload exceeds its declared size";
/// `attachment.finish` before the declared size has arrived.
pub const UPLOAD_INCOMPLETE: &str = "upload is incomplete";
/// `attachment.finish` whose `sha256` is not the hash of what was received (or is not a hash).
pub const ATTACHMENT_CHECKSUM_MISMATCH: &str = "attachment checksum mismatch";
/// `run.start` with an attachment id that cannot be attached: unknown, already on a message,
/// expired. One sentence for all of them.
pub const INVALID_ATTACHMENT: &str = "invalid attachment";
/// `run.start` with more attachments than the daemon allows on one message.
pub const TOO_MANY_ATTACHMENTS: &str = "too many attachments";
/// `run.start` with attachments to a provider that declared it cannot take them.
pub const ATTACHMENTS_UNSUPPORTED: &str = "the provider cannot take attachments";

/// What the daemon takes (`attachment.limits`). Build it with `..Default::default()`: fields are
/// only ever added, as optional ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentLimits {
    /// Largest file, in bytes.
    pub max_bytes: u64,
    /// Largest number of attachments on one message.
    pub max_per_message: u32,
    /// Largest number of raw bytes of one chunk.
    pub chunk_bytes: u32,
}

impl Default for AttachmentLimits {
    fn default() -> Self {
        Self {
            max_bytes: ATTACHMENT_DEFAULT_MAX_BYTES,
            max_per_message: ATTACHMENT_DEFAULT_MAX_PER_MESSAGE,
            chunk_bytes: ATTACHMENT_CHUNK_MAX_BYTES as u32,
        }
    }
}

impl AttachmentLimits {
    /// Whether a file of `size` bytes can be attached at all (not empty, not over the limit).
    pub fn allows(&self, size: u64) -> bool {
        size > 0 && size <= self.max_bytes
    }
}

/// The open upload `attachment.begin` made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadTicket {
    /// Names the upload in every later frame.
    pub upload_id: String,
    /// Largest number of raw bytes one `attachment.chunk` of this upload may carry.
    pub chunk_bytes: u32,
}

/// One stored attachment (`attachment.finish`, the echo of `run.start`, `thread.history`).
///
/// Build it with `..Default::default()`: fields are only ever added, as optional ones.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentSummary {
    pub attachment_id: String,
    /// Only a name: NFC, no control characters, no path, at most [`ATTACHMENT_NAME_MAX_BYTES`].
    pub name: String,
    /// Bytes stored.
    pub size: u64,
    /// What the client said it is, when it said and it was well formed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// SHA-256 of the bytes, lowercase hex ([`SHA256_HEX_LEN`] characters).
    pub sha256: String,
}

/// The base64 form of one chunk (standard alphabet, padded, no line breaks).
pub fn encode_chunk(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

/// The bytes of one chunk, or `None` for anything that is not canonical standard base64 (another
/// alphabet, missing padding, white space, stray characters). Does not look at the length of the
/// result: the caller checks it against its limit.
pub fn decode_chunk(data: &str) -> Option<Vec<u8>> {
    STANDARD.decode(data).ok()
}

/// SHA-256 of `bytes` as lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256Hasher::new();
    hasher.update(bytes);
    hasher.finish_hex()
}

/// Whether `text` is a SHA-256 in lowercase hex: [`SHA256_HEX_LEN`] characters of `0-9a-f`.
pub fn is_sha256_hex(text: &str) -> bool {
    text.len() == SHA256_HEX_LEN && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Streaming SHA-256, so a file of 20 MiB is hashed chunk by chunk and never held twice.
#[derive(Debug, Default, Clone)]
pub struct Sha256Hasher(Sha256);

impl Sha256Hasher {
    pub fn new() -> Self {
        Self(Sha256::new())
    }

    pub fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    /// The hash of everything fed so far, lowercase hex.
    pub fn finish_hex(self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let digest = self.0.finalize();
        let mut out = String::with_capacity(SHA256_HEX_LEN);
        for byte in digest.iter() {
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_the_published_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn a_streamed_hash_is_the_hash_of_the_whole() {
        let data: Vec<u8> = (0..100_000u32).map(|n| (n % 251) as u8).collect();
        let mut hasher = Sha256Hasher::new();
        for chunk in data.chunks(ATTACHMENT_CHUNK_MAX_BYTES) {
            hasher.update(chunk);
        }
        assert_eq!(hasher.finish_hex(), sha256_hex(&data));
        assert!(is_sha256_hex(&sha256_hex(&data)));
    }

    #[test]
    fn only_a_lowercase_hex_of_the_right_length_is_a_hash() {
        let good = sha256_hex(b"x");
        assert!(is_sha256_hex(&good));
        assert!(!is_sha256_hex(&good.to_uppercase()));
        assert!(!is_sha256_hex(&good[1..]));
        assert!(!is_sha256_hex(&format!("{good}0")));
        assert!(!is_sha256_hex(&format!("g{}", &good[1..])));
        assert!(!is_sha256_hex(""));
    }

    #[test]
    fn chunks_round_trip_and_only_canonical_base64_decodes() {
        let bytes: Vec<u8> = (0..=255u8)
            .cycle()
            .take(ATTACHMENT_CHUNK_MAX_BYTES)
            .collect();
        let text = encode_chunk(&bytes);
        assert_eq!(text.len(), 43_692, "32 KiB is 43 692 characters of base64");
        assert_eq!(decode_chunk(&text), Some(bytes));
        assert_eq!(decode_chunk(""), Some(Vec::new()));
        for bad in [
            "AAA",       // padding missing
            "AA==\n",    // white space
            "AA ==",     // white space inside
            "A=AA",      // padding in the middle
            "AB==",      // non-canonical trailing bits
            "AA-_",      // the URL-safe alphabet
            "\u{e9}AAA", // not ASCII
        ] {
            assert_eq!(decode_chunk(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn the_default_limits_are_the_ones_the_wire_documents() {
        let limits = AttachmentLimits::default();
        assert_eq!(limits.max_bytes, 20 * 1024 * 1024);
        assert_eq!(limits.max_per_message, 10);
        assert_eq!(limits.chunk_bytes, 32_768);
        assert!(limits.allows(1) && limits.allows(limits.max_bytes));
        assert!(!limits.allows(0) && !limits.allows(limits.max_bytes + 1));
    }
}
