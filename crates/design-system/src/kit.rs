//! rune-kit for the app (ADR-0017: the kit is Emza's UI foundation). `apps/*` never depends on
//! `rune-kit` directly (only `emza-design-system` may, see
//! `docs/architecture/dependency-graph.md`); this module re-exports the whole kit at the pinned
//! rev, plus Emza presets that map the theme onto it.
//!
//! Build a component with `.build(&theme.kit())`, or with a preset kit below ([`overlay`],
//! [`primary`], [`segmented`], [`switch`]). Overlays never draw in place:
//! - `Tooltip`, `Popover`, `HoverCard`, `Menu`, `Select` return their trigger and push their
//!   content into a layer `Vec<El>`;
//! - `Dialog::build(&kit, &mut layer)` returns nothing, it only pushes into the layer;
//! - `Toast` builds a plain `El`; toasts go into a `ToastRegion`, which is pushed into the layer.
//!
//! The view mounts the layer once at the window root with [`root`]. Where Emza has a wrapper
//! in [`crate::components`] (`Icon`, `IconButton`, `Spinner`), use the wrapper: it carries the
//! accessible name, density and reduced-motion rules. A component the kit does not ship is a
//! gap (`docs/ui/rune-kit-gap-audit.md`), never a hand-drawn copy of a kit control.

/// The whole kit at the pinned rev (T24). The explicit re-exports below stay for their docs
/// and for the renamed [`KitState`].
pub use rune_kit::*;

/// Forced visual state of a kit control segment (for example a disabled tab in
/// `SegmentedControl::segment_state`). Renamed so it never shadows an app's own `State`.
pub use rune_kit::State as KitState;
/// Anchored popover helpers (`popover::anchored`, `popover::raised`), T21.
pub use rune_kit::popover;
/// Mounts the overlay layer (dialogs, menus) above the app's view at the window root (T23).
pub use rune_kit::root;
pub use rune_kit::shell::{TabItem, TabItemStatus};
pub use rune_kit::{
    Badge, BadgeVariant, Button, ButtonVariant, Card, Checkbox, ControlSize, Dialog, Divider,
    Field, HoverCard, Keybind, Kit, Menu, MenuEntry, MenuItem, Placement, Popover,
    SegmentedControl, Select, Sidebar, SidebarHeader, SidebarRow, SidebarSection, SplitAxis,
    SplitPane, Switch, TabStrip, TextArea, TextField, TextInput, Toast, ToastRegion, ToastStack,
    ToastStackState, Toolbar, Tooltip, WindowTitlebar,
};

use rune::{ChromeInsets, Color, El, Shadow};

use crate::{Contrast, Theme, radius, size, space};

/// Opacity of the black scrim over the window behind a dialog, the ⌘K palette or a toast (Lô 13).
/// The kit's own 30 % turned the whole light window into a grey slab ("plastic" to the owner); a
/// dialog stands out by its shadow and its edge, the scrim only says "this is modal".
pub fn scrim_alpha(theme: &Theme) -> f32 {
    match (theme.contrast, theme.dark) {
        // High contrast keeps the window clearly behind the dialog.
        (Contrast::High, _) => 0.45,
        (_, true) => 0.30,
        (_, false) => 0.12,
    }
}

/// Kit for overlay surfaces, a [`Dialog`] or a context [`Menu`] (T23): the theme's kit with the
/// Emza secondary ink for the muted text (a dialog's description, a menu's shortcut), a light scrim
/// ([`scrim_alpha`]), in the light theme the window's own white for the surface (the kit's is a
/// bluish grey), a hairline edge in the border token on the dialog and menu surfaces, and in high
/// contrast a solid inner ring in the strong 2 pt `border` instead, so they keep an edge over the
/// dimmed window. The kit's own faint 0.5 pt outer ring is dropped (`ring = None`): it recoloured
/// this edge to 10 % black (T23 and Lô 13 tests read the stored shadows, not the painted ones).
pub fn overlay(theme: &Theme) -> Kit {
    let mut k = theme.kit();
    k.c.text_muted = theme.text_secondary;
    // Through the kit's own `alpha`: a window that blends in linear light re-solves the colour over
    // the window, so 12 % looks like 12 %.
    k.c.scrim = k.alpha(Color::BLACK, scrim_alpha(theme));
    // The kit recolours every zero-blur shadow with `ring` (its border token, at 10 % opacity), which
    // would turn the edge below into a faint ring too. The edge is the one this function pushes.
    k.ring = None;
    if !theme.dark {
        k.c.layer_01 = theme.window;
    }
    let ring = Shadow {
        x: 0.0,
        y: 0.0,
        blur: 0.0,
        spread: if theme.contrast == Contrast::High {
            theme.border_width()
        } else {
            1.0
        },
        color: theme.border,
        inset: true,
    };
    k.elevation.overlay.push(ring);
    k.elevation.floating.push(ring);
    k
}

