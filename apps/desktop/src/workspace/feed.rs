//! The feed of a group (the main screen when a group is picked): its root threads as cards, oldest
//! at the top and the newest at the bottom, stuck to the bottom like a chat; scrolling to the top
//! asks for older ones. Under it the composer "Bắt đầu thread trong <group>": Enter makes a thread
//! titled by the message's first line and sends the message in it; the new card shows at the end
//! and is not opened. "Thread mới" makes an empty one in a dialog.
//!
//! The list is one focus stop (`FEED_LIST`): ↑/↓/Home/End/PageUp/PageDown move the keyboard's card,
//! Enter opens it, and the list points at it for assistive tech (`active_descendant`).

use std::borrow::Cow;
use std::rc::Rc;

use emza_design_system::components::{ComposerFrame, ComposerToolbar};
use emza_design_system::kit::TextArea;
use emza_design_system::{Theme, icons, size, space};
use jiff::Timestamp;
use rune::{
    ClipboardContent, El, GrowthSpec, Key, KeyEvent, LiveRegion, ScrollSpec, Tx, col, el, row, text,
};

use super::card;
use super::nav::{self, FEED_LIST};
use super::state::{Load, Route, Step, Workspace};
use crate::attach::ui::{self as attach_ui, Target};
use crate::i18n::{t, t_args};
use crate::shell::state::{Connection, State};
use crate::slice_ui::action_button;

/// Key of the composer's editor (its outer element).
pub const COMPOSER: &str = "feed-composer";
/// Estimated height of a row, for the virtualised list (a heading is a row of its own).
const CARD_HEIGHT: f32 = card::ROW_PITCH;
const MIN_LINES: usize = 2;
const MAX_LINES: usize = 8;

fn step_of(ev: &KeyEvent) -> Option<Step> {
    if ev.mods.cmd || ev.mods.ctrl || ev.mods.alt {
        return None;
    }
    Some(match ev.key {
        Key::Up => Step::Up,
        Key::Down => Step::Down,
        Key::Home => Step::First,
        Key::End => Step::Last,
        Key::PageUp => Step::PageUp,
        Key::PageDown => Step::PageDown,
        _ => return None,
    })
}

/// The keys of the list: the keyboard's card moves, Enter opens it.
fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let Some(Route::Feed(group)) = s.ws.route.clone() else {
        return false;
    };
    if let Some(step) = step_of(ev) {
        if let Some(id) = s.ws.step_cursor(&group, step) {
            tx.scroll_into_view_in(FEED_LIST, card::row_key(&id));
        }
        return true;
    }
    if matches!(ev.key, Key::Enter) && !ev.mods.shift {
        if let Some(id) = s.ws.feed(&group).and_then(|feed| feed.cursor.clone()) {
            nav::open_thread(s, tx, &id);
        }
        return true;
    }
    false
}

/// The feed on screen for `group`.
pub fn view(s: &State, theme: &Theme, group: &str) -> El {
    let ws = &s.ws;
    let title = ws
        .group(group)
        .map_or_else(|| group.to_owned(), |row| row.title.clone());
    let connected = s.connection == Some(Connection::Connected);
    // Files dropped anywhere on the feed go to its composer (the first message of a new thread).
    attach_ui::drop_target(
        col()
            .key("feed")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(bar(ws, theme, group))
            .child(list(ws, theme, group, &title))
            .child(composer(ws, theme, group, &title, connected)),
        &Target::Feed(group.to_owned()),
    )
}

