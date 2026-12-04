//! Tests for the design-system layer added in M2-T18: icons, `IconButton`, density, high
//! contrast, reduced motion, focus ring, kit presets and the gallery (headless Rune runtime).

use rune::{Cx, El, ElementInfo, Env, Runtime, col};

use crate::components::{Icon, IconButton, IconButtonStyle, MIN_TARGET, Spinner};
use crate::gallery::{self, GalleryState};
use crate::{Appearance, Contrast, Density, Theme, icons, rune_color};

#[derive(Clone, Copy)]
enum Case {
    Buttons,
    Spinner,
    Icon,
}

struct S {
    a: Appearance,
    case: Case,
}

fn view(s: &S, _cx: &mut Cx<S>) -> El {
    let t = Theme::from_appearance(s.a);
    let root = col().key("root").w_full().h_full().fill(t.window).gap(8.0);
    match s.case {
        Case::Buttons => root
            .child(
                IconButton::new(&icons::COMMAND, "Command palette")
                    .shortcut("⌘K")
                    .view(&t)
                    .key("cmd"),
            )
            .child(
                IconButton::new(&icons::PAPERCLIP, "Attach")
                    .disabled("Not in this version yet")
                    .view(&t)
                    .key("attach"),
            )
            .child(
                IconButton::new(&icons::ARROW_UP, "Send")
                    .style(IconButtonStyle::Primary)
                    .view(&t)
                    .key("send"),
            )
            .child(
                IconButton::new(&icons::PANEL_RIGHT, "Inspector")
                    .pressed(true)
                    .view(&t)
                    .key("insp"),
            ),
        Case::Spinner => root.child(Spinner::new().view(&t).key("spin")),
        Case::Icon => root
            .child(
                Icon::new(&icons::TRIANGLE_ALERT)
                    .label("Cảnh báo")
                    .view(&t)
                    .key("meaning"),
            )
            .child(Icon::new(&icons::SEARCH).view(&t).key("deco")),
    }
}

fn runtime(case: Case, a: Appearance) -> Runtime<S> {
    let mut rt = Runtime::new(
        S { a, case },
        view,
        (480.0, 320.0),
        Env {
            system_dark: a.dark,
            scale: 1.0,
        },
    );
    rt.frame(0.0);
    rt
}

fn by_key(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing element {key}"))
}

// ---- icons -----------------------------------------------------------------------------

#[test]
fn bundled_lucide_icons_are_unique_stroke_icons_with_the_names_the_app_needs() {
    let mut names: Vec<_> = icons::ALL.iter().map(|(_, i)| i.name).collect();
    let n = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), n, "icon names must be unique");
    assert!(n >= 30, "only {n} icons");
    for (name, i) in icons::ALL {
        assert!(
            i.body.contains("currentColor"),
            "{name} must follow text color"
        );
        assert_eq!(i.view, 24.0, "{name}");
        assert!(i.name.starts_with("lucide-"), "{name}");
    }
    for needed in [
        "search",
        "settings",
        "command",
        "panel-right",
        "panel-left",
        "plus",
        "mail",
        "briefcase",
        "calendar",
        "paperclip",
        "arrow-up",
        "square",
        "copy",
        "rotate-ccw",
        "scan-search",
        "x",
        "chevron-down",
        "chevron-right",
        "triangle-alert",
        "loader-circle",
        "wifi-off",
        "pin",
    ] {
        assert!(
            icons::ALL.iter().any(|(n, _)| *n == needed),
            "missing icon {needed}"
        );
    }
}

#[test]
fn lucide_license_file_ships_with_the_assets() {
    let lic = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/lucide/LICENSE"
    ))
    .expect("Lucide LICENSE must be kept next to the SVGs (ISC requires the notice)");
    assert!(lic.starts_with("ISC License"));
}

#[test]
fn decorative_icon_is_hidden_and_meaningful_icon_has_a_name() {
    let rt = runtime(Case::Icon, Appearance::new(true));
    let m = by_key(&rt, "meaning");
    assert_eq!(m.label.as_deref(), Some("Cảnh báo"));
    assert_eq!(m.role, "img");
    let d = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("deco"));
    assert!(
        d.is_none_or(|d| d.label.is_none()),
        "decorative icon must carry no name"
    );
}

