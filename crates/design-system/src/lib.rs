//! Semantic design tokens from `docs/ui/workspace.md` (colors, 4 px spacing, radius).
//! Feature views use these names, never raw hex (`ui-conventions.md`). [`Theme`] maps them to
//! Rune colors and [`components`] holds the shared Rune components (M2-T10).

mod appearance;
pub mod components;
pub mod gallery;
pub mod i18n;
pub mod icons;
pub mod kit;
mod opencode;
#[cfg(test)]
mod system_tests;
mod theme;

pub use appearance::{Appearance, Contrast, Density, Metrics};
pub use opencode::{FAMILIES, FONTS, Tint};
pub use theme::{Theme, rune_color};

/// An sRGB color as `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u32);

impl Rgb {
    fn channel(self, shift: u32) -> f64 {
        let c = f64::from((self.0 >> shift) & 0xFF) / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    /// WCAG 2.x relative luminance.
    pub fn luminance(self) -> f64 {
        0.2126 * self.channel(16) + 0.7152 * self.channel(8) + 0.0722 * self.channel(0)
    }

    /// WCAG contrast ratio between two colors (1.0..=21.0).
    pub fn contrast(self, other: Rgb) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }
}

/// Semantic palette for one appearance. Layers, darkest first in dark and lightest first in
/// light: `sidebar` (chrome) -> `window` (main canvas) -> `surface` (cards) -> `elevated` (selected
/// row, popups). Every text-like color (`text`, `text_secondary`, `accent_text`, `success`,
/// `warning`, `danger`, `info`, `ai`) is >= 4.5:1 on all four layers (unit test).
///
/// The standard palettes ([`palette`]) come from Rune's OpenCode theme (Lô 19, ADR-0026); a theme
/// colour that is not readable as text on every layer is replaced by Emza's own ([`SEED_DARK`],
/// [`SEED_LIGHT`]). High contrast ([`HC_DARK`], [`HC_LIGHT`]) is Emza's own: the theme has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub window: Rgb,
    pub sidebar: Rgb,
    pub surface: Rgb,
    pub elevated: Rgb,
    pub border: Rgb,
    pub text: Rgb,
    pub text_secondary: Rgb,
    /// Brand fill (buttons, focus ring, unread dot). Not for small text on light.
    pub accent: Rgb,
    /// Accent that is readable as text on every layer.
    pub accent_text: Rgb,
    /// Ink on an `accent` fill.
    pub accent_fg: Rgb,
    /// The colour of a link: the theme's `text-interactive-base` (a thread's chip in a thread, Lô 21).
    /// Readable as text on every layer; the accent's text in the seeds and in high contrast.
    pub link: Rgb,
    /// Success and "connected" (a status dot, a check). Readable as text on every layer. It was the
    /// accent's text colour while the accent was green; the theme's accent is blue (Lô 19), so it is
    /// a token of its own.
    pub success: Rgb,
    pub warning: Rgb,
    pub danger: Rgb,
    pub info: Rgb,
    pub ai: Rgb,
    /// Keyboard focus ring (non-text contrast >= 3:1 on every layer, unit test). Standard
    /// themes reuse the accent; high contrast uses a dedicated yellow / blue.
    pub focus: Rgb,
}

/// Emza's own dark palette (`docs/ui/workspace.md` rev 2, the one before the OpenCode theme): what a
/// theme colour falls back to when it is not readable as text ([`opencode`]).
pub const SEED_DARK: Palette = Palette {
    window: Rgb(0x151618),
    sidebar: Rgb(0x0F1012),
    surface: Rgb(0x1C1D21),
    elevated: Rgb(0x26282D),
    border: Rgb(0x2F3137),
    text: Rgb(0xECEDF0),
    text_secondary: Rgb(0xA6AAB4),
    accent: Rgb(0x10B981),
    accent_text: Rgb(0x34D399),
    link: Rgb(0x34D399),
    accent_fg: Rgb(0x04140D),
    success: Rgb(0x34D399),
    warning: Rgb(0xFBBF24),
    danger: Rgb(0xF87171),
    info: Rgb(0x60A5FA),
    ai: Rgb(0xB7A3FC),
    focus: Rgb(0x34D399),
};

/// Emza's own light palette (`docs/ui/workspace.md` rev 2): status colors darker than in dark so that
/// they read as text on white and on the grey layers. The fallback of [`SEED_DARK`]'s kind.
pub const SEED_LIGHT: Palette = Palette {
    window: Rgb(0xFFFFFF),
    sidebar: Rgb(0xF3F4F6),
    surface: Rgb(0xF6F7F9),
    elevated: Rgb(0xECEEF1),
    border: Rgb(0xDADDE3),
    text: Rgb(0x1A1B1E),
    text_secondary: Rgb(0x565B69),
    accent: Rgb(0x047857),
    accent_text: Rgb(0x047857),
    link: Rgb(0x047857),
    accent_fg: Rgb(0xFFFFFF),
    success: Rgb(0x047857),
    warning: Rgb(0x92400E),
    danger: Rgb(0xB91C1C),
    info: Rgb(0x1D4ED8),
    ai: Rgb(0x6D3FD1),
    focus: Rgb(0x047857),
};

