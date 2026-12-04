# ADR-0026: Rune's OpenCode theme as the design system base

- **Status:** proposed (spike, Lô 19; the parent session reviews screenshots before continuing, the owner reviews the running build) · revertable with one commit
- **Owner:** TL (UI lane) · decided by: owner, through the parent session
- **Date:** 2026-12-03
- **Source:** the owner looked at the thread screen of `96b091e` and asked "it looks really crude, doesn't it? are we even using Rune?"; the parent session's diagnosis in `quyet-dinh-session-cha.md`, "Lô 19"
- **Supplements:** ADR-0017 (the Rune kit is the UI base). Replaces no ADR-0017 decision: kit first, the design system is a thin layer, pinned rev `71add23`.
- **Standards changed:** `docs/engineering/architecture-rules.md` ("Rune kit" section), `docs/architecture/dependency-graph.md` (`deps external` block). ADR-0025 unchanged (reserved for the backend lane's contract 12).

## Context
- Emza is built with Rune and `rune-kit`, but only uses the **neutral kit**: `Theme::kit()` calls `Kit::from_palette_focus` with three seed colours (background, text, emerald accent). Every other token (borders, layers, shadows, state colours, radii, type scale) is derived by the kit, so it looks generic.
- Rune says so in `rune-kit/src/tokens/neutral.rs`: the neutral variant is only for prototyping, "real apps use a theme crate (e.g. `rune-theme-opencode`)".
- The demo the owner compared against (`demo/opencode/*.png`) uses exactly that crate: `themes/opencode` in the Rune repo at rev `71add23` (MIT), about 1,200 tokens per light/dark mode (palette, layers, elevation, shadows, state colours, avatars) tuned from `@opencode/ui`, plus InterVariable and IBM Plex Mono. API: `rune_theme_opencode::kit(dark)`, `theme(dark)`, `FONTS`, `FAMILIES`.
- Lô 13 and Lô 15 tweaked details on the neutral base (borders, composer background, row sizes, badges) and could not catch up: the root cause is the tokens.
- Verified: the crate depends only on `rune`, `rune-kit` and `serde_json = "1"` (Emza already pins `serde_json`, so `Cargo.lock` gains exactly one package); the theme has no high-contrast variant.

## Options

| # | Option | Pros | Cons |
|---|---|---|---|
| A | **Use the `rune-theme-opencode` crate (same repo, same rev), through `emza-design-system`** | Tokens, shadows, states, avatars exactly as in the demo; nothing copied by hand; the theme follows Rune rev bumps; one source for both kit and palette | One more dependency (same repo and license as `rune-kit`); adopts the theme's colour identity (blue accent instead of emerald); ~1.2 MB of fonts added to the binary |
| B | Keep the neutral kit and keep tweaking details by hand | No new dependency; keeps emerald | Already tried in Lô 13, 15 and 16 and the owner still finds it "crude"; screenshot-by-screenshot tweaks with no end point |
| C | Copy `theme.json` and the fonts into the Emza repo (vendoring) | No crate dependency | Duplicates 93 KB of tokens + 1.2 MB of fonts, drifts on rev bumps; the token loader still has to be rewritten |

## Decision: A

1. **Only `emza-design-system` may depend on `rune-theme-opencode`**, like `rune-kit` (`allow` in `dependency-graph.md`). The app gets fonts through `emza_design_system::{FONTS, FAMILIES}` (re-exports) and does not import the theme crate. Pin: same repo and rev `71add23` as `rune`.
2. **Kit:** `Theme::kit()` in standard mode is `rune_theme_opencode::kit(dark)` plus Emza's focus ring colour (`border_focus`). The presets in `kit.rs` (overlay, primary button, switch…) are still built on that kit.
3. **Emza's palette also comes from the theme** (`opencode.rs`), because the parts Emza draws outside the kit read the palette; changing only the kit would give a hybrid look:

   | Emza token | Taken from the theme |
   |---|---|
   | `window` | `bg_base` |
   | `sidebar` | `bg_deep` (the kit shell paints the sidebar strip with this colour) |
   | `surface` | `layer_01` |
   | `elevated` | `layer_02` |
   | `border` | `v2-border-border-base` (translucent) blended over `window` |
   | `text`, `text_secondary` | `text_base`, `text_muted` |
   | `accent`, `accent_text`, `accent_fg` | `bg_accent`, `text_accent`, white |
   | `success`, `warning`, `danger`, `info` | `state-fg-*` |
   | `ai` | `lilac` scale step 11 |
   | `focus` | light: `accent`; dark: `text_accent` (as before the theme) |

   Any theme text colour that **does not reach 4.5:1 on one of the four layers** falls back to Emza's old colour for that token (`SEED_DARK`, `SEED_LIGHT`), with tests: AA is not dropped for style. There are currently two such cases: warning on light (theme `#cb9f34`, 2.2:1 on white) and success on light (theme `#198b43`, 3.9:1). The dark focus ring uses `text_accent`, not `bg_accent` (2.6:1 on dark layers), the same rule as before the theme.
4. **`success` becomes its own token.** "Success" used to be the accent text colour (emerald); the theme's accent is blue, so the "Connected" dot needs its own green.
5. **Fonts:** `AppSpec` loads `FONTS` and `FAMILIES` (InterVariable, IBM Plex Mono, both SIL OFL 1.1). This amends Lô 15's "do not change fonts" non-goal: Rune's default font (static Inter) becomes the theme's InterVariable and Plex Mono; Emza's type scale is unchanged (`Theme::fonts()` still comes from the kit, caption 12). Licence notes in `docs/legal/third-party-fonts.md`.
6. **Letter badges** are drawn exactly the way the demo draws them (fixed in Lô 17.1: the first spike used `avatar-background-*` and `avatar-text-*`, giving a light background with coloured text, unlike the demo): a saturated solid `v2-avatar-bg-*` background, a 1 pt `v2-avatar-border-*` border, white `v2-avatar-fg` text; 7 hues (pink, red, cyan, blue, orange, purple, green; gray and yellow dropped). On light backgrounds the theme's `avatar-bg` only gives white text 2.8 to 3.8:1 for cyan, green, orange and pink; any tile under 4.5:1 uses step 900 of the same scale (`v2-<hue>-900`, 4.9 to 6.0:1). Dark backgrounds are already deep (7 to 13:1). No hand-picked colour table remains; colours are still derived deterministically from the id. High contrast keeps derived tints.
7. **Emza's own parts kept on top of the theme:** high contrast (the theme has none; the kit is built from seeds as before, with Emza's HC palette), the `kit::overlay` scrim, the focus ring (thickness, 2 pt offset, colour), "Unknown" always shown as text.
8. **Only tokens and fonts are taken, not brand identity:** `brand()`/ember, `app_icons` and `provider_icons` are not used. (Those icons live in the same crate but are not called; whether the linker drops them from the binary is not measured.)

