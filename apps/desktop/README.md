# emza-desktop

- **Purpose:** native Rune shell, UI composition root.
- **Public API (M2 skeleton):** binary `emza-desktop` (S1 shell skeleton).
- **Allowed deps:** internal: design-system, client, protocol, telemetry (F5: never application, domain or capability crates); external: rune (pinned git rev) (`docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** no DB or provider process calls from views; no blocking IO on the UI thread; colors from design-system tokens.
- **Tests:** `cargo test -p emza-desktop`.
- **Filled by:** M2-T10..T15 (`docs/delivery/runs/M2/break-task.md`).
