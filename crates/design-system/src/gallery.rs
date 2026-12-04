//! Design-system gallery (`cargo run -p emza-design-system --example gallery`): every token and
//! component in one scrolling page, with switches for scheme, high contrast, density and
//! reduced motion. Headless capture: `--snap out.png --theme dark|light --size 1280x1700`;
//! `EMZA_GALLERY_CONTRAST=high`, `EMZA_GALLERY_DENSITY=compact`, `EMZA_GALLERY_REDUCED=1`
//! preset the other axes (rune's CLI has no flags for them).

use rune::{App, AppSpec, Cx, El, ScrollSpec, TextEdit, col, row, text};
use rune_kit::{
    Badge, BadgeVariant, Button, ButtonVariant, Divider, SegmentedControl, Switch, TextField,
};

use crate::components::{
    Avatar, BannerKind, Breadcrumb, ComposerFrame, ConnectionBanner, Health, Icon, IconButton,
    IconButtonStyle, MessageBubble, Reported, RunFooter, Sender, Spinner, StatusBar, UnknownValue,
};
use crate::kit::{self, ControlSize, Toast};
use crate::{
    Appearance, Contrast, Density, Palette, Rgb, Theme, icons, palette_for, radius, size, space,
};

/// Gallery state: the appearance axes the toolbar switches.
#[derive(Debug, Clone)]
pub struct GalleryState {
    /// `None` follows the system appearance.
    pub dark: Option<bool>,
    pub contrast: Contrast,
    pub density: Density,
    pub reduced: bool,
}

impl GalleryState {
    pub fn from_env() -> Self {
        let var = |k: &str| std::env::var(k).unwrap_or_default();
        Self {
            dark: None,
            contrast: if var("EMZA_GALLERY_CONTRAST") == "high" {
                Contrast::High
            } else {
                Contrast::Standard
            },
            density: if var("EMZA_GALLERY_DENSITY") == "compact" {
                Density::Compact
            } else {
                Density::Comfortable
            },
            reduced: var("EMZA_GALLERY_REDUCED") == "1",
        }
    }

    /// The theme for a system appearance and the runtime's reduced-motion flag.
    pub fn theme(&self, system_dark: bool, system_reduced: bool) -> Theme {
        Theme::from_appearance(
            Appearance::new(self.dark.unwrap_or(system_dark))
                .contrast(self.contrast)
                .density(self.density)
                .reduce_motion(self.reduced || system_reduced),
        )
    }
}

/// Opens the gallery window (or captures with `--snap`).
pub fn run() {
    let spec = AppSpec::<GalleryState>::new(
        "Emza design system",
        (1280.0, 1320.0),
        GalleryState::from_env,
        view,
    );
    App::new(spec).run();
}

pub(crate) fn view(s: &GalleryState, cx: &mut Cx<GalleryState>) -> El {
    let t = s.theme(cx.system_dark(), cx.is_reduced_motion());
    page(s, &t)
}

/// The full page for a theme (separate from `view` so tests render it for every appearance).
pub fn page(s: &GalleryState, t: &Theme) -> El {
    let k = t.kit();
    let f = t.fonts();
    let left = col()
        .gap(space::XL)
        .grow(1.0)
        .min_w(0.0)
        .child(section(t, "Colors / layers", layers(t)))
        .child(section(t, "Colors / text + status", text_tokens(t)))
        .child(section(t, "Typography", typography(t)))
        .child(section(t, "Spacing, radius, focus", spacing(t)))
        .child(section(t, "Icons (Lucide, ISC)", icon_grid(t)));
    let right = col()
        .gap(space::XL)
        .grow(1.0)
        .min_w(0.0)
        .child(section(
            t,
            "IconButton (label = tooltip = a11y name)",
            icon_buttons(t),
        ))
        .child(section(t, "Controls (rune-kit)", controls(t)))
        .child(section(t, "Avatar + breadcrumb", rows(t)))
        .child(section(t, "Chat", chat(t)))
        .child(section(t, "Banners, status, unknown", status(t)))
        .child(section(t, "Presets (switch row, toast)", presets(t)));
    col()
        .key("gallery")
        .w_full()
        .h_full()
        .fill(t.window)
        .child(controls_bar(s, t))
        .child(Divider::horizontal().build(&k))
        .child(
            col()
                .scroll(ScrollSpec::default())
                .grow(1.0)
                .min_h(0.0)
                .padding(space::XL)
                .child(row().gap(space::XL).items_start().child(left).child(right)),
        )
        .child(
            StatusBar {
                left: format!("Gallery · {}", describe(s, t)),
                health: Health::Unknown,
            }
            .view(t, None),
        )
        .font(f.ui)
}

