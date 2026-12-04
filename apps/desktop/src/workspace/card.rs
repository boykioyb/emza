//! A thread as the feed of a group shows it (Lô 15, after the Rune opencode demo's session list):
//! one line, the title, then dimmed how many replies and child threads it has, and at the right
//! how long ago it last had news ("3 hours", "1 day", one short style since Lô 17); "answering"
//! shows while the newest reply is still being written. The group it was made in ("Older",
//! "Yesterday", "Today") is the heading above its first row ([`bucket_heading`]), not part of the row. The whole row is the press target, and its accessible name
//! says everything it shows and the time it was made. Among the messages of a root thread a child
//! thread is a link-like row ([`view_in_thread`]).

use emza_design_system::components::{Icon, MessageBubble};
use emza_design_system::{Theme, icons, radius, size, space};
use jiff::Timestamp;
use rune::{El, Tx, el, row, text};

use super::state::Card;
use super::time;
use crate::i18n::{t, t_args};
use crate::shell::state::State;

/// Height of a child thread's line in a thread (Lô 21).
const CHIP_HEIGHT: f32 = 26.0;

/// Height of a row of the feed (Lô 17: it was the density's 34), as the demo's session rows are; with
/// the list's 4 pt above and below it, one row takes [`ROW_PITCH`]. Above the 28 pt hit target.
pub const ROW_HEIGHT: f32 = 32.0;

/// What one row of the feed takes in its list: the row and its padding.
pub const ROW_PITCH: f32 = ROW_HEIGHT + 2.0 * space::XS;

/// Key of a card's element.
pub fn key(id: &str) -> String {
    format!("card-{id}")
}

/// Key of the row of a virtualised list that holds the card (not the card: both would otherwise
/// carry one key, and a key lookup would find the unnamed row first).
pub fn row_key(id: &str) -> String {
    format!("row-card-{id}")
}

/// "3 reply": what a count says. `None` when the daemon did not tell it, and when it is zero: a card
/// does not say "0 reply" (Lô 13). Child threads are not counted on screen (ADR-0027).
fn count(n: Option<u64>) -> Option<String> {
    n.filter(|n| *n > 0)
        .map(|n| t_args("workspace.card.reply_count", &[("count", &n.to_string())]))
}

/// What the card says to assistive tech: title, replies, when it was made, how long ago it last had news (the time the row shows at its right: a name that
/// leaves out a visible text fails voice control), state.
pub fn name(card: &Card, now: Timestamp) -> String {
    let mut parts = vec![card.title.clone()];
    parts.extend(count(card.run_count));
    if let Some(day) = card
        .created_at
        .as_deref()
        .and_then(|at| time::day_label(at, now))
    {
        parts.push(t_args(
            "workspace.card.created",
            &[("day", &day.to_lowercase())],
        ));
    }
    // A short time is said as the row shows it, with "ago" after a count ("3 hours ago"): the name
    // contains what the row shows.
    if let Some(at) = elapsed(card, now) {
        parts.push(t_args("workspace.card.active", &[("when", &at.said())]));
    }
    if card.answering() {
        parts.push(t("workspace.card.answering").to_owned());
    }
    parts.join(", ")
}

/// The dimmed count after the title of a feed row: "2 reply", empty when it has none.
pub fn counts(card: &Card) -> String {
    count(card.run_count).unwrap_or_default()
}

/// The time at the right of a feed row: how long ago the thread last had news (its newest reply),
/// else how long ago it was made.
pub fn ago(card: &Card, now: Timestamp) -> Option<String> {
    news_at(card).and_then(|at| time::ago(at, now))
}

/// [`ago`] before it is put in words.
fn elapsed(card: &Card, now: Timestamp) -> Option<time::Ago> {
    news_at(card).and_then(|at| time::elapsed(at, now))
}

/// When the thread last had news: its newest reply, else its creation.
fn news_at(card: &Card) -> Option<&str> {
    card.last_activity_at
        .as_deref()
        .or(card.created_at.as_deref())
}

