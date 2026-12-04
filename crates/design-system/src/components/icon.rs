//! `Icon` and `IconButton`: Lucide icons (`crate::icons`) with a mandatory accessible name.

use rune::{Color, El, Icon as RuneIcon, icon};
use rune_kit::{ControlSize, IconButtonVariant};

use crate::Theme;

/// A Lucide icon drawn in a token color. Decorative by default (hidden from accessibility
/// because a text label sits next to it); call [`Icon::label`] when the icon stands alone.
#[derive(Debug, Clone, Copy)]
pub struct Icon {
    glyph: &'static RuneIcon,
    size: f32,
    color: Option<Color>,
    label: Option<&'static str>,
}

impl Icon {
    pub fn new(glyph: &'static RuneIcon) -> Self {
        Self {
            glyph,
            size: 16.0,
            color: None,
            label: None,
        }
    }
    pub fn size(mut self, pts: f32) -> Self {
        self.size = pts;
        self
    }
    pub fn color(mut self, c: Color) -> Self {
        self.color = Some(c);
        self
    }
    /// Accessible name for a standalone, meaningful icon (status, warning).
    pub fn label(mut self, l: &'static str) -> Self {
        self.label = Some(l);
        self
    }
    pub fn view(&self, theme: &Theme) -> El {
        let mut e = icon(self.glyph, self.size).color(self.color.unwrap_or(theme.text_secondary));
        e = match self.label {
            Some(l) => e.role("img").label(l),
            None => e.a11y_hidden(),
        };
        e
    }
}

/// Visual weight of an [`IconButton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconButtonStyle {
    /// Transparent until hover; muted glyph. Toolbars, titlebar, row actions.
    #[default]
    Ghost,
    /// Bordered neutral button.
    Neutral,
    /// Accent fill. One per surface (Send).
    Primary,
}

/// Icon-only button. There is no constructor without a `label`: it becomes the accessible
/// name and the tooltip (`ui-conventions.md`: "icons with labels/tooltips"). 28 pt hit target
/// in every density (S4-7). Handlers are attached by the caller with `.on_press`.
#[allow(missing_debug_implementations)]
pub struct IconButton {
    glyph: &'static RuneIcon,
    label: String,
    shortcut: Option<String>,
    style: IconButtonStyle,
    pressed: Option<bool>,
    disabled: Option<String>,
    compact: bool,
}

impl IconButton {
    pub fn new(glyph: &'static RuneIcon, label: impl Into<String>) -> Self {
        Self {
            glyph,
            label: label.into(),
            shortcut: None,
            style: IconButtonStyle::Ghost,
            pressed: None,
            disabled: None,
            compact: false,
        }
    }
    /// The 24 pt button, for the corner of a card that is itself 44 pt high (Lô 18.1: the ✕ of an
    /// attachment). Every other icon button keeps the 28 pt target.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }
    /// Shortcut shown after the label in the tooltip, e.g. `"⌘K"`.
    pub fn shortcut(mut self, s: impl Into<String>) -> Self {
        self.shortcut = Some(s.into());
        self
    }
    pub fn style(mut self, s: IconButtonStyle) -> Self {
        self.style = s;
        self
    }
    /// Toggle state (for example the inspector toggle); exposed to assistive tech.
    pub fn pressed(mut self, on: bool) -> Self {
        self.pressed = Some(on);
        self
    }
    /// Disabled with the reason shown in the tooltip ("Not in this version yet").
    pub fn disabled(mut self, reason: impl Into<String>) -> Self {
        self.disabled = Some(reason.into());
        self
    }
    pub fn label_text(&self) -> &str {
        &self.label
    }
    /// The tooltip text: label, then the reason when disabled, then the shortcut.
    pub fn tooltip(&self) -> String {
        let mut t = self.label.clone();
        if let Some(r) = &self.disabled {
            t.push_str(" — ");
            t.push_str(r);
        }
        if let Some(s) = &self.shortcut {
            t.push_str("  ");
            t.push_str(s);
        }
        t
    }

    /// Builds the button; attach `.on_press(..)` / `.key(..)` on the result. A disabled button
    /// ignores presses.
    pub fn view(self, theme: &Theme) -> El {
        let mut b = rune_kit::IconButton::new(self.glyph)
            .control_size(if self.compact {
                ControlSize::Regular
            } else {
                ControlSize::Large
            })
            .variant(match self.style {
                IconButtonStyle::Ghost => IconButtonVariant::GhostMuted,
                IconButtonStyle::Neutral => IconButtonVariant::Neutral,
                IconButtonStyle::Primary => IconButtonVariant::Submit,
            })
            .label(self.label.clone())
            .help(self.tooltip());
        if let Some(on) = self.pressed {
            b = b.pressed(on);
        }
        let disabled = self.disabled.is_some();
        let primary = self.style == IconButtonStyle::Primary;
        let ghost = self.style == IconButtonStyle::Ghost;
        // The kit dims a disabled control only when told before `build` (T19, audit §4). A
        // disabled Primary is not dimmed: it takes the quiet tile below instead (T21, Lô 13, Lô 16).
        // T21 (d): neither is a disabled Ghost. Its glyph is already the secondary ink, and at
        // 50 % on top it read as a faint smudge next to the "Context" chip; `El::disabled` below
        // still drops hover, press and focus, and the tooltip names the reason.
        b = b.disabled(disabled && !primary && !ghost);
        // Primary is the one accent-filled button per surface (Send, T20): the kit's Submit skin
        // reads its fill from the contrast slot, so that slot takes the Emza accent here. T21:
        // fully while it works; disabled it is the same accent faded (Lô 13; T21 had a flat grey
        // step, which the owner found weaker than "Cancel"), no sheen, no shadow.
        // T23: the same accent / faded Submit kit as a dialog's primary text button.
        // Lô 16: the icon-only Send off is a faint tile and a faint arrow (the demo's), not the
        // accent faded; on, it is the accent.
        let mut k = match (primary, disabled) {
            (true, false) => crate::kit::primary(theme, true),
            (true, true) => crate::kit::quiet_primary(theme),
            _ => theme.kit(),
        };
        // T21 (d): a Ghost glyph is the Emza secondary ink, the same as a standalone `Icon`,
        // the caption chips and the footer, instead of the kit's lighter `icon_muted`.
        k.c.icon_muted = theme.text_secondary;
        let e = b.build(&k);
        let e = if self.disabled.is_some() {
            e.disabled(true)
        } else {
            e
        };
        // Built at rest (above), the kit attached its hover and press overlays; a disabled Ghost
        // shows neither (T21 (d), headless test `t21_disabled_attach_is_secondary_ink_and_inert`).
        let e = if disabled && ghost {
            e.hover(Color::TRANSPARENT).press(Color::TRANSPARENT)
        } else {
            e
        };
        theme.focus_ring(e)
    }
}