/// High-contrast dark (WCAG AAA 7:1 for every text token on every layer, 1 px white borders,
/// yellow focus ring). Selected with [`Contrast::High`].
pub const HC_DARK: Palette = Palette {
    window: Rgb(0x0A0A0A),
    sidebar: Rgb(0x000000),
    surface: Rgb(0x141414),
    elevated: Rgb(0x1F1F1F),
    border: Rgb(0xFFFFFF),
    text: Rgb(0xFFFFFF),
    text_secondary: Rgb(0xE0E0E0),
    accent: Rgb(0x3DDC97),
    accent_text: Rgb(0x5CF0B0),
    link: Rgb(0x5CF0B0),
    accent_fg: Rgb(0x000000),
    success: Rgb(0x5CF0B0),
    warning: Rgb(0xFFD54A),
    danger: Rgb(0xFF9A9A),
    info: Rgb(0x9CCBFF),
    ai: Rgb(0xD6CBFF),
    focus: Rgb(0xFFE14D),
};

/// High-contrast light (AAA 7:1 text, black borders, blue focus ring).
pub const HC_LIGHT: Palette = Palette {
    window: Rgb(0xFFFFFF),
    sidebar: Rgb(0xEDEDED),
    surface: Rgb(0xF5F5F5),
    elevated: Rgb(0xE6E6E6),
    border: Rgb(0x000000),
    text: Rgb(0x000000),
    text_secondary: Rgb(0x2B2B2B),
    accent: Rgb(0x004D33),
    accent_text: Rgb(0x004D33),
    link: Rgb(0x004D33),
    accent_fg: Rgb(0xFFFFFF),
    success: Rgb(0x004D33),
    warning: Rgb(0x6B3A00),
    danger: Rgb(0x9B0000),
    info: Rgb(0x00409E),
    ai: Rgb(0x4B1FA3),
    focus: Rgb(0x0000CC),
};

/// Palette for the current appearance.
pub fn palette(dark: bool) -> &'static Palette {
    palette_for(dark, Contrast::Standard)
}

/// Palette for an appearance and contrast preference.
pub fn palette_for(dark: bool, contrast: Contrast) -> &'static Palette {
    match (contrast, dark) {
        (Contrast::Standard, dark) => opencode::standard(dark),
        (Contrast::High, true) => &HC_DARK,
        (Contrast::High, false) => &HC_LIGHT,
    }
}

/// Spacing on the 4 px grid.
pub mod space {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 24.0;
    pub const XXL: f32 = 32.0;
}

/// Corner radius scale.
pub mod radius {
    pub const SM: f32 = 4.0;
    pub const MD: f32 = 6.0;
    pub const LG: f32 = 8.0;
    pub const XL: f32 = 12.0;
    /// Composer and large cards.
    pub const XXL: f32 = 16.0;
}

