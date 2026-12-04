# ADR-0026: Rune's OpenCode theme as the design system foundation

- **Status:** proposed (spike, Batch 19. Parent session approves screenshots before work continues, owner reviews the running build) · revertible with one commit
- **Owner:** TL (UI track) · Decision maker: owner, through the parent session
- **Date:** 2026-12-03
- **Sources:** The owner reviewed the thread screen at `96b091e` and asked, "It really does look rough, doesn't it? Have we used Rune yet?" The parent session's diagnosis is in `quyet-dinh-session-cha.md`, "Batch 19"
- **Supplements:** ADR-0017 (Rune Kit is the UI foundation). All ADR-0017 decisions still apply: use the kit first, keep the design system thin, and pin rev `71add23`.
- **Standards changes:** `docs/engineering/architecture-rules.md` ("Rune kit" section) and `docs/architecture/dependency-graph.md` (`deps external` block). ADR-0025 stays unchanged (backend track contract 12).

## Context
- Emza uses Rune and `rune-kit` with only the **neutral kit**: `Theme::kit()` calls `Kit::from_palette_focus` with three seed colors (background, text, emerald accent). The kit derives all other tokens (borders, background layers, shadows, state colors, corner radii, and type scale), resulting in a generic look.
- Rune states this in `rune-kit/src/tokens/neutral.rs`: the neutral kit is for prototyping and "real apps use a theme crate (e.g. `rune-theme-opencode`)".
- The demo the owner used for comparison (`demo/opencode/*.png`) uses that very crate: `themes/opencode` in the Rune repo at rev `71add23` (MIT), with about 1 200 tokens per light/dark mode (palette, background layers, elevation, shadows, state colors, avatars) refined from `@opencode/ui`, plus InterVariable and IBM Plex Mono. API: `rune_theme_opencode::kit(dark)`, `theme(dark)`, `FONTS`, `FAMILIES`.
- Batches 13 and 15 adjusted details on top of the neutral kit (borders, composer background, row sizing, badges) and fell short because the tokens were the underlying issue.
- Verified: the crate only depends on `rune`, `rune-kit`, and `serde_json = "1"` (Emza already pins `serde_json`, so `Cargo.lock` adds exactly one package). The theme has no high-contrast variant.

## Alternatives

| # | Option | Pros | Cons |
|---|---|---|---|
| A | **Use the `rune-theme-opencode` crate (same repo and rev) through `emza-design-system`** | Matches the demo's tokens, shadows, states, and avatars without manual copying. Updates with the Rune rev and gives the kit and palette a single source | Adds one dependency (same repo and license as `rune-kit`), adopts its color identity (blue accent in place of emerald), and adds ~1,2 MB of fonts to the binary |
| B | Keep the neutral kit and continue adjusting each detail manually | No new dependency and retains emerald | Tried in Batches 13, 15, and 16, and the owner still found it "rough". Adjustments depend on each screenshot, with no clear endpoint |
| C | Copy `theme.json` and the fonts into the Emza repo (vendoring) | No crate dependency | Duplicates 93 KB of tokens + 1,2 MB of fonts and falls out of sync on rev updates. Still requires rewriting the token loader |

## Decision: A

1. **Only `emza-design-system` may depend on `rune-theme-opencode`**, as with `rune-kit` (`allow` in `dependency-graph.md`). The app gets fonts through `emza_design_system::{FONTS, FAMILIES}` (re-export) without importing the theme crate. Pin: same repo and rev `71add23` as `rune`.
2. **Kit:** In standard mode, `Theme::kit()` uses `rune_theme_opencode::kit(dark)` with Emza's focus ring color (`border_focus`). Presets in `kit.rs` (overlay, primary button, switch, etc.) still build on that kit.
3. **Emza's palette also comes from the theme** (`opencode.rs`) because UI drawn by Emza outside the kit reads the palette. Changing the kit alone would create a mixed interface:

   | Emza token | Theme source |
   |---|---|
   | `window` | `bg_base` |
   | `sidebar` | `bg_deep` (the kit shell uses this color for the sidebar strip) |
   | `surface` | `layer_01` |
   | `elevated` | `layer_02` |
   | `border` | `v2-border-border-base` (transparent), blended over `window` |
   | `text`, `text_secondary` | `text_base`, `text_muted` |
   | `accent`, `accent_text`, `accent_fg` | `bg_accent`, `text_accent`, white |
   | `success`, `warning`, `danger`, `info` | `state-fg-*` |
   | `ai` | level 11 of the `lilac` scale |
   | `focus` | light: `accent`; dark: `text_accent` (as before the theme) |

   If a theme text color **fails to reach 4.5:1 on any of the four layers**, use Emza's previous color for that token (`SEED_DARK`, `SEED_LIGHT`). Tests ensure that AA survives the visual change. There are currently two such cases: warning on light backgrounds (theme `#cb9f34`, 2,2:1 on white) and success on light backgrounds (theme `#198b43`, 3,9:1). The dark focus ring uses `text_accent` because `bg_accent` has 2,6:1 on dark layers, following the same rule as before the theme.
