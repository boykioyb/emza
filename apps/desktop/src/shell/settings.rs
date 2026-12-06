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
use emza_design_system::kit::{self, ControlSize, SegmentedControl, Switch, TextInput};
use emza_design_system::{Theme, icons, radius, size, space};
use rune::{El, ScrollSpec, col, row, text};

use super::actions;
use super::state::{Appearance, Connection, State};
use crate::i18n::{Locale, LocalePref, t, t_args};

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
        .child(accounts_section(s, p))
        .child(bot_section(s, p))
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

fn account_detail(account: &emza_protocol::AccountSummary) -> String {
    let status = account_status(account.status);
    let Some(ms) = account.status_checked_ms else {
        return status.to_owned();
    };
    format!(
        "{} · {}",
        status,
        t_args(
            "shell.settings.account.checked",
            &[("at", &epoch_ms_rfc3339(ms))]
        )
    )
}

/// UTC epoch milliseconds as RFC 3339, without exposing a local path or provider detail.
fn epoch_ms_rfc3339(ms: i64) -> String {
    let seconds = ms.div_euclid(1_000);
    let millis = ms.rem_euclid(1_000);
    let days = seconds.div_euclid(86_400);
    let second_of_day = seconds.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{millis:03}Z",
        second_of_day / 3_600,
        (second_of_day / 60) % 60,
        second_of_day % 60
    )
}

fn account_status(status: emza_protocol::AccountStatus) -> &'static str {
    use emza_protocol::AccountStatus;
    match status {
        AccountStatus::Ready => t("shell.settings.account.status.ready"),
        AccountStatus::AuthRequired => t("shell.settings.account.status.auth_required"),
        AccountStatus::Error => t("shell.settings.account.status.error"),
        AccountStatus::Unknown => UNKNOWN,
    }
}

fn account_model_rows(s: &State, p: &Theme, account: &emza_protocol::AccountSummary) -> Vec<El> {
    let Some(models) = s.accounts.models.get(&account.id) else {
        return Vec::new();
    };
    if models.is_empty() {
        return vec![
            row()
                .key(format!("settings-account-models-empty-{}", account.id))
                .w_full()
                .px(space::XL)
                .py(space::SM)
                .child(
                    text(t("shell.settings.account.models_empty"))
                        .font(p.fonts().caption)
                        .color(p.text_secondary),
                ),
        ];
    }
    models
        .iter()
        .map(|model| {
            row()
                .key(format!(
                    "settings-account-model-{}-{}",
                    account.id, model.model_id
                ))
                .w_full()
                .px(space::XL)
                .py(space::SM)
                .child(
                    text(format!(
                        "{} · {} · {}",
                        model.model_id, model.entitlement, model.source
                    ))
                    .font(p.fonts().caption)
                    .color(p.text_secondary)
                    .truncate(),
                )
        })
        .collect()
}

fn provider_need(package: &emza_protocol::PackageSummary) -> &'static str {
    match package.needs_account {
        Some(true) => t("shell.settings.provider.account_required"),
        Some(false) => t("shell.settings.provider.account_optional"),
        None => UNKNOWN,
    }
}

fn provider_package_rows(s: &State, p: &Theme, bot: bool) -> Vec<El> {
    let mut rows = Vec::new();
    let summary = match s.accounts.packages_load {
        crate::workspace::state::Load::Idle => UNKNOWN.to_owned(),
        crate::workspace::state::Load::Loading => t("shell.settings.accounts.loading").to_owned(),
        crate::workspace::state::Load::Loaded if s.accounts.packages.is_empty() => {
            t("shell.settings.provider.empty").to_owned()
        }
        crate::workspace::state::Load::Loaded => t_args(
            "shell.settings.provider.count",
            &[("count", &s.accounts.packages.len().to_string())],
        ),
        crate::workspace::state::Load::Failed(key) => t(key).to_owned(),
    };
    rows.push(
        setting_row(
            p,
            if bot {
                "settings-bot-providers"
            } else {
                "settings-provider-packages"
            },
            t("shell.settings.provider.row"),
        )
        .child(
            text(summary)
                .key("value")
                .font(p.fonts().ui)
                .color(p.text_secondary)
                .truncate(),
        ),
    );
    for package in s
        .accounts
        .packages
        .iter()
        .filter(|package| package.state == emza_protocol::PackageState::Enabled)
    {
        let Some(provider) = package.provider_name.clone() else {
            continue;
        };
        let selected = if bot {
            s.leader_config.provider.text.trim() == provider
        } else {
            s.accounts.provider.text.trim() == provider
        };
        let title = format!("{provider} · {} · {}", package.id, provider_need(package));
        rows.push(
            row()
                .key(format!(
                    "settings-{}provider-{provider}",
                    if bot { "bot-" } else { "" }
                ))
                .w_full()
                .min_h(p.setting_row_height())
                .px(space::MD)
                .items_center()
                .gap(space::SM)
                .child(
                    text(if selected { "●" } else { "○" })
                        .font(p.fonts().ui)
                        .color(if selected { p.accent } else { p.text_secondary }),
                )
                .child(
                    text(title)
                        .font(p.fonts().ui)
                        .color(p.text)
                        .truncate()
                        .grow(1.0),
                )
                .on_press(move |s: &mut State| {
                    if bot {
                        s.leader_config.provider.replace_text(provider.clone());
                    } else {
                        s.accounts.provider.replace_text(provider.clone());
                    }
                }),
        );
    }
    rows
}

