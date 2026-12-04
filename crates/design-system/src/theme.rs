//! Token -> Rune mapping. Feature views take colors from [`Theme`], never from hex literals.

use std::cell::RefCell;

use rune::color::srgb_decode;
use rune::{Color, El, TextStyle};
use rune_kit::{Kit, PaletteFocus, PaletteSeed};

use crate::{Appearance, Contrast, Density, Metrics, Palette, Rgb, palette_for, size};

/// Maps a design-system sRGB token to Rune's linear color.
pub fn rune_color(c: Rgb) -> Color {
    let ch = |shift: u32| srgb_decode(((c.0 >> shift) & 0xFF) as f32 / 255.0);
    Color {
        r: ch(16),
        g: ch(8),
        b: ch(0),
        a: 1.0,
    }
}

/// Type scale (point size / line height) taken from rune-kit's `Type`, so Emza text matches the
/// kit's controls. Use these instead of `tok::type_` in views.
#[derive(Debug, Clone, Copy)]
pub struct Fonts {
    /// Chat reading text: 14 / 22.
    pub reading: TextStyle,
    /// UI body and row titles: 13 / 20.
    pub ui: TextStyle,
    /// `ui` medium weight: headers, names.
    pub ui_medium: TextStyle,
    /// Secondary captions, footers, timestamps: 12 / 16 (Lô 13: it was 11; the owner's 1x screen
    /// draws 11 px text too soft and heavy).
    pub caption: TextStyle,
    pub caption_medium: TextStyle,
    /// Code and ids.
    pub mono: TextStyle,
    /// The title of a thread (Lô 21): 22 / 28, weight 650.
    pub title: TextStyle,
    /// The name over a message (Lô 21): the reading size, weight 600.
    pub name: TextStyle,
    /// The title of a link in a thread (Lô 21): the UI size, weight 600.
    pub link: TextStyle,
}

thread_local! {
    static KITS: RefCell<[Option<Kit>; 2]> = const { RefCell::new([None, None]) };
}

/// Point size of Emza's caption text (Lô 13), and its line height.
pub const CAPTION_SIZE: f32 = 12.0;
const CAPTION_LINE: f32 = 16.0;

/// The kit's small text at the caption size.
fn caption(mut style: TextStyle) -> TextStyle {
    style.size = CAPTION_SIZE;
    style.lh(CAPTION_LINE)
}

/// Semantic colors for one appearance, already converted for Rune.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub dark: bool,
    pub contrast: Contrast,
    pub density: Density,
    /// Reduced motion: no looping animation (spinner, shimmer, streaming cursor blink) and no
    /// slide/scale transitions; use [`Theme::motion`] / [`Theme::animate`].
    pub reduce_motion: bool,
    /// Keyboard focus ring color (>= 3:1 on every layer, unit test).
    pub focus: Color,
    pub window: Color,
    pub sidebar: Color,
    pub surface: Color,
    pub elevated: Color,
    pub border: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub accent: Color,
    /// Accent readable as text on every layer (>= 4.5:1).
    pub accent_text: Color,
    /// The colour of a link (Lô 21: a child thread's line in a thread).
    pub link: Color,
    /// Ink on an accent fill.
    pub accent_fg: Color,
    /// Success and "connected": its own token since Lô 19 (the accent is blue).
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub info: Color,
    pub ai: Color,
}

impl Theme {
    /// Theme for the system appearance (`Cx::system_dark()`).
    pub fn new(dark: bool) -> Self {
        Self::from_appearance(Appearance::new(dark))
    }

    /// Theme for an explicit appearance (scheme, contrast, density, reduced motion).
    pub fn from_appearance(a: Appearance) -> Self {
        let mut t = Self::from_palette(a.dark, palette_for(a.dark, a.contrast));
        t.contrast = a.contrast;
        t.density = a.density;
        t.reduce_motion = a.reduce_motion;
        t
    }

    /// Density-dependent spacing (row height, gaps, padding).
    pub fn metrics(&self) -> Metrics {
        self.density.metrics()
    }

    /// Focus ring thickness in points: 2 standard, 3 in high contrast.
    pub fn focus_width(&self) -> f32 {
        if self.contrast == Contrast::High {
            3.0
        } else {
            2.0
        }
    }

    /// Hairline border width: 1 standard, 2 in high contrast (borders are the only separator
    /// between layers there).
    pub fn border_width(&self) -> f32 {
        if self.contrast == Contrast::High {
            2.0
        } else {
            1.0
        }
    }

    /// Fill of an input field that sits on the panel (composer, T21): the kit's first layer
    /// above the window in dark, a step lighter than the panel (`layer_01`). In light it is the
    /// panel's own white (Lô 16): `layer_01` is a blue-grey there, and the Rune opencode demo's light
    /// composer is white with a hairline. High contrast keeps `layer_01` and its strong edge.
    pub fn field(&self) -> Color {
        if self.dark || self.contrast == Contrast::High {
            self.kit().c.layer_01
        } else {
            self.window
        }
    }