4. **`success` becomes its own token.** Previously, success used the accent text color (emerald). With the theme's blue accent, the "Connected" dot needs a separate green.
5. **Fonts:** `AppSpec` loads `FONTS` and `FAMILIES` (InterVariable, IBM Plex Mono, both SIL OFL 1.1). Revise Batch 15's "no font change" non-goal: replace Rune's default static Inter with the theme's InterVariable and Plex Mono. Keep Emza's type scale (`Theme::fonts()` still gets it from the kit, caption 12). Copyright notice in `docs/legal/third-party-fonts.md`.
6. **Letter badges** follow the demo's rendering (corrected in Batch 17.1: the first spike used `avatar-background-*` and `avatar-text-*`, producing a pale background with colored text that differed from the demo): solid saturated background `v2-avatar-bg-*`, 1 pt border `v2-avatar-border-*`, and white text `v2-avatar-fg`. Use 7 hues (pink, red, cyan, blue, orange, purple, and green, omitting gray and yellow). In light mode, the theme's `avatar-bg` gives white text only 2,8 to 3,8:1 for cyan, green, orange, and pink. For tiles below 4,5:1, use level 900 of the same scale (`v2-<hue>-900`, 4,9 to 6,0:1). Dark mode backgrounds are already deep (7 to 13:1). The custom palette is removed, and color is still derived consistently from the ID. High contrast retains derived tints.
7. **Keep Emza's own behavior on top of the theme:** high contrast (the theme has none, so the kit is built from seeds as before, with Emza's HC palette), the `kit::overlay` scrim, the focus ring (thickness, 2 pt offset, color), and the visible "Unknown" text.
8. **Use the tokens and fonts only, excluding the brand identity:** do not use `brand()`/ember, `app_icons`, or `provider_icons`. (Those icons are in the same crate but are never used. Linker removal from the binary has not been measured.)

## Consequences and risks
- **The accent changes from emerald to blue** on primary buttons, pressed button badges, the "replying" state, and focus rings. If the owner wants emerald, change one place (`opencode.rs`: `accent`, `accent_text`, `focus`) and keep the rest of the theme.
- **Light mode: `sidebar` (`bg_deep`) and `surface` (`layer_01`) share `#fafafa`**. This is a theme choice. The "distinct layers" test is relaxed for the standard palette (window differs from all layers. The sidebar, surface, and elevated layers are pairwise distinct with that one exception).
- **Badge text falls short of 4.5:1 in some theme combinations** (lowest 3,04:1, light orange). Badges are decorative (hidden from accessibility, with names always shown beside them), so the test enforces 3,0:1 instead of 4,5:1. High contrast retains the derived tint palette and still reaches ≥ 4,5:1.
- **`Theme::kit()` no longer caches per thread in standard mode** (the theme's kit is already cached in the crate, so each call clones once and assigns once). The previous implementation also cloned every call. Frame time has not been measured. If it slows down, cache the kit with the focus color applied.
- **The binary grows by ~1,2 MB** (InterVariable 875 KB, Plex Mono 2 files totaling 313 KB).
- **The owner's 1x rendering is still softer than the demo's 2x screenshots**. This is outside the changes in this batch.
- **Updating the Rune rev** requires a separate ADR per ADR-0017 #4. The theme moves with the rev.

## Rollback
Revert the spike commit (`Cargo.toml`, `Cargo.lock`, `crates/design-system/src/{opencode,theme,lib,components/avatar,components/status_bar,gallery}.rs`, `apps/desktop/src/shell/mod.rs`, and the corresponding tests). There are no migrations or data changes.

## Evidence
`docs/delivery/runs/M2/evidence/opencode-theme/` (before | after | demo screenshots at 1280×820, 1x and 2x, light and dark).
