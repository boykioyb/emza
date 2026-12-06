//! Who answers a thread in M2: one bot, "Leader". This is the one place the UI knows its name and
//! its avatar: the bot's messages (`chat::view`), the row that opens every thread ("Leader nhận thread
//! này", `chat::head`) and the empty-state sentence of the shell read it from here.
//!
//! **A temporary exception to the rule "no hardcoded role" (ADR-0027, item 8):** M2 has no source
//! for the bot's name, because the project's Leader membership is M3's (ADR-0024). It ends when M3
//! has the Leader of the project: this module then reads that instead, and nothing else changes.

use emza_design_system::Theme;
use emza_design_system::components::{MessageBubble, Sender};
use rune::El;

/// The bot's name.
pub(crate) const NAME: &str = "Leader";

/// The bot as the sender of a message.
pub(crate) fn sender(name: &str) -> Sender {
    Sender::Bot {
        name: name.to_owned(),
    }
}

/// The bot's avatar tile: the same one at the left of its messages.
pub(crate) fn avatar(theme: &Theme, name: &str) -> El {
    MessageBubble::avatar(&sender(name), theme)
}
