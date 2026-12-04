//! Frame budget of a paged list: `thread.list` (contract 9), the feeds and `group.list`
//! (contract 10). Titles are up to 512 bytes and a control character costs six bytes once escaped,
//! so even a modest `limit` of items may not fit the 64 KiB frame. The backend returns up to
//! `limit` items, each with the cursor that continues after it; this keeps the longest prefix
//! whose real ack frame fits and points `next_before` at the cursor of the last item kept, so the
//! client simply asks again. Same method as `history::fit`.

use crate::wire;
use emza_protocol::{AckResult, ErrorBody, MAX_FRAME_BYTES, error_code};
use serde::Serialize;

fn frame_len<T: Clone>(
    request_id: &str,
    items: &[T],
    next_before: Option<&str>,
    ack: &impl Fn(Vec<T>, Option<String>) -> AckResult,
) -> usize {
    let result = ack(items.to_vec(), next_before.map(str::to_owned));
    // + 1 for the newline `write_frame` appends.
    serde_json::to_vec(&wire::ack(request_id, result)).map_or(usize::MAX, |v| v.len() + 1)
}

fn too_large() -> ErrorBody {
    ErrorBody {
        code: error_code::INTERNAL.to_owned(),
        message: "list entry is too large for one frame".to_owned(),
        retryable: false,
    }
}

/// The items to send and the `next_before` to send with them. `entries` are the page as the
/// backend gave it, each with the cursor that continues after it; `more` is the backend's word on
/// whether anything follows the last one; `ack` builds the `ack` result (the same one that will be
/// sent, `list_kind` and all) from the items and the cursor, so the measured frame is the real one.
pub(super) fn fit<T: Clone + Serialize>(
    request_id: &str,
    entries: Vec<(T, String)>,
    more: bool,
    ack: impl Fn(Vec<T>, Option<String>) -> AckResult,
) -> Result<(Vec<T>, Option<String>), ErrorBody> {
    if entries.is_empty() {
        return Ok((Vec::new(), None));
    }
    // Skeleton with the longest possible cursor, so choosing `next_before` later cannot grow it.
    let longest = entries
        .iter()
        .map(|(_, cursor)| cursor.as_str())
        .max_by_key(|cursor| cursor.len());
    let skeleton = frame_len(request_id, &[], longest, &ack);
    let room = MAX_FRAME_BYTES.saturating_sub(skeleton);
    let mut used = 0usize;
    let mut keep = 0usize;
    for (item, _) in &entries {
        let size = serde_json::to_vec(item).map_or(usize::MAX, |v| v.len()) + 1; // + comma
        if used.saturating_add(size) > room {
            break;
        }
        used += size;
        keep += 1;
    }
    if keep == 0 {
        return Err(too_large());
    }
    let total = entries.len();
    let cursors: Vec<String> = entries.iter().map(|(_, cursor)| cursor.clone()).collect();
    let mut items: Vec<T> = entries
        .into_iter()
        .take(keep)
        .map(|(item, _)| item)
        .collect();
    // Trimmed: the rest of this page is still ahead. Untrimmed: only what the backend says.
    let mut continues = keep < total || more;
    // The sum above is exact for the fixed JSON layout; verify once, and shed items if it is not.
    loop {
        let cursor = continues.then(|| cursors[items.len() - 1].as_str());
        if frame_len(request_id, &items, cursor, &ack) <= MAX_FRAME_BYTES {
            return Ok((items, cursor.map(str::to_owned)));
        }
        if items.len() <= 1 {
            return Err(too_large());
        }
        items.pop();
        continues = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emza_protocol::{GroupSummary, ThreadSummary};

    fn thread(n: usize, title_len: usize) -> (ThreadSummary, String) {
        (
            ThreadSummary {
                thread_id: format!("t-{n:04}"),
                group_id: "g-1".to_owned(),
                title: "x".repeat(title_len),
                ..ThreadSummary::default()
            },
            format!("1000:0:t-{n:04}"),
        )
    }

    fn threads_ack(items: Vec<ThreadSummary>, next_before: Option<String>) -> AckResult {
        AckResult {
            threads: Some(items),
            next_before,
            ..AckResult::default()
        }
    }

    fn page(count: usize, title_len: usize) -> Vec<(ThreadSummary, String)> {
        (0..count).map(|n| thread(n, title_len)).collect()
    }

    #[test]
    fn a_page_that_fits_is_sent_whole_and_the_cursor_follows_the_backend() {
        let (items, next) = fit("q", page(5, 20), false, threads_ack).expect("fit");
        assert_eq!((items.len(), next), (5, None));
        let (items, next) = fit("q", page(5, 20), true, threads_ack).expect("fit");
        assert_eq!(items.len(), 5);
        assert_eq!(next.as_deref(), Some("1000:0:t-0004"));
    }

    #[test]
    fn an_empty_page_has_no_cursor_even_when_the_backend_claims_more() {
        let (items, next) = fit("q", page(0, 0), true, threads_ack).expect("fit");
        assert!(items.is_empty() && next.is_none());
    }

    #[test]
    fn a_page_over_the_budget_is_trimmed_and_resumes_after_the_last_item_kept() {
        // 40 threads of 4 KiB: far more than one frame.
        let (items, next) = fit("q", page(40, 4 * 1024), false, threads_ack).expect("fit");
        assert!(items.len() < 40 && !items.is_empty(), "{}", items.len());
        assert_eq!(
            next,
            Some(format!("1000:0:t-{:04}", items.len() - 1)),
            "the cursor of the last item kept, though the backend said no more"
        );
        let len = frame_len("q", &items, next.as_deref(), &threads_ack);
        assert!(len <= MAX_FRAME_BYTES, "{len}");
        // One more item would not have fitted.
        let mut more = items.clone();
        more.push(thread(items.len(), 4 * 1024).0);
        assert!(frame_len("q", &more, next.as_deref(), &threads_ack) > MAX_FRAME_BYTES);
    }

    #[test]
    fn a_single_item_that_cannot_fit_is_an_error_not_a_cut_title() {
        let e = fit("q", page(1, 70 * 1024), false, threads_ack).expect_err("too large");
        assert_eq!(e.code, error_code::INTERNAL);
    }

    #[test]
    fn groups_are_fitted_the_same_way() {
        let group = |n: usize| {
            (
                GroupSummary {
                    group_id: format!("g-{n:04}"),
                    title: "\u{1}".repeat(512),
                    created_at: "2026-12-02T00:00:00.000Z".to_owned(),
                    last_activity_at: "2026-12-02T00:00:00.000Z".to_owned(),
                    latest_thread_title: Some("\u{1}".repeat(512)),
                    ..GroupSummary::default()
                },
                format!("1000:g-{n:04}"),
            )
        };
        let ack = |items: Vec<GroupSummary>, next_before: Option<String>| AckResult {
            groups: Some(items),
            next_before,
            ..AckResult::default()
        };
        let entries: Vec<_> = (0..30).map(group).collect();
        let (items, next) = fit("q", entries, false, ack).expect("fit");
        // ~6 KiB each once escaped: a frame holds about ten.
        assert!((5..15).contains(&items.len()), "{}", items.len());
        assert_eq!(next, Some(format!("1000:g-{:04}", items.len() - 1)));
        assert!(frame_len("q", &items, next.as_deref(), &ack) <= MAX_FRAME_BYTES);
    }
}
