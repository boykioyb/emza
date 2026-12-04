# Emza Master Specification
Baseline 2026-12-01 — design documents. As of that baseline, implementation had yet to begin and no POC had passed.

Emza is a local-first platform for autonomous AI teams, with support for remote operation and a design that accommodates distributed deployment. The Rust/Rune desktop app is the client. The Rust runtime runs locally, on a Mac Mini cluster, or in the cloud. Users assign goals to the Leader, who directs the workers.

## Getting started
1. Read CLAUDE.md, AGENTS.md and docs/product/requirements.md.
2. Read docs/delivery/milestones.md and docs/poc/plan.md.
3. Review the architecture and record ADRs and unverified assumptions. Build the MVP in stages.
4. Start with M0 and proceed through each milestone in order. Update STATUS.md with evidence and blockers.

## Index
- product: vision, requirements, scope, glossary.
- architecture: domain, runtime, provider, context, learning, governance, cluster, vault, security, plugins, settings, reliability.
- ui: design system, workspace, composer, workbench, settings.
- delivery: milestones, backlog, test strategy, DoD.
- poc: technical experiments and pass criteria.
- adr: decisions and open questions.

The user's requirements and the latest decisions take precedence over older proposals. The numeric thresholds, libraries, and UI in these documents are candidates for evaluation. Treat earlier UI demos as reference material only.

## v1.1 Engineering standards
See [Engineering index](docs/engineering/README.md), [Repository layout](docs/engineering/repository-layout.md), [Rust conventions](docs/engineering/rust-conventions.md), [CI](docs/engineering/testing-ci.md) and [DoD](docs/engineering/review-checklist.md). These are mandatory implementation baselines subject to documented POC/ADR decisions.
