use std::collections::VecDeque;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{ChildStderr, ChildStdin, ChildStdout};
use std::sync::mpsc::{Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread;

use crate::{MAX_LINE_BYTES, STDERR_CAP_BYTES};

pub(super) enum Frame {
    Text(String),
    Invalid,
}

pub(super) struct WriteRequest {
    pub frame: Vec<u8>,
    pub ack: SyncSender<Result<(), ()>>,
}

pub(super) fn spawn_reader(stdout: ChildStdout, tx: SyncSender<Frame>) -> io::Result<()> {
    thread::Builder::new()
        .name("provider-stdout".to_owned())
        .spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                let mut frame = Vec::new();
                match (&mut reader)
                    .take(MAX_LINE_BYTES as u64)
                    .read_until(b'\n', &mut frame)
                {
                    Ok(0) | Err(_) => return,
                    Ok(_) if frame.last() == Some(&b'\n') => {
                        if let Ok(text) = String::from_utf8(frame) {
                            if tx.send(Frame::Text(text)).is_ok() {
                                continue;
                            }
                            return;
                        }
                    }
                    Ok(_) => {}
                }
                let _ = tx.send(Frame::Invalid);
                return;
            }
        })
        .map(|_| ())
}

pub(super) fn spawn_writer(mut stdin: ChildStdin, rx: Receiver<WriteRequest>) -> io::Result<()> {
    thread::Builder::new()
        .name("provider-stdin".to_owned())
        .spawn(move || {
            while let Ok(request) = rx.recv() {
                let written = stdin.write_all(&request.frame).map_err(|_| ());
                if request.ack.send(written).is_err() || written.is_err() {
                    return;
                }
            }
        })
        .map(|_| ())
}

/// Drains the provider's stderr into `tail`, keeping only the last [`STDERR_CAP_BYTES`]. It must
/// keep reading until the pipe closes, or a provider that writes a lot would block on it.
pub(super) fn spawn_stderr(
    mut stderr: ChildStderr,
    tail: Arc<Mutex<VecDeque<u8>>>,
) -> io::Result<()> {
    thread::Builder::new()
        .name("provider-stderr".to_owned())
        .spawn(move || {
            let mut chunk = [0u8; 1024];
            loop {
                match stderr.read(&mut chunk) {
                    Ok(0) | Err(_) => return,
                    Ok(n) => {
                        let Ok(mut bytes) = tail.lock() else {
                            return;
                        };
                        bytes.extend(&chunk[..n]);
                        let excess = bytes.len().saturating_sub(STDERR_CAP_BYTES);
                        bytes.drain(..excess);
                    }
                }
            }
        })
        .map(|_| ())
}