/// The heading to put above `card` in the feed (Lô 17): the group it was made in ("Older",
/// "Yesterday", "Today"), when `prev` (the row above it) is in another group or there is none. A card with
/// no usable creation time has no heading. The rows are oldest first, so the groups come in order.
pub fn bucket_heading(prev: Option<&Card>, card: &Card, now: Timestamp) -> Option<&'static str> {
    let own = time::bucket(card.created_at.as_deref()?, now)?;
    let above = prev
        .and_then(|prev| prev.created_at.as_deref())
        .and_then(|at| time::bucket(at, now));
    (above != Some(own)).then(|| own.label())
}

/// The row of the feed. `cursor`: the keyboard's row of its list (the list is the one Tab stop;
/// ↑/↓ move the cursor, Enter opens it).
pub fn view(card: &Card, theme: &Theme, now: Timestamp, cursor: bool) -> El {
    let f = theme.fonts();
    let counts = counts(card);
    let mut line = row()
        .key(key(&card.id))
        .role("group")
        .label(name(card, now))
        .w_full()
        .min_h(ROW_HEIGHT)
        .px(space::MD)
        .py(space::XS)
        .gap(space::SM)
        .items_center()
        .radius(radius::MD)
        .child(
            text(card.title.clone())
                .key("title")
                .font(f.ui_medium)
                .color(theme.text)
                .truncate()
                .shrink()
                .a11y_hidden(),
        );
    if !counts.is_empty() {
        line = line.child(
            text(counts)
                .key("meta")
                .font(f.ui)
                .color(theme.text_secondary)
                .a11y_hidden(),
        );
    }
    if card.answering() {
        line = line.child(
            // Announced when it appears and goes: the row's name changes with it, but a row
            // without the focus does not announce its name.
            text(t("workspace.card.answering"))
                .key("answering")
                .role("status")
                .font(f.caption)
                .color(theme.accent_text),
        );
    }
    line = line.child(el().grow(1.0).min_w(0.0));
    if let Some(ago) = ago(card, now) {
        line = line.child(
            text(ago)
                .key("when")
                .font(f.ui)
                .color(theme.text_secondary)
                .a11y_hidden(),
        );
    }
    let id = card.id.clone();
    let mut line = theme
        .kit()
        .interactive(line)
        .on_press_tx(move |s: &mut State, tx: &mut Tx| super::nav::open_thread(s, tx, &id));
    if cursor {
        // The ring of the keyboard's row: the Emza focus ring (2 pt offset), drawn only while the
        // feed's list holds focus **from the keyboard** (not on open, not after a click).
        line = line.focus_ring_for(super::nav::FEED_LIST, theme.focus_width(), 2.0, theme.focus);
    }
    line
}

/// What a child thread's line says after its title (Lô 21): "no messages yet" for none, "N replies" for
/// some, with "· last HH:MM" (when it last had news, `last_activity_at`) once it has some. A figure the
/// daemon did not tell is left out; nothing is written as a 0 it did not report.
pub fn chip_meta(card: &Card, now: Timestamp) -> Option<String> {
    let last = card
        .last_activity_at
        .as_deref()
        .and_then(|at| time::when(at, now));
    match (card.run_count, last) {
        (Some(0), _) => Some(t("workspace.card.chip.empty").to_owned()),
        (Some(runs), Some(at)) => Some(t_args(
            "workspace.card.chip.replies_last",
            &[("count", &runs.to_string()), ("at", &at)],
        )),
        (Some(runs), None) => Some(t_args(
            "workspace.card.chip.replies",
            &[("count", &runs.to_string())],
        )),
        (None, Some(at)) => Some(t_args("workspace.card.chip.last", &[("at", &at)])),
        (None, None) => None,
    }
}

/// What a child thread's line says to assistive tech: the title, what the line shows after it, and
/// that it is being answered.
pub fn chip_name(card: &Card, now: Timestamp) -> String {
    let mut parts = vec![card.title.clone()];
    parts.extend(chip_meta(card, now));
    if card.answering() {
        parts.push(t("workspace.card.answering").to_owned());
    }
    parts.join(", ")
}

/// How far a child thread's line reaches out on each side of its content (Lô 21): the hover fill has
/// that much room, and the line is pulled left by it so its icon stays in the messages' text column.
pub const LINK_PAD: f32 = 6.0;

