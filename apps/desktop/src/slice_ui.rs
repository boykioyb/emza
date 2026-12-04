//! Small view helpers shared by the slice panes. Text buttons are the kit `Button` (tokens,
//! hover/press/disabled states) so no pane draws its own; icon-only actions use
//! `emza_design_system::components::IconButton` (mandatory accessible name and tooltip).

use emza_design_system::Theme;
use emza_design_system::kit::{Button, ButtonVariant, ControlSize};
use rune::{El, Icon as RuneIcon, text};

pub fn label(value: impl Into<String>, theme: &Theme) -> El {
    text(value).font(theme.fonts().ui).color(theme.text)
}

pub fn muted(value: impl Into<String>, theme: &Theme) -> El {
    text(value)
        .font(theme.fonts().caption)
        .color(theme.text_secondary)
}

/// Neutral text button, keyed, Return-pressable, Emza focus ring.
pub fn button(key: &str, name: &str, theme: &Theme) -> El {
    kit_button(key, name, None, true, theme)
}

/// The light action of a bar (Lô 16, "New session" of `demo/opencode/home.png`): the glyph and a
/// label in the muted ink, no fill, no edge, no shadow; the fill appears on hover and press (the
/// kit's muted ghost button), the focus ring as everywhere. As tall as an `IconButton` (28 pt). The
/// accessible name is `name`; `shortcut` is in the tooltip after it ("Thread mới  ⌘N").
pub fn action_button(
    key: &str,
    name: &str,
    glyph: &'static RuneIcon,
    shortcut: Option<&str>,
    theme: &Theme,
) -> El {
    let help = shortcut.map_or_else(|| name.to_owned(), |keys| format!("{name}  {keys}"));
    let e = Button::new(name)
        .variant(ButtonVariant::GhostMuted)
        .control_size(ControlSize::Large)
        .icon(glyph)
        .help(help)
        .build(&theme.kit())
        .key(key)
        .min_w(0.0)
        .focusable(true)
        .press_on_return();
    theme.focus_ring(e)
}

/// Text button that is visibly disabled (kit dim) as well as inert when `enabled` is false.
pub fn button_enabled(key: &str, name: &str, enabled: bool, theme: &Theme) -> El {
    kit_button(key, name, None, enabled, theme)
}

/// Text button with a leading icon ("New messages" with a chevron).
pub fn icon_text_button(key: &str, name: &str, glyph: &'static RuneIcon, theme: &Theme) -> El {
    kit_button(key, name, Some(glyph), true, theme)
}

fn kit_button(
    key: &str,
    name: &str,
    glyph: Option<&'static RuneIcon>,
    enabled: bool,
    theme: &Theme,
) -> El {
    let mut b = Button::new(name)
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Large)
        .disabled(!enabled);
    if let Some(g) = glyph {
        b = b.icon(g);
    }
    let e = b.build(&theme.kit()).key(key).min_w(0.0);
    let e = if enabled {
        e.focusable(true).press_on_return()
    } else {
        e.focusable(false)
    };
    theme.focus_ring(e)
}
