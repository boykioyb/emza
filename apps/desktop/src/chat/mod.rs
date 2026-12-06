//! M2-T14 S3 chat + M2-T13 S4 composer. Debug builds can replay protocol fixtures
//! (`EMZA_CHAT_SCENARIO`); the live path (M2-T16c, `live.rs`) talks to the daemon over UDS.

pub(crate) mod bot;
mod composer;
mod head;
pub(crate) mod live;
pub(crate) mod rows;
mod state;
#[cfg(test)]
#[cfg(debug_assertions)] // fixture replay is debug-only
mod tests;
#[cfg(test)]
mod tests_attach;
#[cfg(test)]
mod tests_composer;
#[cfg(test)]
mod tests_feed;
#[cfg(test)]
mod tests_form;
#[cfg(test)]
mod tests_live_daemon; // #[ignore]d: needs a real daemon (scripts/dev-desktop.sh --check)
#[cfg(test)]
mod tests_m3_settings;
#[cfg(test)]
mod tests_projects;
#[cfg(test)]
#[cfg(debug_assertions)] // fixture replay is debug-only
mod tests_t13;
#[cfg(test)]
mod tests_t16c;
#[cfg(test)]
#[cfg(debug_assertions)] // fixture replay is debug-only
mod tests_t20;
pub(crate) mod view;

#[cfg(debug_assertions)]
use rune::Tx;

use crate::shell::state::State;

pub(crate) use composer::INPUT as COMPOSER_INPUT;
pub(crate) use composer::{drive_send_after_stop, overlays as composer_overlays};
pub(crate) use state::Chat;

impl Chat {
    #[cfg(all(test, debug_assertions))]
    pub(crate) fn from_fixture(scenario: crate::dev_source::Scenario) -> Result<Self, String> {
        Self::new(scenario, 1.0)
    }

    pub(crate) fn inspection(&self, id: usize) -> Option<&crate::inspector::state::Run> {
        self.runs
            .iter()
            .find(|run| run.id == id)
            .map(|run| &run.inspection)
    }

    pub(crate) fn latest_attempt(&self) -> Option<usize> {
        self.runs.last().map(|run| run.id)
    }

    #[cfg(debug_assertions)]
    pub(crate) fn from_env() -> Option<Self> {
        use crate::dev_source::Scenario;
        use std::time::Duration;

        // Lô 21 evidence: the thread of the owner's screen has no run (`EMZA_DEV_FIXTURE=owner-empty`,
        // or `owner-children`, Lô 22).
        if matches!(
            std::env::var("EMZA_DEV_FIXTURE").as_deref(),
            Ok("owner-empty" | "owner-children")
        ) {
            return Some(Chat::new_empty());
        }

        let scenario = match std::env::var("EMZA_CHAT_SCENARIO").ok()?.as_str() {
            "normal" => Scenario::Normal,
            "missing-usage" => Scenario::MissingUsage,
            "failed" => Scenario::Failed,
            "interrupted" => Scenario::Interrupted,
            "no-interrupt-support" => Scenario::NoInterruptSupport,
            "duplicates" => Scenario::Duplicates,
            "unknown" => Scenario::Unknown,
            _ => return None,
        };
        let at = std::env::var("EMZA_CHAT_AT_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .map(Duration::from_millis);
        // Interactive preview is slow enough to use the controls. Snapshot offsets are at 1×.
        let mut chat = match Chat::new(scenario, if at.is_some() { 1.0 } else { 0.1 }) {
            Ok(chat) => chat,
            Err(error) => {
                eprintln!("Chat preview unavailable: {error}");
                return None;
            }
        };
        // T26 evidence: `--snap` cannot type, so a Markdown reply (heading, list, code block,
        // table, link) is seeded before the fixture's own deltas arrive.
        if std::env::var_os("EMZA_DEV_REPLY_MD").is_some() {
            chat.seed_reply(DEV_MARKDOWN);
        }
        // Lô 17 evidence: a longer reply read from a Markdown file (`EMZA_DEV_REPLY_MD_FILE`), with
        // headings, a list, bold, inline code and a code block, for the snaps that sit next to the
        // Rune demo's session.
        if let Some(text) = std::env::var_os("EMZA_DEV_REPLY_MD_FILE")
            .and_then(|path| std::fs::read_to_string(path).ok())
        {
            chat.seed_reply(&text);
        }
        // Lô 18 evidence (`EMZA_DEV_ATTACH=chips,sent,drop`): the composer with a chip of every kind,
        // the files under the first message, a drag over the composer.
        if let Ok(kinds) = std::env::var("EMZA_DEV_ATTACH") {
            let has = |kind: &str| kinds.split(',').any(|k| k == kind);
            if has("chips") || has("drop") {
                chat.attach = crate::attach::Attach::demo(has("drop"));
            }
            if has("sent") {
                chat.seed_files(crate::attach::Attach::demo_sent());
            }
        }
        if let Some(elapsed) = at {
            chat.advance(elapsed);
        }
        Some(chat)
    }
}

/// The reply `EMZA_DEV_REPLY_MD` seeds for the T26 snaps.
#[cfg(debug_assertions)]
const DEV_MARKDOWN: &str = "## Results\n\nCompleted **two tasks**:\n\n- read `Cargo.toml`\n- ran checks\n\n```rs\nfn main() {\n    println!(\"hello\");\n}\n```\n\n| Item | Status |\n| --- | --- |\n| Build | done |\n| Test | 389 pass |\n\nSee [the docs](https://example.com/docs). ";

#[cfg(debug_assertions)]
fn fixture_shown(s: &State) -> bool {
    crate::slice_playback::show_chat(s)
}

#[cfg(not(debug_assertions))]
fn fixture_shown(_: &State) -> bool {
    false
}

/// A count of tokens as the header says it: "165", "12.3K", "1.2M" (one decimal, from a thousand).
pub(crate) fn compact_count(n: u64) -> String {
    match n {
        0..1_000 => n.to_string(),
        1_000..1_000_000 => format!("{:.1}K", n as f64 / 1_000.0),
        _ => format!("{:.1}M", n as f64 / 1_000_000.0),
    }
}

/// Whether the main pane shows the chat (live: the thread the route names; debug: the fixture).
pub(crate) fn shown(s: &State) -> bool {
    s.chat.is_some()
        && match &s.live {
            Some(live) => live.shows(s.ws.open_thread_id()),
            None => fixture_shown(s),
        }
}

/// Fixture-mode poll (`slice_playback`); live mode polls through `live::poll`.
#[cfg(debug_assertions)]
pub(crate) fn poll(state: &mut State, clock: f64, tx: &mut Tx) -> bool {
    state
        .chat
        .as_mut()
        .is_some_and(|chat| chat.poll_shown(clock, tx))
}
