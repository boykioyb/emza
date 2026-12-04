//! Shell commands and the window-wide keymap (S1 shortcuts).
//! ⌘K palette · ⌘N new thread (in the open group) · ⌘[ back · ⌘, settings · ⌘⇧I toggle inspector;
//! Esc goes back from a thread to where it was opened (Lô 12).
//! Esc-to-stop-run belongs to the composer (T13/T14), not here.
//!
//! T22: Settings is a route of the content panel, not an overlay. ⌘, (or the header button, the
//! sidebar row, the ⌘K item) opens it in place of the thread; Esc or its back button returns to
//! the same thread with the same draft, focus back where it was. Picking a thread, ⌘N or ⌘⇧I
//! leave it too.

use rune::{KeyEvent, Tx};

use super::state::{Appearance, Phase, State};

/// ⌘K. T22: the palette opens over whatever the panel shows, Settings included.
pub fn open_palette(s: &mut State) {
    s.project_menu_open = false;
    if !s.palette_open {
        s.palette.open();
    }
    s.palette_open = true;
}

/// ⌘K and the header button, from a handler that knows focus (T28): the kit dialog opens on its ✕
/// (the first Tab stop), so the filter field is focused explicitly, as the sidebar's dialogs do
/// their name field. The dialog hands focus back to where it was when it closes.
pub fn open_palette_tx(s: &mut State, tx: &mut Tx) {
    open_palette(s);
    tx.focus_when_shown(super::palette::INPUT, tx.focus_visible() || tx.by_keys());
}

/// Shows the Settings screen (T22). Opening it again while shown changes nothing. Closes the
/// palette and the drawer it may be opened from.
pub fn open_settings(s: &mut State) {
    s.project_menu_open = false;
    s.palette_open = false;
    s.drawer_open = false;
    s.settings_open = true;
}

/// [`open_settings`] from a handler that knows focus: remembers what had it and moves it to the
/// screen's back button, with the ring when the keyboard opened it. The palette does not count:
/// its field goes away with it (T28: focus stays in the field, whichever way a row was chosen), so
/// leaving Settings opened from ⌘K returns to the composer when the chat is shown, instead of
/// leaving focus nowhere (T23, closes T22-F01).
pub fn open_settings_tx(s: &mut State, tx: &mut Tx) {
    if !s.settings_open {
        s.settings_return = if s.palette_open {
            crate::chat::shown(s).then(|| crate::chat::COMPOSER_INPUT.to_owned())
        } else {
            tx.focused().map(str::to_owned)
        };
    }
    open_settings(s);
    tx.focus_when_shown(SETTINGS_BACK, tx.focus_visible() || tx.by_keys());
}

/// Leaves the Settings screen for the thread under it (T22): the thread selection and the chat
/// with its draft were never touched. Focus goes back to what had it when Settings opened.
pub fn close_settings(s: &mut State, tx: &mut Tx) {
    if !s.settings_open {
        return;
    }
    s.settings_open = false;
    if let Some(key) = s.settings_return.take() {
        tx.return_focus(key, tx.focus_visible() || tx.by_keys());
    }
}

/// Key of the Settings screen's back button (focused as it opens).
pub const SETTINGS_BACK: &str = "settings-back";

/// ⌘N, the "New thread" row of the palette and the rail's button: the dialog of a new root thread
/// in the group on screen. With no group open (or while a dialog's request is with the daemon)
/// nothing opens.
pub fn new_thread(s: &mut State, tx: &mut Tx) {
    // Not over a dialog that is open: it would be replaced, and what was typed in it lost.
    if s.ws.dialog.is_some() {
        return;
    }
    s.palette_open = false;
    s.project_menu_open = false;
    // T22: the dialog is for the group's feed, so Settings gives way to it.
    s.settings_open = false;
    s.settings_return = None;
    if s.phase == Phase::Ready
        && let Some(group) = s.ws.open_group_id().map(str::to_owned)
        && s.ws.begin_thread(&group)
    {
        tx.focus_when_shown(
            crate::workspace::dialogs::TITLE_INPUT,
            tx.focus_visible() || tx.by_keys(),
        );
    }
}

/// Theme from Settings: applies on the next frame and is saved with the other prefs (T22).
pub fn set_appearance(s: &mut State, a: Appearance) {
    s.prefs.appearance = a;
    s.save_prefs();
}

