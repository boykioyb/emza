//! M2-T28: the ⌘K palette on the Rune kit (ADR-0017). A kit `Dialog` (scrim over the window,
//! modal trap, Esc / ✕ / outside press close it, focus goes back to where it was) holding a kit
//! `TextInput` that filters and a kit `PopupList` (embedded with `build_list`) of the commands and
//! the groups. The popup list takes no focus, so ↑/↓, Home/End and Enter are read from the field
//! (as the kit's `Combobox` does); the shortcut of a command is a kit `Keybind` on its row.
//!
//! Only what the app really has: "New thread" (⌘N, in the open group), "Open settings" (⌘,),
//! and the groups of the sidebar (the sidebar's "Find" row opens this palette). The filter is
//! client-side, over the command names and the group titles (NFC, case-insensitive, every word must occur); full-text search
//! is not here. An IME composition in the field is left alone: no key reaches the list until it
//! is committed.

use emza_design_system::components::Icon;
use emza_design_system::kit::{self, Keybind, PopupItem, PopupList, TextInput};
use emza_design_system::{Theme, icons, size, space};
use rune::{El, Icon as RuneIcon, Key, KeyEvent, TextEdit, Tx, col};
use unicode_normalization::{UnicodeNormalization, is_nfc};

use super::actions;
use super::state::{Phase, State};
use crate::i18n::t;

/// Key of the filter field; focus is in it while the palette is open.
pub(crate) const INPUT: &str = "palette-input";
/// Key of the list; its rows are `palette-list-option-{id}`.
pub(crate) const LIST: &str = "palette-list";
/// Groups offered while the field is empty, in sidebar order.
const THREADS_EMPTY: usize = 6;
/// Groups offered while it holds a filter.
const THREADS_FILTERED: usize = 20;

/// What the palette remembers while open: the filter and the highlighted row, by id (as the kit's
/// `Combobox` keeps its highlight), so a list that changes under it (a new thread, a reorder) does
/// not move the highlight to another row. Both are reset when it opens ([`Palette::open`]).
#[derive(Debug, Clone)]
pub struct Palette {
    pub query: TextEdit,
    pub active: Option<String>,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            query: TextEdit::new(""),
            active: None,
        }
    }
}

impl Palette {
    pub fn open(&mut self) {
        *self = Self::default();
    }
}

/// What a row does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Do {
    NewThread,
    Settings,
    /// Opens the feed of this group (its id).
    Group(String),
}

/// One row of the list, before it becomes a `PopupItem`.
#[derive(Debug, Clone)]
pub(super) struct Item {
    pub(super) id: String,
    label: String,
    /// Muted text after the label (the group that is already open).
    note: &'static str,
    glyph: &'static RuneIcon,
    /// The keycaps of the command's shortcut (`actions::map_key`), empty for a row without one.
    pub(super) keys: &'static [&'static str],
    enabled: bool,
    action: Do,
}

/// Shortcut keycaps shown on the commands, with the shortcut each stands for: a test ties them to
/// `actions::map_key`, so a hint never names a key that does nothing.
pub(crate) static SHORTCUTS: [(&str, [&str; 2], actions::Shortcut); 2] = [
    ("new-thread", ["⌘", "N"], actions::Shortcut::NewThread),
    ("settings", ["⌘", ","], actions::Shortcut::Settings),
];

fn keys_of(id: &str) -> &'static [&'static str] {
    SHORTCUTS
        .iter()
        .find(|(k, _, _)| *k == id)
        .map_or(&[], |(_, keys, _)| &keys[..])
}

/// NFC and lower case, so "Thiết" typed composed or decomposed matches either, as the sidebar
/// search does.
fn fold(text: &str) -> String {
    if is_nfc(text) {
        text.to_lowercase()
    } else {
        text.nfc().collect::<String>().to_lowercase()
    }
}

/// Every word of the filter occurs in the label.
fn matches(query: &str, label: &str) -> bool {
    let label = fold(label);
    fold(query)
        .split_whitespace()
        .all(|word| label.contains(word))
}

/// The rows for the current state: the commands, then the groups, narrowed by the filter.
pub(super) fn items(s: &State) -> Vec<Item> {
    let ready = s.phase == Phase::Ready;
    let query = s.palette.query.text.as_str();
    let mut rows = vec![
        Item {
            id: "new-thread".into(),
            label: t("shell.palette.new_thread").into(),
            note: "",
            glyph: &icons::SQUARE_PEN,
            keys: keys_of("new-thread"),
            enabled: ready && s.ws.open_group_id().is_some(),
            action: Do::NewThread,
        },
        Item {
            id: "settings".into(),
            label: t("shell.palette.open_settings").into(),
            note: "",
            glyph: &icons::SETTINGS,
            keys: keys_of("settings"),
            enabled: true,
            action: Do::Settings,
        },
    ];
    rows.retain(|row| matches(query, &row.label));
    if ready {
        let cap = if query.trim().is_empty() {
            THREADS_EMPTY
        } else {
            THREADS_FILTERED
        };
        let open = s.ws.open_group_id();
        let groups =
            s.ws.groups
                .iter()
                .filter(|group| matches(query, &crate::workspace::title::display(&group.title)))
                .take(cap);
        for group in groups {
            rows.push(Item {
                id: format!("group-{}", group.id),
                label: crate::workspace::title::display(&group.title),
                note: if open == Some(group.id.as_str()) {
                    t("shell.palette.open_now")
                } else {
                    ""
                },
                glyph: &icons::MESSAGE_SQUARE,
                keys: &[],
                enabled: true,
                action: Do::Group(group.id.clone()),
            });
        }
    }
    rows
}

