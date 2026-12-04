//! Thread and group titles: what the UI accepts, what it sends, what it shows.
//!
//! The daemon takes a title that is not empty after trimming and at most [`MAX_BYTES`] bytes
//! (`emza_storage::MAX_TITLE_BYTES`). The UI is stricter on what a person sees: at most
//! [`LIMIT`] graphemes, no control or invisible format characters (a bidi override would spoof a
//! row), and NFC, so a title typed in decomposed form matches one typed composed.

use std::borrow::Cow;

use rune::TextEdit;
use unicode_normalization::char::{is_combining_mark, is_public_assigned};
use unicode_normalization::{UnicodeNormalization, is_nfc};
use unicode_segmentation::UnicodeSegmentation;

use crate::i18n::t;

/// Most graphemes of a title.
pub const LIMIT: usize = 200;
/// Most bytes of a title the daemon takes.
pub const MAX_BYTES: usize = 512;

pub fn nfc(text: &str) -> Cow<'_, str> {
    if is_nfc(text) {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(text.nfc().collect())
    }
}

/// Unicode `Cf` format characters. ZWNJ/ZWJ stay allowed inside grapheme clusters (emoji like
/// 👨‍👩‍👧‍👦 need them); every other `Cf` is rejected in titles.
fn cf(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{110BD}'
            | '\u{110CD}'
            | '\u{13430}'..='\u{1343F}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0001}'
            | '\u{E0020}'..='\u{E007F}'
    )
}

fn format_char(c: char) -> bool {
    cf(c) && !matches!(c, '\u{200C}' | '\u{200D}')
}

fn visible(c: char) -> bool {
    !c.is_control()
        && !c.is_whitespace()
        && !cf(c)
        && !matches!(c, '\u{2028}' | '\u{2029}')
        && !is_combining_mark(c)
        && is_public_assigned(c)
}

/// Whether `title` (already trimmed) can be a title: something visible, no control or format
/// characters, within both limits.
pub fn valid(title: &str) -> bool {
    !title.is_empty()
        && title.len() <= MAX_BYTES
        && title.graphemes(true).count() <= LIMIT
        && title
            .chars()
            .all(|c| !c.is_control() && !format_char(c) && !matches!(c, '\u{2028}' | '\u{2029}'))
        && title.chars().any(visible)
}

/// The text of a title field as it will be sent: trimmed, NFC.
pub fn clean(text: &str) -> String {
    nfc(text.trim()).into_owned()
}

/// Cuts `text` to at most `bytes` bytes and [`LIMIT`] graphemes, at a grapheme boundary.
pub fn cut(text: &str, bytes: usize) -> &str {
    let mut end = 0;
    for (i, g) in text.grapheme_indices(true).take(LIMIT) {
        if i + g.len() > bytes {
            break;
        }
        end = i + g.len();
    }
    &text[..end]
}

/// The title a message starts a thread with (the composer of a feed): its first line that has
/// anything visible, NFC, cut to the limits. `None` when no line has.
pub fn from_message(message: &str) -> Option<String> {
    let line = message
        .lines()
        .map(|l| nfc(l.trim()).into_owned())
        .find(|l| l.chars().any(visible))?;
    let plain: String = line
        .chars()
        .filter(|c| !c.is_control() && !format_char(*c))
        .collect();
    let title = cut(plain.trim(), MAX_BYTES).trim_end().to_owned();
    valid(&title).then_some(title)
}

/// Cuts a title field to the limits as it is typed or pasted (the kit field has no `max_len`, and
/// the core one counts scalars, not what the user sees). An IME composition is left alone until it
/// is committed. Returns whether it cut.
pub fn clamp(edit: &mut TextEdit) -> bool {
    if edit.is_composing() {
        return false;
    }
    let kept = cut(&edit.text, MAX_BYTES).len();
    if kept >= edit.text.len() {
        return false;
    }
    let caret = edit.focus.min(kept);
    edit.text.truncate(kept);
    edit.set_caret(caret);
    true
}

/// A title from the daemon as a row shows it: control and format characters become spaces, it is
/// cut at the limits, an empty one reads "(không tên)".
pub fn display(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|c| {
            if c.is_control() || format_char(c) || matches!(c, '\u{2028}' | '\u{2029}') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let kept = cut(cleaned.trim(), MAX_BYTES).trim();
    if kept.is_empty() {
        t("workspace.title.untitled").to_owned()
    } else {
        kept.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_controls_formats_and_invisible_only_text() {
        for bad in [
            "",
            "\n",
            "\0",
            "a\u{202E}b",
            "\u{200B}",
            "\u{00AD}",
            "\u{2060}hidden",
        ] {
            assert!(!valid(bad), "{bad:?}");
        }
        assert!(valid("Thiết kế 日本語"));
        assert!(valid("👨‍👩‍👧‍👦"), "ZWJ inside an emoji is allowed");
    }

    #[test]
    fn both_limits_apply_graphemes_and_bytes() {
        // 200 Vietnamese letters of 3 bytes each: within 200 graphemes, over the daemon's 512 bytes.
        let long = "ệ".repeat(200);
        assert_eq!(long.graphemes(true).count(), 200);
        assert!(long.len() > MAX_BYTES);
        assert!(!valid(&long));
        assert!(valid(&"ệ".repeat(170)));
        assert!(!valid(&"a".repeat(LIMIT + 1)), "201 graphemes");
        assert!(valid(&"a".repeat(LIMIT)));
    }

    #[test]
    fn cut_stops_at_a_grapheme_boundary_within_both_limits() {
        let long = "ệ".repeat(300);
        let kept = cut(&long, MAX_BYTES);
        assert_eq!(kept.chars().count(), MAX_BYTES / 3);
        assert!(kept.len() <= MAX_BYTES);
        let emoji = "👨‍👩‍👧‍👦";
        let many = emoji.repeat(50);
        let kept = cut(&many, MAX_BYTES);
        assert!(kept.len() <= MAX_BYTES);
        assert_eq!(
            kept.len() % emoji.len(),
            0,
            "never in the middle of an emoji"
        );
        assert_eq!(cut("ngắn", MAX_BYTES), "ngắn");
    }

    #[test]
    fn a_message_title_is_its_first_visible_line_in_nfc() {
        let nfd: String = "Thiết kế".nfd().collect();
        assert_ne!(nfd, "Thiết kế");
        assert_eq!(
            from_message(&format!("\n  \n {nfd}  \nphần còn lại")).as_deref(),
            Some("Thiết kế")
        );
        assert_eq!(from_message("\n\u{200B}\n"), None, "nothing visible");
        assert_eq!(from_message(""), None);
        let title = from_message(&format!("{}\nhai", "ệ".repeat(400))).expect("a title");
        assert!(title.len() <= MAX_BYTES && valid(&title));
    }

    #[test]
    fn clamp_cuts_a_pasted_title_and_keeps_the_caret_in_range() {
        let mut edit = TextEdit::new("ệ".repeat(300));
        assert!(clamp(&mut edit));
        assert!(edit.text.len() <= MAX_BYTES);
        assert!(edit.focus <= edit.text.len());
        assert!(!clamp(&mut edit), "within the limits: nothing to cut");
    }

    #[test]
    fn a_daemon_title_cannot_spoof_a_row() {
        assert_eq!(display("ab\u{202E}cd\u{200B}e\nf"), "ab cd e f");
        assert_eq!(display("\u{202E}"), "(không tên)");
        assert_eq!(display("  gọn  "), "gọn");
    }
}
