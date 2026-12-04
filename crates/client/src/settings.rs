//! Calls of `settings.*` (contract 14, ADR-0011): read the effective value of a setting, set it at one scope, clear
//! it.
//!
//! Like [`crate::system_health`], these are not part of [`crate::Client`]: each call is one short-lived connection
//! with a hard deadline, on blocking std I/O. The actor is not an argument: the daemon takes it from the
//! connection.

use emza_protocol::{
    ErrorBody, MAX_FRAME_BYTES, Reply, ServerFrame, SettingResult, SettingScope, SettingsCommand,
    UNKNOWN_COMMAND_TYPE,
};
use serde_json::Value;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

const REQUEST_ID: &str = "settings-call";

/// Why a call did not bring a [`SettingResult`] back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsError {
    /// Nobody accepts on the socket. Carries the I/O error kind, never a path.
    Unreachable(ErrorKind),
    /// The connection was made and nothing came back within the deadline.
    Timeout,
    /// The daemon closed the connection, or sent something that is not a reply to this call (not JSON, a frame
    /// over the limit, an ack without `setting`).
    Protocol,
    /// A daemon that predates `settings.*` ("unknown command type").
    Unsupported,
    /// The daemon answered with an error: `code` is one of `emza_protocol::setting_error` or an older code.
    Refused(ErrorBody),
}

/// `settings.get_effective`: the value in effect for `key` over `chain` (at most one scope per kind).
///
/// # Errors
/// [`SettingsError`].
pub fn settings_get_effective(
    socket: &Path,
    timeout: Duration,
    key: &str,
    chain: &[SettingScope],
) -> Result<SettingResult, SettingsError> {
    settings_call(
        socket,
        timeout,
        &SettingsCommand::GetEffective {
            request_id: REQUEST_ID.to_owned(),
            key: key.to_owned(),
            chain: chain.to_vec(),
        },
    )
}

/// `settings.set`: sets `key` at `scope` to `value` (JSON of the declared type). `chain` is the rest of the scopes
/// in play.
///
/// # Errors
/// [`SettingsError`]; a change the daemon refuses is [`SettingsError::Refused`] with its code.
pub fn settings_set(
    socket: &Path,
    timeout: Duration,
    key: &str,
    scope: &SettingScope,
    value: Value,
    chain: &[SettingScope],
) -> Result<SettingResult, SettingsError> {
    settings_call(
        socket,
        timeout,
        &SettingsCommand::Set {
            request_id: REQUEST_ID.to_owned(),
            key: key.to_owned(),
            scope: scope.clone(),
            value,
            chain: chain.to_vec(),
        },
    )
}

/// `settings.reset`: clears the value of `key` at `scope`.
///
/// # Errors
/// [`SettingsError`].
pub fn settings_reset(
    socket: &Path,
    timeout: Duration,
    key: &str,
    scope: &SettingScope,
    chain: &[SettingScope],
) -> Result<SettingResult, SettingsError> {
    settings_call(
        socket,
        timeout,
        &SettingsCommand::Reset {
            request_id: REQUEST_ID.to_owned(),
            key: key.to_owned(),
            scope: scope.clone(),
            chain: chain.to_vec(),
        },
    )
}

fn settings_call(
    socket: &Path,
    timeout: Duration,
    command: &SettingsCommand,
) -> Result<SettingResult, SettingsError> {
    let deadline = Instant::now() + timeout;
    let mut stream =
        UnixStream::connect(socket).map_err(|e| SettingsError::Unreachable(e.kind()))?;
    let mut line = serde_json::to_vec(command).map_err(|_| SettingsError::Protocol)?;
    if line.len() >= MAX_FRAME_BYTES {
        return Err(SettingsError::Protocol);
    }
    line.push(b'\n');
    stream
        .set_write_timeout(Some(timeout.max(Duration::from_millis(1))))
        .map_err(|_| SettingsError::Protocol)?;
    stream.write_all(&line).map_err(map_io)?;

    let mut inbox: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        if let Some(pos) = inbox.iter().position(|b| *b == b'\n') {
            let frame: Vec<u8> = inbox.drain(..=pos).collect();
            if let Some(setting) = read_frame(&frame[..frame.len() - 1])? {
                return Ok(setting);
            }
            continue;
        }
        if inbox.len() > MAX_FRAME_BYTES {
            return Err(SettingsError::Protocol);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(SettingsError::Timeout);
        }
        stream
            .set_read_timeout(Some(left))
            .map_err(|_| SettingsError::Protocol)?;
        match stream.read(&mut chunk) {
            Ok(0) => return Err(SettingsError::Protocol),
            Ok(n) => inbox.extend_from_slice(&chunk[..n]),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Err(SettingsError::Timeout);
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return Err(SettingsError::Protocol),
        }
    }
}

fn map_io(error: std::io::Error) -> SettingsError {
    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) {
        SettingsError::Timeout
    } else {
        SettingsError::Protocol
    }
}

/// One line from the daemon. `Ok(Some)` is the answer, `Ok(None)` a frame that is not for this call.
fn read_frame(body: &[u8]) -> Result<Option<SettingResult>, SettingsError> {
    match serde_json::from_slice::<ServerFrame>(body) {
        Ok(ServerFrame::Reply(Reply::Ack { request_id, result })) if request_id == REQUEST_ID => {
            result.setting.map(Some).ok_or(SettingsError::Protocol)
        }
        Ok(ServerFrame::Reply(Reply::Error { request_id, error }))
            if request_id.as_deref() == Some(REQUEST_ID) || request_id.is_none() =>
        {
            if error.message == UNKNOWN_COMMAND_TYPE {
                Err(SettingsError::Unsupported)
            } else {
                Err(SettingsError::Refused(error))
            }
        }
        Ok(_) => Ok(None),
        Err(_) => Err(SettingsError::Protocol),
    }
}
