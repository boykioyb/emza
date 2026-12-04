use rune::{Color, El, Tx, col, el, row, text};

use super::{Icon, IconButton};
use crate::i18n::t_args;
use crate::{Theme, icons, radius, space};

/// Width of an attachment card (Lô 18.1, owner-approved): three of them and their gaps fit a
/// 640 pt composer.
pub const CARD_WIDTH: f32 = 196.0;
/// Height of an attachment card: two lines of text and the 28 pt icon cell, with room.
pub const CARD_HEIGHT: f32 = 44.0;
/// The icon cell on the card's left.
const ICON_CELL: f32 = 28.0;
/// Size of the glyph in it.
const ICON_SIZE: f32 = 14.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachmentState {
    Ready,
    Uploading {
        percent: u8,
    },
    /// "25 MB, over 20 MB" - blocks sending.
    TooLarge {
        detail: String,
    },
    /// Unreadable / deleted / no permission / refused, in words that start with a capital and carry
    /// no "Error:" in front: the card is already red.
    Error {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentChip {
    pub name: String,
    /// Already formatted ("1,2 MB").
    pub size: String,
    pub state: AttachmentState,
}

impl AttachmentChip {
    /// True when this chip must block sending (S4 rules).
    pub fn blocks_send(&self) -> bool {
        matches!(
            self.state,
            AttachmentState::TooLarge { .. }
                | AttachmentState::Error { .. }
                | AttachmentState::Uploading { .. }
        )
    }

    /// True for a file that cannot be sent as it is (too large, refused): its icon is the red
    /// warning and its second line is red.
    pub fn is_bad(&self) -> bool {
        matches!(
            self.state,
            AttachmentState::TooLarge { .. } | AttachmentState::Error { .. }
        )
    }

    /// What the state says, `None` for a stored file (its second line is then its size).
    pub fn status_text(&self) -> Option<String> {
        match &self.state {
            AttachmentState::Ready => None,
            AttachmentState::Uploading { percent } => Some(t_args(
                "ds.attachment.uploading",
                &[("percent", &percent.to_string())],
            )),
            AttachmentState::TooLarge { detail } => Some(detail.clone()),
            AttachmentState::Error { reason } => Some(reason.clone()),
        }
    }

    /// The card's second line: the size of a stored file, else the state's words.
    pub fn detail(&self) -> String {
        self.status_text().unwrap_or_else(|| self.size.clone())
    }

    /// Name, size and the whole state, for assistive technology (the card cuts long text with "…").
    /// The size is left out when the state's words already begin with it ("25 MB, over 20 MB").
    pub fn aria_label(&self) -> String {
        let status = self.status_text();
        let mut parts = vec![self.name.clone()];
        let said = status
            .as_deref()
            .is_some_and(|status| !self.size.is_empty() && status.starts_with(&self.size));
        if !self.size.is_empty() && !said {
            parts.push(self.size.clone());
        }
        parts.extend(status);
        parts.join(", ")
    }

    /// The tooltip on hover: the whole name and the whole second line, one to a line (the card cuts
    /// both with "…").
    pub fn tooltip(&self) -> String {
        let detail = self.detail();
        if detail.is_empty() {
            self.name.clone()
        } else {
            format!("{}\n{detail}", self.name)
        }
    }

    /// Card with a `chip-remove` child (✕) the caller attaches the remove handler to.
    pub fn view(&self, theme: &Theme) -> El {
        self.card(theme)
            .child(Self::remove_button(theme, &self.name))
    }

    /// The card of a file still in the composer (Lô 18): the ✕ is wired to `on_remove`, which runs
    /// with the app's state (the card's own key says which file).
    pub fn view_removable<S: 'static>(
        &self,
        theme: &Theme,
        on_remove: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        self.card(theme)
            .child(Self::remove_button(theme, &self.name).on_press_tx(on_remove))
    }

    /// The card of a file of a message that was sent (Lô 18): the same card, name and size, and
    /// no ✕, a message is not edited. Not a Tab stop and not pressable (opening a file from history
    /// is a non-goal).
    pub fn view_sent(&self, theme: &Theme) -> El {
        self.card(theme)
    }

    /// The ✕: the design system's kit-based `IconButton`, 24 pt (Lô 18.1), always shown and a Tab stop.
    fn remove_button(theme: &Theme, name: &str) -> El {
        IconButton::new(&icons::X, t_args("ds.attachment.remove", &[("name", name)]))
            .compact()
            .view(theme)
            .key("chip-remove")
    }

    /// The card's own frame is `GAP-06` (the kit has the pill only inside its text fields). A fixed
    /// 196 x 44 row: the icon cell, the two lines (cut with "…" when long) and, added by the caller,
    /// the ✕. It is filled as the field it sits beside ([`Theme::field`]: the panel's own white in light, as
    /// the owner's mockup draws it, the first layer in dark), not the grey `surface` of a card, and set off
    /// by its edge. One thin neutral edge in every state: what is wrong is said by the icon and the words.
    fn card(&self, theme: &Theme) -> El {
        let c = theme.kit().c;
        let fonts = theme.fonts();
        let (edge_width, edge) = theme.card_edge();
        let bad = self.is_bad();
        let (glyph, glyph_color, glyph_key) = if bad {
            (&icons::TRIANGLE_ALERT, theme.danger, "chip-glyph-alert")
        } else {
            (&icons::FILE_TEXT, c.std_icon, "chip-glyph-file")
        };
        let cell = el()
            .key("chip-icon")
            .w(ICON_CELL)
            .h(ICON_CELL)
            .center()
            .radius(radius::MD)
            .fill(theme.inset())
            .child(
                Icon::new(glyph)
                    .size(ICON_SIZE)
                    .color(glyph_color)
                    .view(theme)
                    .key(glyph_key),
            );
        let mut lines = col().grow(1.0).min_w(0.0).child(
            text(self.name.clone())
                .key("chip-name")
                .font(fonts.link.lh(18.0))
                .color(c.text_strong)
                .truncate(),
        );
        let detail = self.detail();
        if !detail.is_empty() {
            lines = lines.child(
                text(detail)
                    .key("chip-detail")
                    .font(fonts.caption)
                    .color(self.detail_color(theme))
                    .truncate(),
            );
        }
        row()
            .role("group")
            .label(self.aria_label())
            .help(self.tooltip())
            .w(CARD_WIDTH)
            .h(CARD_HEIGHT)
            .pl(space::SM)
            .pr(space::XS)
            .gap(space::SM)
            .items_center()
            .radius(radius::LG)
            .fill(theme.field())
            .border(edge_width, edge)
            .child(cell)
            .child(lines)
    }

    /// The second line's colour: the kit's body grey (`text-base`, AA on the card's fill) and the danger's own
    /// for a file that cannot be sent. Never the edge's: it is a line, not text.
    fn detail_color(&self, theme: &Theme) -> Color {
        if self.is_bad() {
            theme.danger
        } else {
            theme.kit().c.std_text
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chip(state: AttachmentState) -> AttachmentChip {
        AttachmentChip {
            name: "doc.pdf".into(),
            size: "1 MB".into(),
            state,
        }
    }

    #[test]
    fn too_large_and_refused_and_going_up_block_a_stored_file_does_not() {
        assert!(
            chip(AttachmentState::TooLarge {
                detail: "25 MB, over 20 MB".into()
            })
            .blocks_send()
        );
        assert!(chip(AttachmentState::Uploading { percent: 3 }).blocks_send());
        assert!(
            chip(AttachmentState::Error {
                reason: "File not found".into()
            })
            .blocks_send()
        );
        assert!(!chip(AttachmentState::Ready).blocks_send());
    }
}
