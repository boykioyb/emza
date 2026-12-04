//! T22 Settings screen: a route of the content panel (not a popover), laid out as the Rune
//! settings demo (`examples/settings`, `demo/settings-light.png`). The panel header turns into a
//! back button and a centred "Settings" title ([`header`]); the body is a scrolling grouped page
//! ([`Theme::grouped`]) with one centred column (`size::SETTINGS_COLUMN`) of sections: a secondary
//! caption over a rounded card (`kit::settings_card`) whose rows put the label left and the
//! control or value right, with inset hairlines between them.
//!
//! Only settings the app really has: theme (saved), density and high contrast (saved), the language
//! (saved, M3-T21), reduced motion (read-only, from the OS) and the runtime link (read-only; never a
//! socket path or a secret). A value the app does not know reads "Unknown".
//!
//! Every word of this screen is a key of the catalogs ([`crate::i18n`]): the screen is the first to be
//! converted (M3-T21), and the language picker is its proof that a change is drawn at once.

use emza_design_system::components::IconButton;
use emza_design_system::kit::shell::Toolbar;
use emza_design_system::kit::{self, ControlSize, SegmentedControl, Switch};
use emza_design_system::{Theme, icons, radius, size, space};
use rune::{El, ScrollSpec, col, row, text};

use super::actions;
use super::state::{Appearance, Connection, State};
use crate::i18n::{Locale, LocalePref, t};

/// Screen title, also the accessible name of the screen.
fn title() -> &'static str {
    t("shell.settings.title")
}

/// Word for a value the app does not know (`CLAUDE.md`: unknown is shown, never guessed). It is the
/// word itself in every language (S3 section 8), not a catalog entry.
pub(crate) const UNKNOWN: &str = "Unknown";

/// Theme choices in the Rune demo's order (Auto / Light / Dark).
fn themes() -> [(&'static str, Appearance); 3] {
    [
        (t("shell.settings.theme.auto"), Appearance::System),
        (t("shell.settings.theme.light"), Appearance::Light),
        (t("shell.settings.theme.dark"), Appearance::Dark),
    ]
}

/// The kit toolbar on the Settings screen (T25): the back button (Esc) leading, the title centred
/// over the card; the usual actions are added by the caller, trailing. `bar` may already hold the
/// drawer toggle.
pub(crate) fn toolbar(p: &Theme, bar: Toolbar) -> Toolbar {
    let back = IconButton::new(&icons::CHEVRON_LEFT, t("shell.settings.back"))
        .shortcut("Esc")
        .view(p)
        .key(actions::SETTINGS_BACK)
        .on_press_tx(actions::close_settings);
    bar.leading(back).title(title())
}

/// The screen body, in place of the main pane and the inspector.
pub(crate) fn screen(s: &State, p: &Theme) -> El {
    let (page, _) = p.grouped();
    let column = col()
        .key("settings-column")
        .w_full()
        .max_w(size::SETTINGS_COLUMN)
        .gap(space::XL)
        .child(section(
            p,
            "settings-appearance",
            t("shell.settings.section.appearance"),
            vec![theme_row(s, p), density_row(s, p), contrast_row(s, p)],
        ))
        .child(section(
            p,
            "settings-language-section",
            t("shell.settings.section.language"),
            vec![language_row(s, p)],
        ))
        .child(section(
            p,
            "settings-motion-section",
            t("shell.settings.section.motion"),
            vec![motion_row(p)],
        ))
        .child(section(
            p,
            "settings-connection",
            t("shell.settings.section.connection"),
            vec![
                value_row(
                    p,
                    "settings-runtime",
                    t("shell.settings.row.runtime"),
                    runtime(s),
                ),
                value_row(
                    p,
                    "settings-link",
                    t("shell.settings.row.status"),
                    link(s.connection),
                ),
            ],
        ));
    col()
        .key("settings")
        .role("main")
        .label(title())
        .grow(1.0)
        .w_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(page)
        .scroll(ScrollSpec::default())
        .items_center()
        .px(space::XL)
        .pt(space::XL)
        .pb(space::XL)
        .child(column)
}

/// Where the app gets its data: the local daemon when it talks to one, the labelled fixtures in
/// a debug build without it, otherwise unknown. Never the socket path.
fn runtime(s: &State) -> &'static str {
    if s.live.is_some() {
        t("shell.settings.runtime.local")
    } else if cfg!(debug_assertions) {
        t("shell.settings.runtime.mock")
    } else {
        UNKNOWN
    }
}

/// Same words as the status bar; no link state yet is [`UNKNOWN`], never connected.
fn link(c: Option<Connection>) -> &'static str {
    match c {
        Some(Connection::Connected) => t("shell.settings.link.connected"),
        Some(Connection::Reconnecting) => t("shell.settings.link.reconnecting"),
        Some(Connection::Disconnected) => t("shell.settings.link.disconnected"),
        None => UNKNOWN,
    }
}

/// Section caption (secondary, inset as the card's rows) over its card.
fn section(p: &Theme, key: &'static str, title: &'static str, rows: Vec<El>) -> El {
    col()
        .key(key)
        .role("group")
        .label(title)
        .w_full()
        .gap(space::SM)
        .child(
            text(title)
                .key("title")
                .role("heading")
                .font(p.fonts().caption_medium)
                .color(p.text_secondary)
                .ml(space::MD),
        )
        .child(kit::settings_card(p, rows))
}

