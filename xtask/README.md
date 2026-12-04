# xtask

- **Purpose:** repository tooling.
- **Public API (M2 skeleton):** `cargo xtask check-architecture [--inject A:B] [--inject-ext A:CRATE]`; `cargo xtask check-ui-kit [--inject PATH:CODE]` (M2-T24, ADR-0017: no new hand-drawn pattern the Rune kit ships; baseline and gap IDs in `docs/ui/rune-kit-gap-audit.md`).
- **Allowed deps:** internal: none (F10: nobody depends on xtask); external: serde_json (`docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** exit 0 clean, 1 violation, 2 usage/IO; an injected forbidden edge must exit 1; an injected hand-drawn line (e.g. `text_input(` in a view) must exit 1.
- **Tests:** `cargo test -p xtask`.
- **Filled by:** M2-T01, M2-T24 (`docs/delivery/runs/M2/break-task.md`).
