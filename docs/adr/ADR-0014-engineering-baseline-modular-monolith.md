# ADR-0014: Engineering baseline v1.1 — modular monolith + ports/adapters

- **Status:** proposed · no POC needed · to close at the M0 review (M0-T07), with enforcement by xtask/CI in M2-01
- **Owner:** TL
- **Sources:** decisions.md ("v1.1 proposed engineering baseline"), `docs/engineering/README.md`, `architecture-rules.md`, `repository-layout.md`, `rust-conventions.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** close before M2-01 (Rust workspace)

## Context
Baseline v1.1: modular monolith + ports/adapters, feature-based modules, a typed domain, separate wire DTOs, workspace lint/CI, crates created incrementally. The runtime must run independently of the UI, in local/remote/cluster mode. "Do not create empty crates just to match the diagram."

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Modular monolith, many crates by capability, ports in application, adapters in their own crates, composition root in `apps/*` | Boundaries checkable with `cargo metadata`; parallel compilation; one binary per role | Many crates → an xtask is needed to check the graph |
| B | One large crate split into modules | Simple at first | Boundaries cannot be enforced; compilation gets slower over time |
| C | Microservices | Independent scaling | Contradicts "no speculative microservices"; heavy operations for local-first |

## Proposed decision
1. **A**, as specified in `architecture-rules.md`. The dependency graph and prohibited dependency rules live in `docs/architecture/dependency-graph.md` (machine-readable). An xtask will check them in M2 using `cargo metadata --format-version 1`.
2. Crates are created per milestone once they have real content (plan in `docs/delivery/runs/M0/architecture-skeleton.md`), no bulk scaffolding.
3. Boundary exceptions must have an owner, a reason and a review date; recorded in ADR-0015 or a new ADR.

## Consequences
M2-01 must have the `check-architecture` xtask before adding a third crate. The graph in the docs and the actual graph must match (the xtask compares them; a mismatch → CI fails or the docs are updated in the same PR).

## POC to close
No POC needed. Evidence: the M0-T07 review accepts the graph; the M2 xtask runs on the real workspace, exit 0.
