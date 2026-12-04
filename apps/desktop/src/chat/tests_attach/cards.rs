//! Attachments as cards (Lô 18.1, owner-approved): where they sit in the two composers and under a sent
//! message, the one line about the provider, and the colours and words of a card that cannot go. The
//! card's own parts (196 x 44, the edge, the icon cell, the cut text) are the design system's tests.

use emza_design_system::Theme;

use super::*;
use crate::attach::ui::{CARDS, PROVIDER_NOTE};
use crate::chat::composer::INPUT;

/// Where an element is going to rest (`target`): the composer slides when a line is added to it, and
/// its children follow, so `rect` is mid-way for some frames.
fn rect(w: &World, key: &str) -> [f32; 4] {
    w.h.element(key)
        .unwrap_or_else(|| panic!("no element keyed {key}"))
        .target
}

fn light() -> Theme {
    Theme::new(false)
}

/// Where the cards are on screen, in the order of the files.
fn cards(w: &World, n: usize) -> Vec<[f32; 4]> {
    (0..n)
        .map(|i| rect(w, &format!("attach-chip-{i}")))
        .collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn five_files_in_the_thread_composer_make_two_rows_of_three_and_two() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.attach_files(
        (0..5)
            .map(|i| dir.file(&format!("tệp-{i}.txt"), b"x"))
            .collect(),
    );
    w.until("every file stored", |w| w.all_stored(5));
    // Let the cards that just came in finish fading in.
    for _ in 0..40 {
        w.h.rt.frame(FRAME);
    }
    let c = cards(&w, 5);
    for card in &c {
        assert_eq!((card[2], card[3]), (196.0, 44.0));
    }
    assert!(
        near(c[0][1], c[1][1]) && near(c[1][1], c[2][1]),
        "three to a row: {c:?}"
    );
    assert!(
        near(c[3][1], c[4][1]) && c[3][1] > c[2][1],
        "then two: {c:?}"
    );
    assert!(near(c[1][0] - (c[0][0] + c[0][2]), 8.0), "8 across: {c:?}");
    assert!(near(c[2][0] - (c[1][0] + c[1][2]), 8.0), "8 across: {c:?}");
    assert!(near(c[3][1] - (c[0][1] + c[0][3]), 8.0), "8 down: {c:?}");
    assert!(near(c[3][0], c[0][0]) && near(c[4][0], c[1][0]));
    // The composer holds them all: every card inside it, the fourth card under the first row.
    let composer = rect(&w, "composer");
    for card in &c {
        assert!(
            card[0] >= composer[0]
                && card[0] + card[2] <= composer[0] + composer[2]
                && card[1] + card[3] <= composer[1] + composer[3],
            "{card:?} inside {composer:?}"
        );
    }
    // The ✕ of each is inside its card, on the right.
    let removes: Vec<_> =
        w.h.rt
            .elements()
            .into_iter()
            .filter(|e| e.key.as_deref() == Some("chip-remove") && e.role == "button" && !e.exiting)
            .collect();
    assert_eq!(removes.len(), 5);
    for remove in removes {
        assert_eq!((remove.rect[2], remove.rect[3]), (24.0, 24.0));
        assert!(remove.focusable && remove.opacity == 1.0);
    }
}

#[test]
fn the_provider_line_is_one_row_of_twelve_between_the_cards_and_the_field() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.attach_files(vec![dir.file("a.txt", b"aaa"), dir.file("b.txt", b"bbb")]);
    w.until("both stored", |w| w.all_stored(2));
    for _ in 0..4 {
        w.h.rt.frame(FRAME);
    }
    let cards = rect(&w, CARDS);
    let note = rect(&w, PROVIDER_NOTE);
    let input = rect(&w, INPUT);
    assert!(
        near(note[1] - (cards[1] + cards[3]), 6.0),
        "6 under the cards: {cards:?} {note:?}"
    );
    assert!(
        near(input[1] - (note[1] + note[3]), 8.0),
        "8 above the field: {note:?} {input:?}"
    );
    // 12 / 16 in the warning colour (AA on every layer: the design system's token test), with the icon 13 pt.
    let text =
        w.h.rt
            .elements()
            .into_iter()
            .find(|e| e.text.as_deref() == Some(crate::i18n::t(PROVIDER_MAYBE)))
            .expect("the line's words");
    let style = text.text_style.expect("style");
    assert_eq!((style.size, style.line_height), (12.0, 16.0));
    let theme = light();
    assert_eq!(text.text_color, Some(theme.warning));
    let icon =
        w.h.rt
            .elements()
            .into_iter()
            .find(|e| e.role == "icon" && e.path.contains(PROVIDER_NOTE))
            .expect("the warning icon");
    assert_eq!((icon.rect[2], icon.rect[3]), (13.0, 13.0));
}

