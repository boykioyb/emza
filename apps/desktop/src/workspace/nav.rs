//! Moving around: the sidebar's group, a card, back (the button, Esc, ⌘[) and the breadcrumb. Each
//! of them closes what it should (the drawer, the palette, Settings) and leaves the screen it came
//! from as it was, so back lands where the user was, scrolled where they were.

use rune::Tx;

use super::state::Route;
use crate::shell::state::State;

/// Key of the feed's list (its scroll viewport and its one focus stop).
pub const FEED_LIST: &str = "feed-list";

/// Key of the scrolling list on screen for `route`.
pub fn scroll_key(route: &Route) -> &'static str {
    match route {
        Route::Feed(_) => FEED_LIST,
        Route::Thread(_) => crate::chat::view::TRANSCRIPT,
    }
}

fn leave_overlays(s: &mut State) {
    s.drawer_open = false;
    s.project_menu_open = false;
    s.palette_open = false;
    s.settings_open = false;
    s.settings_return = None;
}

/// The sidebar's pick (a click, Enter or Space on a group): its feed, with nothing to go back to.
pub fn pick_group(s: &mut State, id: &str) {
    leave_overlays(s);
    s.ws.open_group(id);
}

/// The project switcher's pick: the project's groups replace the sidebar's and the screen is the
/// empty one (or the first group's feed), with nothing to go back to. Settings and the palette
/// close; the drawer stays, the next thing to pick is a group.
pub fn pick_project(s: &mut State, tx: &mut Tx, id: &str) {
    s.project_menu_open = false;
    s.palette_open = false;
    s.settings_open = false;
    s.settings_return = None;
    if s.ws.select_project(id) {
        if s.live.is_none() {
            // Fixture mode: nothing is listed from a daemon, what the workspace holds is all there is.
            s.ws.groups_load = super::state::Load::Loaded;
        }
        s.sync_prefs();
        tx.request_poll();
    }
}

/// A card was pressed (or Enter on the keyboard's card): its thread replaces the screen.
pub fn open_thread(s: &mut State, tx: &mut Tx, id: &str) {
    leave_overlays(s);
    s.ws.open_thread(id);
    // The reply is what a person opens a thread to write.
    tx.focus_when_shown(
        crate::chat::COMPOSER_INPUT,
        tx.focus_visible() || tx.by_keys(),
    );
    tx.request_poll();
}

/// The control focus goes to when a screen comes back: the feed's list, a thread's composer.
fn landing(route: &Route) -> &'static str {
    match route {
        Route::Feed(_) => FEED_LIST,
        Route::Thread(_) => crate::chat::COMPOSER_INPUT,
    }
}

/// Back to the place the user came from, scrolled as it was. Returns whether there was one.
pub fn back(s: &mut State, tx: &mut Tx) -> bool {
    let Some(frame) = s.ws.go_back() else {
        return false;
    };
    leave_overlays(s);
    s.restore_scroll = Some((scroll_key(&frame.route), frame.scroll));
    tx.focus_when_shown(landing(&frame.route), tx.focus_visible() || tx.by_keys());
    tx.request_poll();
    true
}

/// A step of the breadcrumb.
pub fn go_to(s: &mut State, tx: &mut Tx, route: &Route) {
    leave_overlays(s);
    let scroll = s.ws.go_to(route);
    s.restore_scroll = Some((scroll_key(route), scroll));
    tx.focus_when_shown(landing(route), tx.focus_visible() || tx.by_keys());
    tx.request_poll();
}

/// Puts a list back where it was left. Called every poll until the list is on screen again.
pub fn restore(s: &mut State, tx: &mut Tx) {
    let Some((key, scroll)) = s.restore_scroll.take() else {
        return;
    };
    if scroll.at_bottom() {
        tx.scroll_to_bottom_instant(key);
    } else {
        tx.scroll_to_instant(key, 0.0, scroll.offset);
    }
}
