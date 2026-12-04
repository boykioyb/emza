//! Calls of `package.*` (contract 15, ADR-0021): list, install, enable, disable and uninstall a package.
//!
//! Like [`crate::settings_get_effective`], these are not part of [`crate::Client`]: each call is one short-lived
//! connection with a hard deadline, on blocking std I/O. The actor is not an argument: the daemon takes it from the
//! connection. `install` sends the path of a directory **on this machine**; the daemon reads it as the same user
//! (the remote model of M5 will have to say what a path means).

use emza_protocol::{
    AckResult, ErrorBody, MAX_FRAME_BYTES, PackageCommand, PackagePage, PackageSummary, Reply,
    ServerFrame, UNKNOWN_COMMAND_TYPE,
};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

const REQUEST_ID: &str = "package-call";

/// Why a call did not bring its answer back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageError {
    /// Nobody accepts on the socket. Carries the I/O error kind, never a path.
    Unreachable(ErrorKind),
    /// The connection was made and nothing came back within the deadline.
    Timeout,
    /// The daemon closed the connection, or sent something that is not a reply to this call (not JSON, a frame
    /// over the limit, an ack without the field this call expects).
    Protocol,
    /// A daemon that predates `package.*` ("unknown command type").
    Unsupported,
    /// The daemon answered with an error: `code` is one of `emza_protocol::package_error` or an older code.
    Refused(ErrorBody),
}

/// `package.list`: one page of packages ordered by id. Pass the `next_after` of a page as `after` for the next.
///
/// # Errors
/// [`PackageError`].
pub fn package_list(
    socket: &Path,
    timeout: Duration,
    after: Option<&str>,
    limit: Option<u32>,
) -> Result<PackagePage, PackageError> {
    let ack = package_call(
        socket,
        timeout,
        &PackageCommand::List {
            request_id: REQUEST_ID.to_owned(),
            after: after.map(str::to_owned),
            limit,
        },
    )?;
    ack.packages.ok_or(PackageError::Protocol)
}

/// `package.install`: installs the package in the directory `path` (absolute, on this machine). The package ends
/// `installed`; it does not run until it is enabled. Only a daemon on the `dev` or `test` channel accepts it.
///
/// # Errors
/// [`PackageError`]; a package the daemon refuses is [`PackageError::Refused`] with its code.
pub fn package_install(
    socket: &Path,
    timeout: Duration,
    path: &Path,
) -> Result<PackageSummary, PackageError> {
    let path = path.to_str().ok_or(PackageError::Protocol)?.to_owned();
    let ack = package_call(
        socket,
        timeout,
        &PackageCommand::Install {
            request_id: REQUEST_ID.to_owned(),
            path,
        },
    )?;
    ack.package.ok_or(PackageError::Protocol)
}

/// `package.enable`: enables the package; `grant` is the set of capabilities the user approved (empty keeps the
/// grants the package has).
///
/// # Errors
/// [`PackageError`].
pub fn package_enable(
    socket: &Path,
    timeout: Duration,
    package_id: &str,
    grant: &[String],
) -> Result<PackageSummary, PackageError> {
    let ack = package_call(
        socket,
        timeout,
        &PackageCommand::Enable {
            request_id: REQUEST_ID.to_owned(),
            package_id: package_id.to_owned(),
            grant: grant.to_vec(),
        },
    )?;
    ack.package.ok_or(PackageError::Protocol)
}

/// `package.disable`: disables an enabled package; its grants are kept.
///
/// # Errors
/// [`PackageError`].
pub fn package_disable(
    socket: &Path,
    timeout: Duration,
    package_id: &str,
) -> Result<PackageSummary, PackageError> {
    let ack = package_call(
        socket,
        timeout,
        &PackageCommand::Disable {
            request_id: REQUEST_ID.to_owned(),
            package_id: package_id.to_owned(),
        },
    )?;
    ack.package.ok_or(PackageError::Protocol)
}

/// `package.uninstall`: removes the package and its files; its settings are kept. Returns the id that is gone.
///
/// # Errors
/// [`PackageError`].
pub fn package_uninstall(
    socket: &Path,
    timeout: Duration,
    package_id: &str,
) -> Result<String, PackageError> {
    let ack = package_call(
        socket,
        timeout,
        &PackageCommand::Uninstall {
            request_id: REQUEST_ID.to_owned(),
            package_id: package_id.to_owned(),
        },
    )?;
    ack.package_removed.ok_or(PackageError::Protocol)
}

fn package_call(
    socket: &Path,
    timeout: Duration,
    command: &PackageCommand,
) -> Result<AckResult, PackageError> {
    let deadline = Instant::now() + timeout;
    let mut stream =
        UnixStream::connect(socket).map_err(|e| PackageError::Unreachable(e.kind()))?;
    let mut line = serde_json::to_vec(command).map_err(|_| PackageError::Protocol)?;
    if line.len() >= MAX_FRAME_BYTES {
        return Err(PackageError::Protocol);
    }
    line.push(b'\n');
    stream
        .set_write_timeout(Some(timeout.max(Duration::from_millis(1))))
        .map_err(|_| PackageError::Protocol)?;
    stream.write_all(&line).map_err(map_io)?;

    let mut inbox: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        if let Some(pos) = inbox.iter().position(|b| *b == b'\n') {
            let frame: Vec<u8> = inbox.drain(..=pos).collect();
            if let Some(result) = read_frame(&frame[..frame.len() - 1])? {
                return Ok(result);
            }
            continue;
        }
        if inbox.len() > MAX_FRAME_BYTES {
            return Err(PackageError::Protocol);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(PackageError::Timeout);
        }
        stream
            .set_read_timeout(Some(left))
            .map_err(|_| PackageError::Protocol)?;
        match stream.read(&mut chunk) {
            Ok(0) => return Err(PackageError::Protocol),
            Ok(n) => inbox.extend_from_slice(&chunk[..n]),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Err(PackageError::Timeout);
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return Err(PackageError::Protocol),
        }
    }
}

fn map_io(error: std::io::Error) -> PackageError {
    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) {
        PackageError::Timeout
    } else {
        PackageError::Protocol
    }
}

/// One line from the daemon. `Ok(Some)` is the answer, `Ok(None)` a frame that is not for this call.
fn read_frame(body: &[u8]) -> Result<Option<AckResult>, PackageError> {
    match serde_json::from_slice::<ServerFrame>(body) {
        Ok(ServerFrame::Reply(Reply::Ack { request_id, result })) if request_id == REQUEST_ID => {
            Ok(Some(result))
        }
        Ok(ServerFrame::Reply(Reply::Error { request_id, error }))
            if request_id.as_deref() == Some(REQUEST_ID) || request_id.is_none() =>
        {
            if error.message == UNKNOWN_COMMAND_TYPE {
                Err(PackageError::Unsupported)
            } else {
                Err(PackageError::Refused(error))
            }
        }
        Ok(_) => Ok(None),
        Err(_) => Err(PackageError::Protocol),
    }
}