    /// Fill of a cell sunk into a card (Lô 18.1: the icon cell of an attachment): the theme's
    /// `surface-inset-base`, a step darker than the card in light and in dark. High contrast has no
    /// theme, so it takes `elevated`, and its strong edge ([`Self::border_width`]) separates it.
    pub fn inset(&self) -> Color {
        if self.contrast == Contrast::High {
            self.elevated
        } else {
            crate::opencode::inset(self.dark)
        }
    }

    /// The thin edge of a card on the panel (Lô 18.1), one line in every state of the card. Light: the
    /// kit's `border_weak`, as the owner's mockup draws it. Dark: [`Self::border`]: the theme's
    /// `border_weak` is `#282828` there, a hair off the composer's own `#242424`, which left the cards
    /// with no visible edge in the snaps. High contrast keeps its strong 2 pt edge, the only separator.
    pub fn card_edge(&self) -> (f32, Color) {
        if self.dark || self.contrast == Contrast::High {
            (self.border_width(), self.border)
        } else {
            (1.0, self.kit().c.border_weak)
        }
    }

    /// Hairline `(width, color)` around a field or popover (T21): the kit's `border_base` (text at
    /// about 10 % over the window) at 1 pt; high contrast keeps its strong 2 pt `border`.
    pub fn hairline(&self) -> (f32, Color) {
        if self.contrast == Contrast::High {
            (self.border_width(), self.border)
        } else {
            (1.0, self.kit().c.border_base)
        }
    }

    /// Grouped page (T22, Settings screen as the Rune settings demo): `(page, card)` fills. Light:
    /// grey page (`sidebar`) under white cards (`window`). Dark and high contrast: the window
    /// colour under one step up (`surface`), the card edge drawn by [`Self::hairline`].
    pub fn grouped(&self) -> (Color, Color) {
        if self.dark || self.contrast == Contrast::High {
            (self.window, self.surface)
        } else {
            (self.sidebar, self.window)
        }
    }

    /// Height of one row in a Settings card (T22): [`size::SETTING_ROW`] comfortable,
    /// [`size::SETTING_ROW_COMPACT`] compact.
    pub fn setting_row_height(&self) -> f32 {
        match self.density {
            Density::Comfortable => size::SETTING_ROW,
            Density::Compact => size::SETTING_ROW_COMPACT,
        }
    }

    /// Applies the Emza focus ring (token color, thickness, 2 pt offset) to a focusable element.
    pub fn focus_ring(&self, e: El) -> El {
        e.focus_ring(self.focus_width(), 2.0, self.focus)
    }

    /// Duration in milliseconds for a transition: `ms`, or 0 under reduced motion.
    pub fn motion(&self, ms: u32) -> u32 {
        if self.reduce_motion { 0 } else { ms }
    }

    /// `true` when looping or decorative animation may run.
    pub fn animate(&self) -> bool {
        !self.reduce_motion
    }

    /// The rune-kit token set for this appearance: Rune's OpenCode theme (Lô 19, ADR-0026) with Emza's
    /// focus ring colour; in high contrast, which the theme lacks, seeded from the Emza palette
    /// (window / text / accent) and cached per scheme. Kit controls (Spinner, Badge, Divider, Button,
    /// glyphs) and the Emza palette ([`crate::palette`]) both come from the theme, so they agree.
    pub fn kit(&self) -> Kit {
        if self.contrast != Contrast::High {
            // Lô 19: the theme's own kit (Rune's OpenCode theme), with Emza's focus ring colour.
            return crate::opencode::kit(self.dark, self.focus);
        }
        // High contrast: the theme has no such variant, so the kit is seeded from Emza's palette as
        // before (window / text / accent), once per thread and scheme.
        let i = usize::from(self.dark);
        KITS.with(|cell| {
            let mut cache = cell.borrow_mut();
            cache[i]
                .get_or_insert_with(|| {
                    let p = palette_for(self.dark, self.contrast);
                    Kit::from_palette_focus(
                        PaletteSeed {
                            bg: rune_color(p.window),
                            fg: rune_color(p.text),
                            accent: rune_color(p.accent),
                        },
                        PaletteFocus::Custom(rune_color(p.focus)),
                    )
                })
                .clone()
        })
    }

    /// Type scale for this appearance (see [`Fonts`]).
    pub fn fonts(&self) -> Fonts {
        let k = self.kit();
        Fonts {
            reading: k.ty.body.lh(22.0),
            ui: k.ty.ui,
            ui_medium: k.ty.ui_medium,
            caption: caption(k.ty.small),
            caption_medium: caption(k.ty.small_medium),
            mono: k.ty.mono,
            title: {
                let mut title = k.ty.body;
                title.size = 22.0;
                title.weight = 650.0;
                title.lh(28.0)
            },
            name: {
                let mut name = k.ty.body;
                name.weight = 600.0;
                name.lh(22.0)
            },
            link: {
                let mut link = k.ty.ui;
                link.weight = 600.0;
                link
            },
        }
    }

