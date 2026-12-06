//! M3-T24 first-run onboarding. The flow is driven only by daemon data: provider packages,
//! account echoes, account checks and model snapshots. A missing fact is shown as `Unknown`;
//! nothing invents provider metadata, a profile path from the wire, entitlement, or sign-in state.

use emza_design_system::kit::TextInput;
use emza_design_system::{Theme, radius, size, space};
use emza_protocol::{AccountStatus, PackageState};
use rune::{El, ScrollSpec, col, row, text};
use std::path::{Path, PathBuf};

use super::settings::UNKNOWN;
use super::state::State;
use crate::i18n::t;

fn data_root() -> Option<PathBuf> {
    if let Some(db) = std::env::var_os("EMZA_DB") {
        return PathBuf::from(db).parent().map(Path::to_path_buf);
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".emza"))
}

fn shell_quote(path: &Path) -> String {
    let text = path.to_string_lossy();
    let simple = text
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.'));
    if simple {
        text.into_owned()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

/// The one manual sign-in command, assembled locally from package metadata and the account id.
/// No path crosses the daemon wire; desktop and daemon are one local user in M3, so the desktop
/// knows the same database root convention (`EMZA_DB`, else `$HOME/.emza`).
pub(crate) fn login_command(s: &State) -> Option<String> {
    let account = s.onboarding.account.as_ref()?;
    let package = s
        .accounts
        .packages
        .iter()
        .find(|package| package.provider_name.as_deref() == Some(account.provider.as_str()))?;
    let env = package.login_env.as_deref()?;
    let command = package.login_command.as_deref()?;
    let profile = data_root()?
        .join("accounts")
        .join(&account.id)
        .join("config");
    Some(format!("{env}={} {command}", shell_quote(&profile)))
}

fn package_needs_account(s: &State) -> bool {
    let provider = s.onboarding.provider.text.trim();
    s.accounts
        .packages
        .iter()
        .find(|package| package.provider_name.as_deref() == Some(provider))
        .and_then(|package| package.needs_account)
        .unwrap_or(true)
}

fn finish_ready(s: &State) -> bool {
    if s.onboarding.busy || s.onboarding.leader_name.text.trim().is_empty() {
        return false;
    }
    if !package_needs_account(s) {
        return true;
    }
    s.onboarding
        .account
        .as_ref()
        .is_some_and(|account| account.status == AccountStatus::Ready)
        && !s.onboarding.model.text.trim().is_empty()
}

fn input(
    s: &State,
    p: &Theme,
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    field: usize,
) -> El {
    let edit = match field {
        0 => &s.onboarding.provider,
        1 => &s.onboarding.account_label,
        2 => &s.onboarding.model,
        _ => &s.onboarding.leader_name,
    };
    TextInput::new(edit)
        .placeholder(placeholder)
        .label(label)
        .width(None)
        .on_edit(move |s: &mut State| match field {
            0 => &mut s.onboarding.provider,
            1 => &mut s.onboarding.account_label,
            2 => &mut s.onboarding.model,
            _ => &mut s.onboarding.leader_name,
        })
        .build(&p.kit())
        .key(key)
}

fn input_row(
    s: &State,
    p: &Theme,
    key: &'static str,
    label: &'static str,
    placeholder: &'static str,
    field: usize,
) -> El {
    row()
        .key(format!("{key}-row"))
        .w_full()
        .child(input(s, p, key, label, placeholder, field))
}

fn provider_rows(s: &State, p: &Theme) -> Vec<El> {
    let mut rows = Vec::new();
    for package in s
        .accounts
        .packages
        .iter()
        .filter(|package| package.state == PackageState::Enabled)
    {
        let Some(provider) = package.provider_name.clone() else {
            continue;
        };
        let selected = s.onboarding.provider.text.trim() == provider;
        let need = match package.needs_account {
            Some(true) => t("shell.settings.provider.account_required"),
            Some(false) => t("shell.settings.provider.account_optional"),
            None => UNKNOWN,
        };
        rows.push(
            row()
                .key(format!("onboarding-provider-{provider}"))
                .w_full()
                .min_h(36.0)
                .px(space::MD)
                .items_center()
                .gap(space::SM)
                .radius(radius::MD)
                .child(
                    text(if selected { "●" } else { "○" })
                        .font(p.fonts().ui)
                        .color(if selected { p.accent } else { p.text_secondary }),
                )
                .child(
                    text(format!("{provider} · {} · {need}", package.id))
                        .font(p.fonts().ui)
                        .color(p.text)
                        .truncate()
                        .grow(1.0),
                )
                .on_press(move |s: &mut State| {
                    s.onboarding.provider.replace_text(provider.clone());
                }),
        );
    }
    rows
}

fn model_rows(s: &State, p: &Theme) -> Vec<El> {
    s.onboarding
        .models
        .iter()
        .map(|model| {
            let id = model.model_id.clone();
            let selected = s.onboarding.model.text.trim() == id;
            row()
                .key(format!("onboarding-model-{id}"))
                .w_full()
                .min_h(32.0)
                .px(space::MD)
                .items_center()
                .gap(space::SM)
                .child(
                    text(if selected { "●" } else { "○" })
                        .font(p.fonts().ui)
                        .color(if selected { p.accent } else { p.text_secondary }),
                )
                .child(
                    text(format!(
                        "{} · {} · {}",
                        model.model_id, model.entitlement, model.source
                    ))
                    .font(p.fonts().ui)
                    .color(p.text)
                    .truncate()
                    .grow(1.0),
                )
                .on_press(move |s: &mut State| {
                    s.onboarding.model.replace_text(id.clone());
                })
        })
        .collect()
}

fn account_area(s: &State, p: &Theme) -> El {
    let mut area = col().key("onboarding-account-area").w_full().gap(space::SM);
    let Some(account) = s.onboarding.account.as_ref() else {
        return area.child(
            crate::slice_ui::button_enabled(
                "onboarding-account-create",
                t("shell.onboarding.create_account"),
                !s.onboarding.busy
                    && !s.onboarding.provider.text.trim().is_empty()
                    && !s.onboarding.account_label.text.trim().is_empty(),
                p,
            )
            .on_press(|s: &mut State| {
                let provider = s.onboarding.provider.text.trim().to_owned();
                let label = s.onboarding.account_label.text.trim().to_owned();
                if let Some(live) = s.live.as_mut()
                    && live.account_create(&provider, &label)
                {
                    s.onboarding.busy = true;
                    s.onboarding.error = None;
                } else {
                    s.onboarding.error = Some("error.run.disconnected");
                }
            }),
        );
    };
    let status = match account.status {
        AccountStatus::Ready => t("shell.settings.account.status.ready"),
        AccountStatus::AuthRequired => t("shell.settings.account.status.auth_required"),
        AccountStatus::Error => t("shell.settings.account.status.error"),
        AccountStatus::Unknown => UNKNOWN,
    };
    area = area.child(
        text(format!(
            "{} · {} · {}",
            account.label, account.provider, status
        ))
        .key("onboarding-account-status")
        .font(p.fonts().ui)
        .color(p.text),
    );
    if let Some(command) = login_command(s) {
        area = area
            .child(
                text(t("shell.onboarding.login_intro"))
                    .font(p.fonts().caption)
                    .color(p.text_secondary)
                    .wrap(),
            )
            .child(
                text(command)
                    .key("onboarding-login-command")
                    .font(p.fonts().mono)
                    .color(p.text)
                    .wrap(),
            );
    } else {
        area = area.child(
            text(t("shell.onboarding.login_unknown"))
                .font(p.fonts().caption)
                .color(p.text_secondary),
        );
    }
    let id = account.id.clone();
    area.child(
        crate::slice_ui::button_enabled(
            "onboarding-account-check",
            t("shell.onboarding.check_again"),
            !s.onboarding.busy,
            p,
        )
        .on_press(move |s: &mut State| {
            if let Some(live) = s.live.as_mut()
                && live.account_check(&id)
            {
                s.onboarding.busy = true;
                s.onboarding.error = None;
            } else {
                s.onboarding.error = Some("error.run.disconnected");
            }
        }),
    )
}

/// The first-run screen replacing the old bare empty state in live mode.
pub(crate) fn screen(s: &State, p: &Theme) -> El {
    let mut card = col()
        .key("onboarding-card")
        .w_full()
        .max_w(size::SETTINGS_COLUMN)
        .gap(space::MD)
        .child(
            text(t("shell.onboarding.title"))
                .key("onboarding-title")
                .font(p.fonts().title)
                .color(p.text),
        )
        .child(
            text(t("shell.onboarding.subtitle"))
                .font(p.fonts().ui)
                .color(p.text_secondary)
                .wrap(),
        )
        .child(input_row(
            s,
            p,
            "onboarding-provider-input",
            t("shell.onboarding.provider"),
            t("shell.settings.account.provider.placeholder"),
            0,
        ));
    for row in provider_rows(s, p) {
        card = card.child(row);
    }
    card = card
        .child(input_row(
            s,
            p,
            "onboarding-account-label",
            t("shell.onboarding.account_label"),
            t("shell.settings.account.label.placeholder"),
            1,
        ))
        .child(account_area(s, p))
        .child(input_row(
            s,
            p,
            "onboarding-model-input",
            t("shell.onboarding.model"),
            t("shell.settings.bot.model.placeholder"),
            2,
        ));
    for row in model_rows(s, p) {
        card = card.child(row);
    }
    card = card
        .child(
            text(t("shell.onboarding.model_hint"))
                .font(p.fonts().caption)
                .color(p.text_secondary)
                .wrap(),
        )
        .child(input_row(
            s,
            p,
            "onboarding-leader-name",
            t("shell.onboarding.leader_name"),
            t("shell.settings.bot.name.placeholder"),
            3,
        ));
    if let Some(error) = s.onboarding.error {
        card = card.child(
            text(t(error))
                .key("onboarding-error")
                .role("alert")
                .font(p.fonts().caption)
                .color(p.danger)
                .wrap(),
        );
    }
    card = card.child(
        crate::slice_ui::button_enabled(
            "onboarding-finish",
            if s.onboarding.busy {
                t("shell.onboarding.working")
            } else {
                t("shell.onboarding.finish")
            },
            finish_ready(s) && s.live.is_some(),
            p,
        )
        .on_press(|s: &mut State| {
            s.onboarding.project_title = t("shell.onboarding.project_default").to_owned();
            s.onboarding.group_title = (s.ws.today)();
            s.onboarding.thread_title = t("shell.onboarding.thread_default").to_owned();
            let title = s.onboarding.project_title.clone();
            if let Some(live) = s.live.as_mut()
                && live.onboarding_create_project(&title)
            {
                s.onboarding.busy = true;
                s.onboarding.error = None;
            } else {
                s.onboarding.error = Some("error.run.disconnected");
            }
        }),
    );
    col()
        .key("onboarding")
        .role("main")
        .label(t("shell.onboarding.title"))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .items_center()
        .px(space::XL)
        .py(space::XL)
        .child(card)
}
