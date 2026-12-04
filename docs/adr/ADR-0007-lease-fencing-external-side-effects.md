# ADR-0007: Leases, fencing and external side effects

- **Status:** proposed · needs-POC — local: `P11`, `P12` (1 machine); remote: `P11.remote`, `P12.remote`
- **Owner:** TL · proposed POC executor: Dev-2 (Backend)
- **Sources:** decisions.md (open ADR #7), `cluster.md`, `runtime-concurrency.md`, `protocol-events.md`, `persistence.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** split per `dependency-graph.md` §2.1 (rework F01, 2026-12-01):
  - `ADR-0007` (local) closes before **M4** (local worker leases), with evidence on 1 machine.
  - `ADR-0007.remote` closes before **M5** (partition between real nodes), with 2 real Mac Minis.
  - Mock/PROVISIONAL results do not close the ADR.

## Context
The control plane is the single authority for leases and task state. Fencing only works when the sink checks the token; arbitrary shells and external APIs usually do not. An unclear result must never be retried blindly.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Lease + monotonically increasing epoch in the DB, every state write is a CAS on `(version, lease_epoch)` | Simple, correct for sinks Emza controls | Does not protect external sinks |
| B | A + an effect journal (intent → dispatched → confirmed / unknown) + reconciliation before retry | Covers external side effects | Every integration needs a reconciler |
| C | Distributed lock service (etcd/Consul) | Industry standard | Extra infrastructure; contradicts "no mandatory Redis/Kafka/K8s" |

## Trade-offs
B is the minimum needed for external side effects without adding infrastructure. C is too heavy for a single-control-plane MVP.

## Proposed decision
1. **B**. Leases are granted atomically in the control plane DB; monotonic epoch; only the current owner may renew; every write is a CAS.
2. Sink classes: (a) Emza sinks (DB, blob, event) must check the epoch; (b) idempotent external APIs → an idempotency key stable per intent; (c) non-idempotent/unknown → journal + reconcile before rescheduling, an `unknown` result goes to a human/the Leader to decide.
3. Partition: a node that cannot renew past the grace period stops new sensitive actions; it keeps its checkpoint.
4. Node lost → marked unavailable → verify the lease has expired → restore the checkpoint (ADR-0006) → reschedule → verify.
5. Clock: leases use the control plane's time; tests use a fake clock.

## Consequences
Integration plugins (M10) must declare their idempotency kind and provide a reconciler, or be restricted. Contract fixtures for stale leases and duplicate dispatch.

## POC to close
| Part | POC (node in the graph) | Condition | Gate |
|---|---|---|---|
| Local | `P11` (1 machine) | Control plane + 2 node processes: atomic lease grant, renewal only by the owner, heartbeat, expiry with a fake clock | M4 |
| Local | `P12` (1 machine) | `kill -9`, simulated partition (`pfctl` or blocking loopback): writes with an old epoch are rejected; recovery; `unknown` effects are reconciled, no blind retry | M4 |
| Remote (`ADR-0007.remote`) | `P11.remote`, `P12.remote` | Heartbeat/lease between 2 real Mac Minis; real network partition; stale leases rejected; unclear side effects reconciled (`milestones.md:45–48`) | M5 |

M1 only needs the status of `P11.remote`/`P12.remote`: real evidence, or `BLOCKED-USER` with a mitigation (soft edge).
