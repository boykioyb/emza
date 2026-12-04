use rune::El;

use super::unknown::{Reported, UnknownValue};
use crate::Theme;
use crate::i18n::{t, t_args};
use crate::kit::{Button, ButtonVariant, ControlSize};

/// Message footer `0.9 s · 165 tokens (observed) · 2 steps` (click opens S5; the caller attaches it).
/// Lô 21 wrote it as the owner-approved mockup does (it was `0.9s · tokens: 165 (observed) · 2 steps`);
/// what the provider did not report is the literal `token: Unknown`, never a number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunFooter {
    /// Formatted duration ("0,9 s"); `None` while the run is still going.
    pub duration: Option<String>,
    pub tokens: Reported<String>,
    pub steps: Option<u32>,
}

impl RunFooter {
    /// The tokens as the footer says them: "165 tokens (observed)", "~165 tokens (estimated)", or
    /// "token: Unknown".
    pub fn tokens_text(&self) -> String {
        match &self.tokens {
            Reported::Observed(value) => {
                t_args("ds.run_footer.tokens_observed", &[("value", value)])
            }
            Reported::Estimated(value) => {
                t_args("ds.run_footer.tokens_estimated", &[("value", value)])
            }
            Reported::Unknown { .. } => t_args(
                "ds.run_footer.tokens_unknown",
                &[("unknown", UnknownValue::UNKNOWN_TEXT)],
            ),
        }
    }

    pub fn summary(&self) -> String {
        let dur = self.duration.clone().unwrap_or_else(|| "…".to_owned());
        let steps = self.steps.map_or_else(
            || t("ds.run_footer.steps_unknown").to_owned(),
            |n| t_args("ds.run_footer.steps", &[("count", &n.to_string())]),
        );
        format!("{dur} · {} · {steps}", self.tokens_text())
    }

    /// T26: the kit's muted ghost `Button` (T25 gap audit #22), named "Run details: …" for
    /// screen readers; the caller attaches the press that opens the inspector.
    pub fn view(&self, theme: &Theme) -> El {
        theme.focus_ring(
            Button::new(self.summary())
                .variant(ButtonVariant::GhostMuted)
                .control_size(ControlSize::Small)
                .build(&theme.kit())
                .label(t_args(
                    "ds.run_footer.details",
                    &[("summary", &self.summary())],
                ))
                .press_on_return(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_usage_prints_unknown_not_zero() {
        let f = RunFooter {
            duration: Some("12,4 s".into()),
            tokens: Reported::unknown("provider không báo"),
            steps: Some(3),
        };
        assert_eq!(f.summary(), "12,4 s · tokens: Unknown · 3 steps");
        let measured = RunFooter {
            tokens: Reported::Observed("165".into()),
            ..f.clone()
        };
        assert_eq!(
            measured.summary(),
            "12,4 s · 165 tokens (observed) · 3 steps"
        );
        let estimated = RunFooter {
            tokens: Reported::Estimated("165".into()),
            ..f
        };
        assert_eq!(
            estimated.summary(),
            "12,4 s · ~165 tokens (estimated) · 3 steps"
        );
    }
}
