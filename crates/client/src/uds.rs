//! Unix-domain-socket [`Transport`] for the daemon (M2-T08a). Non-blocking: `send` queues bytes and
//! flushes what the socket accepts, `try_recv` reads what is ready. Never blocks the UI thread.
//! std only; the wire shape is JSON lines (see `emza-transport` `wire`).

use crate::{Transport, TransportError};
use emza_protocol::{
    AccountCommand, Command, EventEnvelope, LeaderCommand, MAX_FRAME_BYTES, PackageCommand, Reply,
    ServerFrame, ThreadCommand,
};
use std::collections::VecDeque;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

/// Unsent bytes allowed before `send` reports the link as down.
const MAX_OUTBOX: usize = 1024 * 1024;
/// Non-event frames (acks, errors) kept for the UI/tests; oldest dropped first.
const MAX_REPLIES: usize = 256;

#[derive(Debug)]
pub struct UdsTransport {
    path: PathBuf,
    stream: Option<UnixStream>,
    inbox: Vec<u8>,
    outbox: Vec<u8>,
    replies: VecDeque<Reply>,
}

impl UdsTransport {
    /// Connects now; fails if the daemon is not there.
    pub fn connect(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let mut t = Self::disconnected(path);
        t.stream = Some(open(&t.path)?);
        Ok(t)
    }

    /// Starts down: the first `poll` of `Client` reports it and begins the backoff/reconnect cycle.
    pub fn disconnected(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            stream: None,
            inbox: Vec::new(),
            outbox: Vec::new(),
            replies: VecDeque::new(),
        }
    }

    fn down(&mut self) -> TransportError {
        self.stream = None;
        self.inbox.clear();
        self.outbox.clear();
        TransportError
    }

    fn flush(&mut self) -> Result<(), TransportError> {
        let Some(s) = self.stream.as_mut() else {
            return Err(TransportError);
        };
        while !self.outbox.is_empty() {
            match s.write(&self.outbox) {
                Ok(0) => return Err(self.down()),
                Ok(n) => {
                    self.outbox.drain(..n);
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => return Err(self.down()),
            }
        }
        Ok(())
    }
}

/// Send buffer asked for on the client's end of the connection. macOS gives a Unix socket 8 KiB
/// by default, and a non-blocking writer moves no more than the buffer holds per call: a UI that
/// polls once a frame would then send 8 KiB every 16 ms, 21 s for a 20 MiB attachment. A buffer
/// of this size lets a window of chunk frames go out in one flush. Measured on macOS with the
/// client alone enlarged: 103 frames (the daemon's end needs nothing); with only the daemon's end
/// enlarged: 1299. Not measured on Linux, which clamps the request to `wmem_max`: a smaller grant
/// only slows a single upload down, and `Client`'s send budget (`ATTACHMENT_SEND_BUDGET_BYTES`)
/// is what keeps several uploads from overflowing the transport's outbox either way.
pub const SOCKET_BUFFER_BYTES: usize = 1024 * 1024;

fn open(path: &Path) -> std::io::Result<UnixStream> {
    let s = UnixStream::connect(path)?;
    s.set_nonblocking(true)?;
    // Best effort: a refused or clamped size is not an error.
    let _ =
        nix::sys::socket::setsockopt(&s, nix::sys::socket::sockopt::SndBuf, &SOCKET_BUFFER_BYTES);
    Ok(s)
}

impl Transport for UdsTransport {
    fn send(&mut self, cmd: Command) -> Result<(), TransportError> {
        self.send_frame(serde_json::to_vec(&cmd))
    }

    fn send_thread(&mut self, cmd: ThreadCommand) -> Result<(), TransportError> {
        self.send_frame(serde_json::to_vec(&cmd))
    }

    fn send_account(&mut self, cmd: AccountCommand) -> Result<(), TransportError> {
        self.send_frame(serde_json::to_vec(&cmd))
    }

    fn send_leader(&mut self, cmd: LeaderCommand) -> Result<(), TransportError> {
        self.send_frame(serde_json::to_vec(&cmd))
    }

    fn send_package(&mut self, cmd: PackageCommand) -> Result<(), TransportError> {
        self.send_frame(serde_json::to_vec(&cmd))
    }

    /// Takes the `ack` / `error` replies received so far, oldest first. Event frames never
    /// appear here; a reply never drops the link.
    fn take_replies(&mut self) -> Vec<Reply> {
        self.replies.drain(..).collect()
    }

    fn try_recv(&mut self) -> Result<Option<EventEnvelope>, TransportError> {
        self.recv_frames()
    }

    fn reconnect(&mut self) -> Result<(), TransportError> {
        self.down();
        self.stream = Some(open(&self.path).map_err(|_| TransportError)?);
        Ok(())
    }
}

impl UdsTransport {
    fn send_frame(&mut self, encoded: serde_json::Result<Vec<u8>>) -> Result<(), TransportError> {
        if self.stream.is_none() {
            return Err(TransportError);
        }
        let mut line = encoded.map_err(|_| TransportError)?;
        if line.len() > MAX_FRAME_BYTES {
            // The server would reject it and close the link; do not send, do not fake "down".
            return Err(TransportError);
        }
        line.push(b'\n');
        if self.outbox.len() + line.len() > MAX_OUTBOX {
            return Err(self.down());
        }
        self.outbox.extend_from_slice(&line);
        self.flush()
    }

    fn recv_frames(&mut self) -> Result<Option<EventEnvelope>, TransportError> {
        self.flush()?;
        loop {
            if let Some(pos) = self.inbox.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = self.inbox.drain(..=pos).collect();
                let body = &line[..line.len() - 1];
                if body.len() > MAX_FRAME_BYTES {
                    return Err(self.down());
                }
                // One decoder for every server frame (T02b). A frame that is neither a reply nor an
                // envelope is skipped; the seq gap logic notices a lost event.
                match serde_json::from_slice::<ServerFrame>(body) {
                    Ok(ServerFrame::Event(env)) => return Ok(Some(env)),
                    Ok(ServerFrame::Reply(r)) => {
                        if self.replies.len() >= MAX_REPLIES {
                            self.replies.pop_front();
                        }
                        self.replies.push_back(r);
                    }
                    Err(_) => {}
                }
                continue;
            }
            if self.inbox.len() > MAX_FRAME_BYTES {
                return Err(self.down());
            }
            let Some(s) = self.stream.as_mut() else {
                return Err(TransportError);
            };
            let mut chunk = [0u8; 8192];
            match s.read(&mut chunk) {
                Ok(0) => return Err(self.down()),
                Ok(n) => self.inbox.extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(None),
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => return Err(self.down()),
            }
        }
    }
}
