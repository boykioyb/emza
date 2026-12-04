//! The lookup core of the interface's languages (M3-T21 and M3-T22, [ADR-0033](../../../../docs/adr/ADR-0033-localization.md)).
//!
//! It lives here, not in the app, because the components carry words of their own (accessible names,
//! banners, the run footer) and this crate cannot depend on the app. The app keeps its own catalogs and
//! the choice of language ([`Locale`] is chosen there and handed to [`set_current`] once a frame); a
//! key of the components (`ds.*`) is found here, a key of the app is found in the app's [`Translator`].
//!
//! - **Keys** are `<area>.<screen>.<what>`; a key is in a catalog once.
//! - **A [`Translator`]** answers in the chosen language, then in English (the source: the one
//!   language every key has), and only then is the key itself shown: a key nobody wrote is
//!   visible on screen and never a panic.
//! - **[`t_args`]** puts values into a template written with `{name}` holes, so a language may put them
//!   in any order (`"Remove {name}"`); a hole with no value is left as it is.
//!
//! Technical names (provider, model, ids, `Runtime`) are not translated.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;

mod en;
mod ja;
mod vi;

/// A language of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Locale {
    Vi,
    Ja,
    En,
}

impl Locale {
    /// The language's own name, as the picker shows it (never translated).
    pub fn native_name(self) -> &'static str {
        match self {
            Self::Vi => "Tiếng Việt",
            Self::Ja => "日本語",
            Self::En => "English",
        }
    }

    /// The language of a BCP 47 tag (`ja-JP`, `vi`, `en_US`): the primary subtag, `None` for any other.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_']).next()?.trim().to_ascii_lowercase();
        match primary.as_str() {
            "vi" => Some(Self::Vi),
            "ja" => Some(Self::Ja),
            "en" => Some(Self::En),
            _ => None,
        }
    }

    fn slot(self) -> usize {
        match self {
            Self::Vi => 0,
            Self::Ja => 1,
            Self::En => 2,
        }
    }
}

thread_local! {
    static CURRENT: Cell<Locale> = const { Cell::new(Locale::En) };
}

/// The language [`t`] answers in on this thread (English until the shell says otherwise).
pub fn current() -> Locale {
    CURRENT.with(Cell::get)
}

/// Set once per frame by the shell's view.
pub fn set_current(locale: Locale) {
    CURRENT.with(|current| current.set(locale));
}

/// The strings of one area of a catalog: `(key, text)`.
pub type Entries = &'static [(&'static str, &'static str)];

/// A set of catalogs, one list of entries per area and per language.
#[derive(Debug, Clone, Copy)]
pub struct Catalogs {
    pub vi: &'static [Entries],
    pub ja: &'static [Entries],
    pub en: &'static [Entries],
}

type Table = HashMap<&'static str, &'static str>;

/// The lookup over a set of [`Catalogs`]: each language's maps are built on first use. Make one in a
/// `static` with [`Translator::new`].
#[derive(Debug)]
pub struct Translator {
    catalogs: Catalogs,
    tables: [OnceLock<Table>; 3],
}

impl Translator {
    pub const fn new(catalogs: Catalogs) -> Self {
        Self {
            catalogs,
            tables: [OnceLock::new(), OnceLock::new(), OnceLock::new()],
        }
    }

