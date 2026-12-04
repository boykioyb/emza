# emza-design-system

- **Purpose:** semantic tokens (dark/light palette, 4 px spacing, radius) and later shared components.
- **Public API (M2 skeleton):** `Rgb`, `Palette`, `DARK`, `LIGHT`, `palette`, `space`, `radius`.
- **Allowed deps:** internal: none (F1); external: rune, rune-kit (only crate allowed to depend on rune-kit; `docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** feature views use token names, never raw hex; body and secondary text meet WCAG AA (unit test).
- **Tests:** `cargo test -p emza-design-system`.
- **Filled by:** M2-T10 (`docs/delivery/runs/M2/break-task.md`).

## Components (M2-T10)
Each component is a data struct plus `view(&self, &Theme) -> El`. The caller attaches `.key()/.on_press()`.
Use `Theme::new(cx.system_dark())` for Rune colors and `rune_color(Rgb)` for one-off cases. See `src/components/mod.rs`.
`MessageBubble` (`GAP-01`), `RunFooter`, `UnknownValue`/`Reported` (`GAP-08`), `ConnectionBanner`/`BannerKind` (built on
the kit's `Card` + `Button`, `GAP-04`), `StatusBar` (`GAP-11`), `Breadcrumb` (`GAP-10`), `Avatar` (`GAP-03`),
`AttachmentChip`/`AttachmentState` (`GAP-06`, currently unused by any app), `ComposerFrame` (frame only, with input/IME in T13).
In T31, `ThreadRow` (sidebar row data rendered by the app with `SidebarRow`) and `RunStatus` moved to
`apps/desktop/src/sidebar/row.rs`. `StreamText` was removed because the app uses `Markdown`.

## Rune kit is the UI foundation (M2-T24, ADR-0017)
- `emza_design_system::kit` re-exports **all of** `rune_kit` at the pinned revision (`pub use rune_kit::*`) alongside Emza presets (`overlay`, `dialog`, `primary`, `sidebar`, `split_pane`, `segmented`, `switch`, `settings_card`, …). Apps access the kit through `theme.kit()` or a preset and must omit `rune-kit` from their Cargo.toml.
- This crate is a thin layer that maps themes to `Kit` and provides presets, Vietnamese a11y labels, and `Icon`/`IconButton`/`Spinner` wrappers. Do not duplicate kit components. Add a custom component only when the kit lacks it and it has a `GAP-NN` entry in `docs/ui/rune-kit-gap-audit.md` and an exception ADR (ADR-0017).
- The remaining custom components cover documented kit gaps (`GAP-NN`) and Emza frames (`ComposerFrame`, `StatusBar`). The removed components are `TabBar` (T25), `InspectorTab` (T27), `ThreadRow` and `StreamText` (T31). The gap audit's `kit-baseline` block has been **empty** since T31. `cargo xtask check-ui-kit` blocks new custom patterns by requiring every new line to go through the kit or carry `// kit-gap: GAP-NN`.