/// A short form or confirmation dialog (T23), as the Rune kit gallery's `dialog_fit`: sized to
/// its content ([`Dialog::fit`]), at most [`size::DIALOG`] wide, centred in the window over the
/// kit's scrim. Set `.open(..)`, `.description(..)`, `.close_label(..)`, `.on_close(..)` and its
/// children ([`dialog_body`], [`dialog_actions`]), then build with
/// `.build(&kit::overlay(theme), &mut layer)` and mount the layer with [`root`].
pub fn dialog(key: impl Into<String>, title: impl Into<String>) -> Dialog {
    Dialog::new(key, title).width(size::DIALOG).fit()
}

/// Kit for a [`Switch`] that is a whole settings row (T29): the switch's own label is a small faint
/// one, so it takes the UI font in the primary ink, as the other labels of a settings card (13 pt,
/// `Theme::text`). Build with `Switch::new(on).label(..).flat().build(&kit::switch_row(theme))`.
pub fn switch_row(theme: &Theme) -> Kit {
    let mut k = switch(theme);
    k.ty.small = theme.fonts().ui;
    k.c.text_faint = theme.text;
    k
}

/// The ⌘K palette's dialog (T28): as [`dialog`] but at most [`size::PALETTE`] wide. Its body should
/// be [`size::PALETTE_H`] tall (a filter field over a list), so the panel keeps one height while
/// the list narrows; centred in the window over the kit's scrim, as every kit dialog.
pub fn palette(key: impl Into<String>, title: impl Into<String>) -> Dialog {
    Dialog::new(key, title).width(size::PALETTE).fit()
}

/// The fields of a [`dialog`], under its header: inset as the header is, rows [`space::SM`]
/// apart.
pub fn dialog_body(children: Vec<El>) -> El {
    rune::col()
        .key("fields")
        .w_full()
        .px(space::LG)
        .gap(space::SM)
        .children(children)
}

/// The action row at the foot of a [`dialog`] (T23, kit gallery): right-aligned, cancel first
/// and the primary action last.
pub fn dialog_actions(children: Vec<El>) -> El {
    rune::row()
        .key("actions")
        .w_full()
        .padding(space::LG)
        .gap(space::SM)
        .justify_end()
        .children(children)
}

/// Fill opacity of a disabled primary control (Lô 13): the accent, faded.
pub const PRIMARY_DISABLED_ALPHA: f32 = 0.38;

/// The kit with the accent in the Submit skin (T20 Send, T23 dialog primary): the one
/// accent-filled control of a surface. Disabled it is the same accent faded
/// ([`PRIMARY_DISABLED_ALPHA`]), still the primary button but plainly off, with no sheen, shadow,
/// hover or press. (T21/T23 made it a flat grey step; the owner found it weaker than "Cancel" next
/// to it, 2026-12-03, and asked for the accent.)
pub fn primary(theme: &Theme, enabled: bool) -> Kit {
    let mut k = theme.kit();
    if enabled {
        k.c.bg_icon_button_contrast = theme.accent;
        k.c.submit_icon = theme.accent_fg;
        k.c.submit_fg = theme.accent_fg;
        k.c.submit_hover = theme.accent_fg.alpha(0.12);
    } else {
        k.c.bg_icon_button_contrast = k.alpha(theme.accent, PRIMARY_DISABLED_ALPHA);
        k.c.submit_icon = theme.accent_fg;
        k.c.submit_fg = theme.accent_fg;
        k.c.submit_highlight = Color::TRANSPARENT;
        k.c.submit_hover = Color::TRANSPARENT;
        k.c.contrast_pressed = Color::TRANSPARENT;
        k.elevation.button_contrast = Vec::new();
    }
    k
}

/// Fill of a disabled Send: a neutral tile at this share of the secondary ink (Lô 16).
pub const SEND_OFF_TILE_ALPHA: f32 = 0.08;
/// Ink of its arrow at this share of the secondary ink.
pub const SEND_OFF_ARROW_ALPHA: f32 = 0.6;