    /// The text of `key` in `locale`, else in English; `None` when no catalog has it.
    pub fn lookup(&self, locale: Locale, key: &str) -> Option<&'static str> {
        [locale, Locale::En]
            .into_iter()
            .find_map(|l| self.table(l).get(key).copied())
    }

    /// The singular text of `key` (`<key>.one`) when `args` has a `count` of 1 and `locale` itself has
    /// that key: English says "1 reply", not "1 replies". No fallback, so a language without plural forms
    /// keeps its one form.
    pub fn singular(
        &self,
        locale: Locale,
        key: &str,
        args: &[(&str, &str)],
    ) -> Option<&'static str> {
        if !args
            .iter()
            .any(|&(name, value)| name == "count" && value == "1")
        {
            return None;
        }
        self.table(locale)
            .get(format!("{key}.one").as_str())
            .copied()
    }

    /// Missing and extra keys in each translation, relative to English. A missing English `.one`
    /// variant is allowed because Vietnamese and Japanese use a single form.
    pub fn catalog_gaps(&self) -> Vec<(Locale, &'static str)> {
        let en = self.table(Locale::En);
        let mut gaps = Vec::new();
        for locale in [Locale::Vi, Locale::Ja] {
            let translation = self.table(locale);
            gaps.extend(
                translation
                    .keys()
                    .filter(|k| !en.contains_key(*k))
                    .map(|k| (locale, *k)),
            );
            gaps.extend(
                en.keys()
                    .filter(|k| !k.ends_with(".one") && !translation.contains_key(*k))
                    .map(|k| (locale, *k)),
            );
        }
        gaps.sort();
        gaps
    }

    /// A key written twice in one language is a mistake of whoever wrote it: debug builds say which,
    /// release builds keep the first.
    fn table(&self, locale: Locale) -> &Table {
        self.tables[locale.slot()].get_or_init(|| {
            let areas = match locale {
                Locale::Vi => self.catalogs.vi,
                Locale::Ja => self.catalogs.ja,
                Locale::En => self.catalogs.en,
            };
            let mut map = Table::new();
            for &(key, text) in areas.iter().flat_map(|area| area.iter()) {
                let first = map.entry(key).or_insert(text);
                debug_assert!(
                    *first == text,
                    "the key {key:?} is in the {locale:?} catalog twice"
                );
            }
            map
        })
    }
}

/// `template` with each `{name}` replaced by its value in `args`; a hole with no value stays.
pub fn fill(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open..];
        match tail.find('}') {
            Some(close) => {
                let name = &tail[1..close];
                match args.iter().find(|(n, _)| *n == name) {
                    Some((_, value)) => out.push_str(value),
                    None => out.push_str(&tail[..=close]),
                }
                rest = &tail[close + 1..];
            }
            None => {
                out.push_str(tail);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

static COMPONENTS: Translator = Translator::new(Catalogs {
    vi: &[vi::COMPONENTS],
    ja: &[ja::COMPONENTS],
    en: &[en::COMPONENTS],
});

/// The string of a key of the components (`ds.*`) in the current language, else the key itself.
pub fn t(key: &'static str) -> &'static str {
    COMPONENTS.lookup(current(), key).unwrap_or(key)
}

/// [`t`] with `{name}` holes filled, in the singular when `count` is 1 ([`Translator::singular`]).
pub fn t_args(key: &'static str, args: &[(&str, &str)]) -> String {
    let text = COMPONENTS
        .singular(current(), key, args)
        .unwrap_or_else(|| t(key));
    fill(text, args)
}

/// The string of a key of the components, or `None` when this crate does not have it (the app's
/// lookup asks here after its own catalogs).
pub fn lookup_components(key: &str) -> Option<&'static str> {
    COMPONENTS.lookup(current(), key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_catalogs_cover_every_required_english_key() {
        assert_eq!(COMPONENTS.catalog_gaps(), Vec::new());
    }

    #[test]
    fn a_missing_japanese_key_is_detected_even_when_lookup_falls_back() {
        let translator = Translator::new(Catalogs {
            vi: &[&[("test.items", "{count} mục")]],
            ja: &[],
            en: &[&[
                ("test.items", "{count} items"),
                ("test.items.one", "{count} item"),
            ]],
        });

        assert_eq!(translator.catalog_gaps(), vec![(Locale::Ja, "test.items")]);
        assert_eq!(
            translator.lookup(Locale::Ja, "test.items"),
            Some("{count} items")
        );
        assert_eq!(translator.lookup(Locale::Ja, "test.missing"), None);
    }

    #[test]
    fn a_count_of_one_takes_the_singular_only_where_the_language_has_it() {
        let args = [("count", "1")];
        assert_eq!(
            COMPONENTS.singular(Locale::En, "ds.run_footer.steps", &args),
            Some("{count} step")
        );
        assert_eq!(
            COMPONENTS.singular(Locale::Vi, "ds.run_footer.steps", &args),
            None
        );
        assert_eq!(
            COMPONENTS.singular(Locale::Ja, "ds.run_footer.steps", &args),
            None
        );
        assert_eq!(
            COMPONENTS.singular(Locale::En, "ds.run_footer.steps", &[("count", "2")]),
            None
        );
    }
}
