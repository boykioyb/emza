//! M2-T30: feedback for a short action (copying) as a kit `Toast` in a `ToastRegion`, mounted with
//! the other overlays by `kit::root`. Until now a copy changed nothing on screen. One toast at a
//! time, replaced by the next, taken down after [`LIFETIME`] seconds. It has no ✕ and no action, takes
//! no focus and never shows what was copied (a reply or an event can hold something private). The
//! kit region's accessible name is fixed English ("Notifications", `GAP-07`), so it is renamed here. The kit puts the stack bottom right, which is where the composer's Send button
//! is: it is pinned top right, under the toolbar.
//!
//! A copy says "Đã sao chép" only once the clipboard accepted it (`Tx::copy_then`); when the system
//! refuses, the toast says so.
//!
//! Motion is the kit's (a presence transition with a spring); Rune turns it into a fade under the
//! system's reduced-motion setting and this app adds none of its own
//! (`tests_t30::t30_a_toast_shows_and_goes_away_with_reduced_motion_on_and_off`).

use std::time::Duration;

use emza_design_system::kit::{self, Toast, ToastRegion};
use emza_design_system::{Theme, icons, space};
use rune::{El, Tx};

use super::state::State;
use super::view::TITLEBAR_H;
use crate::i18n::t;

/// Key of what copying says ("Đã sao chép").
pub(crate) const COPIED: &str = "shell.toast.copied";
/// Key of what a refused copy says ("Không sao chép được").
pub(crate) const COPY_FAILED: &str = "shell.toast.copy_failed";
/// Key of the name of the region for screen readers ("Thông báo"; the kit's is "Notifications", `GAP-07`).
const REGION: &str = "shell.toast.region";
/// Seconds a toast stays.
pub(crate) const LIFETIME: f64 = 2.5;
const KEY: &str = "toast";

/// The toast on screen. `since` is stamped by [`tick`] on the first poll after it was shown (the
/// handler that shows it does not know the clock).
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub text: String,
    /// Whether it reports something that worked (a check) or failed (an alert).
    ok: bool,
    since: Option<f64>,
}

/// Puts `tx.copy` and its feedback together: every copy button calls this. The toast waits for the
/// clipboard's answer, so it never says "copied" for a copy the system refused.
pub(crate) fn copy(tx: &mut Tx, text: String) {
    tx.copy_then(text, |s: &mut State, result, _| match result {
        Ok(()) => show(s, COPIED),
        Err(_) => show_failure(s, COPY_FAILED),
    });
}

/// Shows the catalog string of `key` as done, replacing a toast already up (and restarting its
/// time). The words are those of the language at the moment it is shown: a toast lives 2.5 s.
pub(crate) fn show(s: &mut State, key: &'static str) {
    s.toast = Some(Shown {
        text: t(key).to_owned(),
        ok: true,
        since: None,
    });
}

/// Shows the catalog string of `key` as failed (an alert, not a check).
pub(crate) fn show_failure(s: &mut State, key: &'static str) {
    s.toast = Some(Shown {
        text: t(key).to_owned(),
        ok: false,
        since: None,
    });
}

/// Called from `shell::poll`: starts the toast's clock and takes it down when it is due. Returns
/// whether the view changed.
pub(crate) fn tick(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let Some(toast) = &mut s.toast else {
        return false;
    };
    let since = *toast.since.get_or_insert(now);
    let left = since + LIFETIME - now;
    if left <= 0.0 {
        s.toast = None;
        true
    } else {
        tx.wake_after(Duration::from_secs_f64(left));
        false
    }
}

/// The region with the toast, pushed into the window's overlay layer.
pub(crate) fn overlay(s: &State, p: &Theme, layer: &mut Vec<El>) {
    let Some(shown) = &s.toast else {
        return;
    };
    let k = kit::overlay(p);
    let toast = Toast::new(KEY, shown.text.clone())
        .icon(
            &k,
            if shown.ok {
                &icons::CHECK
            } else {
                &icons::TRIANGLE_ALERT
            },
        )
        .build(&k);
    layer.push(
        ToastRegion::new()
            .toast(toast)
            .build(&k)
            .label(t(REGION))
            // Top right, under the toolbar, not over the composer (the kit's own place). `pin` takes
            // (left, top, right, bottom).
            .pin(None, Some(TITLEBAR_H + space::SM), Some(space::LG), None),
    );
}