/// Interface language from Settings (M3-T21): the next frame draws every converted string in it, and
/// it is saved with the other prefs.
pub fn set_locale(s: &mut State, locale: crate::i18n::LocalePref) {
    s.prefs.locale = locale;
    s.save_prefs();
}

pub fn set_high_contrast(s: &mut State, on: bool) {
    s.prefs.high_contrast = on;
    s.save_prefs();
}

pub fn set_compact(s: &mut State, on: bool) {
    s.prefs.compact = on;
    s.save_prefs();
}

/// The palette's own close (its ✕ and outside click): Settings under it stays (T22).
pub fn close_palette(s: &mut State) {
    s.palette_open = false;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    Palette,
    NewThread,
    Back,
    Settings,
    ToggleInspector,
}

/// Pure key → shortcut mapping so it can be tested without a window.
pub fn map_key(ev: &KeyEvent) -> Option<Shortcut> {
    if ev.mods.alt || (ev.mods.ctrl && !ev.mods.cmd) {
        return None;
    }
    if ev.is_command('k') && !ev.mods.shift {
        Some(Shortcut::Palette)
    } else if ev.is_command('n') && !ev.mods.shift {
        Some(Shortcut::NewThread)
    } else if ev.is_command('[') && !ev.mods.shift {
        Some(Shortcut::Back)
    } else if ev.is_command(',') {
        Some(Shortcut::Settings)
    } else if ev.is_command('i') && ev.mods.shift {
        Some(Shortcut::ToggleInspector)
    } else {
        None
    }
}

/// An IME composition is open in a field that can hold focus (the thread's composer, the feed's
/// composer): an Esc then belongs to the IME (it cancels the composition), not to
/// the window (back, close the inspector or Settings).
fn composing(s: &State) -> bool {
    s.chat
        .as_ref()
        .is_some_and(|chat| chat.draft.is_composing())
        || s.ws
            .open_group_id()
            .and_then(|group| s.ws.feed(group))
            .is_some_and(|feed| feed.draft.is_composing())
}

/// Window-wide key capture. Returns true when the key was taken.
pub fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    use crate::inspector::view::{close, open_latest};
    // T13: the composer's "Stop and send" question is a modal too: Esc belongs to it and the window
    // shortcuts wait (a ⌘N under it would move to a thread whose run it is about to stop).
    let asking = s
        .chat
        .as_ref()
        .is_some_and(crate::chat::Chat::asking_stop_and_send);
    let overlay =
        s.palette_open || s.drawer_open || s.project_menu_open || s.ws.dialog.is_some() || asking;
    if asking && ev.key != rune::Key::Escape && map_key(ev).is_some() {
        return true;
    }
    if ev.key == rune::Key::Escape && !overlay && !composing(s) {
        // T22: Settings first; the inspector is not shown under it.
        if s.settings_open {
            close_settings(s, tx);
            return true;
        }
        if s.inspector_open() {
            close(s, tx);
            return true;
        }
        // Lô 12: from a thread, back to the feed (or the thread) it was opened from.
        if s.ws.open_thread_id().is_some() && crate::workspace::nav::back(s, tx) {
            return true;
        }
    }
    match map_key(ev) {
        Some(Shortcut::NewThread) => new_thread(s, tx),
        // ⌘[ is the browser's back: Settings first (it replaces the screen), then the thread.
        Some(Shortcut::Back) if s.settings_open => close_settings(s, tx),
        Some(Shortcut::Back) if !overlay => {
            if !crate::workspace::nav::back(s, tx) {
                return false;
            }
        }
        Some(Shortcut::Back) => return false,
        // T22: from Settings, ⌘⇧I goes back to the thread and shows its inspector.
        Some(Shortcut::ToggleInspector) if s.settings_open => {
            close_settings(s, tx);
            if !s.inspector_open() {
                open_latest(s, tx);
            }
        }
        Some(Shortcut::ToggleInspector) if s.inspector_open() => close(s, tx),
        Some(Shortcut::ToggleInspector) => open_latest(s, tx),
        Some(Shortcut::Settings) => open_settings_tx(s, tx),
        Some(Shortcut::Palette) => open_palette_tx(s, tx),
        None => return false,
    }
    true
}
