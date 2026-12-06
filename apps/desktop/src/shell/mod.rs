//! M2-T11 S1 Shell (`docs/ui/slice-1-screens.md` §2): sidebar / main / inspector layout,
//! resize, empty state, main shortcuts. Feature panes are mounted by later tasks (T12-T15)
//! into the slots marked in `view.rs`.

pub mod actions;
pub mod header;
pub mod layout;
pub mod onboarding;
pub mod palette;
pub mod prefs;
pub mod settings;
pub mod state;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_lights;
#[cfg(test)]
mod tests_m3_accounts;
#[cfg(test)]
mod tests_t19;
#[cfg(test)]
mod tests_t20;
#[cfg(test)]
mod tests_t21;
#[cfg(test)]
mod tests_t22;
#[cfg(test)]
mod tests_t23;
#[cfg(test)]
mod tests_t25;
#[cfg(test)]
mod tests_t25_poc;
#[cfg(test)]
mod tests_t25_requests;
#[cfg(test)]
mod tests_t28;
#[cfg(test)]
mod tests_t30;
pub mod toast;
pub mod view;

use rune::{App, AppSpec, Titlebar};

use state::{Phase, State};

/// Dev-only: `EMZA_SHELL_PHASE=loading|empty|ready|down` picks the screen for `--snap`.
/// Not compiled into release; `ready` shows a labelled dev project, not real data.
#[cfg(debug_assertions)]
fn initial_phase() -> Phase {
    match std::env::var("EMZA_SHELL_PHASE").as_deref() {
        Ok("loading") => Phase::Loading,
        Ok("ready") => Phase::Ready,
        Ok("down") => Phase::RuntimeDown,
        _ => Phase::Empty,
    }
}

/// Release always talks to the daemon. Debug does when `EMZA_DESKTOP_SOURCE=live`
/// (`scripts/dev-desktop.sh`); otherwise it keeps the fixture previews.
fn live_mode() -> bool {
    !cfg!(debug_assertions) || std::env::var("EMZA_DESKTOP_SOURCE").as_deref() == Ok("live")
}

fn make_live(prefs: prefs::Prefs, path: Option<std::path::PathBuf>) -> State {
    match crate::chat::live::socket_path() {
        Some(socket) => {
            let mut s = State::new(Phase::Loading, prefs, path);
            s.live = Some(crate::chat::live::Live::connect(&socket));
            s
        }
        // No `$HOME` and no `$EMZA_SOCKET`: nowhere to look for the daemon.
        None => State::new(Phase::RuntimeDown, prefs, path),
    }
}

fn make_state() -> State {
    let path = prefs::default_path();
    let p = path.as_deref().map(prefs::Prefs::load).unwrap_or_default();
    if live_mode() {
        return make_live(p, path);
    }
    make_fixture(p, path)
}

#[cfg(debug_assertions)]
fn make_fixture(p: prefs::Prefs, path: Option<std::path::PathBuf>) -> State {
    let mut s = State::new(initial_phase(), p, path);
    if let Some(chat) = crate::chat::Chat::from_env() {
        s.phase = Phase::Ready;
        s.project = Some("Sample project".into());
        s.chat = Some(chat);
    } else if s.phase == Phase::Ready {
        s.project = Some("dev-project".into());
    }
    if s.phase == Phase::Ready {
        crate::slice_playback::configure(&mut s);
    }
    s
}

#[cfg(not(debug_assertions))]
fn make_fixture(p: prefs::Prefs, path: Option<std::path::PathBuf>) -> State {
    make_live(p, path)
}

/// The app's spec. Lô 19: it loads the OpenCode theme's fonts, Inter (variable) and IBM Plex Mono,
/// instead of Rune's built-in Inter.
fn app_spec() -> AppSpec<State> {
    AppSpec::<State> {
        poll: Some(poll),
        fonts: emza_design_system::FONTS,
        families: emza_design_system::FAMILIES,
        ..AppSpec::new("Emza", (1100.0, 720.0), make_state, view::view)
    }
}

pub fn run() {
    let spec = app_spec();
    // T20: no drawn titlebar band. The native titlebar area covers the sidebar's top row and
    // the content panel header; macOS keeps its traffic lights over the sidebar, centred on that
    // row, and `Cx::chrome_insets` tells the view how much to leave clear.
    let (x, y) = view::TRAFFIC_LIGHTS;
    App::new(spec)
        .titlebar(Titlebar::new(view::TITLEBAR_H).traffic_lights(x, y))
        .on_key_capture(actions::on_key)
        .run();
}

/// Lô 15: the feed says "3 hours ago", "yesterday": those move on while nothing else changes, so the
/// view is rebuilt when the wall-clock minute changes, and only while a screen that shows times is
/// up. The poll asks to be woken just after the next minute starts (a deadline of the frame loop,
/// no timer thread). Returns whether the view needs to be rebuilt.
fn tick_times(s: &mut State, tx: &mut rune::Tx) -> bool {
    use std::time::Duration;
    let secs = (s.ws.now)().as_second();
    tx.wake_after(Duration::from_secs(
        60 - secs.rem_euclid(60).unsigned_abs() + 1,
    ));
    let minute = secs.div_euclid(60);
    let moved = minute != s.times_minute;
    s.times_minute = minute;
    moved && s.phase == Phase::Ready && !s.settings_open && s.ws.route.is_some()
}

pub(crate) fn poll(s: &mut State, elapsed: f64, tx: &mut rune::Tx) -> bool {
    // T25: widths and open states live in the kit's panes; save them once a drag is over.
    s.sync_prefs();
    let mut changed = toast::tick(s, elapsed, tx);
    changed |= tick_times(s, tx);
    // T13: "Stop and send" sends the draft once the stopped run has ended.
    changed |= crate::chat::drive_send_after_stop(s, tx);
    // Lô 12: a screen the user came back to is scrolled where it was left.
    crate::workspace::nav::restore(s, tx);
    if s.live.is_some() {
        return crate::chat::live::poll(s, elapsed, tx) || changed;
    }
    #[cfg(debug_assertions)]
    if s.project.is_some() {
        changed |= crate::slice_playback::poll(s, elapsed, tx);
    }
    changed
}