## Consequences and risks
- **The accent changes from emerald to blue** on primary buttons, pressed-button badges, "replying" and the focus ring. If the owner wants emerald, change one place (`opencode.rs`: `accent`, `accent_text`, `focus`) without dropping the rest of the theme.
- **Light: `sidebar` (`bg_deep`) and `surface` (`layer_01`) are both `#fafafa`**: the theme's choice; the "layers differ" test is relaxed for the standard palette (window differs from every layer; sidebar, surface, elevated differ pairwise except that pair).
- **Badge text does not reach 4.5:1 for some theme pairs** (lowest 3.04:1: light orange); badges are decorative (hidden from accessibility, the name always next to them) so the test pins 3.0:1, not 4.5:1. High contrast keeps the derived tint table and stays ≥ 4.5:1.
- **Standard-mode `Theme::kit()` is no longer cached per thread** (the theme kit is already cached inside the crate; each call is a clone plus an assignment). The old computation also cloned every time. Frame time not measured; if it is slow, cache the focus-augmented version.
- **The binary grows by ~1.2 MB** (InterVariable 875 KB, Plex Mono 2 files 313 KB).
- **The owner's 1x display still looks softer than the 2x demo screenshots**: not a bug of this lô.
- **Bumping the Rune rev** needs its own ADR as in ADR-0017 #4; the theme follows the rev.

## How to revert
Revert the spike commit (`Cargo.toml`, `Cargo.lock`, `crates/design-system/src/{opencode,theme,lib,components/avatar,components/status_bar,gallery}.rs`, `apps/desktop/src/shell/mod.rs` and the matching tests). No migration or data.

## Evidence
`docs/delivery/runs/M2/evidence/opencode-theme/` (before | after | demo screenshots at 1280×820, 1x and 2x, light and dark).