/// Size of the leading avatar tile in rows and message headers.
pub mod size {
    pub const AVATAR_SM: f32 = 20.0;
    pub const AVATAR_MD: f32 = 24.0;
    /// Header and status-bar heights. `HEADER` is the kit toolbar band (48 pt, fixed by
    /// `rune_kit::shell::TOOLBAR_HEIGHT`; it was 44 before T25).
    pub const HEADER: f32 = crate::kit::shell::TOOLBAR_HEIGHT;
    pub const STATUS_BAR: f32 = 28.0;
    /// Readable column width of the chat.
    pub const CHAT_COLUMN: f32 = 760.0;
    /// Reading column of a thread's screen (Lô 21, the owner-approved mockup): its title, messages and
    /// composer. The feed keeps [`CHAT_COLUMN`] until the owner has seen it.
    pub const THREAD_COLUMN: f32 = 640.0;
    /// Glyph that sits on a caption line (tool summary chevron, row status marks, T20).
    pub const CAPTION_ICON: f32 = 12.0;
    /// Gap between the window edge and the content panel (T20: panel floats on the sidebar
    /// background, as in Rune's opencode demo).
    pub const PANEL_INSET: f32 = 8.0;
    /// Width of an anchored settings-style popover (T21). T22 moved Settings to its own screen;
    /// kept for other anchored popovers.
    pub const POPOVER: f32 = 320.0;
    /// Widest the Settings screen's column of cards grows, centred in the panel (T22, Rune
    /// settings demo).
    pub const SETTINGS_COLUMN: f32 = 640.0;
    /// One row inside a Settings card (T22, Rune settings demo `setting_row`), comfortable
    /// density. Compact: [`SETTING_ROW_COMPACT`].
    pub const SETTING_ROW: f32 = 44.0;
    /// Settings card row in compact density; still above the 28 pt hit target.
    pub const SETTING_ROW_COMPACT: f32 = 36.0;
    /// Widest a short form or confirmation dialog grows (T23, `kit::dialog`): the Rune kit
    /// gallery's `dialog_fit`. On a narrower window the kit keeps a 16 pt margin instead.
    pub const DIALOG: f32 = 400.0;
    /// Widest the ⌘K palette grows (T21, T23 replaced its literal).
    pub const PALETTE: f32 = 420.0;
    /// Tallest the palette's list grows before it scrolls (T28): the 3 commands and 6 threads it
    /// offers while the filter is empty, 9 kit popup rows of 28 pt plus the list's padding.
    pub const PALETTE_LIST: f32 = 264.0;
    /// Height of the palette's body (field and list, under the dialog header), fixed so the dialog
    /// does not jump as the filter narrows the list (T28): the field, the gap, the list and the
    /// bottom margin.
    pub const PALETTE_H: f32 = 336.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_text_meets_wcag_aa_on_window_and_surface() {
        for p in [palette(true), palette(false)] {
            assert!(
                p.text.contrast(p.window) >= 4.5,
                "text/window {:.2}",
                p.text.contrast(p.window)
            );
            assert!(
                p.text.contrast(p.surface) >= 4.5,
                "text/surface {:.2}",
                p.text.contrast(p.surface)
            );
        }
    }

    #[test]
    fn secondary_text_meets_aa_on_window() {
        for p in [palette(true), palette(false)] {
            let c = p.text_secondary.contrast(p.window);
            assert!(c >= 4.5, "secondary/window {c:.2}");
        }
    }

    /// Every text-like token on every layer, both themes (fixes review finding F01/T10: accent
    /// text was 3.33:1 on the light surface).
    #[test]
    fn all_text_tokens_meet_aa_on_all_layers() {
        for (name, p) in [
            ("dark", palette(true)),
            ("light", palette(false)),
            ("hc-dark", &HC_DARK),
            ("hc-light", &HC_LIGHT),
        ] {
            for (tn, fg) in [
                ("text", p.text),
                ("secondary", p.text_secondary),
                ("accent_text", p.accent_text),
                ("link", p.link),
                ("success", p.success),
                ("warning", p.warning),
                ("danger", p.danger),
                ("info", p.info),
                ("ai", p.ai),
            ] {
                for (ln, bg) in [
                    ("window", p.window),
                    ("sidebar", p.sidebar),
                    ("surface", p.surface),
                    ("elevated", p.elevated),
                ] {
                    let c = fg.contrast(bg);
                    assert!(c >= 4.5, "{name}: {tn} on {ln} = {c:.2}");
                }
            }
        }
    }

    /// High contrast is AAA (7:1) for text tokens on every layer, the border reads at >= 7:1
    /// and the focus ring at >= 3:1 (WCAG 1.4.11) on every layer, in every theme.
    #[test]
    fn high_contrast_is_aaa_and_focus_ring_is_visible_everywhere() {
        for (name, p) in [("hc-dark", &HC_DARK), ("hc-light", &HC_LIGHT)] {
            for (ln, bg) in [
                ("window", p.window),
                ("sidebar", p.sidebar),
                ("surface", p.surface),
                ("elevated", p.elevated),
            ] {
                for (tn, fg) in [
                    ("text", p.text),
                    ("secondary", p.text_secondary),
                    ("accent_text", p.accent_text),
                    ("link", p.link),
                    ("success", p.success),
                    ("warning", p.warning),
                    ("danger", p.danger),
                    ("info", p.info),
                    ("ai", p.ai),
                    ("border", p.border),
                ] {
                    let c = fg.contrast(bg);
                    assert!(c >= 7.0, "{name}: {tn} on {ln} = {c:.2}");
                }
            }
            let c = p.accent_fg.contrast(p.accent);
            assert!(c >= 7.0, "{name}: accent_fg/accent {c:.2}");
        }
    }

    #[test]
    fn focus_ring_has_non_text_contrast_on_every_layer() {
        for (name, p) in [
            ("dark", palette(true)),
            ("light", palette(false)),
            ("hc-dark", &HC_DARK),
            ("hc-light", &HC_LIGHT),
        ] {
            for bg in [p.window, p.sidebar, p.surface, p.elevated] {
                let c = p.focus.contrast(bg);
                assert!(c >= 3.0, "{name}: focus on {:06X} = {c:.2}", bg.0);
            }
        }
    }