/// Index of the highlighted row: the stored id if that row is there and enabled, else the first
/// enabled one (the list changes as the filter narrows).
fn settle(rows: &[Item], active: Option<&str>) -> Option<usize> {
    active
        .and_then(|id| rows.iter().position(|row| row.id == id && row.enabled))
        .or_else(|| rows.iter().position(|row| row.enabled))
}

/// The next enabled row from `from` in `step` (±1), wrapping.
fn walk(rows: &[Item], from: usize, step: isize) -> Option<usize> {
    let n = rows.len() as isize;
    (1..=n)
        .map(|k| (from as isize + step * k).rem_euclid(n.max(1)) as usize)
        .find(|i| rows.get(*i).is_some_and(|row| row.enabled))
}

/// Runs a row. The palette closes in the same handler as the command's own focus move
/// (`actions::new_thread`, `open_settings_tx`, `pick_group` all set `palette_open = false`); a
/// focus the handler asks for wins over the dialog's return to its opener, which only applies when
/// nothing asked. `open_settings_tx` reads `palette_open` first, which is why it is called while the
/// palette is still open.
fn run(s: &mut State, tx: &mut Tx, action: Do) {
    match action {
        Do::NewThread => actions::new_thread(s, tx),
        Do::Settings => actions::open_settings_tx(s, tx),
        Do::Group(id) => crate::workspace::nav::pick_group(s, &id),
    }
}

/// Picks the row `id` of the current list, if it is still there and enabled.
fn choose(s: &mut State, tx: &mut Tx, id: &str) {
    let action = items(s)
        .into_iter()
        .find(|row| row.id == id && row.enabled)
        .map(|row| row.action);
    if let Some(action) = action {
        run(s, tx, action);
    }
}

/// ↑/↓ (wrapping), Home/End (only while the field is empty and without Shift: with text they move
/// the caret, Shift selects, as in the kit's combobox) and Enter. Returns whether the key was
/// taken. A key during an IME composition is not ours. Not taken, unlike the kit's combobox:
/// PageUp/PageDown and Ctrl+N/P (the list is short).
fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if s.palette.query.is_composing() || ev.mods.cmd || ev.mods.ctrl || ev.mods.alt || ev.mods.logo
    {
        return false;
    }
    let rows = items(s);
    let at = settle(&rows, s.palette.active.as_deref());
    match ev.key {
        Key::Down | Key::Up if !rows.is_empty() => {
            let step = if ev.key == Key::Down { 1 } else { -1 };
            if let Some(next) = at.and_then(|i| walk(&rows, i, step)).or(at) {
                s.palette.active = Some(rows[next].id.clone());
            }
            true
        }
        Key::Home | Key::End
            if s.palette.query.text.is_empty() && !ev.mods.shift && !rows.is_empty() =>
        {
            let target = if ev.key == Key::Home {
                rows.iter().position(|row| row.enabled)
            } else {
                rows.iter().rposition(|row| row.enabled)
            };
            if let Some(i) = target {
                s.palette.active = Some(rows[i].id.clone());
            }
            true
        }
        Key::Enter => {
            if !tx.key_repeat()
                && let Some(i) = at
            {
                let action = rows[i].action.clone();
                run(s, tx, action);
            }
            true
        }
        _ => false,
    }
}

/// The palette's layer entry, mounted over the window by `kit::root` while `palette_open`.
pub(crate) fn overlays(s: &State, p: &Theme, layer: &mut Vec<El>) {
    if !s.palette_open {
        return;
    }
    let k = kit::overlay(p);
    let rows = items(s);
    let active = settle(&rows, s.palette.active.as_deref());
    let popup: Vec<PopupItem> = rows
        .iter()
        .map(|row| {
            let mut item = PopupItem::new(row.id.clone(), row.label.clone())
                .description(row.note)
                .leading(Icon::new(row.glyph).view(p))
                .disabled(!row.enabled);
            if !row.keys.is_empty() {
                item = item.trailing(Keybind::new(row.keys).build(&k));
            }
            item
        })
        .collect();
    let list = PopupList::<State>::new(LIST, "")
        .label(t("shell.palette.list_label"))
        .items(popup)
        .active(active)
        // Room for the commands and the threads offered while the field is empty, so the list does
        // not scroll on open (`PopupList`'s own default is a row short of it).
        .max_height(size::PALETTE_LIST)
        .empty_message(t("shell.palette.empty"))
        // The kit reports the hovered row by index; the highlight is kept by id.
        .on_active(|s: &mut State, i| {
            s.palette.active = items(s).get(i).map(|row| row.id.clone());
        })
        .on_choose(|s: &mut State, id, tx| choose(s, tx, id))
        .build_list(&k);
    let field = TextInput::new(&s.palette.query)
        .placeholder(t("shell.palette.placeholder"))
        .label(t("shell.palette.filter_label"))
        .leading_icon(&icons::SEARCH)
        .width(None)
        .on_edit(|s: &mut State| &mut s.palette.query)
        .on_change(|s: &mut State, _| {
            // Bounded like a title: the filter is local, but a paste of a megabyte would be matched
            // against every row on every frame.
            crate::workspace::title::clamp(&mut s.palette.query);
            s.palette.active = None;
        })
        .on_key(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| on_key(s, ev, tx))
        .build(&p.kit())
        .key(INPUT);
    kit::palette("palette", t("shell.palette.title"))
        .open(true)
        .close_label(t("shell.palette.close"))
        .on_close(actions::close_palette)
        .child(
            col()
                .key("palette")
                .w_full()
                .h(size::PALETTE_H)
                // The kit's `Dialog::fit` wants a body that can give way on a short window; the
                // list inside scrolls.
                .shrink()
                .min_h(0.0)
                .px(space::LG)
                .pb(space::LG)
                .gap(space::SM)
                .child(field)
                .child(list),
        )
        .build(&k, layer);
}
