//! The rows of a thread's transcript (Lô 12): its runs, with the cards of its child threads among
//! them at the time each was made. The two come from different loads (history pages, child
//! pages), so the order must never depend on which arrived first:
//!
//! - a run from history has a creation time, a run sent in this session has none and is the newest;
//! - a card goes before the first run that is newer than it, after the last run it is newer than;
//! - a card older than the oldest run listed shows only once no older run can still come
//!   (`Chat::runs_may_come_before`), because a run that has not arrived might belong before it.
//!
//! Lô 21 (the owner-approved thread form): the timeline starts with an opening event, "Bạn tạo thread
//! này …", once no older run can come; and the cards that follow one another stand in one row (a
//! wrapped line of chips), keyed by the row they follow, not by a card, so a card coming in at either
//! end of the line, or a page of them, leaves the key where it was.
//!
//! Lô 22 (ADR-0027): the row that says who took the thread, "Leader took this thread", comes right after
//! the opening event, in every thread, and the cards (child threads that already exist: the UI makes
//! no more) come after it.

use super::state::Chat;
use crate::workspace::time;

/// A child thread's card, as much of it as ordering needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Stamp {
    pub id: String,
    pub created_at: Option<String>,
}

/// One row of the transcript.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Row {
    /// The thread's opening event, "You created this thread …": first, once nothing older can come.
    Opening,
    /// "Leader took this thread": right after the opening event, in every thread, empty or not. A
    /// convention of the display (M2 has one bot that answers every thread), not a stored event.
    Leader,
    /// The run at this index of `Chat::runs`.
    Run(usize),
    /// The cards of these child threads, oldest first, that follow one another.
    Cards(Vec<String>),
}

/// The transcript's rows: `children` are the child threads, oldest first.
pub(crate) fn rows(chat: &Chat, children: &[Stamp]) -> Vec<Row> {
    let mut out = ordered(chat, children);
    // Cards that follow one another are one row.
    let mut grouped: Vec<Row> = Vec::with_capacity(out.len());
    for row in out.drain(..) {
        match (row, grouped.last_mut()) {
            (Row::Cards(more), Some(Row::Cards(cards))) => cards.extend(more),
            (row, _) => grouped.push(row),
        }
    }
    if !chat.runs_may_come_before() {
        grouped.splice(0..0, [Row::Opening, Row::Leader]);
    }
    grouped
}

/// The key of the row `rows[at]` in the list (and of the line it follows for a group of cards).
pub(crate) fn key(rows: &[Row], at: usize, chat: &Chat) -> String {
    match &rows[at] {
        Row::Opening => "row-opening".to_owned(),
        Row::Leader => "row-leader".to_owned(),
        Row::Run(index) => chat
            .runs
            .get(*index)
            .map_or_else(|| "missing".to_owned(), |run| format!("run-{}", run.id)),
        Row::Cards(_) => {
            let after = match at.checked_sub(1).map(|prev| &rows[prev]) {
                // The cards that follow the thread's own first rows hang under them.
                Some(Row::Opening | Row::Leader) => "opening".to_owned(),
                Some(Row::Run(index)) => chat
                    .runs
                    .get(*index)
                    .map_or_else(|| "missing".to_owned(), |run| run.id.to_string()),
                Some(Row::Cards(_)) | None => "start".to_owned(),
            };
            format!("row-cards-after-{after}")
        }
    }
}