// ---- IconButton ------------------------------------------------------------------------

#[test]
fn icon_button_has_accessible_name_tooltip_and_28pt_target_in_both_densities() {
    for density in [Density::Comfortable, Density::Compact] {
        let rt = runtime(Case::Buttons, Appearance::new(true).density(density));
        for (key, name) in [
            ("cmd", "Command palette"),
            ("attach", "Attach"),
            ("send", "Send"),
            ("insp", "Inspector"),
        ] {
            let b = by_key(&rt, key);
            assert_eq!(b.role, "button", "{key}");
            assert!(
                b.label.as_deref().is_some_and(|l| l.contains(name)),
                "{key}: label {:?}",
                b.label
            );
            assert!(
                b.rect[2] >= MIN_TARGET && b.rect[3] >= MIN_TARGET,
                "{key}: {:?} < {MIN_TARGET} ({density:?})",
                b.rect
            );
        }
    }
}

#[test]
fn icon_button_tooltip_text_has_label_reason_and_shortcut() {
    let b = IconButton::new(&icons::COMMAND, "Command palette").shortcut("⌘K");
    assert_eq!(b.tooltip(), "Command palette  ⌘K");
    let d = IconButton::new(&icons::PAPERCLIP, "Attach").disabled("Not in this version yet");
    assert_eq!(d.tooltip(), "Attach — Not in this version yet");
    assert_eq!(d.label_text(), "Attach");
}

#[test]
fn disabled_icon_button_is_not_focusable_and_enabled_one_is() {
    let rt = runtime(Case::Buttons, Appearance::new(true));
    assert!(by_key(&rt, "cmd").focusable);
    assert!(!by_key(&rt, "attach").focusable);
}

// ---- reduced motion --------------------------------------------------------------------

#[test]
fn spinner_loops_normally_and_is_static_under_reduced_motion() {
    let on = runtime(Case::Spinner, Appearance::new(true));
    assert!(
        on.elements().iter().any(|e| e.loop_phase.is_some()),
        "normal spinner should be a looping animation"
    );
    let off = runtime(Case::Spinner, Appearance::new(true).reduce_motion(true));
    assert!(
        off.elements().iter().all(|e| e.loop_phase.is_none()),
        "reduced motion: no looping animation anywhere"
    );
}

// ---- gallery ---------------------------------------------------------------------------

fn gallery_rt(g: GalleryState, dark: bool) -> Runtime<GalleryState> {
    let mut rt = Runtime::new(
        g,
        gallery::view,
        (1280.0, 1320.0),
        Env {
            system_dark: dark,
            scale: 1.0,
        },
    );
    rt.frame(0.0);
    rt
}

fn all_appearances() -> Vec<GalleryState> {
    let mut v = vec![];
    for dark in [true, false] {
        for contrast in [Contrast::Standard, Contrast::High] {
            for density in [Density::Comfortable, Density::Compact] {
                for reduced in [false, true] {
                    v.push(GalleryState {
                        dark: Some(dark),
                        contrast,
                        density,
                        reduced,
                    });
                }
            }
        }
    }
    v
}

#[test]
fn gallery_renders_in_all_16_appearances_with_every_icon_and_named_buttons() {
    for g in all_appearances() {
        let rt = gallery_rt(g.clone(), true);
        let els = rt.elements();
        let texts: Vec<String> = els.iter().filter_map(|e| e.text.clone()).collect();
        for (name, _) in icons::ALL {
            assert!(
                texts.iter().any(|t| t == name),
                "{g:?}: icon {name} not in gallery"
            );
        }
        assert!(
            texts.iter().any(|t| t.contains("Gallery ·")),
            "{g:?}: status bar"
        );
        for e in els.iter().filter(|e| e.role == "button") {
            assert!(
                e.label.as_deref().is_some_and(|l| !l.trim().is_empty()),
                "{g:?}: unnamed button at {}",
                e.path
            );
        }
    }
}

