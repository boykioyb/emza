//! The group feed (Lô 12): groups in the sidebar, the cards of a group's root threads as the main
//! screen, a thread (chat with its child cards) replacing it when opened. `state` is what is shown;
//! `chat::live` fills it from the daemon.

pub mod card;
pub mod dialogs;
pub mod feed;
#[cfg(debug_assertions)]
pub mod fixture;
pub mod nav;
pub mod projects;
pub mod sidebar;
pub mod state;
pub mod time;
pub mod title;
pub mod today;

#[cfg(test)]
#[cfg(debug_assertions)] // the fixture workspace is debug-only
mod tests_screens;

#[cfg(test)]
mod tests_state;