fn describe(s: &GalleryState, t: &Theme) -> String {
    format!(
        "{} · {} · {} · {}",
        if t.dark { "dark" } else { "light" },
        match s.contrast {
            Contrast::Standard => "standard contrast",
            Contrast::High => "high contrast",
        },
        match s.density {
            Density::Comfortable => "comfortable",
            Density::Compact => "compact",
        },
        if t.reduce_motion {
            "reduced motion"
        } else {
            "motion on"
        }
    )
}

fn controls_bar(s: &GalleryState, t: &Theme) -> El {
    let k = t.kit();
    let scheme = SegmentedControl::new(
        &["Auto", "Dark", "Light"],
        Some(match s.dark {
            None => 0,
            Some(true) => 1,
            Some(false) => 2,
        }),
    )
    .label("Appearance")
    .on_pick(|s: &mut GalleryState, i, _| {
        s.dark = [None, Some(true), Some(false)][i];
    })
    .build(&k);
    let density = SegmentedControl::new(
        &["Comfortable", "Compact"],
        Some(usize::from(s.density == Density::Compact)),
    )
    .label("Density")
    .on_pick(|s: &mut GalleryState, i, _| {
        s.density = if i == 0 {
            Density::Comfortable
        } else {
            Density::Compact
        };
    })
    .build(&k);
    let hc = Switch::new(s.contrast == Contrast::High)
        .label("High contrast")
        .on_toggle(|s: &mut GalleryState| {
            s.contrast = if s.contrast == Contrast::High {
                Contrast::Standard
            } else {
                Contrast::High
            };
        })
        .build(&k);
    let rm = Switch::new(s.reduced)
        .label("Reduce motion")
        .on_toggle(|s: &mut GalleryState| s.reduced = !s.reduced)
        .build(&k);
    row()
        .key("gallery-controls")
        .w_full()
        .h(t.metrics().header_height)
        .px(space::XL)
        .gap(space::XL)
        .items_center()
        .fill(t.sidebar)
        .child(
            text("Emza design system")
                .font(t.fonts().ui_medium)
                .color(t.text),
        )
        .child(scheme)
        .child(density)
        .child(hc)
        .child(rm)
}

fn section(t: &Theme, title: &str, body: El) -> El {
    col()
        .gap(space::SM)
        .w_full()
        .child(
            text(title.to_owned())
                .font(t.fonts().caption_medium)
                .color(t.text_secondary),
        )
        .child(body)
}

fn swatch(t: &Theme, name: &str, hex: Rgb, ratio: Option<f64>) -> El {
    let label = match ratio {
        Some(r) => format!("{name} {:06X} · {r:.1}:1", hex.0),
        None => format!("{name} {:06X}", hex.0),
    };
    row()
        .gap(space::SM)
        .items_center()
        .child(el_box(crate::rune_color(hex), t.border, t.border_width()).size(28.0, 20.0))
        .child(text(label).font(t.fonts().caption).color(t.text_secondary))
}

fn el_box(fill: rune::Color, border: rune::Color, w: f32) -> El {
    rune::el().fill(fill).radius(radius::SM).border(w, border)
}

fn pal(t: &Theme) -> &'static Palette {
    palette_for(t.dark, t.contrast)
}

fn layers(t: &Theme) -> El {
    let p = pal(t);
    col()
        .gap(space::XS)
        .child(swatch(t, "sidebar", p.sidebar, None))
        .child(swatch(t, "window", p.window, None))
        .child(swatch(t, "surface", p.surface, None))
        .child(swatch(t, "elevated", p.elevated, None))
        .child(swatch(
            t,
            "border",
            p.border,
            Some(p.border.contrast(p.window)),
        ))
        .child(swatch(
            t,
            "focus",
            p.focus,
            Some(p.focus.contrast(p.window)),
        ))
}

fn text_tokens(t: &Theme) -> El {
    let p = pal(t);
    let mut c = col().gap(space::XS);
    for (n, v, ink) in [
        ("text", p.text, t.text),
        ("secondary", p.text_secondary, t.text_secondary),
        ("accent_text", p.accent_text, t.accent_text),
        ("success", p.success, t.success),
        ("warning", p.warning, t.warning),
        ("danger", p.danger, t.danger),
        ("info", p.info, t.info),
        ("ai", p.ai, t.ai),
    ] {
        c = c.child(
            text(format!(
                "{n} {:06X} · {:.1}:1 on window",
                v.0,
                v.contrast(p.window)
            ))
            .font(t.fonts().ui)
            .color(ink),
        );
    }
    c
}