/// A child thread among the messages of a thread (Lô 15, a chip in Lô 20, a flat link since Lô 21, as
/// Slack's "N replies" line): no border and no fill, 26 high, "↳" and the title in bold in the link
/// colour, what it holds dimmed ("no messages yet", "2 replies · last 09:03"); under the pointer or the
/// keyboard a faint fill and "Xem thread ›". A Tab stop of its own, opened with Enter or Space as well
/// as a press (the transcript is one list of messages, not a list with a cursor). The caller lines its
/// icon up with the messages' text (`MessageBubble::INDENT`, less [`LINK_PAD`]). It does not name who
/// answered, as Slack's does with avatars: the summary of a thread does not say.
pub fn view_in_thread(card: &Card, theme: &Theme, now: Timestamp) -> El {
    let f = theme.fonts();
    let weak = theme.kit().c.std_text;
    let mut line = row()
        .key(key(&card.id))
        .role("group")
        .label(chip_name(card, now))
        // As wide as its content, and no wider than the reading column (the title is cut).
        .min_w(0.0)
        .shrink()
        .max_w(size::THREAD_COLUMN - MessageBubble::INDENT + 2.0 * LINK_PAD)
        .min_h(CHIP_HEIGHT)
        .px(LINK_PAD)
        .gap(space::SM)
        .items_center()
        .radius(radius::MD)
        .hover_group()
        .child(
            Icon::new(&icons::CORNER_DOWN_RIGHT)
                .size(14.0)
                .color(theme.link)
                .view(theme)
                .key("hook"),
        )
        .child(
            text(card.title.clone())
                .key("title")
                .font(f.link)
                .color(theme.link)
                .truncate()
                .shrink()
                .a11y_hidden(),
        );
    if let Some(meta) = chip_meta(card, now) {
        line = line.child(text(meta).key("meta").font(f.ui).color(weak).a11y_hidden());
    }
    if card.answering() {
        line = line.child(
            // Announced when it appears and goes: the line's name changes with it, but a line
            // without the focus does not announce its name.
            text(t("workspace.card.answering"))
                .key("answering")
                .role("status")
                .font(f.caption)
                .color(theme.accent_text),
        );
    }
    let id = card.id.clone();
    let open = id.clone();
    theme
        .kit()
        .interactive(
            line.child(
                // Under the pointer or the keyboard only; it takes its room at rest, so the line
                // does not change size when it shows.
                row()
                    .key("open-hint")
                    .gap(space::XS)
                    .items_center()
                    .a11y_hidden()
                    .group_opacity(0.0, 1.0)
                    .child(
                        text(t("workspace.card.open_thread"))
                            .font(f.ui)
                            .color(weak)
                            .a11y_hidden(),
                    )
                    .child(
                        Icon::new(&icons::CHEVRON_RIGHT)
                            .size(14.0)
                            .color(weak)
                            .view(theme),
                    ),
            ),
        )
        .on_press_tx(move |s: &mut State, tx: &mut Tx| super::nav::open_thread(s, tx, &open))
        .focusable(true)
        .focus_ring(theme.focus_width(), 2.0, theme.focus)
        .on_key(move |s: &mut State, ev: &rune::KeyEvent, tx: &mut Tx| {
            let space = matches!(&ev.key, rune::Key::Text(t) if t == " ");
            if matches!(ev.key, rune::Key::Enter) || space {
                super::nav::open_thread(s, tx, &id);
                return true;
            }
            false
        })
}

#[cfg(test)]
mod tests {
    use emza_protocol::RunStatus;

    use super::*;

    fn card() -> Card {
        Card {
            id: "t-1".into(),
            group_id: "g-1".into(),
            parent_id: None,
            title: "Báo cáo".into(),
            created_at: Some("2026-11-20T08:00:00Z".into()),
            last_activity_at: Some("2026-12-01T09:00:00Z".into()),
            run_count: Some(2),
            child_count: Some(0),
            last_run_state: None,
        }
    }

    fn now() -> Timestamp {
        time::parse("2026-12-01T10:00:00Z").expect("now")
    }

