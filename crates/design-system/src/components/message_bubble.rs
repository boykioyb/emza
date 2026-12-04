use rune::{El, col, row, text};

use super::Avatar;
use crate::i18n::t;
use crate::{Theme, size, space};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sender {
    User,
    Bot { name: String },
}

impl Sender {
    /// Who the message is from, as its header says it ("Bạn" for the user).
    pub fn name(&self) -> &str {
        match self {
            Self::User => t("ds.message.you"),
            Self::Bot { name } => name,
        }
    }
}

/// A message of a thread (Lô 20), the way Slack and MausBot show one: a flat row on the canvas, the
/// sender's avatar tile at the left, then the sender's name and the time on one line and the body
/// under them. Both the user's messages and the bot's are left-aligned in the same column; nothing
/// is boxed (the owner asked for a Slack-thread look). Content and footer are supplied by the caller
/// (the kit's `Markdown`, `RunFooter`, tool rows...).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageBubble {
    pub sender: Sender,
    /// Already formatted ("10:42"); empty when the message has no time of its own.
    pub time: String,
}

impl MessageBubble {
    /// Side of the sender's avatar tile.
    pub const AVATAR: f32 = 28.0;
    /// How far the text starts from the row's left edge: the avatar and the gap after it. What
    /// belongs to a message but is not one (a child thread's link) lines up with it.
    pub const INDENT: f32 = Self::AVATAR + space::MD;

    /// The line a message is named by: "Leader · 09:00" (or the name alone with no time).
    pub fn header(name: &str, time: &str) -> String {
        if time.is_empty() {
            name.to_owned()
        } else {
            format!("{name} · {time}")
        }
    }

    /// The sender's avatar tile, as it stands at the left of its messages. One place, so the row that
    /// says who took a thread (Lô 22) draws the very same tile as the messages of that sender.
    pub fn avatar(sender: &Sender, theme: &Theme) -> El {
        let name = sender.name();
        Avatar::new(name)
            .keyed(format!("message-{name}"))
            .size(Self::AVATAR)
            .view(theme)
    }

    pub fn aria_label(&self) -> String {
        let name = self.sender.name();
        if self.time.is_empty() {
            name.to_owned()
        } else {
            format!("{name}, {}", self.time)
        }
    }

    /// The row. The avatar tile is decorative (hidden from assistive tech) and so is the header's
    /// name and time: the group's own name ("Bạn, 09:00", "Leader, 09:00") says who and when once.
    pub fn view(&self, theme: &Theme, body: El, footer: Option<El>) -> El {
        let f = theme.fonts();
        let name = self.sender.name();
        let mut header = row()
            .key("message-header")
            .gap(space::SM)
            .items_center()
            .a11y_hidden()
            .child(
                text(name.to_owned())
                    .key("message-name")
                    .font(f.name)
                    .color(theme.text)
                    .a11y_hidden(),
            );
        if !self.time.is_empty() {
            header = header.child(
                text(self.time.clone())
                    .key("message-time")
                    .font(f.caption)
                    .color(theme.text_secondary)
                    .a11y_hidden(),
            );
        }
        let mut column = col()
            .key("message-column")
            .grow(1.0)
            .min_w(0.0)
            .gap(space::XS)
            .child(header)
            .child(body);
        if let Some(fo) = footer {
            column = column.child(fo);
        }
        let message = row()
            .key("message")
            .role("group")
            .label(self.aria_label())
            .w_full()
            .min_w(0.0)
            .gap(space::MD)
            .items_start()
            .max_w(size::THREAD_COLUMN)
            .child(Self::avatar(&self.sender, theme))
            .child(column);
        row().w_full().child(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        let b = MessageBubble {
            sender: Sender::Bot {
                name: "Leader-A".into(),
            },
            time: "10:42".into(),
        };
        assert_eq!(b.aria_label(), "Leader-A, 10:42");
        // The user is "Bạn"; a message with no time is named by its sender alone.
        let user = MessageBubble {
            sender: Sender::User,
            time: String::new(),
        };
        assert_eq!(user.sender.name(), "Bạn");
        assert_eq!(user.aria_label(), "Bạn");
        assert_eq!(MessageBubble::header("Bạn", ""), "Bạn");
        assert_eq!(
            MessageBubble::header("Leader-A", "10:42"),
            "Leader-A · 10:42"
        );
    }
}
