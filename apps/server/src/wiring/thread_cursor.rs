//! The cursor of `thread.list` (contract 9), as the client sees it: `before` and `next_before`.
//!
//! Wire form `<last_activity_ms>:<0|1>:<thread_id>` (`1` = child). It is the whole sort key of the
//! thread the page ended with, so the next page keeps its place when that thread moves or newer
//! threads appear. Clients treat it as opaque. Anything that is not exactly this form, in this
//! canonical spelling, is refused with [`invalid`]: one answer for every way a cursor can be wrong.

use emza_application::ports::ThreadCursor;
use emza_domain::ids::ThreadId;
use emza_protocol::ErrorBody;

pub(super) fn encode(cursor: &ThreadCursor) -> String {
    format!(
        "{}:{}:{}",
        cursor.last_activity_ms,
        u8::from(cursor.is_child),
        cursor.id
    )
}

pub(super) fn decode(raw: &str) -> Option<ThreadCursor> {
    let mut parts = raw.splitn(3, ':');
    let (ms, kind, id) = (parts.next()?, parts.next()?, parts.next()?);
    let last_activity_ms: i64 = ms.parse().ok()?;
    // `+5`, `007` and `-0` parse but are not what `encode` writes: refuse every other spelling.
    if last_activity_ms.to_string() != ms {
        return None;
    }
    let is_child = match kind {
        "0" => false,
        "1" => true,
        _ => return None,
    };
    Some(ThreadCursor {
        last_activity_ms,
        is_child,
        id: ThreadId::parse(id).ok()?,
    })
}

/// Same sentence for a malformed cursor and for one that names no thread (or one of another
/// group): the caller learns nothing about which.
pub(super) fn invalid() -> ErrorBody {
    super::failure("invalid_request", emza_protocol::INVALID_CURSOR, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cursor(ms: i64, is_child: bool, id: &str) -> ThreadCursor {
        ThreadCursor {
            last_activity_ms: ms,
            is_child,
            id: ThreadId::parse(id).expect("id"),
        }
    }

    #[test]
    fn a_cursor_round_trips() {
        for c in [
            cursor(1_764_633_600_000, false, "t-3f9a"),
            cursor(0, true, "t_child-1"),
            cursor(-62_167_219_200_000, false, "a"),
            cursor(i64::MAX, true, &"x".repeat(64)),
        ] {
            assert_eq!(decode(&encode(&c)), Some(c));
        }
    }

    #[test]
    fn every_malformed_cursor_is_refused() {
        let id64 = "x".repeat(64);
        let id65 = "x".repeat(65);
        let long = format!("1:0:{id65}");
        let cases = [
            "",
            "garbage",
            "t-1",
            "1:0",
            "1:0:",
            ":0:t-1",
            "1::t-1",
            "1:2:t-1",
            "1:00:t-1",
            "1:true:t-1",
            "x:0:t-1",
            "+5:0:t-1",
            "007:0:t-1",
            "-0:0:t-1",
            " 5:0:t-1",
            "5 :0:t-1",
            "99999999999999999999:0:t-1",
            "1:0:t 1",
            "1:0:t:1",
            "1:0:t/1",
            "1:0:../x",
            "1:0:t-é",
            &long,
        ];
        for raw in cases {
            assert_eq!(decode(raw), None, "{raw:?} must be refused");
        }
        assert!(decode(&format!("1:0:{id64}")).is_some());
    }

    #[test]
    fn the_refusal_is_one_fixed_sentence() {
        let e = invalid();
        assert_eq!(
            (e.code.as_str(), e.message.as_str(), e.retryable),
            ("invalid_request", "invalid cursor", false)
        );
    }
}
