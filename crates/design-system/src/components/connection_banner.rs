use rune::{El, Icon as RuneIcon, LiveRegion, Tx, row, text};

use crate::components::Icon;
use crate::i18n::{t, t_args};
use crate::kit::{Button, ButtonVariant, Card, ControlSize};
use crate::{Theme, icons, space};

/// S6 banner kinds. `quota-unknown` intentionally has no banner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BannerKind {
    Reconnecting { attempt: u32 },
    Disconnected,
    RuntimeDown,
    Restored,
    ProviderError { provider: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionBanner {
    pub kind: BannerKind,
}

impl ConnectionBanner {
    pub fn message(&self) -> String {
        match &self.kind {
            // No attempt number: the live region reads the banner when its text changes, and the
            // connection is retried without end (spec §7); a counter would announce every retry.
            BannerKind::Reconnecting { .. } => t("ds.banner.reconnecting").to_owned(),
            BannerKind::Disconnected => t("ds.banner.disconnected").to_owned(),
            BannerKind::RuntimeDown => t("ds.banner.runtime_down").to_owned(),
            BannerKind::Restored => t("ds.banner.restored").to_owned(),
            BannerKind::ProviderError { provider } => {
                t_args("ds.banner.provider_error", &[("provider", provider)])
            }
        }
    }

    /// Action label for the single main button, if any.
    pub fn action(&self) -> Option<&'static str> {
        match self.kind {
            BannerKind::Reconnecting { .. } => Some(t("ds.banner.action.retry_now")),
            BannerKind::Disconnected => Some(t("ds.banner.action.retry")),
            BannerKind::RuntimeDown => Some(t("ds.banner.action.start")),
            BannerKind::Restored => None,
            BannerKind::ProviderError { .. } => Some(t("ds.banner.action.open_settings")),
        }
    }

    /// The glyph before the message: a loader while reconnecting, a check once restored, an alert
    /// otherwise (T30: Lucide icons, they were the text marks ◐ ✓ ⚠).
    pub fn icon(&self) -> &'static RuneIcon {
        match self.kind {
            BannerKind::Reconnecting { .. } => &icons::LOADER_CIRCLE,
            BannerKind::Restored => &icons::CIRCLE_CHECK,
            _ => &icons::TRIANGLE_ALERT,
        }
    }

    /// The banner (T30): a kit `Card` whose accent rule carries the state colour, with the icon, the
    /// message and the kit `Button` of the action on one line (`GAP-04`: the kit has no banner that
    /// sticks to the panel's top, so the placement stays ours). `role=status`, a polite live region
    /// and the text always present next to the colour (S6-3).
    pub fn view(&self, theme: &Theme) -> El {
        self.render(theme, |action| action, Vec::new())
    }

    /// Renders the banner with its primary action bound to the caller's state.
    pub fn view_with_action<S: 'static>(
        &self,
        theme: &Theme,
        key: &str,
        handler: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        self.view_with_actions(theme, key, handler, Vec::new())
    }

    /// [`Self::view_with_action`] with more buttons after the main one on the same line (the
    /// "Details" of a lost connection).
    pub fn view_with_actions<S: 'static>(
        &self,
        theme: &Theme,
        key: &str,
        handler: impl Fn(&mut S, &mut Tx) + 'static,
        more: Vec<El>,
    ) -> El {
        self.render(theme, |action| action.key(key).on_press_tx(handler), more)
    }

    fn render(&self, theme: &Theme, bind: impl FnOnce(El) -> El, more: Vec<El>) -> El {
        let tint = match self.kind {
            BannerKind::Reconnecting { .. } => theme.warning,
            BannerKind::Restored => theme.success,
            _ => theme.danger,
        };
        let mut line = row()
            .w_full()
            .gap(space::SM)
            .items_center()
            .child(Icon::new(self.icon()).color(tint).view(theme))
            .child(
                text(self.message())
                    .font(theme.fonts().ui)
                    .color(theme.text)
                    .grow(1.0)
                    .min_w(0.0)
                    // A long name (a provider id) breaks anywhere rather than pushing the buttons
                    // out; the banner's own label reads the sentence, so the text is not read twice.
                    .wrap_anywhere()
                    .a11y_hidden(),
            );
        if let Some(label) = self.action() {
            line = line.child(bind(
                theme.focus_ring(
                    Button::new(label)
                        .variant(ButtonVariant::Neutral)
                        .control_size(ControlSize::Large)
                        .build(&theme.kit())
                        .label(label)
                        .key("banner-action")
                        .press_on_return(),
                ),
            ));
        }
        line = line.children(more);
        Card::new()
            .accent(tint)
            .child(line)
            .build(&theme.kit())
            .key("banner")
            .role("status")
            .label(self.message())
            .live_region(LiveRegion::Polite)
            .w_full()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconnecting_says_it_is_retrying_and_offers_retry_now() {
        let b = ConnectionBanner {
            kind: BannerKind::Reconnecting { attempt: 3 },
        };
        assert_eq!(b.message(), "Lost the runtime connection. Retrying…");
        assert_eq!(b.action(), Some("Retry now"));
    }

    /// T30: many consecutive retries are one announcement: the banner's text (its live region) is the
    /// same for every attempt, so the screen reader is not told again each time.
    #[test]
    fn consecutive_retries_do_not_change_the_text() {
        let first = ConnectionBanner {
            kind: BannerKind::Reconnecting { attempt: 1 },
        }
        .message();
        for attempt in 2..50 {
            let b = ConnectionBanner {
                kind: BannerKind::Reconnecting { attempt },
            };
            assert_eq!(b.message(), first, "attempt {attempt}");
        }
    }

    #[test]
    fn restored_has_no_action() {
        let b = ConnectionBanner {
            kind: BannerKind::Restored,
        };
        assert_eq!(b.action(), None);
    }
}