fn accounts_section(s: &State, p: &Theme) -> El {
    let mut rows = Vec::new();
    let summary = match s.accounts.load {
        crate::workspace::state::Load::Idle => UNKNOWN.to_owned(),
        crate::workspace::state::Load::Loading => t("shell.settings.accounts.loading").to_owned(),
        crate::workspace::state::Load::Loaded if s.accounts.items.is_empty() => {
            t("shell.settings.accounts.empty").to_owned()
        }
        crate::workspace::state::Load::Loaded => t_args(
            "shell.settings.accounts.count",
            &[("count", &s.accounts.items.len().to_string())],
        ),
        crate::workspace::state::Load::Failed(key) => t(key).to_owned(),
    };
    rows.push(
        setting_row(
            p,
            "settings-accounts-summary",
            t("shell.settings.accounts.row"),
        )
        .child(
            text(summary)
                .key("value")
                .font(p.fonts().ui)
                .color(p.text_secondary)
                .truncate(),
        ),
    );
    for account in &s.accounts.items {
        rows.push(account_row(s, p, account));
        rows.extend(account_model_rows(s, p, account));
    }
    rows.extend(provider_package_rows(s, p, false));
    rows.push(provider_input_row(s, p));
    rows.push(label_input_row(s, p));
    rows.push(create_account_row(s, p));
    if let Some(error) = s.accounts.error {
        rows.push(
            row()
                .key("settings-account-error")
                .role("alert")
                .w_full()
                .px(space::MD)
                .py(space::SM)
                .child(
                    text(t(error))
                        .font(p.fonts().caption)
                        .color(p.danger)
                        .wrap(),
                ),
        );
    }
    section(
        p,
        "settings-accounts-section",
        t("shell.settings.section.accounts"),
        rows,
    )
}

fn account_row(s: &State, p: &Theme, account: &emza_protocol::AccountSummary) -> El {
    let id = account.id.clone();
    let check_id = account.id.clone();
    let remove_id = account.id.clone();
    let version = account.version;
    let busy = s.accounts.busy;
    let confirming = s.accounts.confirm_remove.as_deref() == Some(account.id.as_str());
    let title = format!("{} · {}", account.label, account.provider);
    row()
        .key(format!("settings-account-{}", account.id))
        .w_full()
        .min_h(p.setting_row_height())
        .px(space::MD)
        .py(space::SM)
        .items_center()
        .gap(space::SM)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .child(text(title).font(p.fonts().ui).color(p.text).truncate())
                .child(
                    text(account_detail(account))
                        .font(p.fonts().caption)
                        .color(p.text_secondary),
                ),
        )
        .child(
            crate::slice_ui::button_enabled(
                &format!("account-check-{}", account.id),
                t("shell.settings.account.check"),
                !busy,
                p,
            )
            .on_press(move |s: &mut State| {
                if let Some(live) = s.live.as_mut()
                    && live.account_check(&check_id)
                {
                    s.accounts.busy = true;
                    s.accounts.error = None;
                }
            }),
        )
        .child({
            let model_id = account.id.clone();
            crate::slice_ui::button_enabled(
                &format!("account-models-{}", account.id),
                if s.accounts.models_busy.as_deref() == Some(account.id.as_str()) {
                    t("shell.settings.account.models_refreshing")
                } else {
                    t("shell.settings.account.models_refresh")
                },
                !busy && s.accounts.models_busy.is_none(),
                p,
            )
            .on_press(move |s: &mut State| {
                if let Some(live) = s.live.as_mut()
                    && live.account_models_refresh(&model_id)
                {
                    s.accounts.models_busy = Some(model_id.clone());
                    s.accounts.error = None;
                }
            })
        })
        .child(
            crate::slice_ui::button_enabled(
                &format!("account-remove-{}", account.id),
                if confirming {
                    t("shell.settings.account.confirm_remove")
                } else {
                    t("shell.settings.account.remove")
                },
                !busy,
                p,
            )
            .on_press(move |s: &mut State| {
                if s.accounts.confirm_remove.as_deref() != Some(remove_id.as_str()) {
                    s.accounts.confirm_remove = Some(remove_id.clone());
                    return;
                }
                s.accounts.confirm_remove = None;
                if let Some(live) = s.live.as_mut()
                    && live.account_remove(&id, version)
                {
                    s.accounts.busy = true;
                    s.accounts.error = None;
                }
            }),
        )
}