/// The line over the list (Lô 17): "Thread mới" at the right edge of the reading column, as the Rune
/// opencode demo has "New session" on the line of its first heading, and, when the last refresh
/// failed, what went wrong. No count: the list's name says how many threads it holds (the count
/// as a line of its own was the "N thread" the owner found noisy).
///
/// It is a fixed line, not part of the list: the list sticks to the bottom and its first row (a
/// heading, "Cũ hơn") scrolls away on a long feed, which would take the button with it.
fn bar(ws: &Workspace, theme: &Theme, group: &str) -> El {
    let group = group.to_owned();
    let line = row()
        .key("feed-bar")
        .w_full()
        .max_w(size::CHAT_COLUMN)
        .px(space::MD)
        .py(space::XS)
        .gap(space::MD)
        .items_center()
        .children(ws.feed(&group).and_then(|feed| feed.note).map(|note| {
            text(t_args(
                "workspace.feed.refresh_failed",
                &[("note", t(note))],
            ))
            .key("feed-note")
            .role("status")
            .font(theme.fonts().caption)
            .color(theme.danger)
        }))
        .child(el().grow(1.0).min_w(0.0))
        .child(
            action_button(
                "feed-new-thread",
                t("workspace.feed.new_thread"),
                &icons::SQUARE_PEN,
                Some("⌘N"),
                theme,
            )
            .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                if s.ws.begin_thread(&group) {
                    tx.focus_when_shown(
                        super::dialogs::TITLE_INPUT,
                        tx.focus_visible() || tx.by_keys(),
                    );
                }
            }),
        );
    col()
        .key("feed-bar-slot")
        .w_full()
        .items_center()
        .px(space::LG)
        .pt(space::XS)
        .child(line)
}

/// One row of the feed's virtualised list: the heading of a day, or a thread. A heading is a row of
/// its own (not a part of the thread's row) so a thread's row keeps its height when an older page
/// goes in front and the heading over it goes away.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Entry {
    /// The day over `card` (the first thread of that day).
    Day {
        label: String,
        card: String,
    },
    Card(String),
}

/// The list as it is drawn: the threads oldest first, a heading over the first of each day.
fn entries(ws: &Workspace, group: &str, now: Timestamp) -> Vec<Entry> {
    let Some(feed) = ws.feed(group) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(feed.cards.len() * 2);
    let mut above = None;
    for id in &feed.cards {
        let Some(card) = ws.card(id) else {
            out.push(Entry::Card(id.clone()));
            continue;
        };
        if let Some(label) = card::bucket_heading(above, card, now) {
            out.push(Entry::Day {
                label: label.to_owned(),
                card: id.clone(),
            });
        }
        out.push(Entry::Card(id.clone()));
        above = Some(card);
    }
    out
}

/// What changes when the headings do: the group labels and the thread each stands over. A thread
/// added at the end of a group changes nothing; the first thread of a new group does.
fn headings_version(ws: &Workspace, group: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    for entry in entries(ws, group, (ws.now)()) {
        if let Entry::Day { label, card } = entry {
            (label, card).hash(&mut hash);
        }
    }
    hash.finish()
}

