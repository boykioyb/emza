//! The head of a thread's screen (Lô 21, the owner-approved mockup): its title, big, and one line
//! under it that says where it is and what it holds, and the line the timeline opens with ("Bạn tạo
//! thread này …"). Every number comes from the daemon's summary of the thread (`run_count`,
//! `child_count`, `created_at`, `last_activity_at`): one it did not tell is left out of the line,
//! never written as 0 and never guessed.

use emza_design_system::components::MessageBubble;
use emza_design_system::{Theme, icons, size, space};
use jiff::Timestamp;
use rune::{El, col, el, row, text};

use crate::i18n::{t, t_args};
use crate::workspace::state::{Card, Workspace};
use crate::workspace::time;

/// Key of the head (title and line) in the transcript.
pub(crate) const HEAD: &str = "thread-head-block";
/// Key of the title.
pub(crate) const TITLE: &str = "thread-title";
/// Key of the line under it.
pub(crate) const LINE: &str = "thread-line";
/// Key of the opening event row.
pub(crate) const OPENING: &str = "thread-opening";
/// Key of the row that says who took the thread.
pub(crate) const LEADER: &str = "thread-leader";

/// "In 03-12-2026 · no messages yet", "In Thiết kế shell · 3 messages · updated 09:04": where the
/// thread is, how many messages (`run_count`: "no messages yet" at none), and when it last had news (only
/// with messages). Child threads are not counted (ADR-0027). A thread that is itself a child (old
/// data) says whose it is instead of its group. A figure the summary lacks is left out.
pub(crate) fn line(ws: &Workspace, card: &Card, now: Timestamp) -> String {
    let place = match card.parent_id.as_deref().and_then(|parent| ws.card(parent)) {
        Some(parent) => Some(t_args("chat.head.child_of", &[("title", &parent.title)])),
        None => ws
            .group(&card.group_id)
            .map(|group| t_args("chat.head.in_group", &[("title", &group.title)])),
    };
    line_of(place, card.run_count, card.last_activity_at.as_deref(), now)
}

/// [`line`] from what it is made of.
fn line_of(
    place: Option<String>,
    runs: Option<u64>,
    last_activity: Option<&str>,
    now: Timestamp,
) -> String {
    let mut parts: Vec<String> = place.into_iter().collect();
    match runs {
        Some(0) => parts.push(t("chat.head.no_messages").to_owned()),
        Some(runs) => parts.push(t_args(
            "chat.head.messages",
            &[("count", &runs.to_string())],
        )),
        None => {}
    }
    if runs.is_some_and(|runs| runs > 0)
        && let Some(at) = last_activity.and_then(|at| time::when(at, now))
    {
        parts.push(t_args("chat.head.updated", &[("when", &at)]));
    }
    parts.join(" · ")
}

/// "You created this thread today at 14:02"; without a creation time the sentence stops at "thread".
pub(crate) fn opening_text(created_at: Option<&str>, now: Timestamp) -> String {
    match created_at.and_then(|at| time::made(at, now)) {
        Some(when) => t_args("chat.head.opening_when", &[("when", &when)]),
        None => t("chat.head.opening").to_owned(),
    }
}

/// The title and the line, in the reading column.
pub(crate) fn head(ws: &Workspace, card: &Card, theme: &Theme) -> El {
    let f = theme.fonts();
    col()
        .key(HEAD)
        .w_full()
        .items_center()
        .px(space::LG)
        .pt(space::LG)
        .pb(space::SM)
        .child(
            col()
                .w_full()
                .max_w(size::THREAD_COLUMN)
                .gap(space::XS)
                .child(
                    text(card.title.clone())
                        .key(TITLE)
                        .role("heading")
                        .font(f.title)
                        .color(theme.text)
                        .wrap(),
                )
                .children({
                    let line = line(ws, card, ws.now());
                    (!line.is_empty()).then(|| {
                        text(line)
                            .key(LINE)
                            .font(f.ui)
                            .color(theme.kit().c.std_text)
                            .wrap()
                    })
                }),
        )
}

/// The opening event row: a plus in the avatars' column and the sentence, in the reading column.
pub(crate) fn opening(card: Option<&Card>, ws: &Workspace, theme: &Theme) -> El {
    let said = opening_text(card.and_then(|c| c.created_at.as_deref()), ws.now());
    row()
        .key(OPENING)
        .role("status")
        .label(said.clone())
        .w_full()
        .max_w(size::THREAD_COLUMN)
        .gap(space::MD)
        .items_center()
        .child(
            el().w(MessageBubble::AVATAR)
                .h(20.0)
                .center()
                .a11y_hidden()
                .child(
                    emza_design_system::components::Icon::new(&icons::PLUS)
                        .size(14.0)
                        .color(theme.kit().c.text_weak)
                        .view(theme),
                ),
        )
        .child(
            text(said)
                .font(theme.fonts().ui)
                .color(theme.kit().c.std_text)
                .a11y_hidden(),
        )
}