/// The icon-only Send while it cannot be pressed (Lô 16, as `session-bottom.png`: a faint tile and
/// a faint arrow, not the green button faded): [`primary`] off (no sheen, shadow, hover or press)
/// with a neutral tile and the arrow in the secondary ink at [`SEND_OFF_ARROW_ALPHA`]. A dialog's
/// disabled primary is still the faded accent ([`primary_button`]); it sits beside "Cancel".
pub fn quiet_primary(theme: &Theme) -> Kit {
    let mut k = primary(theme, false);
    k.c.bg_icon_button_contrast = k.alpha(theme.text_secondary, SEND_OFF_TILE_ALPHA);
    k.c.submit_icon = k.alpha(theme.text_secondary, SEND_OFF_ARROW_ALPHA);
    k
}

/// A dialog's primary text button (T23): the kit's Submit skin in the accent ([`primary`]),
/// [`ControlSize::Large`] as the field beside it, with the theme's focus ring. Disabled (nothing
/// to submit yet) it is the faded accent, ignores presses and leaves the Tab order. Attach
/// `.key(..)` and `.on_press_tx(..)` on the result.
pub fn primary_button(theme: &Theme, label: &str, enabled: bool) -> El {
    let e = Button::new(label)
        .variant(ButtonVariant::Submit)
        .control_size(ControlSize::Large)
        .build(&primary(theme, enabled));
    theme.focus_ring(if enabled {
        e.press_on_return()
    } else {
        e.disabled(true)
    })
}

/// A dialog's other text buttons (T23): `Neutral` (the kit's secondary button: fill and edge) for
/// cancel (Lô 13: it was a bare `Ghost` word, which read stronger than the disabled primary),
/// `Danger` (the kit's destructive preset: neutral fill, danger ink) for a confirmation that
/// removes something. Same size,
/// Return press and focus ring as [`primary_button`].
pub fn dialog_button(theme: &Theme, label: &str, variant: ButtonVariant) -> El {
    theme.focus_ring(
        Button::new(label)
            .variant(variant)
            .control_size(ControlSize::Large)
            .build(&theme.kit())
            .press_on_return(),
    )
}

/// Kit for the window frame (T25), the one a `SplitView` is built with: the window background
/// ([`Kit`] `bg_deep`, behind the sidebar and around the main card) is Emza's sidebar tone, the
/// main card (`bg_base`) is the window tone with Emza's border colour and radius, so the kit's
/// shell reads as the app's own layers. The card's border stays 1 pt wide (the kit draws it with a
/// fixed width): in high contrast Emza's 2 pt edge becomes 1 pt in the strong HC colour (T25).
pub fn frame(theme: &Theme) -> Kit {
    let mut k = theme.kit();
    k.c.bg_deep = theme.sidebar;
    k.c.bg_base = theme.window;
    k.c.border_muted = theme.border;
    k.radius.lg = radius::XL;
    k
}

/// Sidebar preset: row height and gaps follow the theme's [`crate::Density`].
pub fn sidebar(theme: &Theme) -> Sidebar {
    let m = theme.metrics();
    Sidebar::new().row_height(m.row_height).inset(m.gap)
}

/// Window titlebar preset: clear of the native window controls (`cx.chrome_insets()`), height
/// from the density. Attach icon buttons with `.leading(..)` / `.trailing(..)`.
pub fn titlebar(theme: &Theme, insets: ChromeInsets) -> WindowTitlebar {
    WindowTitlebar::from_insets(insets)
        .height(theme.metrics().header_height.max(insets.height))
        .gap(theme.metrics().gap)
}

/// Draggable split (inspector, sidebar): `first` | `second`, divider in the border token,
/// keyboard-resizable, an accessible `label`, and min sizes `(first, second)`. `ratio` is the
/// first pane's share; `panes` is `(first, second)`.
pub fn split_pane(
    theme: &Theme,
    axis: SplitAxis,
    ratio: f32,
    panes: (El, El),
    label: &str,
    min_sizes: (f32, f32),
) -> SplitPane {
    SplitPane::new(axis, ratio, panes.0, panes.1)
        .label(label)
        .min_sizes(min_sizes.0, min_sizes.1)
        .divider_color(rune_color_border(theme))
        .tab_stop(true)
}