    #[test]
    fn accent_ink_meets_aa_on_accent_fill() {
        for p in [palette(true), palette(false)] {
            let c = p.accent_fg.contrast(p.accent);
            assert!(c >= 4.5, "accent_fg/accent {c:.2}");
        }
    }

    /// The four layers are told apart in every palette, except that in the OpenCode theme's light
    /// the sidebar band (`bg_deep`) and the first layer over the panel (`layer_01`) are the same
    /// `#fafafa`: the theme's own choice (its sidebar and its cards share one grey), so the standard
    /// palettes only need the panel, the sidebar and the selected-row layer to differ from each other
    /// and the panel to differ from every layer.
    #[test]
    fn layers_are_distinct() {
        for p in [&HC_DARK, &HC_LIGHT] {
            let l = [p.sidebar, p.window, p.surface, p.elevated];
            for i in 0..l.len() {
                for j in i + 1..l.len() {
                    assert_ne!(l[i], l[j]);
                }
            }
        }
        for p in [palette(true), palette(false)] {
            assert_ne!(p.window, p.sidebar);
            assert_ne!(p.window, p.surface);
            assert_ne!(p.window, p.elevated);
            assert_ne!(p.sidebar, p.elevated);
            assert_ne!(p.surface, p.elevated);
        }
    }

    /// Lô 19: the standard palettes are Rune's OpenCode theme (the window, the sidebar band, the
    /// text, the accent), and a text token of the theme that is under 4.5:1 on a layer falls back to
    /// Emza's own, which is the only way the two differ.
    #[test]
    fn the_standard_palettes_come_from_the_opencode_theme_with_aa_fallbacks() {
        use crate::opencode::rgb;
        for dark in [false, true] {
            let p = palette(dark);
            let k = rune_theme_opencode::kit(dark);
            assert_eq!(p.window, rgb(k.c.bg_base), "dark {dark}");
            assert_eq!(p.sidebar, rgb(k.c.bg_deep));
            assert_eq!(p.text, rgb(k.c.text_base));
            assert_eq!(p.accent, rgb(k.c.bg_accent));
            // Lô 21: a link is the theme's `text-interactive-base` (it reads on every layer in both
            // schemes, so no fallback is used), not the accent's text.
            let link = rgb(rune_theme_opencode::theme(dark).color("text-interactive-base"));
            assert_eq!(p.link, link, "dark {dark}");
            assert!(
                [p.window, p.sidebar, p.surface, p.elevated]
                    .iter()
                    .all(|layer| p.link.contrast(*layer) >= 4.5),
                "a link reads on every layer, dark {dark}"
            );
            let seed = if dark { &SEED_DARK } else { &SEED_LIGHT };
            for (name, got, theme, own) in [
                (
                    "secondary",
                    p.text_secondary,
                    rgb(k.c.text_muted),
                    seed.text_secondary,
                ),
                (
                    "accent_text",
                    p.accent_text,
                    rgb(k.c.text_accent),
                    seed.accent_text,
                ),
                ("success", p.success, rgb(k.c.success.fg), seed.success),
                ("warning", p.warning, rgb(k.c.warning.fg), seed.warning),
                ("danger", p.danger, rgb(k.c.danger.fg), seed.danger),
                ("info", p.info, rgb(k.c.info.fg), seed.info),
            ] {
                assert!(
                    got == theme || got == own,
                    "{name}: neither the theme's nor Emza's"
                );
                let readable = [p.window, p.sidebar, p.surface, p.elevated]
                    .iter()
                    .all(|layer| theme.contrast(*layer) >= 4.5);
                assert_eq!(
                    got == theme,
                    readable,
                    "{name} (dark {dark}): the theme's if readable, else Emza's"
                );
            }
        }
    }

    /// Emza's own palettes (the fallbacks) still pass the same contrast bar, so a fallback never
    /// brings a regression of its own.
    #[test]
    fn the_fallback_palettes_meet_aa_on_all_layers() {
        for (name, p) in [("seed-dark", &SEED_DARK), ("seed-light", &SEED_LIGHT)] {
            for (tn, fg) in [
                ("text", p.text),
                ("secondary", p.text_secondary),
                ("accent_text", p.accent_text),
                ("link", p.link),
                ("success", p.success),
                ("warning", p.warning),
                ("danger", p.danger),
                ("info", p.info),
                ("ai", p.ai),
            ] {
                for bg in [p.window, p.sidebar, p.surface, p.elevated] {
                    assert!(fg.contrast(bg) >= 4.5, "{name}: {tn} on {:06X}", bg.0);
                }
            }
        }
    }
}
