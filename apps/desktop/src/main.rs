//! `emza-desktop`: native Rune shell for the M2 slice. S1 shell lives in `shell/`; feature
//! views (sidebar S2, chat S3, composer S4, inspector S5, banner S6) arrive in M2-T12..T15.
//! Colors come from `emza-design-system` tokens; no raw hex in views (`ui-conventions.md`).

#![forbid(unsafe_code)]

mod attach;
mod chat;
mod i18n;

// Dev event source (M2-T10a): debug builds only, never in release.
mod banner;
#[cfg(debug_assertions)]
#[allow(dead_code)] // consumed by chat/inspector views (T14/T15)
mod dev_source;
mod inspector;
#[allow(dead_code)] // `select` is the debug fallback selector; the app uses `live` (T16c)
mod live_source;
mod safe_error;
mod shell;
#[cfg(debug_assertions)]
mod slice_playback;
#[cfg(all(test, debug_assertions))]
mod slice_tests;
mod slice_ui;
mod workspace;

fn main() {
    shell::run();
}