/// The cards, or what stands in for them.
fn list(ws: &Workspace, theme: &Theme, group: &str, title: &str) -> El {
    let feed = ws.feed(group);
    let (cards, load) = feed.map_or((0, Load::Idle), |feed| {
        (feed.cards.len(), feed.load.clone())
    });
    // Nothing to list yet (Lô 17): one dim line under the bar, not a message in the middle of the
    // screen. A failure to load is told in the danger ink, so it does not read as "nothing here".
    let empty = |message: String, failed: bool| {
        col()
            .key("feed-empty")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .items_center()
            .px(space::LG)
            .child(
                row()
                    .w_full()
                    .max_w(size::CHAT_COLUMN)
                    .px(space::MD)
                    .py(space::SM)
                    .child(
                        text(message)
                            .role("status")
                            .live_region(LiveRegion::Polite)
                            .font(theme.fonts().ui)
                            .color(if failed {
                                theme.danger
                            } else {
                                theme.text_secondary
                            })
                            .wrap(),
                    ),
            )
    };
    match (&load, cards) {
        (Load::Failed(why), _) => return empty(t(why).to_owned(), true),
        (Load::Idle | Load::Loading, 0) => {
            return empty(t("workspace.feed.loading").to_owned(), false);
        }
        (Load::Loaded, 0) => return empty(t("workspace.feed.empty").to_owned(), false),
        _ => {}
    }
    let cursor = feed.and_then(|feed| feed.cursor.clone());
    // The list is append only, but a heading is a row in the middle of it: when the groups move (a
    // new day, a heading appearing or going), the rows are keyed again.
    let epoch = (
        feed.map_or(0, |feed| feed.rows_epoch),
        headings_version(ws, group),
    );
    let scroll = feed.map(|feed| feed.scroll.clone());
    let group_key = group.to_owned();
    let rows: Rc<Vec<Entry>> = Rc::new(entries(ws, group, (ws.now)()));
    let (key_rows, build_rows, build_group) =
        (Rc::clone(&rows), Rc::clone(&rows), group.to_owned());
    let theme = *theme;
    let mut list = col()
        .key(FEED_LIST)
        .role("list")
        // Says how many threads it holds (the count is not drawn as a line any more, Lô 17).
        .label(t_args(
            "workspace.feed.list_label",
            &[
                ("title", title),
                (
                    "count",
                    &ws.group(group)
                        .map_or_else(|| cards.to_string(), |row| row.thread_count.to_string()),
                ),
            ],
        ))
        .focusable(true)
        // The ring is the cursor card's (`card::view`), keyboard only. That card may be scrolled
        // out of the virtualised list when Tab lands on it, and a focus with no ring anywhere is
        // invisible (WCAG 2.4.7): so a keyboard focus brings the cursor card into view.
        .no_focus_ring()
        .on_focus_change({
            let group = group.to_owned();
            move |s: &mut State, focused: bool, tx: &mut Tx| {
                if focused
                    && tx.focus_visible()
                    && let Some(id) = s.ws.feed(&group).and_then(|feed| feed.cursor.clone())
                {
                    tx.scroll_into_view_in(FEED_LIST, card::row_key(&id));
                }
            }
        })
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::stick_bottom())
        .on_key(on_key)
        .on_at_bottom_if(move |s: &mut State, bottom| {
            let feed = s.ws.feed_mut(&group_key);
            let changed = feed.at_bottom != bottom;
            feed.at_bottom = bottom;
            changed
        });
    if let Some(cell) = scroll {
        list = list.on_scroll_offset(move |at: rune::ScrollPos| {
            cell.set(super::state::Scroll {
                offset: at.offset[1],
                max: at.max[1],
            });
        });
    }
    if let Some(id) = &cursor {
        list = list.active_descendant(card::key(id));
    }
    list.child(
        col()
            .key("feed-rows")
            .growth(GrowthSpec::default())
            .w_full()
            .virtual_rows(
                rows.len(),
                CARD_HEIGHT,
                move |_: &State, index| match key_rows.get(index) {
                    Some(Entry::Day { card, .. }) => Cow::Owned(format!("row-day-{card}")),
                    Some(Entry::Card(id)) => Cow::Owned(card::row_key(id)),
                    None => Cow::Borrowed("missing"),
                },
                move |s: &State, index| {
                    let now = (s.ws.now)();
                    let cell = col().w_full().max_w(size::CHAT_COLUMN);
                    match build_rows.get(index) {
                        // The same padding whatever is above: a heading that becomes the first
                        // row (or stops being it) when an older page goes in front must not change
                        // height.
                        Some(Entry::Day { label, .. }) => col()
                            .w_full()
                            .items_center()
                            .px(space::LG)
                            .pt(space::XL)
                            .pb(space::XS)
                            .child(cell.child(day_heading(label.clone(), &theme))),
                        Some(Entry::Card(id)) => {
                            let at =
                                s.ws.feed(&build_group)
                                    .and_then(|feed| feed.cursor.as_ref())
                                    == Some(id);
                            let cell = match s.ws.card(id) {
                                Some(found) => cell.child(card::view(found, &theme, now, at)),
                                None => cell,
                            };
                            col()
                                .w_full()
                                .items_center()
                                .px(space::LG)
                                .py(space::XS)
                                .child(cell)
                        }
                        None => col().w_full(),
                    }
                },
            )
            .virtual_rows_append_only()
            // An older page goes in front of the list: a new epoch makes it rekey (it keeps the
            // rows on screen where they are by itself).
            .virtual_rows_version(epoch)
            .on_visible_rows({
                let group = group.to_owned();
                move |s: &mut State, rows: std::ops::Range<usize>| {
                    // The first card is on screen: ask for older ones (once per page).
                    let feed = s.ws.feed_mut(&group);
                    if rows.start == 0
                        && feed.next_before.is_some()
                        && !feed.loading_older
                        && !feed.older_wanted
                    {
                        feed.older_wanted = true;
                        return true;
                    }
                    false
                }
            }),
    )
}

/// "Cũ hơn", "Hôm qua" or "Hôm nay" over the first thread of its group: dim, lined up with the rows'
/// titles. Said by each row's name ("tạo hôm nay"), so it is hidden from assistive tech.
fn day_heading(label: String, theme: &Theme) -> El {
    text(label)
        .key("day")
        .font(theme.fonts().caption_medium)
        .color(theme.text_secondary)
        .a11y_hidden()
        .px(space::MD)
}

