//! The `demo` scenario: what the owner sees when the desktop is opened by hand
//! (`scripts/dev-desktop.sh` without `--check`). A fixed, offline script of three turns, one per
//! `Start` the provider process receives (then it starts over), so a conversation is not one
//! short sentence: Markdown with headings, lists, bold, inline code and a code block, and several
//! tool calls. Nothing random, nothing read from the network; the text is made up for the demo.

use crate::scenario::Step;

/// A piece of one turn, in the order it happens.
enum Part {
    /// Streamed as deltas of a few words each.
    Text(&'static str),
    /// A tool call (name, how long it takes in ms).
    Tool(&'static str, u64),
}

const TURN_OVERVIEW: &[Part] = &[
    Part::Text("Mình xem qua luồng kết nối lại của daemon trước.\n\n"),
    Part::Tool("Read", 60),
    Part::Tool("Grep", 45),
    Part::Text(
        "## Kết nối lại hoạt động thế nào\n\n\
Khi mất kết nối, client **không bịa** sự kiện nào. Nó làm theo ba bước:\n\n\
- Báo `Disconnected`, rồi `Reconnecting`.\n\
- Mở lại socket và gửi `run.subscribe` với `since_seq` là số thứ tự cuối cùng đã nhận.\n\
- Nhận phần còn lại, **liền mạch từ `since_seq + 1`**, hoặc `replay_unavailable` nếu daemon không còn giữ phần đó.\n\n\
Điểm cần nhớ: `seq` do daemon gán, client chỉ kiểm tra tính liên tục.\n",
    ),
];

const TURN_CODE: &[Part] = &[
    Part::Text("Được, mình thêm phần kiểm tra và chạy thử.\n\n"),
    Part::Tool("Read", 50),
    Part::Tool("Edit", 80),
    Part::Tool("Bash", 120),
    Part::Text(
        "Đây là hàm kiểm tra tính liên tục của `seq`:\n\n\
```rust\n\
fn is_contiguous(seqs: &[u64]) -> bool {\n\
    seqs.windows(2).all(|pair| pair[1] == pair[0] + 1)\n\
}\n\
```\n\n\
Các bước tiếp theo:\n\n\
1. Chạy `cargo test -p emza-client`.\n\
2. Chạy `scripts/e2e-slice.sh --real` và đọc mục `[restart]`.\n\
3. Ghi kết quả vào `STATUS.md`.\n",
    ),
];

const TURN_SUMMARY: &[Part] = &[
    Part::Tool("Bash", 90),
    Part::Text(
        "### Kết luận\n\n\
Test **đã qua**, không có sự kiện nào bị mất hay lặp lại.\n\n\
> Lưu ý: số đo chỉ trên một máy và một luồng, nên chưa nói được gì về tải thật.\n\n\
Việc còn lại:\n\n\
- Kiểm `replay_unavailable` khi daemon đã dọn bộ đệm.\n\
- Xem lại thông báo cho người dùng khi kết nối lại quá lâu.\n",
    ),
];

/// The three turns, in the order they are played.
const TURNS: [&[Part]; 3] = [TURN_OVERVIEW, TURN_CODE, TURN_SUMMARY];

/// Gap between two deltas, and how many words go into one.
const DELTA_GAP_MS: u64 = 35;
const WORDS_PER_DELTA: usize = 2;
const USAGE_PER_TURN: [(u64, u64); 3] = [(1480, 310), (1920, 355), (2310, 180)];

/// Turn `turn` (0-based; it wraps after the last one) as a script of (due ms, step).
pub fn script(turn: usize) -> Vec<(u64, Step)> {
    let index = turn % TURNS.len();
    let mut steps = vec![(0, Step::Started)];
    let mut at = 20;
    for part in TURNS[index] {
        match part {
            Part::Text(text) => {
                for chunk in chunks(text) {
                    steps.push((at, Step::Delta(chunk)));
                    at += DELTA_GAP_MS;
                }
            }
            Part::Tool(name, duration_ms) => {
                steps.push((at, Step::ToolStarted((*name).to_owned())));
                at += duration_ms;
                steps.push((
                    at,
                    Step::ToolFinished {
                        tool: (*name).to_owned(),
                        duration_ms: *duration_ms,
                    },
                ));
                at += DELTA_GAP_MS;
            }
        }
    }
    let (input, output) = USAGE_PER_TURN[index];
    steps.push((at, Step::Usage { input, output }));
    steps.push((at + 10, Step::Completed));
    steps
}

/// `text` cut into pieces of a few words, whitespace kept, so that the pieces joined are `text`.
fn chunks(text: &str) -> Vec<String> {
    let words: Vec<&str> = text.split_inclusive(char::is_whitespace).collect();
    words
        .chunks(WORDS_PER_DELTA)
        .map(|group| group.concat())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_of(steps: &[(u64, Step)]) -> String {
        steps
            .iter()
            .filter_map(|(_, step)| match step {
                Step::Delta(text) => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn chunks_joined_are_the_text() {
        for text in ["", "a", "a b  c\n\nd e f g h\n", "  leading and trailing  "] {
            assert_eq!(chunks(text).concat(), text, "{text:?}");
        }
        assert!(chunks("a b c d e f g").iter().all(|c| !c.is_empty()));
    }

    #[test]
    fn every_turn_is_ordered_and_ends_once() {
        for turn in 0..TURNS.len() {
            let steps = script(turn);
            assert!(
                steps.windows(2).all(|pair| pair[0].0 <= pair[1].0),
                "turn {turn}: due times never go back"
            );
            assert_eq!(steps[0].1, Step::Started);
            assert_eq!(steps.last().map(|(_, s)| s), Some(&Step::Completed));
            let completed = steps
                .iter()
                .filter(|(_, s)| matches!(s, Step::Completed))
                .count();
            assert_eq!(completed, 1);
            // A tool that starts also finishes, one at a time.
            let mut open = 0i32;
            for (_, step) in &steps {
                match step {
                    Step::ToolStarted(_) => open += 1,
                    Step::ToolFinished { .. } => open -= 1,
                    _ => {}
                }
                assert!((0..=1).contains(&open), "turn {turn}: tools do not overlap");
            }
            assert_eq!(open, 0, "turn {turn}");
        }
    }

    #[test]
    fn the_turns_show_the_markdown_the_owner_needs_to_see() {
        let all: String = (0..TURNS.len()).map(|t| text_of(&script(t))).collect();
        for must in ["## ", "### ", "- ", "1. ", "**", "`", "```rust", "> "] {
            assert!(all.contains(must), "the demo never shows {must:?}");
        }
        let tools = |turn| {
            script(turn)
                .iter()
                .filter(|(_, s)| matches!(s, Step::ToolStarted(_)))
                .count()
        };
        assert!(tools(0) >= 2 && tools(1) >= 3 && tools(2) >= 1);
    }

    #[test]
    fn the_turns_differ_and_wrap_around() {
        assert_ne!(text_of(&script(0)), text_of(&script(1)));
        assert_ne!(text_of(&script(1)), text_of(&script(2)));
        assert_eq!(script(0), script(TURNS.len()));
        assert_eq!(script(1), script(TURNS.len() + 1));
    }

    #[test]
    fn a_turn_is_short_enough_to_watch_and_long_enough_to_stream() {
        for turn in 0..TURNS.len() {
            let steps = script(turn);
            let end = steps.last().map(|(due, _)| *due).unwrap_or(0);
            assert!((1_200..6_000).contains(&end), "turn {turn} takes {end} ms");
            let deltas = steps
                .iter()
                .filter(|(_, s)| matches!(s, Step::Delta(_)))
                .count();
            assert!(deltas >= 15, "turn {turn} streams in {deltas} pieces");
        }
    }
}
