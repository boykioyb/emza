# ADR-0033: Localization (VI source, JA translation, EN fallback)

- **Status:** proposed (pending the owner; until the owner answers, defaults Q8 and Q9 in `docs/delivery/runs/M3/plan.md` section 10.2 apply: use the OS locale if it is `vi`/`ja`, otherwise use `vi`; use `en` for missing strings; mark JA as "machine-translated, unreviewed" if no native speaker is available; current copy is the VI source catalog). Implementation under this ADR has yet to begin.
- **Owner:** TL · decision maker: owner, via the parent session
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M3/plan.md` sections 3 (M3-07), 5.5, 8.1 (G3-9), 10.1 (R9, R10), 10.3; tasks M3-T21, T22, T23 in `break-task.md`; `docs/poc/results/P01.md` (IME).
- **Related:** [ADR-0011](ADR-0011-settings-precedence.md), [ADR-0017](ADR-0017-rune-kit-ui-foundation.md) (kit-first, no patching the vendored kit), [ADR-0032](ADR-0032-solo-leader-membership.md) (bot names come from data), R2-22 in `runs/M2/run2/` (settings wire).
- **Existing behavior:** Rune and vendored kit code, plus the composer's handling of IME and NFC (T13, T23), stay the same.

## Context
- All Vietnamese copy is currently hardcoded (`rg -il "i18n|locale|l10n"` found no locale infrastructure at planning time). A11y labels in `crates/design-system` are Vietnamese. English labels from the kit (`GAP-07`: ToastRegion, SplitView) have not yet been addressed.
- M3-07 calls for VI/JA localization and IME support in the main input fields.
- The UI is already large (1018 tests), and every string is hardcoded. Moving to keys creates a large diff and makes regressions more likely (R10).
- Headless IME tests that simulate preedit already exist. Telex/VNI/Hiragana IME on a real machine remains unverified (BLOCKED-USER, `P01.md` PARTIAL).
- Japanese fonts and line breaking in Rune: **Unknown** (R9).

## Options

| # | Option | Pros | Cons |
|---|---|---|---|
| A | **Resource keys** `<area>.<screen>.<content>`. VI is the source catalog, JA is a translation, EN is a fallback, and locale is a setting | Every new string has a home, tests can check key coverage, and this follows the rule against hardcoding | Moving existing strings to keys is a large diff (M3-T22) |
| B | Add JA translations for existing strings without keys (look up translations by Vietnamese text) | Small diff | Missing strings cannot be checked, edits to VI break JA mappings, and there is no EN fallback |
| C | Use an external i18n library (e.g., Fluent) | Built-in plurals and formatting | Adds a dependency not verified with Rune and requires asking the parent session (name, version, license, rationale). M3 does not need complex plurals |

## Decision
Choose **A** without adding a dependency. Open a separate ADR if complex plurals or formatting are needed later.
1. **Keys** follow `<area>.<screen>.<content>` (example areas: `chat`, `shell`, `account`). Each key has exactly one string per catalog.
2. **The VI catalog is the source:** all current display copy (Q9 default: preserve the existing copy). **JA is a translation.** **EN is the fallback** for missing strings in the chosen locale. If EN has no entry either, display the key and record a test failure without panicking.
3. **Technical names stay untranslated:** Leader (when used as a technical term or role), models, providers, IDs, and command names.
4. **Locale is a setting** (key convention `<publisher>.<name>.<key>`) read and written through the R2-22 settings wire. **M3-T21 finalizes the exact key.** Default: follow the OS if its locale is `vi` or `ja`, otherwise use `vi`. If R2-22 has not merged, temporarily use desktop `prefs` as the theme does today and document the temporary arrangement.
5. **All new M3 strings use keys from the start.** M3-T22 moves existing strings to keys in a separate workstream, capturing before/after screenshots with the same `snap.sh`. Record the reason for any changed assertions in existing tests in `review.md`.
6. **English kit labels (`GAP-07`):** **leave the vendored kit untouched** (ADR-0017). Record them in the gap audit and wrap them in `crates/design-system` only if the kit accepts a label parameter. List the parts that cannot be wrapped and remain in English.
7. **Japanese fonts and line breaking:** **Unknown**, to be measured in M3-T23 before making a commitment. The goal is correct display without clipping, with no promise about JA typography. If Rune lacks glyph fallback, a font will be needed (an asset, not necessarily a crate). That is a separate, unverified decision.
8. **JA review:** if no native speaker is available, mark the translation "machine-translated, unreviewed" (Q8). Do not claim that the JA translation has been reviewed.
9. **Tests:** key coverage across all three catalogs (VI and JA complete, EN complete or intentionally missing keys), with headless Telex/VNI/Hiragana IME tests that simulate preedit. The owner runs A-IME-1…4 on a real machine (BLOCKED-USER). Real IME acceptance remains unverified.

## Consequences
- **Code:** M3-T21 (key and locale infrastructure in the UI workstream), M3-T22 (string migration), M3-T23 (JA catalog, font measurements), M3-T27/T46 (IME). The UI workstream runs sequentially, one person at a time.
- **Migration:** **none.** Locale is a setting (through R2-22), with no DB column. If R2-22 has not merged, there are no daemon-side storage changes.
- **Wire:** changes only if R2-22 lacks this key. Any new command includes a round-trip fixture in the same commit.
- **Dependencies:** none added. Possible needs (undecided, unverified) include a crate for reading the macOS system locale (or built-in Rune code, whose existence has not been checked) and a font with Japanese glyphs.
- **Risks:** R9 (JA fonts), R10 (large key migration diff), and A-IME on a real machine remains unverified.
- **Non-goals:** languages beyond VI/JA/EN; plurals and complex number/date formatting; RTL; patching the vendored kit; translating technical names.

## Implementation notes (M3-T22, 2026-12-04)
- **Lookup chain:** chosen language, then `en`, then `vi` (the source, with all keys), and then the key itself. Decision 2 says "display the key if EN has no entry either". With EN and JA still nearly empty, raw keys would appear on every untranslated screen, so VI precedes the key (consistent with the M3-T23 line "show untranslated strings in en, then VI").
- **Labels in `crates/design-system`:** lookup (`Locale`, current language, `Translator`, named slots such as `{name}`, `t`, `t_args`) lives in DS (`emza_design_system::i18n`). Component keys have the `ds.` prefix. The app owns the catalog (one file per area in `apps/desktop/src/i18n/vi/`) and language selection. The rationale and comparison with passing strings as parameters are in `runs/M3/review.md` (M3-T22).
- **Strings containing a number or name** use templates with named placeholders (the VI catalog uses `"Xoá {name}"`) because languages can order words differently. Code still formats numbers, dates, times, and units (number and date formatting is a non-goal).
- **Copy stored in state:** store static copy as keys and render it with `t(..)`. Cases that still retain the language from the time of storage are recorded in `runs/M3/review.md` (J-2).

## Rollback
With the default locale set to `vi` and VI as the source catalog, setting the locale to `vi` restores the previous interface. Reverting M3-T22 restores hardcoded strings. M3-T21 and T23 are independent, and reverting leaves data untouched.

## Unknowns
- Whether Rune has Japanese glyphs and breaks lines correctly, and whether a separate font is needed: **unverified** (R9).
- Whether Rune can read the macOS system locale or needs an external crate: **yes, Rune can read it** (M3-T21) through `Cx::locale()` / `Cx::system_languages()` (`NSLocale.preferredLanguages` on macOS), so no external crate is needed.
- Exact locale key and whether R2-22 accepts desktop's key: M3-T21 stores `locale=system|vi|ja|en` in desktop `prefs` (temporary; `system` = OS language if `vi`/`ja`, otherwise `vi`; `en` only if selected). The parent session decided (integration 20) that the key is **`emza.core.locale`**, declared by the daemon composition root in R2-22, with type `Choice{vi, ja, en}`, scope `User`, default `vi`, and `override`. The "Auto" setting **has no stored value**. It means `User` scope is unset (the resolver reports `Default` as the source), and desktop follows the system language as before. Selecting "Auto" calls `settings.reset`. When R2-22 merges, desktop moves from `prefs` to this key.
- `GAP-07`: whether the kit exposes label parameters for wrapping is unverified.
- Telex/VNI/Hiragana IME on a real machine: BLOCKED-USER (`P01.md` PARTIAL).
- Who reviews the JA translation (Q8) and the Batch 13 copy table (Q9): awaiting the owner's response.

## Amendment 2026-12-04 (owner): English is the source
The owner chose English as the default and the source language; Vietnamese and Japanese stay selectable. This replaces decision 2, the lookup chain, the default locale and the rollback above:
- **Catalogs:** `en` is the source and holds every key (app `apps/desktop/src/i18n/en/`, components `crates/design-system/src/i18n/en.rs`). `vi` and `ja` are translations of it; the JA catalog is still machine-translated and not reviewed by a native speaker (Q8).
- **Lookup:** the chosen language, then `en`, then the key itself. Vietnamese is no longer a fallback.
- **Default locale:** "Auto" follows the system when it is Vietnamese or Japanese and is English otherwise. The thread-local current language of `emza-design-system` starts as `en`. The daemon's `emza.core.locale` defaults to `en`.
- **Plurals:** a template filled with `count` = 1 uses `<key>.one` when the current language has it (`Translator::singular`), so English says "1 reply" and "2 replies". A language without plural forms (`vi`, `ja`) simply has no `.one` keys.
- **Rollback:** set the locale to `vi` to get the previous interface back; reverting the amendment restores the Vietnamese source catalog.
