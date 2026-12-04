//! Rune's OpenCode theme as Emza's base (Lô 19, ADR-0026). Until Lô 19 the kit was seeded from three
//! colours (`Kit::from_palette_focus`) and every other token was derived, which looked generic next
//! to Rune's opencode demo; the demo uses the theme crate `rune-theme-opencode` (tokens, shadows,
//! Inter and IBM Plex Mono), and `rune-kit` says "real apps use a theme crate". This module is the
//! only place that reads it, so the dependency stays inside `emza-design-system` like `rune-kit`.
//!
//! - [`standard`] maps the theme's tokens onto Emza's [`Palette`], so what Emza draws outside the kit
//!   (the window, the sidebar, text, edges, status colours) is the theme's too: a kit from the theme
//!   under a palette from the seed would look like a mix.
//! - [`FONTS`] and [`FAMILIES`] are what `AppSpec` loads.
//! - The badge tints ([`tints`]) are the theme's `v2-avatar-*` tokens, the ones its demo draws.
//!
//! Only tokens and fonts are taken: not the brand mark (`brand`), the app and provider icons.
//! High contrast is not here: the theme has no such variant (`Theme::kit` builds it from the seed).

use std::sync::OnceLock;

use rune::Color;
use rune::color::srgb_encode;
use rune_theme_opencode as oc;

use crate::{Palette, Rgb, SEED_DARK, SEED_LIGHT};

/// Inter (variable) and IBM Plex Mono (both SIL OFL 1.1, licences next to the fonts in the theme
/// crate), for `AppSpec::fonts`.
pub const FONTS: &[&[u8]] = oc::FONTS;

/// `AppSpec::families`: (sans, mono).
pub const FAMILIES: (&str, &str) = oc::FAMILIES;

/// Number of badge tints: the theme's seven hues ([`HUES`]).
pub const TINTS: usize = 7;

/// An opaque colour as Emza's sRGB token (the theme's surface, text and state colours are opaque).
pub(crate) fn rgb(c: Color) -> Rgb {
    let channel =
        |v: f32, shift: u32| ((srgb_encode(v).clamp(0.0, 1.0) * 255.0).round() as u32) << shift;
    Rgb(channel(c.r, 16) | channel(c.g, 8) | channel(c.b, 0))
}

/// The theme's `surface-inset-base`: the fill of a cell sunk into a card (Lô 18.1: the icon cell of an
/// attachment). The kit has no field for it, so it is read by name.
pub(crate) fn inset(dark: bool) -> Color {
    oc::theme(dark).color("surface-inset-base")
}

/// `ink` over `base`, blended in sRGB as the kit does by default: a translucent edge as the opaque
/// colour it makes on the window.
fn over(ink: Color, base: Color) -> Rgb {
    let a = ink.a;
    let mix = |i: f32, b: f32| srgb_encode(i) * a + srgb_encode(b) * (1.0 - a);
    let channel = |v: f32, shift: u32| ((v.clamp(0.0, 1.0) * 255.0).round() as u32) << shift;
    Rgb(channel(mix(ink.r, base.r), 16)
        | channel(mix(ink.g, base.g), 8)
        | channel(mix(ink.b, base.b), 0))
}

/// The standard palette of one appearance, built once.
pub(crate) fn standard(dark: bool) -> &'static Palette {
    static DARK: OnceLock<Palette> = OnceLock::new();
    static LIGHT: OnceLock<Palette> = OnceLock::new();
    if dark {
        DARK.get_or_init(|| build(true))
    } else {
        LIGHT.get_or_init(|| build(false))
    }
}