fn bot_summary(s: &State) -> String {
    if s.leader_config.busy {
        return t("shell.settings.bot.saving").to_owned();
    }
    if !s.leader_config.known {
        return UNKNOWN.to_owned();
    }
    s.leader_config
        .current
        .as_ref()
        .map(|leader| leader.bot.name.clone())
        .unwrap_or_else(|| t("shell.settings.bot.none").to_owned())
}

fn bot_text_row(
    s: &State,
    p: &Theme,
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    field: usize,
) -> El {
    let edit = match field {
        0 => &s.leader_config.name,
        1 => &s.leader_config.provider,
        _ => &s.leader_config.model,
    };
    let input = TextInput::new(edit)
        .placeholder(placeholder)
        .label(label)
        .width(None)
        .on_edit(move |s: &mut State| match field {
            0 => &mut s.leader_config.name,
            1 => &mut s.leader_config.provider,
            _ => &mut s.leader_config.model,
        })
        .build(&p.kit())
        .key(key);
    row()
        .key(format!("{key}-row"))
        .w_full()
        .px(space::MD)
        .py(space::SM)
        .child(input)
}

fn bot_account_row(s: &State, p: &Theme, account: Option<&emza_protocol::AccountSummary>) -> El {
    let selected_id = s.leader_config.account.clone();
    let id = account.map(|account| account.id.clone());
    let selected = id == selected_id;
    let key = id.clone().unwrap_or_else(|| "none".to_owned());
    let title = account.map_or_else(
        || t("shell.settings.bot.no_account").to_owned(),
        |account| format!("{} · {} · {}", account.label, account.provider, account.id),
    );
    row()
        .key(format!("settings-bot-account-{key}"))
        .w_full()
        .min_h(p.setting_row_height())
        .px(space::MD)
        .items_center()
        .gap(space::SM)
        .child(
            text(if selected { "●" } else { "○" })
                .font(p.fonts().ui)
                .color(if selected { p.accent } else { p.text_secondary }),
        )
        .child(
            text(title)
                .font(p.fonts().ui)
                .color(p.text)
                .truncate()
                .grow(1.0),
        )
        .on_press(move |s: &mut State| {
            s.leader_config.account = id.clone();
        })
}