fn rune_color_border(theme: &Theme) -> rune::Color {
    theme.border
}

/// Raised popover surface (T21, Settings): the kit's `popover::raised` (raised fill, 1 pt
/// half-alpha border, `elevation.md` soft shadow) at radius 8. High contrast swaps the border
/// for its strong 2 pt `border`.
pub fn popover_surface(theme: &Theme, content: El) -> El {
    let e = popover::raised(&theme.kit(), content, radius::LG);
    if theme.contrast == Contrast::High {
        e.border(theme.border_width(), theme.border)
    } else {
        e
    }
}

/// Kit for a `SegmentedControl` that reads as a choice (T21): 28 pt tall with a 2 pt groove, a
/// track one step darker than the surface it sits on and a selected pill one step lighter
/// (white in light), so the selection is clear without color. Build with
/// `.build(&kit::segmented(theme))`.
pub fn segmented(theme: &Theme) -> Kit {
    let mut k = theme.kit();
    k.metrics.segmented = Some(SegmentedMetrics {
        height: 28.0,
        padding_x: 12.0,
        radius: radius::MD,
        inset: 2.0,
        gap: 0.0,
    });
    let (track, pill) = if theme.dark {
        (k.c.bg_base, k.c.layer_03)
    } else {
        (k.c.layer_03, k.c.bg_base)
    };
    k.c.layer_01 = track;
    k.c.bg_base = pill;
    k
}

/// Kit for a flat `Switch` (T21): no sheen, no knob gradient or shadow, and a 1 pt strong
/// outline while off so the off track reads on any surface. Build with
/// `Switch::new(on).flat().build(&kit::switch(theme))`.
pub fn switch(theme: &Theme) -> Kit {
    let mut k = theme.kit();
    let mut look = SwitchLook {
        sheen: false,
        knob_depth: false,
        track_border: 1.0,
        track_border_off: k.c.border_strong,
        track_border_on: Color::TRANSPARENT,
    };
    // A white knob in both states and both schemes, as the Rune settings demo and NSSwitch; the
    // seeded palette would draw it in the text color (black in light).
    k.c.knob = k.c.white;
    k.c.knob_on = k.c.white;
    // High contrast (T29, closes a T21 gap): a white knob on the bright accent track read about
    // 1.8:1 in dark, and the off outline (20% ink) is weak. The knob takes the ink the accent
    // carries text in (`accent_fg`), and the off outline is the theme's strong border at its
    // high-contrast width.
    if theme.contrast == Contrast::High {
        k.c.knob_on = theme.accent_fg;
        look.track_border = theme.border_width();
        look.track_border_off = theme.border;
    }
    k.metrics.switch_look = Some(look);
    k
}

/// One Settings card (T22, Rune settings demo `section`): the grouped card fill
/// ([`Theme::grouped`]), radius 12, the [`Theme::hairline`] edge (2 pt strong border in high
/// contrast) and, in light, a 1 pt soft drop so the white card lifts off the grey page. `rows` are
/// placed with an inset hairline divider between them, keyed `sep{i}` and hidden from
/// accessibility.
pub fn settings_card(theme: &Theme, rows: Vec<El>) -> El {
    let (_, fill) = theme.grouped();
    let (edge_w, edge) = theme.hairline();
    let count = rows.len();
    let mut card = rune::col()
        .key("card")
        .w_full()
        .padding(space::XS)
        .fill(fill)
        .radius(radius::XL)
        .border(edge_w, edge);
    if !theme.dark && theme.contrast != Contrast::High {
        let k = theme.kit();
        card = card.shadow(1.0, 2.0, k.alpha(k.c.black, CARD_SHADOW_ALPHA));
    }
    for (i, row) in rows.into_iter().enumerate() {
        card = card.child(row);
        if i + 1 < count {
            card = card.child(
                rune::el()
                    .key(format!("sep{i}"))
                    .h(edge_w)
                    .mx(space::MD)
                    .fill(edge)
                    .a11y_hidden(),
            );
        }
    }
    card
}