/// One card row: 13 pt label left, the control or value right, `setting_row_height` tall. The
/// accessible name is the label.
fn setting_row(p: &Theme, key: &str, label: &'static str) -> El {
    row()
        .key(key)
        .w_full()
        .h(p.setting_row_height())
        .px(space::MD)
        .items_center()
        .gap(space::MD)
        .radius(radius::MD)
        .label(label)
        .child(
            text(label)
                .key("label")
                .font(p.fonts().ui)
                .color(p.text)
                .grow(1.0)
                .min_w(0.0)
                .truncate()
                .a11y_hidden(),
        )
}

fn theme_row(s: &State, p: &Theme) -> El {
    let choices = themes();
    let current = choices
        .iter()
        .position(|(_, a)| *a == s.prefs.appearance)
        .unwrap_or(0);
    let labels = choices.map(|(name, _)| name);
    let control = SegmentedControl::new(&labels, Some(current))
        .label(t("shell.settings.row.theme"))
        .fit()
        .help(0, t("shell.settings.theme.auto.help"))
        .on_pick(|s: &mut State, i, _| {
            actions::set_appearance(s, themes().get(i).map_or(Appearance::System, |t| t.1));
        })
        .build(&kit::segmented(p))
        .key("settings-scheme");
    setting_row(p, "settings-theme", t("shell.settings.row.theme")).child(p.focus_ring(control))
}

fn density_row(s: &State, p: &Theme) -> El {
    let labels = [
        t("shell.settings.density.comfortable"),
        t("shell.settings.density.compact"),
    ];
    let control = SegmentedControl::new(&labels, Some(usize::from(s.prefs.compact)))
        .label(t("shell.settings.row.density"))
        .fit()
        .on_pick(|s: &mut State, i, _| actions::set_compact(s, i == 1))
        .build(&kit::segmented(p))
        .key("settings-density");
    setting_row(p, "settings-density-row", t("shell.settings.row.density"))
        .child(p.focus_ring(control))
}

/// The interface language (M3-T21): "Auto" follows the system, then each language by its own name
/// (never translated). A pick is saved and the next frame draws every converted string in it.
///
/// The four choices do not fit beside a label at the narrowest window (420): the section's caption
/// already names the row, so the control stands alone on the right, with the segments' padding at
/// `space::SM`; the row keeps the label as its accessible name.
fn language_row(s: &State, p: &Theme) -> El {
    let labels = [
        t("shell.settings.language.auto"),
        Locale::Vi.native_name(),
        Locale::Ja.native_name(),
        Locale::En.native_name(),
    ];
    let current = LocalePref::ALL
        .iter()
        .position(|pref| *pref == s.prefs.locale)
        .unwrap_or(0);
    let mut tight = kit::segmented(p);
    if let Some(metrics) = tight.metrics.segmented.as_mut() {
        metrics.padding_x = space::SM;
    }
    let control = SegmentedControl::new(&labels, Some(current))
        .label(t("shell.settings.row.language"))
        .fit()
        .help(0, t("shell.settings.language.auto.help"))
        .on_pick(|s: &mut State, i, _| {
            actions::set_locale(s, LocalePref::ALL.get(i).copied().unwrap_or_default());
        })
        .build(&tight)
        .key("settings-language");
    row()
        .key("settings-language-row")
        .w_full()
        .h(p.setting_row_height())
        .px(space::MD)
        .items_center()
        .justify_end()
        .radius(radius::MD)
        .label(t("shell.settings.row.language"))
        .child(p.focus_ring(control))
}

/// The whole row is the kit's `Switch` (T29; it was a hand-built `role("switch")` row around a
/// hidden knob): one Tab stop, Space/Return or a click anywhere on the row flips high contrast, the
/// accessible name, `switch` role and checked state come from the kit.
fn contrast_row(s: &State, p: &Theme) -> El {
    let on = s.prefs.high_contrast;
    let (hover, press) = (p.kit().c.hover, p.kit().c.pressed);
    p.focus_ring(
        Switch::new(on)
            .label(t("shell.settings.row.contrast"))
            .flat()
            .control_size(ControlSize::Small)
            .on_toggle(|s: &mut State| {
                let on = !s.prefs.high_contrast;
                actions::set_high_contrast(s, on);
            })
            .build(&kit::switch_row(p))
            .key("settings-contrast")
            // The kit's switch presses on Space; a settings row also takes Return (T22 behaviour).
            .press_on_return()
            .w_full()
            .h(p.setting_row_height())
            .px(space::MD)
            .radius(radius::MD)
            .justify_between()
            .hover(hover)
            .press(press),
    )
}

/// Reduced motion is the OS setting (`cx.is_reduced_motion()`); the app has no switch of its own.
fn motion_row(p: &Theme) -> El {
    let value = if p.reduce_motion {
        t("shell.settings.motion.system.on")
    } else {
        t("shell.settings.motion.system")
    };
    setting_row(p, "settings-motion-row", t("shell.settings.row.motion")).child(
        text(value)
            .key("settings-motion")
            .font(p.fonts().ui)
            .color(p.text_secondary),
    )
}

/// Read-only row: secondary value on the right.
fn value_row(p: &Theme, key: &'static str, label: &'static str, value: &'static str) -> El {
    setting_row(p, key, label).child(
        text(value)
            .key("value")
            .font(p.fonts().ui)
            .color(p.text_secondary)
            .truncate(),
    )
}
