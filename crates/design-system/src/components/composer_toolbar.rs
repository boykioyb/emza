use rune::{El, el, row};

use super::{IconButton, IconButtonStyle};
use crate::i18n::t;
use crate::{Theme, icons, space};

/// The reason shown on "Đính kèm" while attachments do not exist yet (T13 non-goal, Lô 16.2 waits
/// for the owner), in the current language.
pub fn attach_soon() -> &'static str {
    t("ds.composer.attach_soon")
}

/// The toolbar under both composers, the thread's and the feed's (Lô 16): "Đính kèm", the context
/// line where there is a run, a spacer and the action (Gửi, or Dừng while a run goes). One builder
/// with fixed keys, so the two composers have the same structure and cannot drift apart again (the
/// feed's had only the send button). There is no mode, model or effort picker: provider and model
/// discovery is M3, and nothing here names one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComposerToolbar;

impl ComposerToolbar {
    /// Key of the toolbar row.
    pub const KEY: &'static str = "composer-toolbar";
    /// Key of "Đính kèm".
    pub const ATTACH: &'static str = "composer-attach";
    /// Key of the send button.
    pub const SEND: &'static str = "composer-send";

    /// The send button: the arrow, `label` as its accessible name and "Enter" in its tooltip.
    /// `disabled` is the reason it cannot be pressed now (shown in the tooltip). Attach the press
    /// with `.on_press_tx(..)` on the result.
    pub fn send(theme: &Theme, label: &str, disabled: Option<&str>) -> El {
        let mut button = IconButton::new(&icons::ARROW_UP, label)
            .shortcut("Enter")
            .style(IconButtonStyle::Primary);
        if let Some(why) = disabled {
            button = button.disabled(why);
        }
        button.view(theme).key(Self::SEND)
    }

    /// The row: attach (disabled "coming soon", the gallery's), `context` (the dim line of a thread
    /// with runs), a spacer, `action`.
    pub fn view(theme: &Theme, context: Option<El>, action: El) -> El {
        Self::view_with_attach(
            Self::attach_button(theme, Some(attach_soon())),
            context,
            action,
        )
    }

    /// "Đính kèm" (Lô 18): the paperclip. `off` is the reason it cannot be pressed (the tooltip), or
    /// `None` when it works; attach the press with `.on_press_tx(..)` on the result. A disabled one
    /// leaves the Tab order, so Tab still goes field → action (S4); an enabled one is a Tab stop
    /// between them.
    pub fn attach_button(theme: &Theme, off: Option<&str>) -> El {
        let mut button = IconButton::new(&icons::PAPERCLIP, t("ds.composer.attach"));
        if let Some(why) = off {
            button = button.disabled(why);
        }
        let button = button.view(theme).key(Self::ATTACH);
        if off.is_some() {
            button.focusable(false)
        } else {
            button
        }
    }

    /// [`ComposerToolbar::view`] with the attach button the app built ([`ComposerToolbar::attach_button`]).
    pub fn view_with_attach(attach: El, context: Option<El>, action: El) -> El {
        row()
            .key(Self::KEY)
            .w_full()
            .gap(space::XS)
            .items_center()
            .child(attach)
            .children(context)
            .child(el().grow(1.0).min_w(0.0))
            .child(action)
    }
}
