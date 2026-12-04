# ADR-0017: The Rune kit is Emza's UI foundation

- **Status:** accepted for the kit-first rule (the owner settled it 2026-12-02); boundary A and the feature list chosen by the TL, reviewable by the PO/owner · no POC needed for the rule; the `math` feature needs a security review before being enabled
- **Owner:** TL · decided by: owner, through the PO (assignment T24)
- **Date:** 2026-12-02
- **Sources:** owner request "take the whole Rune kit … rework all of Emza and from now on use the whole Rune kit"; the owner's comment on the hand-drawn UI in T20–T23 ("looks far too crude"); `docs/ui/rune-kit-catalog.md`; `docs/ui/rune-kit-gap-audit.md`; ADR-0001 (Rune is the UI stack); ADR-0015 #6 (Rune rev pin)
- **Standards changed:** `docs/engineering/ui-conventions.md`, `docs/engineering/review-checklist.md`, `docs/engineering/testing-ci.md`, `docs/engineering/architecture-rules.md` ("Rune kit" section)

## Context
- Rune (`anomalyco/rune`, pinned rev `71add23e500d76f4fc62802b5b8203ed111c6c03`) ships the `rune-kit` 0.0.1 crate (MIT): 147 types/traits, 10 fns, 16 modules at the crate root, split into 89 catalog entries (Controls 16, Overlays 11, Containers 7, Feedback 4, Shell 14, Tree/List 5, Text/Content 9, Canvas 3, Tokens 12, Helpers 8).
- Emza uses the kit only partly. The gap audit counted:
  - 23 fully hand-drawn components (design-system 12, app 11);
  - 8 hybrid components;
  - 26 lines of hand-built controls/overlays in 12 files.
- The hand-drawn versions (dialog, popover, composer, tabs) were called crude by the owner in T20–T23. T23 moved the sidebar dialog to the kit `Dialog` and that passed.
- Before T24, `emza_design_system::kit` re-exported only 43 names. Using any other kit component meant editing design-system first, so developers tended to build their own.

## Boundary options

| # | Option | Pros | Cons |
|---|---|---|---|
| **A** | **design-system is a thin layer: map theme → `Kit`, Emza presets, Vietnamese a11y labels, `Icon`/`IconButton`/`Spinner` wrappers; re-export the whole kit (`pub use rune_kit::*`). The app does not depend on `rune-kit` directly** | One place for token mapping, high contrast, density, reduced motion. `check-architecture` keeps the "only design-system may use rune-kit" rule. The app can use any kit component without editing another crate. The guard checks one import path | One more indirection layer. The kit API is fully exposed through `kit::*`: a kit rev bump surfaces compile errors in the app |
| B | The app depends on `rune-kit` directly, design-system keeps only tokens | Fewest layers, read the kit docs and use it | Theme mapping and a11y overrides (Vietnamese labels, HC ring) get copied across many views. `dependency-graph.md` must change (allow rune-kit for desktop). No single place to block patterns |

## Decision: A

1. **Kit first.** From T24, controls, dialogs, popovers, menus, inputs, buttons, lists, tabs, toasts, tooltips and shell layout (split, sidebar, toolbar, titlebar) all use kit components through `emza_design_system::kit`. Look them up in `docs/ui/rune-kit-catalog.md`.
2. **Thin layer.** `crates/design-system` only contains:
   - tokens/theme and the mapping to `Kit` (`Theme::kit()`, the presets in `kit.rs`);
   - wrappers adding Emza rules (`Icon`, `IconButton`, `Spinner`);
   - Emza components the kit does **not** have, each tagged with a `GAP-NN`.

   No component duplicating kit functionality is added.
