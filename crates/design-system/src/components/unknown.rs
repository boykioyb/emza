use rune::{El, row, text};

use crate::Theme;
use crate::i18n::{t, t_args};

/// A number the provider may or may not report (`slice-1-screens.md` §8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reported<T> {
    /// Reported by the provider/runtime.
    Observed(T),
    /// Client estimate; always shown with `~` and a label.
    Estimated(T),
    /// Not reported. `reason` feeds the tooltip.
    Unknown { reason: String },
}

impl<T> Reported<T> {
    pub fn unknown(reason: impl Into<String>) -> Self {
        Self::Unknown {
            reason: reason.into(),
        }
    }
}

/// The one place that renders [`Reported`]. Unknown is the literal word `Unknown`, never 0,
/// "—" or a percentage (§8 rules 1-2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownValue {
    pub value: Reported<String>,
}

impl UnknownValue {
    pub const UNKNOWN_TEXT: &'static str = "Unknown";

    /// The same said in words where the line is a sentence (the composer's context), in the current
    /// language ("unknown" in Vietnamese).
    pub fn unknown_words() -> &'static str {
        t("ds.unknown.words")
    }

    pub fn new(value: Reported<String>) -> Self {
        Self { value }
    }

    /// Plain text used for the visible label and the accessible name.
    pub fn display(&self) -> String {
        match &self.value {
            Reported::Observed(v) => t_args("ds.unknown.observed", &[("value", v)]),
            Reported::Estimated(v) => t_args("ds.unknown.estimated", &[("value", v)]),
            Reported::Unknown { .. } => Self::UNKNOWN_TEXT.to_owned(),
        }
    }

    pub fn view(&self, theme: &Theme) -> El {
        let shown = self.display();
        match &self.value {
            Reported::Unknown { reason } => row()
                .key("unknown-value")
                .role("text")
                .label(shown.clone())
                .gap(4.0)
                .child(
                    text(shown)
                        .font(theme.fonts().ui)
                        .color(theme.text_secondary),
                )
                .child(
                    text("ⓘ")
                        .font(theme.fonts().caption)
                        .color(theme.text_secondary),
                )
                .help(reason.clone()),
            _ => row()
                .key("known-value")
                .role("text")
                .label(shown.clone())
                .child(text(shown).font(theme.fonts().ui).color(theme.text)),
        }
    }

    /// The value in Vietnamese for the dim composer line (Lô 15): "unknown" for a value the provider
    /// did not report (the reason is the tooltip), else [`UnknownValue::display`].
    pub fn display_vi(&self) -> String {
        match &self.value {
            Reported::Unknown { .. } => Self::unknown_words().to_owned(),
            _ => self.display(),
        }
    }

    /// One dim line "`name`: value" for a toolbar (composer "Context: unknown"): caption size in
    /// the secondary colour, no chip fill. Unknown reads "unknown", in words, never a number or a
    /// dash; the reason is the tooltip. The accessible name is the same line.
    pub fn caption_chip(&self, theme: &Theme, name: &str) -> El {
        let shown = format!("{name}: {}", self.display_vi());
        let mut line = text(shown.clone())
            .key("value-chip")
            .role("text")
            .label(shown)
            .font(theme.fonts().caption)
            .color(theme.text_secondary);
        if let Reported::Unknown { reason } = &self.value {
            line = line.help(reason.clone());
        }
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_displays_word_not_zero() {
        let u = UnknownValue::new(Reported::unknown("provider không báo"));
        assert_eq!(u.display(), "Unknown");
        assert!(!u.display().contains('0'));
    }

    #[test]
    fn estimated_has_tilde_and_label() {
        let u = UnknownValue::new(Reported::Estimated("1.2k".into()));
        assert_eq!(u.display(), "~1.2k (estimated)");
    }

    #[test]
    fn the_vietnamese_line_says_chua_ro_never_a_number() {
        let u = UnknownValue::new(Reported::unknown("provider không báo"));
        assert_eq!(u.display_vi(), "unknown");
        let known = UnknownValue::new(Reported::Observed("42.1k tokens".into()));
        assert_eq!(known.display_vi(), "42.1k tokens (observed)");
    }

    #[test]
    fn observed_has_source_label() {
        let u = UnknownValue::new(Reported::Observed("42".into()));
        assert_eq!(u.display(), "42 (observed)");
    }
}
