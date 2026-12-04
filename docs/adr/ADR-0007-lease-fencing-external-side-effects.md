# ADR-0007: Leases, fencing, and external side effects

- **Status:** proposed · needs-POC — local: `P11`, `P12` (1 machine); remote: `P11.remote`, `P12.remote`
- **Owner:** TL · Proposed POC executor: Dev-2 (Backend)
- **Sources:** decisions.md (open ADR #7), `cluster.md`, `runtime-concurrency.md`, `protocol-events.md`, `persistence.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** split according to `dependency-graph.md` §2.1 (rework F01, 2026-12-01):
  - `ADR-0007` (local) closes before **M4** (local worker leases), with evidence from 1 machine.
  - `ADR-0007.remote` closes before **M5** (partition between real nodes), with 2 real Mac Minis.
  - Mock/PROVISIONAL evidence does not close the ADR.

## Context
The control plane is the sole authority for leases and task state. Fencing works only when the sink checks the token. Arbitrary shell commands and external APIs generally do not check it. If the outcome is unclear, do not retry blindly.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Lease + monotonically increasing epoch in the DB, with CAS on `(version, lease_epoch)` for every state write | Simple and correct for sinks controlled by Emza | Does not protect external sinks |
| B | A + effect journal (intent → dispatched → confirmed / unknown) + reconciliation before retry | Covers external side effects | Each integration needs a reconciler |
| C | Distributed lock service (etcd/Consul) | Industry standard | Adds infrastructure and conflicts with "no mandatory Redis/Kafka/K8s" |

## Trade-offs
B is the minimum needed to handle external side effects without adding infrastructure. C is too heavy for an MVP with a single control plane.

## Proposed decision
1. **B**. Grant leases atomically in the control plane DB. Epochs increase monotonically, only the current owner may renew, and all writes use CAS.
2. Classify sinks: (a) Emza sinks (DB, blob, event) must check the epoch, (b) idempotent external APIs → use a stable idempotency key per intent, (c) non-idempotent or unclear → journal and reconcile before rescheduling, and escalate `unknown` outcomes to a human or the Leader for a decision.
3. Partition: a node that cannot renew within the grace period stops initiating new sensitive actions and retains its checkpoint.
4. Node lost → mark unavailable → verify lease expiration → restore the checkpoint (ADR-0006) → reschedule → verify.
5. Clock: leases use the control plane's time. Tests use a fake clock.

## Consequences
Integration plugins (M10) must declare their idempotency category and provide a reconciler or operate under restrictions. Provide contract fixtures for stale leases and duplicate dispatch.

## POCs required for closure
| Part | POC (graph node) | Conditions | Gate |
|---|---|---|---|
| Local | `P11` (1 machine) | Control plane + 2 node processes: atomic lease grant, owner-only renewal, heartbeat, expiration under a fake clock | M4 |
| Local | `P12` (1 machine) | `kill -9`, simulated partition (`pfctl` or blocked loopback): reject writes with a stale epoch, recover, and reconcile an `unknown` effect without blindly retrying | M4 |
| Remote (`ADR-0007.remote`) | `P11.remote`, `P12.remote` | Heartbeat and leases between 2 real Mac Minis, a real network partition, rejection of stale leases, and reconciliation of an unclear side effect (`milestones.md:45–48`) | M5 |

M1 only requires the status of `P11.remote`/`P12.remote`: real evidence or `BLOCKED-USER` with a mitigation (soft dependency).
