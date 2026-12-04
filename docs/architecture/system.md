# System architecture
Rust workspace: apps/desktop, server, node, cli, supervisor; crates/domain, protocol, transport, runtime, scheduler, cluster, vault, storage, security, settings, plugin-host, workbench, design-system, governance, learning, maintenance; packages/providers, integrations, infrastructure, resources; sdk, deploy, tests.

```mermaid
flowchart TD
 D[Desktop Rune] -->|IPC or authenticated RPC| C[Control Plane]
 C --> V[Vault and durable DB]
 C --> S[Scheduler and policy]
 S --> N1[Node Mac Mini]
 S --> N2[Node Mac Mini or Linux]
 N1 --> P1[Provider CLI and tools]
 N2 --> P2[Provider CLI and tools]
 N1 --> O[Artifact and checkpoint storage]
 N2 --> O
```
Local mode co-locates components; remote uses same service contracts. UI never owns execution lifecycle. Rust daemon owns durable state, supervisor owns restart/update. Candidate Tokio, SQLx, Axum, tonic, rustls, Unix socket; verify Rune and dependencies. No mandatory Redis/Kafka/Kubernetes. Local SQLite single owner, server PostgreSQL optional when needed; no SQLite on shared NAS. Event bus bounded, durable events transactional with state/outbox; replay cursor, dedup, schema version, correlation, backpressure. Separate runtime, layout and view state. No direct plugin DB access.

Service contracts: ProjectService, GoalService, TaskService, ProviderService, VaultService, TerminalService, FileService, SettingsService, EventService, NodeService. Local and remote implementations same semantics; auth and policy at service boundary, not UI. Protocol version negotiation and capability discovery required.

## Detailed implementation layout
The target tree and dependency rules in `docs/engineering/repository-layout.md` and `architecture-rules.md` refine the initial crate list above (including application and telemetry). Create crates incrementally; no empty scaffolding. Engineering standards govern implementation boundaries.
