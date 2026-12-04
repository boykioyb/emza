# emza-protocol

- **Purpose:** wire DTOs `emza.v1` for the UI ↔ core slice contract (`docs/ui/slice-1-screens.md` §9).
- **Public API (M2-T02):** `EventEnvelope` (`event_id`, `run_id`, `seq`, `occurred_at` + flattened `Event`), `Event` (payload, tagged `type`), `ErrorBody{code,message,retryable}`, `Capabilities{interrupt,steer,queue,resume}`, `Command`, `UsageSource`, `error_code`, `is_rfc3339_utc`, `PROTO_VERSION`, `MAX_FRAME_BYTES`. `system.health` (contract 13, ADR-0019, `health.rs`): `SystemCommand::Health`, `Health`, `HealthPhase`, `ProviderHealth`, `HEALTH_MAX_BYTES`; the ack carries `AckResult::health`. A value not known is absent, never 0.
- **Fixtures:** `tests/fixtures/*.json` (see `tests/fixtures/README.md`). Only add fixtures. Existing files are immutable.
- **Allowed deps:** internal: none (F1); external: serde (`docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** additive changes only; unknown event types decode to `Event::Unknown`; missing usage stays `None`, never 0; never serialize domain types directly.
- **Tests:** `cargo test -p emza-protocol`.
- **Dedupe:** at-least-once delivery. The consumer deduplicates by `(run_id, seq)`.
- **Filled by:** M2-T02 (`docs/delivery/runs/M2/break-task.md`).