fn build(dark: bool) -> Palette {
    let k = oc::kit(dark);
    let c = &k.c;
    let seed = if dark { &SEED_DARK } else { &SEED_LIGHT };
    // The kit's shell paints the sidebar band in `bg_deep` and the panel in `bg_base`; a card is the
    // first layer over the panel and a selected row or popup the second.
    let (window, sidebar, surface, elevated) = (
        rgb(c.bg_base),
        rgb(c.bg_deep),
        rgb(c.layer_01),
        rgb(c.layer_02),
    );
    let layers = [window, sidebar, surface, elevated];
    // A text colour of the theme that is under 4.5:1 on one of the layers (the light warning is
    // 2.2:1 on white) falls back to Emza's own for that token: AA is not given up for the look.
    let text = |theme: Rgb, fallback: Rgb| {
        if layers.iter().all(|layer| theme.contrast(*layer) >= 4.5) {
            theme
        } else {
            fallback
        }
    };
    let accent = rgb(c.bg_accent);
    let accent_fg = if rgb(c.white).contrast(accent) >= 4.5 {
        rgb(c.white)
    } else {
        rgb(c.black)
    };
    let accent_text = text(rgb(c.text_accent), seed.accent_text);
    // The ring is the accent in light and its text tint in dark, as before the theme; >= 3:1 on every
    // layer (unit test), else Emza's own.
    let ring = if dark { rgb(c.text_accent) } else { accent };
    let focus = if layers.iter().all(|layer| ring.contrast(*layer) >= 3.0) {
        ring
    } else {
        seed.focus
    };
    let edge = oc::theme(dark)
        .authored("v2-border-border-base")
        .unwrap_or(c.border_base);
    Palette {
        window,
        sidebar,
        surface,
        elevated,
        border: over(edge, c.bg_base),
        text: rgb(c.text_base),
        text_secondary: text(rgb(c.text_muted), seed.text_secondary),
        accent,
        accent_text,
        // The theme's link colour (6,3:1 on white, 9,1:1 in dark); under 4.5:1 on a layer it would be
        // the accent's text.
        link: text(
            rgb(oc::theme(dark).color("text-interactive-base")),
            accent_text,
        ),
        accent_fg,
        success: text(rgb(c.success.fg), seed.success),
        warning: text(rgb(c.warning.fg), seed.warning),
        danger: text(rgb(c.danger.fg), seed.danger),
        info: text(rgb(c.info.fg), seed.info),
        ai: text(rgb(oc::scale("lilac", dark, 11)), seed.ai),
        focus,
    }
}

/// One badge tint: a solid tile, the 1 pt edge around it and the ink of its letter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tint {
    pub tile: Color,
    pub edge: Color,
    pub letter: Color,
}

/// The theme's badge hues, in slot order: pink, red, cyan, blue, orange, purple and green (its gray
/// is for neutral chrome and its yellow does not carry a white letter at any step).
const HUES: [&str; TINTS] = ["pink", "red", "cyan", "blue", "orange", "purple", "green"];

/// Contrast a letter needs on its tile (WCAG AA for text).
const LETTER_CONTRAST: f64 = 4.5;

/// The badge tints of one appearance, as the Rune opencode demo draws them: a solid, saturated tile
/// (`v2-avatar-bg-*`), a 1 pt edge in the hue's brighter (dark) or deeper (light) tone
/// (`v2-avatar-border-*`) and a white letter (`v2-avatar-fg`). In light the theme's tiles are
/// mid-tone and white on cyan, green, orange and pink is 2.8 to 3.8:1; a tile that does not give the
/// letter 4.5:1 takes the hue's step 900 (`v2-<hue>-900`, the same scale, one step deeper) instead.
pub(crate) fn tints(dark: bool) -> [Tint; TINTS] {
    let t = oc::theme(dark);
    let letter = t.color("v2-avatar-fg");
    HUES.map(|hue| {
        let mut tile = t.color(&format!("v2-avatar-bg-{hue}"));
        if rgb(letter).contrast(rgb(tile)) < LETTER_CONTRAST {
            tile = t.color(&format!("v2-{hue}-900"));
        }
        Tint {
            tile,
            edge: t.color(&format!("v2-avatar-border-{hue}")),
            letter,
        }
    })
}

/// The kit of one appearance: the theme's, with Emza's focus ring colour on its focus edge.
pub(crate) fn kit(dark: bool, focus: Color) -> rune_kit::Kit {
    let mut k = oc::kit(dark).clone();
    k.c.border_focus = focus;
    k
}
