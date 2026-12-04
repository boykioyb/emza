# emza-domain

- **Purpose:** pure entities, value objects and invariants for group / thread / message / run.
- **Public API (M2 slice):** `ids` (typed IDs), `run::RunState` + `RunState::transition` (run lifecycle from `docs/ui/slice-1-screens.md` §4).
- **Allowed deps:** none internal; no Tokio, SQL, Rune, HTTP, provider CLI or OS (`dependency-graph.md` F1, `architecture-rules.md`).
- **Invariants:** a run only moves along the documented transitions; terminal states never change.
- **Tests:** unit tests in-module (`cargo test -p emza-domain`).