fn typography(t: &Theme) -> El {
    let f = t.fonts();
    col()
        .gap(space::XS)
        .child(
            text("Reading 14/22 — Hello, this is chat content. こんにちは")
                .font(f.reading)
                .color(t.text),
        )
        .child(
            text("UI 13/20 — New thread, Settings")
                .font(f.ui)
                .color(t.text),
        )
        .child(
            text("UI medium — Bot name, title")
                .font(f.ui_medium)
                .color(t.text),
        )
        .child(
            text("Caption 11/16 — 10:42 · 12.4s · 3 steps")
                .font(f.caption)
                .color(t.text_secondary),
        )
        .child(
            text("mono 12/18 — run_a3f2 /tmp/emza.sock")
                .font(f.mono)
                .color(t.text),
        )
}

fn spacing(t: &Theme) -> El {
    let mut r = row().gap(space::MD).items_end();
    for (n, v) in [
        ("XS", space::XS),
        ("SM", space::SM),
        ("MD", space::MD),
        ("LG", space::LG),
        ("XL", space::XL),
        ("XXL", space::XXL),
    ] {
        r = r.child(
            col()
                .gap(space::XS)
                .items_center()
                .child(el_box(t.accent, t.accent, 0.0).size(v, v))
                .child(
                    text(format!("{n} {v:.0}"))
                        .font(t.fonts().caption)
                        .color(t.text_secondary),
                ),
        );
    }
    let mut rad = row().gap(space::MD);
    for (n, v) in [
        ("SM", radius::SM),
        ("MD", radius::MD),
        ("LG", radius::LG),
        ("XL", radius::XL),
        ("XXL", radius::XXL),
    ] {
        rad = rad.child(
            col()
                .gap(space::XS)
                .items_center()
                .child(
                    rune::el()
                        .size(40.0, 40.0)
                        .radius(v)
                        .fill(t.elevated)
                        .border(t.border_width(), t.border),
                )
                .child(
                    text(format!("{n} {v:.0}"))
                        .font(t.fonts().caption)
                        .color(t.text_secondary),
                ),
        );
    }
    let m = t.metrics();
    col()
        .gap(space::MD)
        .child(r)
        .child(rad)
        .child(
            text(format!(
                "density: row {:.0} · gap {:.0} · pad {:.0} · header {:.0} · focus ring {:.0} pt",
                m.row_height,
                m.gap,
                m.pad_x,
                m.header_height,
                t.focus_width()
            ))
            .font(t.fonts().caption)
            .color(t.text_secondary),
        )
        .child(
            rune::el()
                .key("focus-sample")
                .a11y_hidden()
                .px(space::MD)
                .h(28.0)
                .radius(radius::MD)
                .fill(t.surface)
                .border(t.focus_width(), t.focus)
                .items_center()
                .child(
                    text("Focus ring sample (static)")
                        .font(t.fonts().ui)
                        .color(t.text),
                ),
        )
        .child(
            t.focus_ring(
                rune::el()
                    .key("focus-demo")
                    .focusable(true)
                    .px(space::MD)
                    .h(28.0)
                    .radius(radius::MD)
                    .fill(t.surface)
                    .items_center()
                    .child(
                        text("Focusable (Tab) — focus ring token")
                            .font(t.fonts().ui)
                            .color(t.text),
                    ),
            ),
        )
}

fn icon_grid(t: &Theme) -> El {
    let mut c = col().gap(space::SM);
    for chunk in icons::ALL.chunks(6) {
        let mut r = row().gap(space::SM);
        for (name, glyph) in chunk {
            r = r.child(
                col()
                    .w(88.0)
                    .gap(space::XS)
                    .items_center()
                    .child(Icon::new(glyph).size(20.0).color(t.text).view(t))
                    .child(
                        text((*name).to_owned())
                            .font(t.fonts().caption)
                            .color(t.text_secondary)
                            .truncate(),
                    ),
            );
        }
        c = c.child(r);
    }
    c
}

fn icon_buttons(t: &Theme) -> El {
    row()
        .gap(space::MD)
        .items_center()
        .child(
            IconButton::new(&icons::COMMAND, "Command palette")
                .shortcut("⌘K")
                .view(t),
        )
        .child(
            IconButton::new(&icons::SETTINGS, "Settings")
                .shortcut("⌘,")
                .view(t),
        )
        .child(
            IconButton::new(&icons::PANEL_RIGHT, "Inspector")
                .shortcut("⌘⇧I")
                .pressed(true)
                .view(t),
        )
        .child(
            IconButton::new(&icons::PLUS, "New thread")
                .shortcut("⌘N")
                .style(IconButtonStyle::Neutral)
                .view(t),
        )
        .child(
            IconButton::new(&icons::PAPERCLIP, "Attach")
                .disabled("Not in this version yet")
                .view(t),
        )
        .child(
            IconButton::new(&icons::ARROW_UP, "Send")
                .style(IconButtonStyle::Primary)
                .view(t),
        )
        .child(
            IconButton::new(&icons::SQUARE, "Stop")
                .style(IconButtonStyle::Primary)
                .view(t),
        )
}

