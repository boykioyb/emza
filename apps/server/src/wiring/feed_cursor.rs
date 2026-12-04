//! The cursors of the feed, of `group.list` (contract 10) and of `project.list` (contract 11), as
//! the client sees them.
//!
//! A feed cursor is `<created_ms>:<thread_id>`, a group cursor `<last_activity_ms>:<group_id>` and a
//! project cursor `<last_activity_ms>:<project_id>`:
//! the whole sort key of the card or group a page ended with, so the next page keeps its place.
//! Clients treat both as opaque. Anything that is not exactly this form, in this canonical
//! spelling, cannot be read and is refused with `INVALID_CURSOR` like a cursor that names nothing.
//! A cursor of the flat list (`<ms>:<0|1>:<id>`) has a third part and does not read as either.

use emza_application::ports::{CreatedCursor, GroupCursor, ProjectCursor};
use emza_domain::ids::{GroupId, ProjectId, ThreadId};

/// `<number>:<rest>` with the number in the one spelling `encode` writes (no `+`, no leading
/// zeros, no `-0`).
fn split(raw: &str) -> Option<(i64, &str)> {
    let (ms, id) = raw.split_once(':')?;
    let ms_value: i64 = ms.parse().ok()?;
    (ms_value.to_string() == ms).then_some((ms_value, id))
}

pub(super) fn encode_created(cursor: &CreatedCursor) -> String {
    format!("{}:{}", cursor.created_ms, cursor.id)
}

pub(super) fn decode_created(raw: &str) -> Option<CreatedCursor> {
    let (created_ms, id) = split(raw)?;
    Some(CreatedCursor {
        created_ms,
        id: ThreadId::parse(id).ok()?,
    })
}

pub(super) fn encode_group(cursor: &GroupCursor) -> String {
    format!("{}:{}", cursor.last_activity_ms, cursor.id)
}

pub(super) fn decode_group(raw: &str) -> Option<GroupCursor> {
    let (last_activity_ms, id) = split(raw)?;
    Some(GroupCursor {
        last_activity_ms,
        id: GroupId::parse(id).ok()?,
    })
}

pub(super) fn encode_project(cursor: &ProjectCursor) -> String {
    format!("{}:{}", cursor.last_activity_ms, cursor.id)
}

pub(super) fn decode_project(raw: &str) -> Option<ProjectCursor> {
    let (last_activity_ms, id) = split(raw)?;
    Some(ProjectCursor {
        last_activity_ms,
        id: ProjectId::parse(id).ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursors_round_trip() {
        for (ms, id) in [
            (1_764_633_600_000, "t-3f9a"),
            (0, "a"),
            (-62_167_219_200_000, "t_1-x"),
        ] {
            let c = CreatedCursor {
                created_ms: ms,
                id: ThreadId::parse(id).expect("id"),
            };
            assert_eq!(decode_created(&encode_created(&c)), Some(c));
            let g = GroupCursor {
                last_activity_ms: ms,
                id: GroupId::parse(id).expect("id"),
            };
            assert_eq!(decode_group(&encode_group(&g)), Some(g));
            let p = ProjectCursor {
                last_activity_ms: ms,
                id: ProjectId::parse(id).expect("id"),
            };
            assert_eq!(decode_project(&encode_project(&p)), Some(p));
        }
        let long = "x".repeat(64);
        assert!(decode_created(&format!("1:{long}")).is_some());
    }

    #[test]
    fn every_malformed_cursor_is_refused() {
        let long = format!("1:{}", "x".repeat(65));
        let cases = [
            "",
            "garbage",
            "t-1",
            "1",
            "1:",
            ":t-1",
            "x:t-1",
            "+5:t-1",
            "007:t-1",
            "-0:t-1",
            " 5:t-1",
            "5 :t-1",
            "99999999999999999999:t-1",
            "1:t 1",
            "1:t:1",
            "1:t/1",
            "1:../x",
            "1:t-é",
            "1:0:t-1",
            &long,
        ];
        for raw in cases {
            assert_eq!(decode_created(raw), None, "{raw:?}");
            assert_eq!(decode_group(raw), None, "{raw:?}");
            assert_eq!(decode_project(raw), None, "{raw:?}");
        }
    }
}
