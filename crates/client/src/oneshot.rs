//! Blocking one-command/one-reply calls used by command families outside the streaming client.

use emza_protocol::{
    AckResult, ErrorBody, MAX_FRAME_BYTES, Reply, ServerFrame, UNKNOWN_COMMAND_TYPE,
};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

/// Why a one-shot call did not bring its answer back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CallError {
    Unreachable(ErrorKind),
    Timeout,
    Protocol,
    Unsupported,
    Refused(ErrorBody),
}

/// Sends one command on one short-lived connection and extracts the field of the ack this call
/// expects. `request_id` is fixed because the connection serves exactly this command.
pub(crate) fn call<T>(
    socket: &Path,
    timeout: Duration,
    request_id: &'static str,
    encoded: serde_json::Result<Vec<u8>>,
    extract: impl FnOnce(AckResult) -> Option<T>,
) -> Result<T, CallError> {
    let deadline = Instant::now() + timeout;
    let mut stream = UnixStream::connect(socket).map_err(|e| CallError::Unreachable(e.kind()))?;
    let mut line = encoded.map_err(|_| CallError::Protocol)?;
    if line.len() >= MAX_FRAME_BYTES {
        return Err(CallError::Protocol);
    }
    line.push(b'\n');
    stream
        .set_write_timeout(Some(timeout.max(Duration::from_millis(1))))
        .map_err(|_| CallError::Protocol)?;
    stream.write_all(&line).map_err(map_io)?;

    let mut inbox = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        if let Some(pos) = inbox.iter().position(|b| *b == b'\n') {
            let frame: Vec<u8> = inbox.drain(..=pos).collect();
            if let Some(result) = read_frame(&frame[..frame.len() - 1], request_id)? {
                return extract(result).ok_or(CallError::Protocol);
            }
            continue;
        }
        if inbox.len() > MAX_FRAME_BYTES {
            return Err(CallError::Protocol);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(CallError::Timeout);
        }
        stream
            .set_read_timeout(Some(left))
            .map_err(|_| CallError::Protocol)?;
        match stream.read(&mut chunk) {
            Ok(0) => return Err(CallError::Protocol),
            Ok(n) => inbox.extend_from_slice(&chunk[..n]),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Err(CallError::Timeout);
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return Err(CallError::Protocol),
        }
    }
}

fn map_io(error: std::io::Error) -> CallError {
    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) {
        CallError::Timeout
    } else {
        CallError::Protocol
    }
}

fn read_frame(body: &[u8], expected: &str) -> Result<Option<AckResult>, CallError> {
    match serde_json::from_slice::<ServerFrame>(body) {
        Ok(ServerFrame::Reply(Reply::Ack { request_id, result })) if request_id == expected => {
            Ok(Some(result))
        }
        Ok(ServerFrame::Reply(Reply::Error { request_id, error }))
            if request_id.as_deref() == Some(expected) || request_id.is_none() =>
        {
            if error.message == UNKNOWN_COMMAND_TYPE {
                Err(CallError::Unsupported)
            } else {
                Err(CallError::Refused(error))
            }
        }
        Ok(_) => Ok(None),
        Err(_) => Err(CallError::Protocol),
    }
}

#[cfg(test)]
pub(crate) fn serve_once(response: &'static str) -> std::path::PathBuf {
    use std::io::{BufRead, BufReader};
    use std::os::unix::net::UnixListener;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "emza-client-test-{}-{}.sock",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).expect("bind test socket");
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("accept");
        let mut reader = BufReader::new(stream.try_clone().expect("clone"));
        let mut line = String::new();
        reader.read_line(&mut line).expect("request");
        use std::io::Write;
        let mut stream = stream;
        stream.write_all(response.as_bytes()).expect("response");
        stream.write_all(b"\n").expect("newline");
    });
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_daemon_maps_to_unsupported() {
        let socket = serve_once(
            r#"{"type":"error","request_id":"x","error":{"code":"invalid_request","message":"unknown command type","retryable":false}}"#,
        );
        let result = call::<()>(
            &socket,
            Duration::from_millis(500),
            "x",
            serde_json::to_vec(r#"{"type":"anything","request_id":"x"}"#),
            |_| Some(()),
        );
        assert_eq!(result, Err(CallError::Unsupported));
        let _ = std::fs::remove_file(socket);
    }
}