#[test]
fn a_card_that_cannot_go_is_red_in_words_and_icon_and_keeps_the_same_neutral_edge() {
    let dir = Dir::new();
    let mut w = World::ready_with(|d| d.limits = limits_of(100));
    w.attach_files(vec![
        dir.file("nhỏ.txt", b"ok"),
        dir.file("to.bin", &[7; 300]),
    ]);
    w.until("the small file is stored", |w| w.stored_ids().len() == 1);
    w.h.rt.frame(FRAME);
    let theme = light();
    let all = w.h.rt.elements();
    let in_card = |card: &str, key: &str| {
        all.iter()
            .find(|e| e.path.contains(card) && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("no {key} in {card}"))
            .clone()
    };
    // The second line: the size of the stored one in the body grey, "300 B, over 100 B" in danger.
    let stored = in_card("attach-chip-0", "chip-detail");
    assert_eq!(stored.text.as_deref(), Some("2 B"));
    assert_eq!(stored.text_color, Some(theme.kit().c.std_text));
    let red = in_card("attach-chip-1", "chip-detail");
    assert_eq!(red.text.as_deref(), Some("300 B, over 100 B"));
    assert_eq!(red.text_color, Some(theme.danger));
    // The icon: the file, then the warning.
    in_card("attach-chip-0", "chip-glyph-file");
    in_card("attach-chip-1", "chip-glyph-alert");
    // One edge for both.
    let edge = |card: &str| {
        all.iter()
            .find(|e| e.key.as_deref() == Some(card))
            .and_then(|e| e.border_color)
    };
    assert_eq!(edge("attach-chip-0"), edge("attach-chip-1"));
    assert_eq!(edge("attach-chip-0"), Some(theme.kit().c.border_weak));
    // A red card is not the "may not read it" case: one file stored, so the line is owed.
    assert!(provider_note(&w).is_some());
}

#[test]
fn the_cards_under_a_sent_message_are_the_same_with_the_size_alone_six_below_its_words() {
    let dir = Dir::new();
    let mut w = World::ready();
    w.attach_files(
        (0..4)
            .map(|i| dir.file(&format!("gửi-{i}.txt"), b"abc"))
            .collect(),
    );
    w.until("stored", |w| w.all_stored(4));
    w.type_and_send("đã gửi");
    w.pump(3);
    let c: Vec<[f32; 4]> = (0..4)
        .map(|i| rect(&w, &format!("user-file-0-{i}")))
        .collect();
    for card in &c {
        assert_eq!((card[2], card[3]), (196.0, 44.0));
    }
    // 640 holds three and a message bubble's text column is narrower than the composer: whatever
    // fits on a row, the rows are 8 apart each way.
    assert!(near(c[1][1], c[0][1]), "the first two share a row: {c:?}");
    assert!(near(c[1][0] - (c[0][0] + c[0][2]), 8.0), "{c:?}");
    for pair in c.windows(2) {
        if pair[1][1] > pair[0][1] {
            assert!(
                near(pair[1][1] - (pair[0][1] + pair[0][3]), 8.0),
                "8 down: {c:?}"
            );
        }
    }
    // Same card, no ✕, and a second line that is the size alone.
    let all = w.h.rt.elements();
    assert!(
        !all.iter()
            .any(|e| e.key.as_deref() == Some("chip-remove") && e.path.contains("user-files-0"))
    );
    let sizes: Vec<_> = all
        .iter()
        .filter(|e| e.key.as_deref() == Some("chip-detail") && e.path.contains("user-files-0"))
        .map(|e| e.text.clone().unwrap_or_default())
        .collect();
    assert_eq!(sizes, ["3 B"; 4]);
    // 6 pt between the words and the first row of cards.
    let words = all
        .iter()
        .find(|e| e.text.as_deref() == Some("đã gửi") && e.path.contains("user-bubble-0"))
        .expect("the message's words");
    let files = rect(&w, "user-files-0");
    assert!(
        near(files[1] - (words.rect[1] + words.rect[3]), 6.0),
        "6 under the words: {:?} {files:?}",
        words.rect
    );
}

