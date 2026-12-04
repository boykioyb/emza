//! One line of `codex app-server` stdout, parsed into one of four frame kinds. The wire is JSON-RPC
//! without a `jsonrpc` member (`JSONRPCRequest.json` in the saved schema has none; P03 saw the same).
//! A line that is not a frame is a typed [`FrameError`], never a panic and never a guess.

use serde_json::Value;
use std::io::BufRead;

/// Longest line read from the CLI; longer lines are dropped (P03 used the same bound).
pub const MAX_LINE_BYTES: usize = 1024 * 1024;

/// Why a line is not a frame. Fixed words only, nothing the CLI wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    TooLong,
    NotUtf8,
    NotJson,
    NotObject,
    BadShape,
}

/// A message from the CLI.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    /// Reply to a request of ours (ids are always numbers we chose).
    Response { id: u64, result: Value },
    /// Error reply to a request of ours. `message` is kept only to classify, never forwarded.
    Failure { id: u64, code: i64, message: String },
    /// Notification: no id.
    Notification { method: String, params: Value },
    /// The CLI asks us something (approval, tool call, token refresh). `id` is echoed back as is.
    ServerRequest {
        id: Value,
        method: String,
        params: Value,
    },
}

/// Parse one line (without the newline).
pub fn parse(line: &str) -> Result<Frame, FrameError> {
    if line.len() > MAX_LINE_BYTES {
        return Err(FrameError::TooLong);
    }
    let value: Value = serde_json::from_str(line).map_err(|_| FrameError::NotJson)?;
    let Value::Object(mut map) = value else {
        return Err(FrameError::NotObject);
    };
    if let Some(method) = map.remove("method") {
        let Value::String(method) = method else {
            return Err(FrameError::BadShape);
        };
        let params = map.remove("params").unwrap_or(Value::Null);
        return match map.remove("id") {
            None => Ok(Frame::Notification { method, params }),
            Some(id @ (Value::Number(_) | Value::String(_))) => {
                Ok(Frame::ServerRequest { id, method, params })
            }
            Some(_) => Err(FrameError::BadShape),
        };
    }
    let id = map
        .remove("id")
        .and_then(|v| v.as_u64())
        .ok_or(FrameError::BadShape)?;
    match (map.remove("result"), map.remove("error")) {
        (Some(result), None) => Ok(Frame::Response { id, result }),
        (None, Some(Value::Object(mut error))) => {
            let code = error
                .remove("code")
                .and_then(|v| v.as_i64())
                .ok_or(FrameError::BadShape)?;
            let message = match error.remove("message") {
                Some(Value::String(m)) => m,
                _ => return Err(FrameError::BadShape),
            };
            Ok(Frame::Failure { id, code, message })
        }
        _ => Err(FrameError::BadShape),
    }
}

/// Reads lines from the CLI with a hard bound, so a line without a newline cannot grow memory.
#[derive(Debug)]
pub struct LineReader<R> {
    inner: R,
}

impl<R: BufRead> LineReader<R> {
    pub fn new(inner: R) -> Self {
        Self { inner }
    }

    /// The next line, `None` at end of input, `Err` for a line that is too long (skipped to its
    /// newline) or not UTF-8. An I/O error ends the stream like end of input.
    pub fn next_line(&mut self) -> Option<Result<String, FrameError>> {
        let mut buf: Vec<u8> = Vec::new();
        let mut too_long = false;
        loop {
            let available = match self.inner.fill_buf() {
                Ok(b) => b,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => return None,
            };
            if available.is_empty() {
                // End of input: a last line without a newline still counts.
                if buf.is_empty() && !too_long {
                    return None;
                }
                break;
            }
            let (chunk, found) = match available.iter().position(|&b| b == b'\n') {
                Some(i) => (&available[..i], Some(i + 1)),
                None => (available, None),
            };
            if !too_long {
                if buf.len() + chunk.len() > MAX_LINE_BYTES {
                    too_long = true;
                    buf.clear();
                } else {
                    buf.extend_from_slice(chunk);
                }
            }
            let consumed = found.unwrap_or(chunk.len());
            self.inner.consume(consumed);
            if found.is_some() {
                break;
            }
        }
        if too_long {
            return Some(Err(FrameError::TooLong));
        }
        if buf.last() == Some(&b'\r') {
            buf.pop();
        }
        Some(String::from_utf8(buf).map_err(|_| FrameError::NotUtf8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn the_four_kinds_parse() {
        assert_eq!(
            parse(r#"{"id":2,"result":{"account":null,"requiresOpenaiAuth":true}}"#),
            Ok(Frame::Response {
                id: 2,
                result: serde_json::json!({"account":null,"requiresOpenaiAuth":true})
            })
        );
        assert_eq!(
            parse(r#"{"id":3,"error":{"code":-32600,"message":"m"}}"#),
            Ok(Frame::Failure {
                id: 3,
                code: -32600,
                message: "m".into()
            })
        );
        assert!(matches!(
            parse(r#"{"method":"turn/started","params":{}}"#),
            Ok(Frame::Notification { .. })
        ));
        assert!(matches!(
            parse(r#"{"id":"abc","method":"item/tool/call","params":{}}"#),
            Ok(Frame::ServerRequest { .. })
        ));
    }

    #[test]
    fn bad_lines_are_typed_errors() {
        assert_eq!(parse("not json"), Err(FrameError::NotJson));
        assert_eq!(parse("[1]"), Err(FrameError::NotObject));
        assert_eq!(parse(r#"{"id":1}"#), Err(FrameError::BadShape));
        assert_eq!(
            parse(r#"{"id":1,"result":1,"error":{}}"#),
            Err(FrameError::BadShape)
        );
        assert_eq!(parse(r#"{"id":"x","result":1}"#), Err(FrameError::BadShape));
        assert_eq!(
            parse(r#"{"id":1,"error":{"code":"x","message":"m"}}"#),
            Err(FrameError::BadShape)
        );
        assert_eq!(parse(r#"{"method":5}"#), Err(FrameError::BadShape));
        assert_eq!(
            parse(r#"{"id":null,"method":"x"}"#),
            Err(FrameError::BadShape)
        );
        assert_eq!(
            parse(&"x".repeat(MAX_LINE_BYTES + 1)),
            Err(FrameError::TooLong)
        );
    }

    #[test]
    fn the_line_reader_bounds_memory_and_survives_a_bad_line() {
        let mut data = Vec::new();
        data.extend_from_slice(b"{\"a\":1}\r\n");
        data.extend(std::iter::repeat_n(b'x', MAX_LINE_BYTES + 10));
        data.extend_from_slice(b"\n\xff\xfe\n{\"b\":2}");
        let mut reader = LineReader::new(Cursor::new(data));
        assert_eq!(reader.next_line(), Some(Ok("{\"a\":1}".to_owned())));
        assert_eq!(reader.next_line(), Some(Err(FrameError::TooLong)));
        assert_eq!(reader.next_line(), Some(Err(FrameError::NotUtf8)));
        assert_eq!(reader.next_line(), Some(Ok("{\"b\":2}".to_owned())));
        assert_eq!(reader.next_line(), None);
    }
}