/// "Leader took this thread" (ADR-0027): the bot's avatar in the avatar column and a line of one
/// sentence, the name 14 / 600 in the strong ink and the rest 14 in the body ink, on a line of 20. It
/// says who answers; it is a convention of the display (M2 has one bot for every thread), not a stored
/// event, so it has no time of its own (the opening event above it has the time). The name and the
/// avatar come from [`super::bot`], the same as the bot's messages. Not a control: no focus.
pub(crate) fn leader(theme: &Theme) -> El {
    let f = theme.fonts();
    let name = super::bot::NAME;
    let said = t_args("chat.head.leader", &[("name", name)]);
    // The name stands out in the sentence wherever the language puts it: the words around `{name}` in
    // the catalog's text are the plain ones, before and after it.
    let (before, after) = t("chat.head.leader")
        .split_once("{name}")
        .map_or(("", ""), |(before, after)| (before.trim(), after.trim()));
    row()
        .key(LEADER)
        .role("status")
        .label(said)
        .w_full()
        .max_w(size::THREAD_COLUMN)
        .gap(space::MD)
        .items_center()
        .child(super::bot::avatar(theme))
        .child(
            row()
                .gap(space::XS)
                .items_center()
                .a11y_hidden()
                .children((!before.is_empty()).then(|| {
                    text(before)
                        .font(f.reading.lh(20.0))
                        .color(theme.kit().c.std_text)
                }))
                .child(text(name).font(f.name.lh(20.0)).color(theme.text))
                .children((!after.is_empty()).then(|| {
                    text(after)
                        .font(f.reading.lh(20.0))
                        .color(theme.kit().c.std_text)
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> Timestamp {
        time::parse("2026-12-03T07:30:00Z").expect("now")
    }

    #[test]
    fn the_line_says_only_what_the_summary_told() {
        let place = || Some("In 03-12-2026".to_owned());
        // An empty thread of a group named for the day.
        assert_eq!(
            line_of(place(), Some(0), None, now()),
            "In 03-12-2026 · no messages yet"
        );
        // A figure the daemon did not tell is left out, never written as 0.
        assert_eq!(line_of(place(), None, None, now()), "In 03-12-2026");
        assert_eq!(
            line_of(place(), Some(3), None, now()),
            "In 03-12-2026 · 3 messages"
        );
        // No place known (a group not in the list yet): the rest alone, or nothing at all.
        assert_eq!(line_of(None, Some(0), None, now()), "no messages yet");
        assert_eq!(line_of(None, None, None, now()), "");
    }

    #[test]
    fn the_line_never_counts_child_threads_whatever_the_card_says() {
        // ADR-0027: the screens do not count child threads; a thread that has some (old data, or
        // another client) reads like any other.
        let mut ws = Workspace::fixture();
        let id = crate::inspector::view::FIXTURE_THREAD;
        ws.open_thread(id);
        let card = ws.card_mut_for_test(id).expect("the fixture thread");
        card.child_count = Some(2);
        let card = ws.card(id).expect("card");
        let said = line(&ws, card, now());
        assert!(!said.contains("thread con"), "{said}");
    }

    #[test]
    fn the_line_says_when_a_thread_with_messages_last_had_news() {
        let place = || Some("In Thiết kế shell".to_owned());
        let utc =
            |stamp: &str| time::when_in(stamp, now(), &jiff::tz::TimeZone::UTC).expect("a time");
        let said = line_of(place(), Some(3), Some("2026-12-03T07:04:00Z"), now());
        // The same day reads as a clock; the zone is the machine's, so compare with its own reading.
        let at = time::when("2026-12-03T07:04:00Z", now()).expect("a time");
        assert_eq!(
            said,
            format!("In Thiết kế shell · 3 messages · updated {at}")
        );
        assert_eq!(utc("2026-12-03T09:04:00Z"), "09:04");
        // Nothing to update on a thread with no messages, and no time to say when it is unknown.
        assert!(
            !line_of(place(), Some(0), Some("2026-12-03T07:04:00Z"), now()).contains("updated")
        );
        assert!(!line_of(place(), Some(3), None, now()).contains("updated"));
        assert!(
            !line_of(place(), None, Some("2026-12-03T07:04:00Z"), now()).contains("updated"),
            "messages not known: no update claimed"
        );
    }

    #[test]
    fn the_opening_line_says_when_and_stops_at_this_without_a_time() {
        let said = opening_text(Some("2026-12-03T07:02:00Z"), now());
        assert!(
            said.starts_with("You created this thread today at ")
                || said.starts_with("You created this thread yesterday at "),
            "{said}"
        );
        assert_eq!(opening_text(None, now()), "You created this thread");
        assert_eq!(
            opening_text(Some("không phải giờ"), now()),
            "You created this thread",
            "a stamp that does not parse is not guessed"
        );
    }
}