/// "Bắt đầu thread trong <group>": the same writing area as a chat's.
fn composer(ws: &Workspace, theme: &Theme, group: &str, title: &str, connected: bool) -> El {
    let Some(feed) = ws.feed(group) else {
        return el();
    };
    let edit_group = group.to_owned();
    let submit_group = group.to_owned();
    let target = Target::Feed(group.to_owned());
    let paste_target = target.clone();
    let field = TextArea::new(&feed.draft)
        .plain()
        .placeholder(t_args(
            "workspace.feed.composer.placeholder",
            &[("title", title)],
        ))
        .label(t_args("workspace.feed.composer.label", &[("title", title)]))
        .width(None)
        .auto_grow(MIN_LINES, MAX_LINES)
        .on_edit(move |s: &mut State| &mut s.ws.feed_mut(&edit_group).draft)
        .on_submit(move |s: &mut State, tx: &mut Tx| submit(s, tx, &submit_group))
        .on_input_paste(
            move |s: &mut State, content: &ClipboardContent, tx: &mut Tx| {
                attach_ui::paste(s, &paste_target, content, tx)
            },
        )
        .build(&theme.kit())
        .key(COMPOSER)
        .help(t("workspace.feed.composer.help"));
    let sendable = connected
        && !feed.composing
        && super::title::from_message(feed.draft.text.trim()).is_some();
    // The toolbar is the thread composer's too (`ComposerToolbar`): "Đính kèm", then the send button.
    // No context line: a feed has no run yet, and nothing is made up for it.
    let why = if !connected {
        Some(t("workspace.feed.composer.why.offline"))
    } else if feed.composing {
        Some(t("workspace.feed.composer.why.creating"))
    } else if let Some(why) = feed.attach.reason_waiting() {
        Some(t(why))
    } else if !sendable {
        Some(if feed.attach.is_empty() {
            t("workspace.feed.composer.why.empty")
        } else {
            // A message with only files is refused by the daemon ("message is empty").
            t("workspace.feed.composer.why.files_only")
        })
    } else {
        None
    };
    let submit_group = group.to_owned();
    // No provider is known for a thread that does not exist yet: the chips say it may not read them.
    let toolbar = ComposerToolbar::view_with_attach(
        attach_ui::button(feed.attach.support, None, &target, theme),
        None,
        ComposerToolbar::send(theme, t("workspace.feed.composer.send"), why)
            .on_press_tx(move |s: &mut State, tx: &mut Tx| submit(s, tx, &submit_group)),
    );
    let chips = attach_ui::chips(&feed.attach, None, &target, theme);
    let mut frame = ComposerFrame {
        focused: feed.attach.dropping,
    }
    .view(theme, chips, field, toolbar);
    if feed.attach.dropping {
        frame = frame.child(attach_ui::drop_hint(theme));
    }
    if let Some(error) = feed.composer_error {
        frame = frame.child(
            text(t(error))
                .key("feed-composer-error")
                .role("alert")
                .font(theme.fonts().caption)
                .color(theme.danger)
                .wrap(),
        );
    }
    if !connected {
        frame = frame.child(
            text(t("workspace.feed.composer.offline"))
                .key("feed-composer-offline")
                .role("status")
                .font(theme.fonts().caption)
                .color(theme.text_secondary)
                .wrap(),
        );
    }
    col()
        .key("feed-composer-slot")
        .w_full()
        .items_center()
        .px(space::LG)
        .pt(space::XS)
        .pb(space::LG)
        .child(frame.max_w(size::CHAT_COLUMN))
}

/// Enter in the composer and its send button: queues the message (the link makes the thread, then
/// sends the message in it); in fixture mode the thread is made here.
fn submit(s: &mut State, tx: &mut Tx, group: &str) {
    let connected = s.connection == Some(Connection::Connected) || s.live.is_none();
    if !connected {
        return;
    }
    if s.live.is_none() {
        if s.ws.submit_composer_local(group) {
            tx.scroll_to_bottom_instant(FEED_LIST);
        }
        return;
    }
    if s.ws.submit_composer(group) {
        tx.request_poll();
    }
}
