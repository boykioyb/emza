//! Localization of the app (M3-T21 and M3-T22, [ADR-0033](../../../../docs/adr/ADR-0033-localization.md),
//! proposed: the owner's defaults of `docs/delivery/runs/M3/plan.md` 10.2 apply until they answer).
//!
//! - **Keys** are `<area>.<screen>.<what>` (`shell.settings.title`); every catalog holds a key once.
//!   The app's catalogs are here, one file per area under `en/` (and `vi/`); the components' (`ds.*`) are in
//!   `emza-design-system`, which holds the lookup core too (it cannot depend on this crate, and its
//!   components carry words of their own): [`Locale`], the current language, [`Translator`] and `{name}`
//!   holes are re-used from there.
//! - **Catalogs:** English is the source and the fallback (`en`), Vietnamese (`vi`) and Japanese (`ja`)
//!   translations. [`t`] answers in the current language, then in English, and only then with the key
//!   itself: a key nobody wrote is visible on screen and never a panic.
//! - **Locale** is a setting ([`LocalePref`], saved in the device prefs as `locale=`; the daemon will hold
//!   it as `emza.core.locale` once R2-22 is merged, and "Auto" is then that key unset). The default
//!   follows the system when it is Vietnamese or Japanese and is English otherwise.
//! - **Current language** is one value on the UI thread, set once per frame by the shell's view from the
//!   preference and the system languages ([`set_current`]), so [`t`] is a plain function every view can
//!   call. A change is a state change like any other: the next frame draws every converted string in the
//!   new language, with no restart. Views that cache their elements (`memo`) must put the language in the
//!   memo's version.
//! - **No new dependency:** the system language is Rune's `Cx::locale`.
//!
//! Technical names (provider, model, ids, `Runtime`) are not translated.

use emza_design_system::i18n::{Catalogs, fill, lookup_components};
pub use emza_design_system::i18n::{Locale, Translator, current, set_current};

mod en;
mod ja;
mod vi;

static APP: Translator = Translator::new(Catalogs {
    vi: vi::CATALOG,
    ja: ja::CATALOG,
    en: en::CATALOG,
});

/// What Settings stores: a language, or "follow the system".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LocalePref {
    #[default]
    System,
    Vi,
    Ja,
    En,
}

impl LocalePref {
    /// The picker's choices in order.
    pub const ALL: [Self; 4] = [Self::System, Self::Vi, Self::Ja, Self::En];

    /// The value kept in the prefs file (`locale=system|vi|ja|en`).
    pub fn encode(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Vi => "vi",
            Self::Ja => "ja",
            Self::En => "en",
        }
    }

    /// `None` for a value that is not one of the four: the caller keeps its default.
    pub fn decode(value: &str) -> Option<Self> {
        match value {
            "system" => Some(Self::System),
            "vi" => Some(Self::Vi),
            "ja" => Some(Self::Ja),
            "en" => Some(Self::En),
            _ => None,
        }
    }

    /// The language to draw in. A chosen language is that language. "System" follows the system when
    /// its primary language is Vietnamese or Japanese and is English otherwise (also for no system
    /// language at all).
    pub fn resolve(self, system: Option<&str>) -> Locale {
        match self {
            Self::Vi => Locale::Vi,
            Self::Ja => Locale::Ja,
            Self::En => Locale::En,
            Self::System => match system.and_then(Locale::from_tag) {
                Some(Locale::Vi) => Locale::Vi,
                Some(Locale::Ja) => Locale::Ja,
                _ => Locale::En,
            },
        }
    }
}

/// The string of `key` in the current language: the app's catalogs, then the components', then the
/// key itself. In each, the chosen language, then English.
pub fn t(key: &'static str) -> &'static str {
    APP.lookup(current(), key)
        .or_else(|| lookup_components(key))
        .unwrap_or(key)
}

/// [`t`] with the `{name}` holes of the text filled from `args` (the words of a language may put them
/// in any order), in the singular when `count` is 1 and the language has a `<key>.one`.
pub fn t_args(key: &'static str, args: &[(&str, &str)]) -> String {
    let text = APP.singular(current(), key, args).unwrap_or_else(|| t(key));
    fill(text, args)
}

/// The system language the shell hands to [`LocalePref::resolve`]. Tests run without a system language
/// so that a test machine set to Japanese does not change what the existing tests read.
#[cfg(not(test))]
pub fn system_language<S: 'static>(cx: &rune::Cx<S>) -> Option<String> {
    cx.locale().map(str::to_owned)
}

#[cfg(test)]
pub fn system_language<S: 'static>(_cx: &rune::Cx<S>) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_catalogs_cover_every_required_english_key() {
        assert_eq!(APP.catalog_gaps(), Vec::new());
    }

    #[test]
    fn japanese_uses_the_same_reply_count_template_for_one_and_many() {
        set_current(Locale::Ja);
        assert_eq!(
            t_args("workspace.card.reply_count", &[("count", "1")]),
            "返信1件"
        );
        assert_eq!(
            t_args("workspace.card.reply_count", &[("count", "2")]),
            "返信2件"
        );
    }

    #[test]
    fn auto_is_english_unless_the_system_is_vietnamese_or_japanese() {
        assert_eq!(LocalePref::System.resolve(None), Locale::En);
        assert_eq!(LocalePref::System.resolve(Some("fr-FR")), Locale::En);
        assert_eq!(LocalePref::System.resolve(Some("vi-VN")), Locale::Vi);
        assert_eq!(LocalePref::System.resolve(Some("ja-JP")), Locale::Ja);
        assert_eq!(LocalePref::Vi.resolve(Some("en-US")), Locale::Vi);
    }
}