3. **Exceptions (hand-drawn).** Hand-drawing is only allowed when the kit lacks the component. Conditions:
   - a `GAP-NN` row in the `kit-gaps` block of `docs/ui/rune-kit-gap-audit.md` (what the kit lacks, which source file was checked);
   - the line building the pattern carries the marker `// kit-gap: GAP-NN`;
   - a new gap beyond the 11 recorded in T24 needs a short exception ADR or a row in the "Approved exceptions" section below, approved by the TL.

   Gaps worth fixing upstream (e.g. a11y labels fixed in English, `GAP-07`) get a proposal recorded for Rune. Vendored source is not patched.
4. **Rev pin.** Keep rev `71add23`. Moving to a new rev needs its own ADR: kit API diff, catalog rerun, per-feature `cargo deny` and every gate.
5. **Kit features:**

   | Feature | Pulls in (compared with off) | License | Decision |
   |---|---|---|---|
   | (none enabled, current) | already present: diff, search, tree, zoom_pan, table, list | MIT | keep |
   | `syntax` | `rune-highlights` 0.0.1 (MIT AND Apache-2.0; blob `highlights.wasm` sha256 `cf5fc4d8…1e2e` matches the upstream README, translated to Rust at build time), `wasmparser` 0.245.1 | `cargo deny` ok | enabled together with `markdown` |
   | `markdown` | + `pulldown-cmark` 0.13.6 (MIT), `unicase` 2.10.0 | `cargo deny` ok | **enabled in T26 (2026-12-02)** in the same diff that adopted `Markdown` in place of `chat/format.rs`. After enabling, `cargo deny check` exited 0 (`evidence/T26-chat-composer/cargo-deny.log`). `Cargo.lock` gained 4 crates (`pulldown-cmark`, `rune-highlights`, `unicase`, `wasmparser`). Build time for `-p emza-desktop` after `cargo clean -p rune-kit -p emza-design-system -p emza-desktop` was recorded as 6,0 s → 23,5 s (debug, `real`) (`build-time-{before,after}.log`). A `link` in a reply is plain text, with no `on_link` (no Tab stop, no auto-open) until a policy for opening external links is in place |
   | `mermaid` | + `rune-mermaid` 0.0.1 (MIT) | `cargo deny` ok | deferred until there is a diagram feature |
   | `math` | + `wasmi` 1.1.0 (runs `ratex-math.wasm` in a sandbox; blob sha256 `8167e464…6eea4d`), `spin`, `wasmparser` 0.239.0; KaTeX fonts (SIL OFL 1.1) | `cargo deny` ok for the crates; OFL is outside the allow list and cargo-deny does not scan assets | **not enabled** until a Security review (wasmi sandbox, blob, fonts) |
   | `frame-profile` | frame measurement tool | – | not enabled in normal builds |

   Logs: `docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/features/` (`deny-*.log` exit 0 for all 5 configurations, `added-*.txt`, `licenses.txt`, `blobs-sha256.txt`).
6. **Guard.** `cargo xtask check-ui-kit` (gates `kit-guard` and `kit-guard-selftest` in `scripts/ci-local.sh`) scans non-test files in `apps/desktop/src` and `crates/design-system/src`, catching 5 patterns:
   - `raw-text-input`: calling `text_input(` directly;
   - `hand-modal`: `.modal(`;
   - `hand-scrim`: `scrim(` / `scrim_tx(`;
   - `abs-overlay`: `.absolute(`;
   - `hand-role`: `.role("button" | "dialog" | "menu" | "tab" | "tablist" | "switch" | …)`.

   The count of each pattern per file is compared against a ratchet baseline (the `kit-baseline` block). An increase fails with `NEW`. A decrease without lowering the baseline fails with `STALE`. An undeclared gap marker fails with `UNKNOWN-GAP`.

## Approved exceptions
In T24: `GAP-01` … `GAP-11` in section 4 of the gap audit. No line uses a marker yet; the existing 26 lines are in the baseline and are removed slice by slice in T25–T31.

