use rune::{El, el, row, text};

use crate::components::Icon;
use crate::i18n::t;
use crate::{Theme, icons, size, space};

/// Connection/health state shown at the right of the status bar. Always a word + dot, never
/// color alone. `Unknown` is its own state: we do not pretend to be connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    Connected,
    Reconnecting,
    Disconnected,
    Unknown,
}

impl Health {
    pub fn word(self) -> &'static str {
        match self {
            Self::Connected => t("ds.status.connected"),
            Self::Reconnecting => t("ds.status.reconnecting"),
            Self::Disconnected => t("ds.status.disconnected"),
            Self::Unknown => t("ds.status.unknown"),
        }
    }
}

/// Footer bar: left = context (workspace path, branch), right = health. Quota/token appear
/// only when reported; otherwise the caller passes `Reported::unknown` through `UnknownValue`.
/// T21: the left side is a folder glyph + caption, as in the Rune opencode demo's footer, both
/// inset by the panel padding (`Metrics::pad_x`). Lô 13: an empty `left` shows nothing there (the
/// app has no context to say yet: the project name is already in the sidebar), and the health is
/// a dot and a word, not a chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusBar {
    pub left: String,
    pub health: Health,
}

impl StatusBar {
    pub fn view(&self, theme: &Theme, mut middle: Option<El>) -> El {
        let f = theme.fonts();
        let tint = match self.health {
            Health::Connected => theme.success,
            Health::Reconnecting => theme.warning,
            Health::Disconnected => theme.danger,
            Health::Unknown => theme.text_secondary,
        };
        let label = if self.left.is_empty() {
            self.health.word().to_owned()
        } else {
            format!("{}, {}", self.left, self.health.word())
        };
        let mut bar = row()
            .key("status-bar")
            .role("status")
            .label(label)
            .w_full()
            .h(size::STATUS_BAR)
            .px(theme.metrics().pad_x)
            .gap(space::MD)
            .items_center();
        if self.left.is_empty() {
            // Lô 21 (the mockup): with nothing on the left, what `middle` says (the fixtures' note)
            // stands there, and the health stays at the right.
            bar = bar.children(middle.take()).child(el().grow(1.0).min_w(0.0));
        } else {
            bar = bar
                .child(
                    Icon::new(&icons::FOLDER)
                        .color(theme.text_secondary)
                        .view(theme)
                        .key("status-folder"),
                )
                .child(
                    text(self.left.clone())
                        .font(f.caption)
                        .color(theme.text_secondary)
                        .truncate()
                        .grow(1.0)
                        .min_w(0.0),
                );
        }
        if let Some(m) = middle {
            bar = bar.child(m);
        }
        // T30 (gap audit #34, `GAP-11`: the kit has no status bar): the connection word in the
        // secondary ink with the state dot before it (word and dot, never colour alone). Lô 13: no
        // chip behind the word. The row is read as one status by the bar's own label.
        bar.child(
            row()
                .key("status-health")
                .gap(space::XS + 2.0)
                .items_center()
                .a11y_hidden()
                .child(el().w(6.0).h(6.0).radius(3.0).fill(tint))
                .child(
                    text(self.health.word())
                        .key("status-health-word")
                        .font(f.caption)
                        .color(theme.text_secondary),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_is_a_word_not_connected() {
        assert_eq!(Health::Unknown.word(), "Chưa rõ");
        assert_ne!(Health::Unknown.word(), Health::Connected.word());
    }
}