    fn from_palette(dark: bool, p: &Palette) -> Self {
        Self {
            dark,
            contrast: Contrast::Standard,
            density: Density::Comfortable,
            reduce_motion: false,
            focus: rune_color(p.focus),
            window: rune_color(p.window),
            sidebar: rune_color(p.sidebar),
            surface: rune_color(p.surface),
            elevated: rune_color(p.elevated),
            border: rune_color(p.border),
            text: rune_color(p.text),
            text_secondary: rune_color(p.text_secondary),
            accent: rune_color(p.accent),
            accent_text: rune_color(p.accent_text),
            link: rune_color(p.link),
            accent_fg: rune_color(p.accent_fg),
            success: rune_color(p.success),
            warning: rune_color(p.warning),
            danger: rune_color(p.danger),
            info: rune_color(p.info),
            ai: rune_color(p.ai),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lô 16: the light composer's fill is the panel's white (not the kit's blue-grey layer); dark and
    /// high contrast keep the kit's first layer.
    #[test]
    fn the_light_field_is_the_windows_white_and_the_others_keep_their_layer() {
        let light = Theme::new(false);
        assert_eq!(light.field(), light.window);
        assert_ne!(light.field(), light.kit().c.layer_01);
        let dark = Theme::new(true);
        assert_eq!(dark.field(), dark.kit().c.layer_01);
        for is_dark in [false, true] {
            let hc = Theme::from_appearance(
                crate::Appearance::new(is_dark).contrast(crate::Contrast::High),
            );
            assert_eq!(
                hc.field(),
                hc.kit().c.layer_01,
                "high contrast, dark {is_dark}"
            );
        }
    }

    /// Lô 19: the type scale is the OpenCode theme's (Inter at 13 / 440 with its tracking), which a
    /// kit seeded from three colours does not have, and the caption is the theme's small style at
    /// Emza's 12 pt.
    #[test]
    fn the_type_scale_is_the_opencode_themes() {
        for dark in [false, true] {
            let fonts = Theme::new(dark).fonts();
            let themed = rune_theme_opencode::kit(dark);
            assert_eq!(
                format!("{:?}", fonts.ui),
                format!("{:?}", themed.ty.ui),
                "dark {dark}"
            );
            assert_eq!(fonts.ui.size, 13.0);
            assert_eq!(fonts.ui.weight, 440.0, "the theme's variable-weight Inter");
            assert_eq!(fonts.caption.size, CAPTION_SIZE);
            assert_eq!(fonts.caption.weight, themed.ty.small.weight);
        }
    }

    /// Emza keeps its own focus ring colour on the theme's kit (Lô 19), in every contrast.
    #[test]
    fn the_kit_carries_emzas_focus_ring_colour() {
        for dark in [false, true] {
            for contrast in [Contrast::Standard, Contrast::High] {
                let t = Theme::from_appearance(Appearance::new(dark).contrast(contrast));
                assert_eq!(t.kit().c.border_focus, t.focus, "dark {dark}, {contrast:?}");
            }
        }
    }

    #[test]
    fn white_and_black_round_trip() {
        let w = rune_color(Rgb(0xFF_FFFF));
        assert_eq!((w.r, w.g, w.b, w.a), (1.0, 1.0, 1.0, 1.0));
        let k = rune_color(Rgb(0x00_0000));
        assert_eq!((k.r, k.g, k.b), (0.0, 0.0, 0.0));
    }

    #[test]
    fn appearance_selects_palette_density_and_motion() {
        use crate::{HC_DARK, HC_LIGHT};
        let hc = Theme::from_appearance(
            Appearance::new(true)
                .contrast(Contrast::High)
                .density(Density::Compact)
                .reduce_motion(true),
        );
        assert_eq!(hc.window, rune_color(HC_DARK.window));
        assert_eq!(hc.focus, rune_color(HC_DARK.focus));
        assert_eq!(hc.focus_width(), 3.0);
        assert_eq!(hc.border_width(), 2.0);
        assert_eq!(hc.metrics().row_height, 28.0);
        assert_eq!(hc.motion(200), 0);
        assert!(!hc.animate());
        let l = Theme::from_appearance(Appearance::new(false).contrast(Contrast::High));
        assert_eq!(l.window, rune_color(HC_LIGHT.window));
        let std = Theme::new(true);
        assert_eq!(std.motion(200), 200);
        assert!(std.animate());
        assert_eq!(std.metrics().row_height, 34.0);
    }

    #[test]
    fn kit_cache_is_per_scheme_and_contrast() {
        let a = Theme::from_appearance(Appearance::new(true)).kit();
        let b = Theme::from_appearance(Appearance::new(true).contrast(Contrast::High)).kit();
        assert_ne!(a.c.icon_base, b.c.icon_base);
        // Standard is the OpenCode theme's kit, not the seeded one.
        assert_eq!(a.c.bg_base, rune_theme_opencode::kit(true).c.bg_base);
    }

    #[test]
    fn dark_and_light_differ() {
        assert_ne!(Theme::new(true).window, Theme::new(false).window);
        assert!(Theme::new(true).dark);
    }
}
