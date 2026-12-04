//! Server-side IPC adapter. M2-T08 ports the P10 framing (JSON lines over a Unix domain socket,
//! 64 KiB frames, replay by exclusive cursor). The daemon core is reached only through
//! [`Backend`]; the socket is `0600` in a `0700` directory.

pub mod backend;
pub mod error_map;
pub mod memory;
pub mod server;
pub mod wire;

pub use backend::{
    AttachmentDto, Backend, GroupCreated, GroupDto, GroupListEntry, GroupListPage, Level, Log,
    NullLog, ProjectDto, ProjectListEntry, ProjectListPage, RunEnd, RunEvents, RunStarted,
    ThreadDto, ThreadFeedScope, ThreadListEntry, ThreadListPage,
};
pub use server::{
    BindError, HEALTH_RESERVED_CONNECTIONS, MAX_CONNECTIONS, Server, StopHandle, bind,
};

use emza_protocol::MAX_FRAME_BYTES;

/// Frame rejected before parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameTooLarge {
    pub len: usize,
    pub max: usize,
}

/// Rejects frames above [`MAX_FRAME_BYTES`] before any JSON parsing happens.
pub fn check_frame_len(len: usize) -> Result<(), FrameTooLarge> {
    if len > MAX_FRAME_BYTES {
        return Err(FrameTooLarge {
            len,
            max: MAX_FRAME_BYTES,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_frame_over_limit() {
        assert!(check_frame_len(MAX_FRAME_BYTES).is_ok());
        assert_eq!(
            check_frame_len(MAX_FRAME_BYTES + 1),
            Err(FrameTooLarge {
                len: MAX_FRAME_BYTES + 1,
                max: MAX_FRAME_BYTES
            })
        );
    }
}