#[test]
fn the_feed_composer_wraps_its_cards_too_and_says_the_provider_line_once() {
    let dir = Dir::new();
    let mut w = World {
        h: Harness::on_feed(),
        d: Daemon::new(),
    };
    w.pump(4);
    let group = "general";
    w.h.rt.update(|s, tx| {
        crate::attach::ui::add_paths(
            s,
            &crate::attach::ui::Target::Feed(group.to_owned()),
            (0..4)
                .map(|i| dir.file(&format!("nguồn-{i}.txt"), b"x"))
                .collect(),
            tx,
        );
    });
    w.until("the files are stored", |w| {
        w.state()
            .ws
            .feed(group)
            .is_some_and(|feed| feed.attach.ids().len() == 4)
    });
    w.h.rt.frame(FRAME);
    let c = cards(&w, 4);
    for card in &c {
        assert_eq!((card[2], card[3]), (196.0, 44.0));
    }
    // The feed's column is 760 wide: three cards and their gaps fit (604), four do not (808).
    assert!(near(c[0][1], c[2][1]), "three to a row: {c:?}");
    assert!(c[3][1] > c[2][1], "the fourth wraps: {c:?}");
    assert!(near(c[3][1] - (c[0][1] + c[0][3]), 8.0));
    let notes =
        w.h.rt
            .elements()
            .into_iter()
            .filter(|e| e.key.as_deref() == Some(PROVIDER_NOTE))
            .count();
    assert_eq!(notes, 1, "once under the feed's cards");
}

fn limits_of(max_bytes: u64) -> AttachmentLimits {
    AttachmentLimits {
        max_bytes,
        ..AttachmentLimits::default()
    }
}

/// The owner's window, 1108 x 716 (the snaps' and the mockup's): the thread with the demo composer (five
/// cards: stored, stored, going up, too large, refused) and a message that went with two files.
fn owners_window() -> rune::Runtime<State> {
    use crate::shell::prefs::Prefs;
    use crate::shell::state::{Connection, Phase};
    let mut s = State::new(Phase::Ready, Prefs::default(), None);
    s.project = Some("Emza".into());
    s.connection = Some(Connection::Connected);
    s.ws = crate::workspace::state::Workspace::fixture();
    s.ws.open_thread(crate::inspector::view::FIXTURE_THREAD);
    let mut chat = crate::chat::Chat::from_fixture(crate::dev_source::Scenario::Normal)
        .expect("the fixture chat");
    chat.attach = crate::attach::Attach::demo(false);
    chat.seed_files(crate::attach::Attach::demo_sent());
    s.chat = Some(chat);
    let mut rt = rune::Runtime::new(
        s,
        crate::shell::view::view,
        (1108.0, 716.0),
        rune::Env::new(false, 1.0),
    );
    rt.frame(0.0);
    for _ in 0..40 {
        rt.frame(FRAME);
    }
    rt
}

#[test]
fn at_the_owners_window_the_five_demo_cards_are_three_and_two_and_the_sent_cards_two() {
    let rt = owners_window();
    let at = |key: &str| {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
            .unwrap_or_else(|| panic!("no {key}"))
            .target
    };
    let c: Vec<[f32; 4]> = (0..5).map(|i| at(&format!("attach-chip-{i}"))).collect();
    for card in &c {
        assert_eq!((card[2], card[3]), (196.0, 44.0), "{c:?}");
    }
    assert!(
        near(c[0][1], c[1][1]) && near(c[1][1], c[2][1]),
        "three in the first row: {c:?}"
    );
    assert!(
        near(c[3][1], c[4][1]) && c[3][1] > c[2][1],
        "two in the second: {c:?}"
    );
    assert!(
        near(c[3][1] - (c[0][1] + c[0][3]), 8.0),
        "8 between the rows: {c:?}"
    );
    assert!(near(c[1][0] - (c[0][0] + c[0][2]), 8.0) && near(c[2][0] - (c[1][0] + c[1][2]), 8.0));
    // The line about the provider is under the second row, the cards stay inside the composer.
    let note = at(PROVIDER_NOTE);
    assert!(near(note[1] - (c[3][1] + c[3][3]), 6.0), "{note:?} {c:?}");
    let composer = at("composer");
    assert!(
        c.iter()
            .all(|card| card[0] + card[2] <= composer[0] + composer[2])
    );
    // Under the message: two cards side by side.
    let sent = [at("user-file-0-0"), at("user-file-0-1")];
    assert!(near(sent[0][1], sent[1][1]));
    assert!(
        near(sent[1][0] - (sent[0][0] + sent[0][2]), 8.0),
        "{sent:?}"
    );
}
