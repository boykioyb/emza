//! Attachments as the runtime and the provider adapter see them (contract 12, ADR-0025).
//!
//! A provider never gets a path. It is told which files belong to the message
//! ([`AttachmentRef`]) and asks for their bytes through an [`AttachmentSource`], which the daemon
//! implements over its own blob store and the adapter calls while it serves the provider.

use crate::ports::PortError;

/// One file attached to the message of a run: what the provider is told about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentRef {
    pub id: String,
    /// Only a name; cleaned when the file was stored.
    pub name: String,
    pub size: u64,
    pub media_type: Option<String>,
    /// SHA-256 of the bytes, lowercase hex.
    pub sha256: String,
}

/// Where the bytes of stored attachments are read from. Reads are by position and bounded, so a
/// provider streams a file chunk by chunk and nothing holds a whole 20 MiB file twice.
pub trait AttachmentSource: Send + Sync {
    /// Up to `max` bytes of `attachment` from `offset`; empty at or past the end of the file. A
    /// file that is gone, or whose stored size is not the one it was stored with, is an error
    /// (`E_NOT_FOUND`): the caller learns nothing more.
    fn read(
        &self,
        attachment: &AttachmentRef,
        offset: u64,
        max: usize,
    ) -> Result<Vec<u8>, PortError>;
}
