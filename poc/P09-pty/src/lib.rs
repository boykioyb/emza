#![forbid(unsafe_code)]
//! Wire types for the local PTY fixture daemon and its headless test clients.

use std::io;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const REQUEST_LIMIT: usize = 4096;
pub const RESPONSE_LIMIT: usize = 512 * 1024;
pub const INPUT_LIMIT: usize = 256;

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fixture {
    Vim,
    Less,
    Probe,
    Interrupt,
}

/// Each socket has its own identity. A lease token is valid only on the
/// connection and tab that acquired it, until release or disconnect.
#[derive(Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Open {
        fixture: Fixture,
    },
    Snapshot {
        tab: u64,
    },
    Acquire {
        tab: u64,
    },
    Release {
        tab: u64,
        lease: u64,
    },
    Input {
        tab: u64,
        lease: u64,
        bytes: Vec<u8>,
    },
    Resize {
        tab: u64,
        lease: u64,
        rows: u16,
        cols: u16,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum Response {
    Opened {
        tab: u64,
        pid: u32,
    },
    Snapshot {
        rows: u16,
        cols: u16,
        ansi: String,
        alternate: bool,
        foreground_pgid: Option<i32>,
        exited: bool,
        exit_signal: Option<String>,
    },
    Acquired {
        lease: u64,
    },
    Written {
        bytes: usize,
    },
    Ok,
    Error {
        code: ErrorCode,
        message: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    TabLimit,
    UnknownTab,
    LeaseBusy,
    LeaseRequired,
    InvalidSize,
    InvalidInput,
    Backpressure,
    Exited,
    PtyUnavailable,
}

impl From<ErrorCode> for Response {
    fn from(code: ErrorCode) -> Self {
        use ErrorCode::*;
        let message = match code {
            TabLimit => "All fixture tabs are occupied.",
            UnknownTab => "The tab does not exist.",
            LeaseBusy => "Another client holds the input lease.",
            LeaseRequired => "A current input lease on this connection is required.",
            InvalidSize => "The requested size is outside the fixture limits.",
            InvalidInput => "Input must contain between 1 and 256 bytes.",
            Backpressure => "The PTY input buffer is full.",
            Exited => "The PTY process has exited.",
            PtyUnavailable => "The fixture PTY operation failed.",
        };
        Self::Error {
            code,
            message: message.to_owned(),
        }
    }
}

/// Reads one length-prefixed JSON frame, rejecting oversized input before allocation.
/// A deadline belongs to the caller so it can cover the whole exchange.
pub async fn read_frame<T: DeserializeOwned>(
    stream: &mut (impl AsyncRead + Unpin),
    limit: usize,
) -> io::Result<T> {
    let len = stream.read_u32().await? as usize;
    if len == 0 || len > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut frame = vec![0; len];
    stream.read_exact(&mut frame).await?;
    serde_json::from_slice(&frame).map_err(io::Error::other)
}

/// Sends one length-prefixed JSON frame. The caller bounds the write deadline.
pub async fn write_frame(
    stream: &mut (impl AsyncWrite + Unpin),
    value: &impl Serialize,
    limit: usize,
) -> io::Result<()> {
    let frame = serde_json::to_vec(value)?;
    let len = u32::try_from(frame.len()).map_err(io::Error::other)?;
    if frame.len() > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    stream.write_u32(len).await?;
    stream.write_all(&frame).await
}