fn controls(t: &Theme) -> El {
    let k = t.kit();
    col()
        .gap(space::MD)
        .child(
            row()
                .gap(space::SM)
                .items_center()
                .child(Button::new("Send").variant(ButtonVariant::Submit).build(&k))
                .child(Button::new("Cancel").build(&k))
                .child(Button::new("Retry").icon(&icons::ROTATE_CCW).build(&k))
                .child(Badge::new("Pinned").build(&k))
                .child(Badge::new("Error").variant(BadgeVariant::Accent).build(&k)),
        )
        .child(
            row()
                .gap(space::SM)
                .items_center()
                .child(
                    TextField::new("Find thread", &TextEdit::new(""))
                        .placeholder("Find thread…")
                        .hide_label()
                        .build(&k)
                        .w(240.0),
                )
                .child(Spinner::new().view(t))
                .child(
                    text(if t.animate() {
                        "spinner spinning"
                    } else {
                        "reduced motion: static spinner"
                    })
                    .font(t.fonts().caption)
                    .color(t.text_secondary),
                ),
        )
        .child(
            // T27: the inspector's tabs are the kit's `SegmentedControl::as_tabs`.
            crate::kit::SegmentedControl::new(&["Overview", "Tools", "Tasks"], Some(0))
                .as_tabs()
                .fit()
                .segment_state(2, crate::kit::KitState::Disabled)
                .build(&t.kit()),
        )
}

fn rows(t: &Theme) -> El {
    let c = col().gap(space::XS).child(
        Breadcrumb {
            project: "Emza".into(),
            title: "Design system design".into(),
            note: Some("Sample data".into()),
        }
        .view(t, None),
    );
    c.child(
        row()
            .gap(space::SM)
            .child(Avatar::new("Emza").size(size::AVATAR_MD).view(t))
            .child(Avatar::new("Leader-A").view(t)),
    )
}

fn chat(t: &Theme) -> El {
    let k = t.kit();
    let _ = &k;
    col()
        .gap(space::MD)
        .child(
            MessageBubble {
                sender: Sender::User,
                time: "10:42".into(),
            }
            .view(
                t,
                text("Summarize today's changes for me")
                    .font(t.fonts().reading)
                    .color(t.text),
                None,
            ),
        )
        .child(
            MessageBubble {
                sender: Sender::Bot {
                    name: "Leader-A".into(),
                },
                time: "10:42".into(),
            }
            .view(
                t,
                // T31: a reply is the kit's `Markdown` in the app; the gallery shows plain text.
                text("There are 3 major changes today")
                    .font(t.fonts().reading)
                    .color(t.text),
                Some(
                    RunFooter {
                        duration: Some("12.4s".into()),
                        tokens: Reported::unknown("provider did not report"),
                        steps: Some(3),
                    }
                    .view(t),
                ),
            ),
        )
        .child(
            ComposerFrame { focused: true }.view(
                t,
                None,
                text("Message Leader-A…")
                    .font(t.fonts().reading)
                    .color(t.text_secondary),
                row()
                    .gap(space::XS)
                    .child(
                        IconButton::new(&icons::PAPERCLIP, "Attach")
                            .disabled("Not in this version yet")
                            .view(t),
                    )
                    .child(rune::el().grow(1.0))
                    .child(
                        IconButton::new(&icons::ARROW_UP, "Send")
                            .style(IconButtonStyle::Primary)
                            .view(t),
                    ),
            ),
        )
}

/// T31: the presets the app mounts that are not components of their own: the settings switch row
/// (`kit::switch_row`) and the copy toast (`kit::overlay`'s kit).
fn presets(t: &Theme) -> El {
    let k = t.kit();
    col()
        .gap(space::SM)
        .child(
            Switch::new(true)
                .label("High contrast")
                .flat()
                .control_size(ControlSize::Small)
                .build(&kit::switch_row(t))
                .key("preset-switch-row"),
        )
        .child(
            Toast::new("preset-toast", "Copied")
                .icon(&k, &icons::CHECK)
                .build(&kit::overlay(t)),
        )
}

fn status(t: &Theme) -> El {
    let mut c = col().gap(space::SM);
    for (n, kind) in [
        BannerKind::Reconnecting { attempt: 2 },
        BannerKind::Disconnected,
        BannerKind::Restored,
        BannerKind::ProviderError {
            provider: "mock".into(),
        },
    ]
    .into_iter()
    .enumerate()
    {
        c = c.child(
            col()
                .key(format!("banner-{n}"))
                .child(ConnectionBanner { kind }.view(t)),
        );
    }
    c.child(UnknownValue::new(Reported::unknown("provider did not report")).view(t))
        .child(
            StatusBar {
                left: "~/Projects/emza".into(),
                health: Health::Connected,
            }
            .view(t, None),
        )
}
