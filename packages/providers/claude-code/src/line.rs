//! Bounded line reader: a line longer than the cap is drained and reported, never buffered whole.

use std::io::{self, BufRead};

/// What one call read.
#[derive(Debug, PartialEq, Eq)]
pub enum Line {
    Eof,
    Text(String),
    /// The line was not valid UTF-8 (its bytes are dropped).
    NotUtf8,
    /// The line was longer than the cap (its bytes are dropped; the reader is at the next line).
    TooLong,
}

/// Read one `\n`-terminated line of at most `max` bytes (a trailing `\r` is not counted).
///
/// # Errors
/// The underlying read error.
pub fn read_bounded_line<R: BufRead>(reader: &mut R, max: usize) -> io::Result<Line> {
    let mut buf: Vec<u8> = Vec::new();
    let mut over = false;
    let mut saw_any = false;
    loop {
        let chunk = reader.fill_buf()?;
        if chunk.is_empty() {
            if !saw_any {
                return Ok(Line::Eof);
            }
            return Ok(finish(buf, over, max));
        }
        saw_any = true;
        let newline = chunk.iter().position(|b| *b == b'\n');
        let take = newline.unwrap_or(chunk.len());
        if !over {
            if buf.len() + take > max + 1 {
                // `+ 1`: room for a `\r` that is trimmed below.
                over = true;
                buf.clear();
            } else {
                buf.extend_from_slice(&chunk[..take]);
            }
        }
        let consumed = newline.map_or(take, |i| i + 1);
        reader.consume(consumed);
        if newline.is_some() {
            return Ok(finish(buf, over, max));
        }
    }
}

fn finish(mut buf: Vec<u8>, over: bool, max: usize) -> Line {
    if over {
        return Line::TooLong;
    }
    if buf.last() == Some(&b'\r') {
        buf.pop();
    }
    if buf.len() > max {
        return Line::TooLong;
    }
    match String::from_utf8(buf) {
        Ok(text) => Line::Text(text),
        Err(_) => Line::NotUtf8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn reads_lines_and_eof() {
        let mut r = Cursor::new(b"ab\r\ncd\n\nlast".to_vec());
        assert_eq!(
            read_bounded_line(&mut r, 8).unwrap(),
            Line::Text("ab".into())
        );
        assert_eq!(
            read_bounded_line(&mut r, 8).unwrap(),
            Line::Text("cd".into())
        );
        assert_eq!(
            read_bounded_line(&mut r, 8).unwrap(),
            Line::Text(String::new())
        );
        assert_eq!(
            read_bounded_line(&mut r, 8).unwrap(),
            Line::Text("last".into())
        );
        assert_eq!(read_bounded_line(&mut r, 8).unwrap(), Line::Eof);
    }

    #[test]
    fn a_line_over_the_cap_is_too_long_and_the_next_line_still_reads() {
        let mut r = Cursor::new(b"123456789\nok\n".to_vec());
        assert_eq!(read_bounded_line(&mut r, 8).unwrap(), Line::TooLong);
        assert_eq!(
            read_bounded_line(&mut r, 8).unwrap(),
            Line::Text("ok".into())
        );
    }

    #[test]
    fn exactly_the_cap_is_fine_and_one_more_is_not() {
        let mut r = Cursor::new(b"12345678\n123456789\n".to_vec());
        assert_eq!(
            read_bounded_line(&mut r, 8).unwrap(),
            Line::Text("12345678".into())
        );
        assert_eq!(read_bounded_line(&mut r, 8).unwrap(), Line::TooLong);
    }

    #[test]
    fn a_huge_line_without_newline_is_too_long_not_buffered() {
        let mut r = Cursor::new(vec![b'x'; 100_000]);
        assert_eq!(read_bounded_line(&mut r, 16).unwrap(), Line::TooLong);
        assert_eq!(read_bounded_line(&mut r, 16).unwrap(), Line::Eof);
    }

    #[test]
    fn invalid_utf8_is_reported() {
        let mut r = Cursor::new(vec![0xff, 0xfe, b'\n']);
        assert_eq!(read_bounded_line(&mut r, 16).unwrap(), Line::NotUtf8);
    }
}