fn bot_section(s: &State, p: &Theme) -> El {
    let mut rows = vec![
        setting_row(p, "settings-bot-summary", t("shell.settings.bot.current")).child(
            text(bot_summary(s))
                .key("value")
                .font(p.fonts().ui)
                .color(p.text_secondary)
                .truncate(),
        ),
    ];
    rows.push(bot_text_row(
        s,
        p,
        "settings-bot-name",
        t("shell.settings.bot.name"),
        t("shell.settings.bot.name.placeholder"),
        0,
    ));
    rows.extend(provider_package_rows(s, p, true));
    rows.push(bot_text_row(
        s,
        p,
        "settings-bot-provider",
        t("shell.settings.bot.provider"),
        t("shell.settings.bot.provider.placeholder"),
        1,
    ));
    rows.push(bot_text_row(
        s,
        p,
        "settings-bot-model",
        t("shell.settings.bot.model"),
        t("shell.settings.bot.model.placeholder"),
        2,
    ));
    rows.push(bot_account_row(s, p, None));
    for account in &s.accounts.items {
        rows.push(bot_account_row(s, p, Some(account)));
    }
    let enabled = !s.leader_config.busy
        && s.leader_config.known
        && !s.leader_config.name.text.trim().is_empty()
        && !s.leader_config.provider.text.trim().is_empty()
        && s.live.is_some();
    rows.push(
        row()
            .key("settings-bot-save-row")
            .w_full()
            .h(p.setting_row_height())
            .px(space::MD)
            .items_center()
            .justify_end()
            .child(
                crate::slice_ui::button_enabled(
                    "settings-bot-save",
                    t("shell.settings.bot.save"),
                    enabled,
                    p,
                )
                .on_press(|s: &mut State| {
                    let Some(project) = s.ws.project.clone() else {
                        s.leader_config.error = Some("error.bot.not_found");
                        return;
                    };
                    let name = s.leader_config.name.text.trim().to_owned();
                    let provider = s.leader_config.provider.text.trim().to_owned();
                    if name.is_empty() || provider.is_empty() {
                        s.leader_config.error = Some("error.bot.invalid");
                        return;
                    }
                    let model = s.leader_config.model.text.trim().to_owned();
                    let set = emza_client::LeaderSet {
                        name,
                        provider,
                        account_id: s.leader_config.account.clone(),
                        default_model: (!model.is_empty()).then_some(model),
                        avatar_key: s
                            .leader_config
                            .current
                            .as_ref()
                            .and_then(|leader| leader.bot.avatar_key.clone()),
                        expected_bot_version: s
                            .leader_config
                            .current
                            .as_ref()
                            .map(|leader| leader.bot.version),
                    };
                    if let Some(live) = s.live.as_mut()
                        && live.leader_save(&project, set)
                    {
                        s.leader_config.busy = true;
                        s.leader_config.error = None;
                    } else {
                        s.leader_config.error = Some("error.run.disconnected");
                    }
                }),
            ),
    );
    if let Some(error) = s.leader_config.error {
        rows.push(
            row()
                .key("settings-bot-error")
                .role("alert")
                .w_full()
                .px(space::MD)
                .py(space::SM)
                .child(
                    text(t(error))
                        .font(p.fonts().caption)
                        .color(p.danger)
                        .wrap(),
                ),
        );
    }
    section(
        p,
        "settings-bot-section",
        t("shell.settings.section.bot"),
        rows,
    )
}

fn provider_input_row(s: &State, p: &Theme) -> El {
    let input = TextInput::new(&s.accounts.provider)
        .placeholder(t("shell.settings.account.provider.placeholder"))
        .label(t("shell.settings.account.provider"))
        .width(None)
        .on_edit(|s: &mut State| &mut s.accounts.provider)
        .build(&p.kit())
        .key("settings-account-provider");
    row()
        .key("settings-account-provider-row")
        .w_full()
        .px(space::MD)
        .py(space::SM)
        .child(input)
}

fn label_input_row(s: &State, p: &Theme) -> El {
    let input = TextInput::new(&s.accounts.label)
        .placeholder(t("shell.settings.account.label.placeholder"))
        .label(t("shell.settings.account.label"))
        .width(None)
        .on_edit(|s: &mut State| &mut s.accounts.label)
        .build(&p.kit())
        .key("settings-account-label");
    row()
        .key("settings-account-label-row")
        .w_full()
        .px(space::MD)
        .py(space::SM)
        .child(input)
}

fn create_account_row(s: &State, p: &Theme) -> El {
    let enabled = !s.accounts.busy
        && !s.accounts.provider.text.trim().is_empty()
        && !s.accounts.label.text.trim().is_empty()
        && s.live.is_some();
    row()
        .key("settings-account-create-row")
        .w_full()
        .h(p.setting_row_height())
        .px(space::MD)
        .items_center()
        .justify_end()
        .child(
            crate::slice_ui::button_enabled(
                "settings-account-create",
                t("shell.settings.account.create"),
                enabled,
                p,
            )
            .on_press(|s: &mut State| {
                let provider = s.accounts.provider.text.trim().to_owned();
                let label = s.accounts.label.text.trim().to_owned();
                if provider.is_empty() || label.is_empty() {
                    s.accounts.error = Some("error.account.invalid");
                    return;
                }
                if let Some(live) = s.live.as_mut()
                    && live.account_create(&provider, &label)
                {
                    s.accounts.busy = true;
                    s.accounts.error = None;
                } else {
                    s.accounts.error = Some("error.run.disconnected");
                }
            }),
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
