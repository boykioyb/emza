//! One call: ask a daemon how it is (`system.health`, contract 13, ADR-0019).
//!
//! This is not part of [`crate::Client`]: a supervisor does not want a connection that keeps
//! itself alive, resubscribes runs and reconnects forever. It wants one short-lived connection per
//! probe, a hard deadline, and an answer it can tell apart from "nothing is listening" and from
//! "something is listening and does not answer". [`system_health`] is exactly that, on blocking
//! std I/O.

use emza_protocol::{
    ErrorBody, Health, MAX_FRAME_BYTES, Reply, ServerFrame, SystemCommand, UNKNOWN_COMMAND_TYPE,
};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

/// Why a probe did not bring a [`Health`] back. Which one it is decides what a supervisor does:
/// a daemon that is not there is not a daemon that is stuck.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HealthError {
    /// The socket does not exist or nobody accepts on it: no daemon is listening (it is starting,
    /// it is gone, or it exited). Carries the I/O error kind, never a path.
    Unreachable(ErrorKind),
    /// The connection was made and nothing came back within the deadline: a daemon that does not
    /// answer is the one a supervisor may have to kill.
    Timeout,
    /// The daemon closed the connection, or sent something that is not a reply to this probe
    /// (not JSON, a frame over the limit, an ack without `health`).
    Protocol,
    /// A daemon that predates `system.health` ("unknown command type").
    Unsupported,
    /// The daemon refused: too many connections even for the reserved ones, or any other error
    /// reply.
    Refused(ErrorBody),
}

/// Asks the daemon at `socket` for its health, giving up `timeout` after the call starts (connect
/// and read together; a connect to a Unix socket does not block, so the deadline is the read).
pub fn system_health(socket: &Path, timeout: Duration) -> Result<Health, HealthError> {
    let deadline = Instant::now() + timeout;
    let mut stream = UnixStream::connect(socket).map_err(|e| HealthError::Unreachable(e.kind()))?;
    let request_id = "h-probe".to_owned();
    let mut line = serde_json::to_vec(&SystemCommand::Health {
        request_id: request_id.clone(),
    })
    .map_err(|_| HealthError::Protocol)?;
    line.push(b'\n');
    stream
        .set_write_timeout(Some(timeout.max(Duration::from_millis(1))))
        .map_err(|_| HealthError::Protocol)?;
    stream.write_all(&line).map_err(map_io)?;

    let mut inbox: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        if let Some(pos) = inbox.iter().position(|b| *b == b'\n') {
            let frame: Vec<u8> = inbox.drain(..=pos).collect();
            match read_frame(&frame[..frame.len() - 1], &request_id)? {
                Some(health) => return Ok(health),
                None => continue,
            }
        }
        if inbox.len() > MAX_FRAME_BYTES {
            return Err(HealthError::Protocol);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(HealthError::Timeout);
        }
        stream
            .set_read_timeout(Some(left))
            .map_err(|_| HealthError::Protocol)?;
        match stream.read(&mut chunk) {
            Ok(0) => return Err(HealthError::Protocol),
            Ok(n) => inbox.extend_from_slice(&chunk[..n]),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Err(HealthError::Timeout);
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return Err(HealthError::Protocol),
        }
    }
}

fn map_io(error: std::io::Error) -> HealthError {
    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) {
        HealthError::Timeout
    } else {
        HealthError::Protocol
    }
}

/// One line from the daemon. `Ok(Some)` is the answer, `Ok(None)` a frame that is not for this
/// probe (an event, an ack of another request): skip it.
fn read_frame(body: &[u8], request_id: &str) -> Result<Option<Health>, HealthError> {
    match serde_json::from_slice::<ServerFrame>(body) {
        Ok(ServerFrame::Reply(Reply::Ack {
            request_id: id,
            result,
        })) if id == request_id => result.health.map(Some).ok_or(HealthError::Protocol),
        Ok(ServerFrame::Reply(Reply::Error {
            request_id: id,
            error,
        })) if id.as_deref() == Some(request_id) || id.is_none() => {
            if error.message == UNKNOWN_COMMAND_TYPE {
                Err(HealthError::Unsupported)
            } else {
                Err(HealthError::Refused(error))
            }
        }
        Ok(_) => Ok(None),
        Err(_) => Err(HealthError::Protocol),
    }
}
