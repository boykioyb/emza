# emza-telemetry

- **Purpose:** logging/metrics helpers with redaction for composition roots.
- **Public API (M2 skeleton):** `Redacted<T>`.
- **Allowed deps:** internal: none; only `apps/*` may depend on it (F9) (`docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** a `Redacted` value never prints its content.
- **Tests:** `cargo test -p emza-telemetry`.
- **Filled by:** M2-T08 (tracing setup) (`docs/delivery/runs/M2/break-task.md`).
