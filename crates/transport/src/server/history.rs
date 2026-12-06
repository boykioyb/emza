//! Frame budget of a `thread.history` page (T16c). A run's user text can be 48 KiB after
//! escaping, so a page of `limit` runs may not fit the 64 KiB frame. The backend returns up to
//! `limit` runs; this keeps the longest newest-first prefix whose real ack frame fits, and points
//! `next_before` at the last run kept so the client simply asks again.

use crate::wire;
use emza_protocol::{AckResult, ErrorBody, MAX_FRAME_BYTES, RunSummary, ThreadHistory, error_code};

fn frame_len(request_id: &str, history: &ThreadHistory) -> usize {
    let result = AckResult {
        history: Some(history.clone()),
        ..AckResult::default()
    };
    // + 1 for the newline `write_frame` appends.
    serde_json::to_vec(&wire::ack(request_id, result)).map_or(usize::MAX, |v| v.len() + 1)
}

fn too_large() -> ErrorBody {
    ErrorBody {
        code: error_code::INTERNAL.to_owned(),
        message: "history entry is too large for one frame".to_owned(),
        retryable: false,
    }
}

pub(super) fn fit(request_id: &str, page: ThreadHistory) -> Result<ThreadHistory, ErrorBody> {
    let ThreadHistory {
        mut runs,
        next_before,
    } = page;
    if runs.is_empty() {
        return Ok(ThreadHistory {
            runs,
            next_before: None,
        });
    }
    // Skeleton with the longest possible cursor, so choosing `next_before` later cannot grow it.
    let longest = runs
        .iter()
        .map(|r| r.run_id.as_str())
        .max_by_key(|id| id.len())
        .map(str::to_owned);
    let skeleton = frame_len(
        request_id,
        &ThreadHistory {
            runs: Vec::new(),
            next_before: longest,
        },
    );
    let room = MAX_FRAME_BYTES.saturating_sub(skeleton);
    let mut used = 0usize;
    let mut keep = 0usize;
    for run in &runs {
        let size = serde_json::to_vec(run).map_or(usize::MAX, |v| v.len()) + 1; // + comma
        if used.saturating_add(size) > room {
            break;
        }
        used += size;
        keep += 1;
    }
    if keep == 0 {
        return Err(too_large());
    }
    let trimmed = keep < runs.len();
    runs.truncate(keep);
    let next_before = if trimmed {
        runs.last().map(|r: &RunSummary| r.run_id.clone())
    } else {
        next_before
    };
    let mut out = ThreadHistory { runs, next_before };
    // The sum above is exact for the fixed JSON layout; verify once, and shed runs if it is not.
    while frame_len(request_id, &out) > MAX_FRAME_BYTES {
        if out.runs.len() <= 1 {
            return Err(too_large());
        }
        out.runs.pop();
        out.next_before = out.runs.last().map(|r| r.run_id.clone());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use emza_protocol::{
        ATTACHMENT_MAX_PER_MESSAGE_CEILING, AttachmentSummary, RunStatus, ThreadHistory,
    };

    /// The longest message a run can have: 48 KiB of text after escaping (24 576 quotes) and the
    /// most attachments a daemon may take, each with the longest name (255 quotes).
    fn worst_run(n: usize) -> RunSummary {
        RunSummary {
            run_id: format!("t-{}:r-{n:032x}", "f".repeat(32)),
            state: RunStatus::Completed,
            user_text: Some("\"".repeat(24_576)),
            created_at: "2026-12-03T10:00:00.000Z".to_owned(),
            last_seq: u64::MAX,
            duration_ms: Some(u64::MAX),
            attachments: (0..ATTACHMENT_MAX_PER_MESSAGE_CEILING)
                .map(|i| AttachmentSummary {
                    attachment_id: format!("a-{i:032x}"),
                    name: "\"".repeat(255),
                    size: 1_073_741_824,
                    media_type: Some(format!("a/{}", "b".repeat(125))),
                    sha256: "f".repeat(64),
                })
                .collect(),
            snapshot: None,
        }
    }

    #[test]
    fn a_page_with_the_biggest_possible_message_is_served_with_that_message_alone() {
        let page = ThreadHistory {
            runs: vec![worst_run(1), worst_run(2), worst_run(3)],
            next_before: Some("t-x:r-more".to_owned()),
        };
        // A request id as long as a client could reasonably make one.
        let served = fit(&"q".repeat(64), page).expect("the first message alone fits");
        assert_eq!(served.runs.len(), 1, "one such message fills a frame");
        assert_eq!(served.runs[0].attachments.len(), 16);
        assert_eq!(
            served.next_before.as_deref(),
            Some(served.runs[0].run_id.as_str()),
            "the client asks again from there"
        );
        assert!(frame_len(&"q".repeat(64), &served) <= MAX_FRAME_BYTES);
    }
}