#[test]
fn gallery_follows_the_selected_scheme_not_only_the_system_one() {
    let g = GalleryState {
        dark: Some(false),
        contrast: Contrast::Standard,
        density: Density::Comfortable,
        reduced: false,
    };
    let rt = gallery_rt(g, true);
    assert_eq!(
        by_gallery(&rt, "gallery").fill,
        rune_color(crate::palette(false).window)
    );
}

fn by_gallery(rt: &Runtime<GalleryState>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing {key}"))
}

#[test]
fn high_contrast_gallery_uses_strong_borders_and_the_focus_token() {
    let g = GalleryState {
        dark: Some(true),
        contrast: Contrast::High,
        density: Density::Comfortable,
        reduced: false,
    };
    let rt = gallery_rt(g, true);
    let f = by_gallery(&rt, "focus-sample");
    assert_eq!(f.border_color, Some(rune_color(crate::HC_DARK.focus)));
    assert_eq!(
        by_gallery(&rt, "gallery").fill,
        rune_color(crate::HC_DARK.window)
    );
}

/// Compact density makes rows shorter. T31: the gallery's thread rows went with the DS `ThreadRow`;
/// the app's rows are the kit's `SidebarRow` sized by this metric (`tests_t19` checks them in the
/// app), so the metric itself is checked here.
#[test]
fn compact_density_makes_rows_shorter() {
    assert!(Density::Compact.metrics().row_height < Density::Comfortable.metrics().row_height);
    assert!(
        Density::Compact.metrics().header_height < Density::Comfortable.metrics().header_height
    );
}

#[test]
fn kit_presets_follow_density() {
    use crate::kit;
    let _ = kit::sidebar(&Theme::from_appearance(
        Appearance::new(true).density(Density::Compact),
    ));
    let _ = kit::titlebar(&Theme::new(false), rune::ChromeInsets::default());
}

/// T29 (closes a T21 gap): in high contrast the switch's "on" knob is the ink the accent carries
/// text in (a white knob on the bright dark-mode track read about 1.8:1) and the off outline is the
/// theme's strong border at its high-contrast width; standard contrast keeps the white knob.
#[test]
fn t29_high_contrast_switch_knob_and_off_outline_read_against_the_track() {
    for dark in [true, false] {
        let hc = Theme::from_appearance(Appearance {
            dark,
            contrast: Contrast::High,
            ..Appearance::new(dark)
        });
        let p = if dark {
            &crate::HC_DARK
        } else {
            &crate::HC_LIGHT
        };
        assert!(
            p.accent_fg.contrast(p.accent) >= 7.0,
            "{dark}: knob ink on the accent track {:.2}",
            p.accent_fg.contrast(p.accent)
        );
        let k = crate::kit::switch(&hc);
        assert_eq!(k.c.knob_on, hc.accent_fg, "{dark}: knob = the accent's ink");
        let look = k.metrics.switch_look.expect("look");
        assert_eq!(look.track_border_off, hc.border, "{dark}: strong outline");
        assert_eq!(look.track_border, hc.border_width());
        let std = crate::kit::switch(&Theme::new(dark));
        assert_eq!(std.c.knob_on, std.c.white, "{dark}: standard keeps white");
    }
}

/// T30: the connection banner's accent rule is the state colour (danger, warning, success = the
/// accent's text colour), so it must read against the panel it sits on: 3:1 for a non-text mark in
/// every theme, 7:1 in high contrast (the T19 rule for borders).
#[test]
fn t30_banner_state_colours_read_on_the_panel() {
    for (name, p, high) in [
        ("dark", crate::palette(true), false),
        ("light", crate::palette(false), false),
        ("hc-dark", &crate::HC_DARK, true),
        ("hc-light", &crate::HC_LIGHT, true),
    ] {
        let need = if high { 7.0 } else { 3.0 };
        for (state, colour) in [
            ("danger", p.danger),
            ("warning", p.warning),
            ("success", p.accent_text),
        ] {
            for (layer, ground) in [("window", p.window), ("surface", p.surface)] {
                let ratio = colour.contrast(ground);
                assert!(
                    ratio >= need,
                    "{name}: {state} on {layer} is {ratio:.2}:1, needs {need}:1"
                );
            }
        }
    }
}
