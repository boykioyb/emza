# Emza Master Specification
Baseline 2026-12-01: design documents; no implementation or passed POC at that point.

Emza is a platform for autonomous AI teams: local-first, remote-capable and distributed-ready. The Rust/Rune desktop app is the client; the Rust runtime runs locally or on a Mac Mini cluster or in the cloud. Users give goals to the Leader instead of steering each worker.

## Getting started
1. Read CLAUDE.md, AGENTS.md and docs/product/requirements.md.
2. Read docs/delivery/milestones.md and docs/poc/plan.md.
3. Review the architecture; record ADRs and unverified assumptions. Do not code the whole MVP at once.
4. Carry out M0, then each milestone in turn; update STATUS.md with evidence and blockers.

## Index
- product: vision, requirements, scope, glossary.
- architecture: domain, runtime, provider, context, learning, governance, cluster, vault, security, plugins, settings, reliability.
- ui: design system, workspace, composer, workbench, settings.
- delivery: milestones, backlog, test strategy, DoD.
- poc: technical experiments and pass criteria.
- adr: decisions and open questions.

Precedence: the user's requirements and the latest decisions win over older proposals. Numeric thresholds, libraries and UI in these documents are candidates, not benchmark results. Earlier UI demos are not product code.

## v1.1 Engineering standards
See [Engineering index](docs/engineering/README.md), [Repository layout](docs/engineering/repository-layout.md), [Rust conventions](docs/engineering/rust-conventions.md), [CI](docs/engineering/testing-ci.md) and [DoD](docs/engineering/review-checklist.md). These are mandatory implementation baselines subject to documented POC/ADR decisions.
