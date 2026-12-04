use rune::{El, col};

use crate::i18n::t;
use crate::{Theme, radius, space};

/// Frame only (S4 layout shell). The editable input, send/stop button and IME behaviour belong
/// to M2-T13 (Dev-7) and wait for T00 IME PASS. Slots: chips row, input, toolbar.
///
/// T21: flat like the kit's plain composer story and the Rune opencode demo: [`Theme::field`]
/// fill, a 1 pt [`Theme::hairline`] (focus color while focused), radius 16 and no shadow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComposerFrame {
    pub focused: bool,
}

impl ComposerFrame {
    pub fn view(&self, theme: &Theme, chips: Option<El>, input: El, toolbar: El) -> El {
        let (line_w, line) = theme.hairline();
        let mut frame = col()
            .key("composer")
            .role("group")
            .label(t("ds.composer.frame"))
            .w_full()
            .px(space::SM)
            .pt(space::MD)
            .pb(space::SM)
            .gap(space::SM)
            .radius(radius::XXL)
            .fill(theme.field())
            .border(
                if self.focused {
                    theme.focus_width()
                } else {
                    line_w
                },
                if self.focused { theme.focus } else { line },
            );
        if let Some(c) = chips {
            frame = frame.child(c);
        }
        frame.child(input).child(toolbar)
    }
}
