# emza-client

- **Purpose:** client library for desktop and CLI: per-run cursor, gap detection, reconnect state.
- **Public API (M2 skeleton):** `SeqTracker`, `SeqCheck`. Thread list (contract 9): `Client::list_threads_page(group, before, limit)` sends one `thread.list` page; `ThreadPager` is the pure accumulator that follows `next_before` (stops on an empty page, a repeated cursor or 100 pages). `Client::list_threads` is the first page only. `system_health(socket, timeout) -> Result<Health, HealthError>` (contract 13): one short-lived connection per probe with a hard deadline, outside `Client`, for the supervisor (ADR-0019).
- **Allowed deps:** internal: `emza-protocol` only (F6) (`docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** a gap never advances the cursor; duplicates are dropped (at-least-once delivery).
- **Tests:** `cargo test -p emza-client`.
- **Filled by:** M2-T09 (`docs/delivery/runs/M2/break-task.md`).