In T25 (POC `docs/delivery/runs/M2/evidence/T25-shell-sidebar/POC.md`): two `.modal(` lines carry the marker `// kit-gap: GAP-09` (the click-to-open sidebar drawer, the floating inspector below 1100 pt) and the window drag region line carries `// kit-gap: GAP-13`. Two new gaps, **awaiting TL approval**:

| Gap | What the kit lacks | Hand-drawn code | Upstream proposal for Rune |
|---|---|---|---|
| `GAP-12` | A rail for the collapsed sidebar: `SplitView` only opens/closes the sidebar (closed means fully hidden, peek on hover). No icon-only mode | `shell/view.rs` `rail()`, 48 pt (as wide as the traffic light area when lights are shown), next to a sidebar-less `SplitView` | `SplitView::rail(width)` or a third "collapsed" state in `PaneState` |
| `GAP-13` | A window drag region in the 8 pt margin around the main card: `SplitView` only drags on the toolbar strip, the sidebar titlebar row and the strip above the card | a transparent `titlebar-drag` element (`pin`, `window_drag`) under everything, `TITLEBAR_H` tall | `SplitView` covers the whole titlebar strip with `window_drag` |

In T25 (completed, 2026-12-02): one more gap, **awaiting TL approval**:

| Gap | What the kit lacks | Hand-drawn code | Upstream proposal for Rune |
|---|---|---|---|
| `GAP-14` | `Sidebar` group header rows do not take keyboard focus: `SidebarHeader` sets `focusable(false)`, and the list (`focus_follows`) only lets the current row hold focus | `sidebar/view.rs` `Entry::Group`: `SidebarRow` as a clickable `listitem` (`on_select` only moves the cursor when `tx.by_keys()`, a mouse click opens/closes), `on_key` for Enter/Space, `cursor_group` in state. No hand-set `.role("button")`; the open/closed state is exposed through `.expanded(..)` | `SidebarHeader` gets a focusable mode inside the list's focus group; or `Sidebar::group(..)` builds a clickable group row |

Interim decision (2026-12-02, awaiting TL approval): this workaround may be used, without adding →/←; VoiceOver must read the open/closed state (`.expanded` is in place; checking on a real machine is BLOCKED-USER).

The rail is not dropped unilaterally (decision 2026-12-02): if the TL approves dropping the rail, delete `rail()`, `layout::SidebarMode::Rail` and the rail tests in `tests_lights.rs` in the same diff.

## Consequences
- **Gained:**
  - New UI reaches kit level by default: states, focus ring, a11y roles, keys, motion.
  - Developers no longer need to edit design-system to use a component.
  - The guard prevents regressions, and the baseline shows the remaining debt per slice.
- **Lost:**
  - The kit API is exposed through `kit::*`, so a rev bump can break the app. Offset by the rev pin, and every rev bump needs an ADR.
  - The guard is line-based grep. It misses components that only draw text/frames and does not understand semantics, so reviews must still check against the gap audit.
- **Risks:**
  - The composer moves to `TextArea::plain` (T26). The kit wraps `rune::text_input` correctly, but there are no preedit/candidate tests, so T13 IME must be rechecked with the existing tests and by hand.
  - Moving the shell to `SplitView` (T25) may misalign the T20-fix traffic lights. `SplitView` has no click-to-open drawer or floating inspector (`GAP-09`), so T25 needs a small POC first.
  - The kit `Sidebar` key model (one Tab stop) differs from S2-3 and needs to be settled again with UX/BA.

## Reversal
- Removing `pub use rune_kit::*` returns to the old re-export list. The app fails to compile exactly where new names are used; fix each place.
- Removing the two `kit-guard*` gates from `ci-local.sh` turns the guard off. The baseline and gap audit remain as documentation.
- No data or migration is involved.

## Evidence
- `docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/` (README, `ci-local.log`, `dev-desktop-check.log`, `features/`).
- Guard unit tests: `cargo test -p xtask` (`ui_kit::tests::*`).