/// The runs and the cards in time order, one card to a row (they are grouped by [`rows`]).
fn ordered(chat: &Chat, children: &[Stamp]) -> Vec<Row> {
    let oldest = chat.runs.first().and_then(|run| run.created_at.as_deref());
    let may_come = chat.runs_may_come_before();
    let mut cards = children.iter().filter(|card| {
        // Older than the oldest run listed, with older runs still to come: not yet.
        match (&card.created_at, oldest) {
            (Some(at), Some(oldest)) => !(may_come && time::later(oldest, at)),
            (Some(_) | None, None) => !may_come,
            (None, Some(_)) => true,
        }
    });
    let mut pending = cards.next();
    let mut out = Vec::with_capacity(chat.runs.len() + children.len());
    for (index, run) in chat.runs.iter().enumerate() {
        while let Some(card) = pending {
            // Cards the run is newer than go first. A run without a time is newer than any card.
            let before = match (&run.created_at, &card.created_at) {
                (Some(at), Some(made)) => time::later(at, made),
                (None, _) => true,
                (Some(_), None) => false,
            };
            if !before {
                break;
            }
            out.push(Row::Cards(vec![card.id.clone()]));
            pending = cards.next();
        }
        out.push(Row::Run(index));
    }
    while let Some(card) = pending {
        out.push(Row::Cards(vec![card.id.clone()]));
        pending = cards.next();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat::state::Run;

    /// A chat with `runs` (their creation times), whose first history page is in (`loaded`) and
    /// whose history has an older page (`more_pages`).
    fn chat(runs: &[Option<&str>], loaded: bool, more_pages: bool) -> Chat {
        let mut chat = Chat::live();
        for (i, at) in runs.iter().enumerate() {
            let mut run = Run::new(i);
            run.created_at = at.map(str::to_owned);
            chat.runs.push(run);
        }
        chat.history_loaded = loaded;
        chat.more_pages = more_pages;
        chat
    }

    fn card(id: &str, at: Option<&str>) -> Stamp {
        Stamp {
            id: id.to_owned(),
            created_at: at.map(str::to_owned),
        }
    }

    fn show(rows: &[Row]) -> String {
        rows.iter()
            .map(|row| match row {
                Row::Opening => "^".to_owned(),
                Row::Leader => "L".to_owned(),
                Row::Run(i) => format!("r{i}"),
                Row::Cards(ids) => ids.join("+"),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    const T1: &str = "2026-12-01T08:00:00Z";
    const T2: &str = "2026-12-01T09:00:00Z";
    const T3: &str = "2026-12-01T10:00:00Z";
    const T4: &str = "2026-12-01T11:00:00Z";

    #[test]
    fn cards_stand_between_the_runs_around_their_creation_time() {
        let chat = chat(&[Some(T1), Some(T3)], true, false);
        let rows = rows(&chat, &[card("c-a", Some(T2)), card("c-b", Some(T4))]);
        assert_eq!(show(&rows), "^ L r0 c-a r1 c-b");
    }

    #[test]
    fn a_card_older_than_every_run_goes_first_once_no_older_run_can_come() {
        let chat = chat(&[Some(T2), Some(T3)], true, false);
        let rows = rows(&chat, &[card("c-a", Some(T1))]);
        assert_eq!(show(&rows), "^ L c-a r0 r1");
    }

    #[test]
    fn a_card_older_than_the_oldest_run_waits_while_older_runs_may_come() {
        // Older history is still to load: the card might belong after a run that has not arrived.
        let chat = chat(&[Some(T2), Some(T3)], true, true);
        let rows = rows(&chat, &[card("c-a", Some(T1)), card("c-b", Some(T2))]);
        assert_eq!(
            show(&rows),
            "r0 c-b r1",
            "only the cards from the oldest displayed run on"
        );
        // The first page has not even arrived: nothing is known about what is older.
        let unloaded = self::chat(&[Some(T2)], false, false);
        let rows = super::rows(&unloaded, &[card("c-a", Some(T1)), card("c-c", Some(T3))]);
        assert_eq!(show(&rows), "r0 c-c");
    }

    #[test]
    fn a_thread_with_no_runs_lists_its_cards_once_the_history_is_in() {
        let waiting = chat(&[], false, false);
        assert!(rows(&waiting, &[card("c-a", Some(T1))]).is_empty());
        let loaded = chat(&[], true, false);
        assert_eq!(
            show(&rows(
                &loaded,
                &[card("c-a", Some(T1)), card("c-b", Some(T2))]
            )),
            "^ L c-a+c-b"
        );
    }

    #[test]
    fn a_run_sent_here_has_no_time_and_is_newer_than_every_card() {
        let chat = chat(&[Some(T1), None], true, false);
        let rows = rows(&chat, &[card("c-a", Some(T2)), card("c-b", Some(T4))]);
        assert_eq!(show(&rows), "^ L r0 c-a+c-b r1");
    }

    #[test]
    fn cards_are_taken_oldest_first_as_the_children_list_keeps_them() {
        // Runs from history and cards from the child pages come from different loads, but each
        // list is oldest first (`Workspace::apply_children` puts older pages in front), and the
        // rows are then the same whichever load finished first.
        let runs = chat(&[Some(T1), Some(T2), Some(T4)], true, false);
        let sorted = [card("c-b", Some(T2)), card("c-a", Some(T3))];
        assert_eq!(show(&rows(&runs, &sorted)), "^ L r0 r1 c-b+c-a r2");
        // The rule walks the list once, so a card out of order is the caller's bug, not repaired.
        let swapped = [card("c-a", Some(T3)), card("c-b", Some(T2))];
        assert_ne!(show(&rows(&runs, &swapped)), "^ L r0 r1 c-b+c-a r2");
    }

    #[test]
    fn a_card_made_at_the_time_of_a_run_goes_after_it() {
        // Not strictly newer: it stands after the run it ties with.
        let chat = chat(&[Some(T1), Some(T2)], true, false);
        let rows = rows(&chat, &[card("c-a", Some(T1)), card("c-b", Some(T2))]);
        assert_eq!(show(&rows), "^ L r0 c-a r1 c-b");
    }

    #[test]
    fn a_fixture_chat_has_no_history_to_wait_for() {
        let chat = Chat::from_fixture(crate::dev_source::Scenario::Normal).expect("fixture");
        let rows = rows(&chat, &[card("c-a", Some(T1))]);
        assert_eq!(
            rows,
            [
                Row::Opening,
                Row::Leader,
                Row::Cards(vec!["c-a".to_owned()]),
                Row::Run(0)
            ]
        );
    }

    #[test]
    fn the_opening_event_is_first_and_only_once_nothing_older_can_come() {
        // Older runs may still come (a page left, or the first not in): no opening yet, it would
        // say the thread begins at a run that is only the oldest one loaded.
        let more = chat(&[Some(T2)], true, true);
        assert_eq!(show(&rows(&more, &[])), "r0");
        let unloaded = chat(&[Some(T2)], false, false);
        assert_eq!(show(&rows(&unloaded, &[])), "r0");
        // Nothing older: the thread opens with its event, before everything, even an empty thread.
        let all = chat(&[Some(T2)], true, false);
        assert_eq!(show(&rows(&all, &[])), "^ L r0");
        let empty = chat(&[], true, false);
        assert_eq!(show(&rows(&empty, &[])), "^ L");
    }

    #[test]
    fn cards_that_follow_one_another_are_one_row_keyed_by_what_they_follow() {
        let chat = chat(&[Some(T1), Some(T4)], true, false);
        let children = [card("c-a", Some(T2)), card("c-b", Some(T3))];
        let rows = rows(&chat, &children);
        assert_eq!(show(&rows), "^ L r0 c-a+c-b r1");
        let run_id = chat.runs[0].id;
        assert_eq!(key(&rows, 3, &chat), format!("row-cards-after-{run_id}"));
        // A third card at the end of the line, or one at its start, leaves the key where it was.
        let more = [
            card("c-0", Some(T2)),
            card("c-a", Some(T2)),
            card("c-b", Some(T3)),
            card("c-c", Some(T3)),
        ];
        let again = super::rows(&chat, &more);
        assert_eq!(show(&again), "^ L r0 c-0+c-a+c-b+c-c r1");
        assert_eq!(key(&again, 3, &chat), key(&rows, 3, &chat));
        // Cards at the very start of a thread follow its opening event.
        let early = super::rows(&chat, &[card("c-z", Some("2026-12-01T07:00:00Z"))]);
        assert_eq!(show(&early), "^ L c-z r0 r1");
        assert_eq!(key(&early, 2, &chat), "row-cards-after-opening");
        // And the opening, the runs and the keys of the others do not change when a card comes.
        assert_eq!(key(&rows, 0, &chat), "row-opening");
        assert_eq!(key(&rows, 1, &chat), "row-leader");
        assert_eq!(key(&rows, 2, &chat), format!("run-{run_id}"));
    }
}