/// Opacity of the light-mode card drop shadow (T22): just enough to lift a white card off the
/// grey page, as the Rune demo's `shadow(1, 2, ..)`.
const CARD_SHADOW_ALPHA: f32 = 0.06;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Appearance, Contrast};

    fn theme(dark: bool, contrast: Contrast) -> Theme {
        Theme::from_appearance(Appearance {
            dark,
            contrast,
            ..Appearance::new(dark)
        })
    }

    /// Lô 13: the scrim behind a dialog, the palette and a toast is 12 % black in the light theme (the
    /// kit's 30 % made the whole window a grey slab), 30 % in the dark one, 45 % in high contrast.
    #[test]
    fn the_scrim_is_light_in_the_light_theme_and_firm_in_high_contrast() {
        for (dark, contrast, alpha) in [
            (false, Contrast::Standard, 0.12),
            (true, Contrast::Standard, 0.30),
            (false, Contrast::High, 0.45),
            (true, Contrast::High, 0.45),
        ] {
            let t = theme(dark, contrast);
            assert_eq!(scrim_alpha(&t), alpha, "dark {dark} {contrast:?}");
            assert_eq!(
                overlay(&t).c.scrim,
                t.kit().alpha(Color::BLACK, alpha),
                "dark {dark} {contrast:?}"
            );
        }
        assert!(
            scrim_alpha(&theme(false, Contrast::Standard)) <= 0.15,
            "10-15 % over the light window"
        );
    }

    /// A dialog in the light theme is the window's white (the kit's is a bluish grey) with a hairline
    /// edge; the dark one keeps the kit's raised layer.
    #[test]
    fn a_light_dialog_is_the_window_white_with_a_hairline_edge() {
        let light = theme(false, Contrast::Standard);
        let k = overlay(&light);
        assert_eq!(k.c.layer_01, light.window);
        let edge = k.elevation.overlay.last().expect("an edge");
        assert!(edge.inset && edge.blur == 0.0 && edge.spread == 1.0);
        assert_eq!(edge.color, light.border);
        assert!(
            k.ring.is_none(),
            "the kit must not recolour the edge to 10 % (it painted #0000001a before)"
        );
        let dark = theme(true, Contrast::Standard);
        assert_eq!(
            overlay(&dark).c.layer_01,
            dark.kit().c.layer_01,
            "dark unchanged"
        );
    }

    /// A disabled primary control is the accent faded, not a grey step.
    #[test]
    fn the_disabled_primary_is_the_accent_faded() {
        for dark in [false, true] {
            let t = theme(dark, Contrast::Standard);
            let on = primary(&t, true);
            let off = primary(&t, false);
            assert_eq!(on.c.bg_icon_button_contrast, t.accent);
            assert_eq!(
                off.c.bg_icon_button_contrast,
                t.kit().alpha(t.accent, PRIMARY_DISABLED_ALPHA)
            );
            assert_eq!(
                off.c.submit_fg, t.accent_fg,
                "the same ink as when it works"
            );
        }
    }

    /// Lô 16: the quiet Send is the off primary (no sheen, shadow, hover, press) with a faint neutral
    /// tile and a faint arrow in the secondary ink, in both themes.
    #[test]
    fn the_quiet_send_is_a_faint_neutral_tile_with_a_faint_arrow() {
        const { assert!(SEND_OFF_TILE_ALPHA < SEND_OFF_ARROW_ALPHA) } // the arrow reads over its tile
        for dark in [false, true] {
            let t = theme(dark, Contrast::Standard);
            let quiet = quiet_primary(&t);
            assert_eq!(
                quiet.c.bg_icon_button_contrast,
                t.kit().alpha(t.text_secondary, SEND_OFF_TILE_ALPHA)
            );
            assert_eq!(
                quiet.c.submit_icon,
                t.kit().alpha(t.text_secondary, SEND_OFF_ARROW_ALPHA),
                "the arrow is the secondary ink, faint"
            );
            let off = primary(&t, false);
            assert_eq!(quiet.c.submit_hover, off.c.submit_hover, "no hover");
            assert_eq!(quiet.c.contrast_pressed, off.c.contrast_pressed, "no press");
            assert!(quiet.elevation.button_contrast.is_empty(), "no shadow");
            assert_ne!(
                quiet.c.bg_icon_button_contrast, off.c.bg_icon_button_contrast,
                "not the accent faded"
            );
        }
    }

    /// Lô 13: captions are 12 / 16.
    #[test]
    fn captions_are_twelve_over_sixteen() {
        for dark in [false, true] {
            let f = theme(dark, Contrast::Standard).fonts();
            for style in [f.caption, f.caption_medium] {
                assert_eq!((style.size, style.line_height), (12.0, 16.0));
            }
        }
    }
}
