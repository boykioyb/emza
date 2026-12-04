# emza-application

- **Purpose:** use cases and ports for group/thread/message/run.
- **Public API:** `ports::{ThreadRepository, PortError, SessionCapabilities, Support}` and `provider::{ProviderSession, SessionEvent, UsageSource}`.
- **Allowed deps:** internal: `emza-domain` only; no Tokio, anyhow, SQL, Rune, wire types (`docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** ports return `PortError{code,message,retryable}` with a safe message; `Support::Unknown` is never read as supported. `Support` mirrors `emza-sdk` on purpose (F2 forbids application → sdk); plugin-host maps between them.
- **Tests:** `cargo test -p emza-application`.
- **Filled by:** M2-T03, M2-T05, M2-T07 (`docs/delivery/runs/M2/break-task.md`).