    #[test]
    fn counts_leave_out_zero_and_unknown() {
        let mut c = card();
        assert_eq!(counts(&c), "2 replies");
        // Child threads are not counted on screen (ADR-0027), whatever the card has.
        c.child_count = Some(3);
        assert_eq!(counts(&c), "2 replies");
        assert!(
            !name(&c, now()).contains("thread con"),
            "{}",
            name(&c, now())
        );
        c.run_count = Some(0);
        assert_eq!(counts(&c), "");
        c.run_count = None;
        assert_eq!(counts(&c), "");
    }

    #[test]
    fn the_time_at_the_right_is_the_last_activity_else_the_creation() {
        let mut c = card();
        assert_eq!(ago(&c, now()).as_deref(), Some("1 hour"), "last news");
        c.last_activity_at = None;
        // Eleven days ago by the calendar: a date, not a count of days.
        assert_eq!(
            ago(&c, now()).as_deref(),
            Some("20-11"),
            "else its creation"
        );
        c.created_at = None;
        assert_eq!(ago(&c, now()), None, "nothing known, nothing said");
    }

    #[test]
    fn a_heading_is_for_the_first_row_of_a_group_only() {
        // now is 2026-12-01 10:00 UTC; the zone is the machine's, so the stamps stay far from midnight.
        let first = card(); // 2026-11-20, older
        let mut same = card();
        same.id = "t-2".into();
        same.created_at = Some("2026-11-27T08:30:00Z".into()); // also older
        let mut yesterday = card();
        yesterday.id = "t-3".into();
        yesterday.created_at = Some("2026-11-30T08:00:00Z".into());
        let mut today = card();
        today.id = "t-4".into();
        today.created_at = Some("2026-12-01T09:30:00Z".into());
        assert_eq!(
            bucket_heading(None, &first, now()),
            Some("Older"),
            "the first row has one"
        );
        assert_eq!(
            bucket_heading(Some(&first), &same, now()),
            None,
            "two older days share one heading, not one each"
        );
        assert_eq!(
            bucket_heading(Some(&same), &yesterday, now()),
            Some("Yesterday")
        );
        assert_eq!(
            bucket_heading(Some(&yesterday), &today, now()),
            Some("Today")
        );
        let mut unknown = card();
        unknown.created_at = None;
        assert_eq!(
            bucket_heading(Some(&first), &unknown, now()),
            None,
            "no time, no heading"
        );
    }

    #[test]
    fn the_name_says_what_the_row_shows_and_when_it_was_made() {
        let mut c = card();
        c.last_run_state = Some(RunStatus::Streaming);
        let name = name(&c, now());
        assert!(name.starts_with("Báo cáo, 2 replies, "), "{name}");
        assert!(name.contains("created "), "{name}");
        assert!(name.contains("active 1 hour ago"), "{name}");
        // The visible short time is inside what the name says.
        assert!(name.contains(&ago(&c, now()).expect("a time")), "{name}");
    }

    #[test]
    fn a_child_threads_line_says_what_it_holds_and_leaves_out_what_is_not_known() {
        let mut c = card();
        c.last_activity_at = Some("2026-12-01T09:03:00Z".into());
        let at = time::when("2026-12-01T09:03:00Z", now()).expect("a time");
        // Some replies: how many, and when it last had news.
        c.run_count = Some(2);
        assert_eq!(
            chip_meta(&c, now()),
            Some(format!("2 replies · last {at}")),
            "replies and the time of the last"
        );
        // None yet: that, and no time (nothing happened since it was made).
        c.run_count = Some(0);
        assert_eq!(chip_meta(&c, now()).as_deref(), Some("no messages yet"));
        // A figure the daemon did not tell is left out, not written as 0.
        c.run_count = None;
        assert_eq!(chip_meta(&c, now()), Some(format!("last {at}")));
        c.last_activity_at = None;
        assert_eq!(chip_meta(&c, now()), None, "nothing known, nothing said");
        c.run_count = Some(3);
        assert_eq!(chip_meta(&c, now()).as_deref(), Some("3 replies"));
        // The name says the same and that it is being answered.
        c.last_run_state = Some(RunStatus::Streaming);
        assert_eq!(chip_name(&c, now()), "Báo cáo, 3 replies, answering");
    }
}
