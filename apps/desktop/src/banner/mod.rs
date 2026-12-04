use emza_design_system::Theme;
use emza_design_system::components::{BannerKind, ConnectionBanner};
use emza_design_system::kit::{Button, ButtonVariant, ControlSize};
use rune::{El, Tx};

use crate::i18n::t;
use crate::shell::state::{Command, Connection, Phase, State};

#[derive(Debug, Default)]
pub struct Notice {
    pub restored_at: Option<f64>,
    pub details_open: bool,
    #[cfg(debug_assertions)]
    pub retry_at: Option<f64>,
}

pub fn view(s: &State, theme: &Theme) -> Option<El> {
    let kind = match (s.phase, s.connection) {
        (Phase::RuntimeDown, _) => BannerKind::RuntimeDown,
        (_, Some(Connection::Reconnecting)) => BannerKind::Reconnecting { attempt: 1 },
        (_, Some(Connection::Disconnected)) => BannerKind::Disconnected,
        (_, Some(Connection::Connected)) if s.notice.restored_at.is_some() => BannerKind::Restored,
        _ => return None,
    };
    // "Chi tiết" is a second, ghost button on the same line as the main action (T30: it was
    // appended to the bar after the card, outside the line).
    let mut more = Vec::new();
    if s.connection == Some(Connection::Disconnected) {
        let details = t("banner.details");
        more.push(
            theme.focus_ring(
                Button::new(details)
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Large)
                    .build(&theme.kit())
                    .label(details)
                    .key("connection-details")
                    .press_on_return()
                    .on_press(|s: &mut State| s.notice.details_open = !s.notice.details_open),
            ),
        );
    }
    let bar = match kind {
        BannerKind::RuntimeDown => ConnectionBanner { kind }
            .view_with_actions(
                theme,
                "restart-runtime",
                |s: &mut State, _| s.outbox.push(Command::RestartRuntime),
                more,
            )
            .key("banner-runtime-down"),
        BannerKind::Disconnected | BannerKind::Reconnecting { .. } => {
            ConnectionBanner { kind }.view_with_actions(theme, "banner-action", retry, more)
        }
        _ => ConnectionBanner { kind }.view(theme),
    };
    Some(bar)
}

pub fn details(s: &State, theme: &Theme) -> Option<El> {
    (s.notice.details_open && s.connection == Some(Connection::Disconnected)).then(|| {
        crate::slice_ui::muted(t("banner.details.text"), theme)
            .wrap_anywhere()
            .w_full()
            .padding(emza_design_system::space::SM)
    })
}

fn retry(s: &mut State, _: &mut Tx) {
    s.notice.details_open = false;
    s.outbox
        .retain(|command| *command != Command::RetryConnection);
    s.outbox.push(Command::RetryConnection);
}

#[cfg(debug_assertions)]
pub fn simulate(s: &mut State, elapsed: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    if let Some(index) = s.outbox.iter().position(|c| *c == Command::RetryConnection) {
        s.outbox.remove(index);
        s.connection = Some(Connection::Reconnecting);
        s.notice.retry_at = Some(elapsed + 1.0);
        changed = true;
    }
    if let Some(at) = s.notice.retry_at {
        if elapsed >= at {
            s.notice.retry_at = None;
            s.connection = Some(Connection::Connected);
            s.notice.restored_at = Some(elapsed);
            changed = true;
        } else {
            tx.wake_after(std::time::Duration::from_secs_f64(at - elapsed));
        }
    }
    if let Some(at) = s.notice.restored_at {
        let remaining = at + 3.0 - elapsed;
        if remaining <= 0.0 {
            s.notice.restored_at = None;
            changed = true;
        } else {
            tx.wake_after(std::time::Duration::from_secs_f64(remaining));
        }
    }
    changed
}
