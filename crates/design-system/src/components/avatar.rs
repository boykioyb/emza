use rune::{Color, El, el, text};

use crate::opencode::Tint;
use crate::{Contrast, Theme, radius, size};

/// Square-ish tile with the first letter of a name (project, bot, thread). The tint is derived
/// from the name (or from a stable `key`, a group's id, so renaming a group keeps its colour) so the
/// same name always gets the same color. Decorative: hidden from a11y because the name is always
/// next to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Avatar {
    pub name: String,
    pub size: f32,
    /// What the tint is derived from instead of the name.
    pub key: Option<String>,
}

/// Number of tints: the theme's seven hues (pink, red, cyan, blue, orange, purple, green).
pub const TINTS: usize = crate::opencode::TINTS;

/// How much of its ink the tile takes in high contrast, where the theme's tokens are not used: enough
/// to show the hue, low enough that the letter (the theme's text) keeps 4.5:1 on every tint over
/// every layer (unit test).
pub const HC_TILE_ALPHA: f32 = 0.30;

impl Avatar {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            size: size::AVATAR_SM,
            key: None,
        }
    }

    /// Derives the tint from `key` (a stable id) instead of the name.
    pub fn keyed(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Uppercase initial, `?` for an empty name.
    pub fn initial(&self) -> String {
        self.name
            .chars()
            .find(|c| c.is_alphanumeric())
            .map_or_else(|| "?".to_owned(), |c| c.to_uppercase().to_string())
    }

    /// Index into the tints, stable per key (or name).
    pub fn slot(&self) -> usize {
        self.key
            .as_deref()
            .unwrap_or(&self.name)
            .bytes()
            .fold(0usize, |h, b| {
                h.wrapping_mul(31).wrapping_add(usize::from(b))
            })
            % TINTS
    }

    /// The text colours high contrast tints with (the theme has no such variant): each of the
    /// palette's text colours reads on the layers, and none is `danger` (a red badge reads as an
    /// error). Two repeat (`success` is the accent text in high contrast, and the accent is its own
    /// text in the light one), so high contrast has five different tints at least.
    fn hc_inks(theme: &Theme) -> [Color; TINTS] {
        [
            theme.accent_text,
            theme.info,
            theme.ai,
            theme.warning,
            theme.text_secondary,
            theme.success,
            theme.accent,
        ]
    }

    /// The tile, its 1 pt edge and the letter for this avatar's slot, as the theme draws it.
    /// Standard: the theme's solid tile, edge and white letter as its demo draws a badge (Lô 17, from
    /// Lô 19's `avatar-*` tokens to the `v2-avatar-*` ones the demo uses). High contrast: the slot's
    /// ink at [`HC_TILE_ALPHA`] under the theme's text, with no edge of its own.
    pub fn tint(&self, theme: &Theme) -> Tint {
        if theme.contrast == Contrast::High {
            let ink = Self::hc_inks(theme)[self.slot()];
            let tile = theme.kit().alpha(ink, HC_TILE_ALPHA);
            Tint {
                tile,
                edge: tile,
                letter: theme.text,
            }
        } else {
            crate::opencode::tints(theme.dark)[self.slot()]
        }
    }

    pub fn view(&self, theme: &Theme) -> El {
        let Tint { tile, edge, letter } = self.tint(theme);
        el().size(self.size, self.size)
            .radius(if self.size >= 24.0 {
                radius::LG
            } else {
                radius::MD
            })
            .fill(tile)
            .border(1.0, edge)
            .center()
            .a11y_hidden()
            .child(
                text(self.initial())
                    .font(theme.fonts().caption_medium)
                    .color(letter)
                    .a11y_hidden(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rgb;

    #[test]
    fn initial_is_uppercase_first_letter() {
        assert_eq!(Avatar::new("thiết kế shell").initial(), "T");
        assert_eq!(Avatar::new("  # general").initial(), "G");
        assert_eq!(Avatar::new("").initial(), "?");
    }

    #[test]
    fn slot_is_stable() {
        assert_eq!(Avatar::new("Leader").slot(), Avatar::new("Leader").slot());
    }

    /// Both schemes and both contrasts.
    fn themes() -> Vec<Theme> {
        use crate::appearance::{Appearance, Contrast};
        let mut all = Vec::new();
        for dark in [false, true] {
            for contrast in [Contrast::Standard, Contrast::High] {
                all.push(Theme::from_appearance(Appearance {
                    dark,
                    contrast,
                    ..Appearance::new(dark)
                }));
            }
        }
        all
    }

    /// A keyed tile keeps its colour when the name changes, and spreads over seven different
    /// colours, at least five in high contrast (the slots are not enough: two slots with one colour
    /// would pass).
    #[test]
    fn a_keyed_tint_follows_the_key_not_the_name() {
        let a = Avatar::new("Thiết kế").keyed("g-0123");
        let b = Avatar::new("Đổi tên rồi").keyed("g-0123");
        assert_eq!(a.slot(), b.slot());
        for theme in themes() {
            assert_eq!(a.tint(&theme), b.tint(&theme), "same key, same colour");
            let tints: std::collections::BTreeSet<String> = (0..300)
                .map(|i| {
                    format!(
                        "{:?}",
                        Avatar::new("x").keyed(format!("g-{i:032x}")).tint(&theme)
                    )
                })
                .collect();
            // High contrast has five different inks at least: its success is its accent text.
            let want = if theme.contrast == crate::Contrast::High {
                TINTS - 2
            } else {
                TINTS
            };
            assert!(
                tints.len() >= want,
                "{} different colours of {want}: {tints:?}",
                tints.len()
            );
        }
    }

    /// Lô 17: the standard tints are the theme's `v2-avatar-*` tokens, the ones its demo draws: the
    /// tile is a hue's `avatar-bg` (or the same scale's step 900 where white would not read on it),
    /// the edge its `avatar-border`, the letter `avatar-fg`.
    #[test]
    fn the_standard_tints_are_the_themes_avatar_tokens() {
        let hues = ["pink", "red", "cyan", "blue", "orange", "purple", "green"];
        for dark in [false, true] {
            let theme = Theme::new(dark);
            let tokens = rune_theme_opencode::theme(dark);
            for (slot, hue) in hues.iter().enumerate() {
                let key = (0..10_000)
                    .map(|i| format!("k{i}"))
                    .find(|k| Avatar::new("x").keyed(k.clone()).slot() == slot)
                    .unwrap_or_else(|| panic!("no key reaches tint {slot}"));
                let tint = Avatar::new("x").keyed(key).tint(&theme);
                let bg = tokens.color(&format!("v2-avatar-bg-{hue}"));
                let deeper = tokens.color(&format!("v2-{hue}-900"));
                assert!(
                    tint.tile == bg || tint.tile == deeper,
                    "dark {dark}, {hue}: the theme's tile or its step 900"
                );
                assert_eq!(tint.edge, tokens.color(&format!("v2-avatar-border-{hue}")));
                assert_eq!(tint.letter, tokens.color("v2-avatar-fg"));
            }
        }
    }

    /// The letter is white on a solid, saturated tile (as the demo draws a badge) and reads on it at
    /// 4.5:1 in both schemes. The theme's own light tiles give white 2.8 to 3.8:1 on cyan, green,
    /// orange and pink, so those take the hue's step 900 (5 to 6:1); dark tiles are deep already
    /// (7 to 13:1).
    #[test]
    fn badge_letters_are_white_and_read_at_four_and_a_half_to_one_on_their_tile() {
        use crate::opencode::rgb;
        for dark in [false, true] {
            for (slot, tint) in crate::opencode::tints(dark).into_iter().enumerate() {
                assert_eq!(rgb(tint.letter), Rgb(0xFF_FFFF), "a white letter");
                let c = rgb(tint.letter).contrast(rgb(tint.tile));
                assert!(c >= 4.5, "dark {dark}, tint {slot}: {c:.2}");
                assert!(
                    tint.tile.a > 0.99,
                    "a solid tile, not a tint over the layer"
                );
            }
        }
    }

    /// High contrast keeps the derived tints: every ink reads on the layers it can sit on, and the
    /// letter (the palette's text) reads on every tile (the ink at `HC_TILE_ALPHA` over the layer,
    /// blended in sRGB as the kit does), WCAG luminance ([`Rgb::contrast`]).
    #[test]
    fn in_high_contrast_every_tint_reads_on_the_layers_and_the_letter_on_its_tile() {
        use crate::{Contrast, palette_for, rune_color};
        fn blend(ink: Rgb, layer: Rgb, a: f64) -> Rgb {
            let channel = |shift: u32| {
                let (i, l) = (
                    f64::from((ink.0 >> shift) & 0xFF),
                    f64::from((layer.0 >> shift) & 0xFF),
                );
                ((i * a + l * (1.0 - a)).round() as u32) << shift
            };
            Rgb(channel(16) | channel(8) | channel(0))
        }
        for dark in [false, true] {
            let p = palette_for(dark, Contrast::High);
            let inks = [
                p.accent_text,
                p.info,
                p.ai,
                p.warning,
                p.text_secondary,
                p.success,
            ];
            for (slot, ink) in inks.into_iter().enumerate() {
                for (name, layer) in [
                    ("window", p.window),
                    ("sidebar", p.sidebar),
                    ("surface", p.surface),
                    ("elevated", p.elevated),
                ] {
                    let on_layer = ink.contrast(layer);
                    assert!(on_layer >= 4.5, "tint {slot} on {name}: {on_layer:.2}");
                    let letter = p.text.contrast(blend(ink, layer, f64::from(HC_TILE_ALPHA)));
                    assert!(
                        letter >= 4.5,
                        "the letter on tint {slot} over {name} (dark {dark}): {letter:.2}"
                    );
                }
            }
            // The theme draws these inks.
            let theme = Theme::from_appearance(crate::Appearance {
                contrast: Contrast::High,
                ..crate::Appearance::new(dark)
            });
            for slot in 0..TINTS {
                let key = (0..10_000)
                    .map(|i| format!("k{i}"))
                    .find(|k| Avatar::new("x").keyed(k.clone()).slot() == slot)
                    .unwrap_or_else(|| panic!("no key reaches tint {slot}"));
                let tint = Avatar::new("x").keyed(key).tint(&theme);
                assert_eq!(
                    tint.letter,
                    rune_color(p.text),
                    "HC letter is the theme's text"
                );
            }
        }
    }
}
