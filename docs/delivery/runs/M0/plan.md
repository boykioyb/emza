# M0 — Architecture review: plan
Owner: PO · Started: 2026-12-01 · Status: IN PROGRESS

## Goal
Audit all documentation and settle the foundational architecture decisions needed before the POCs, so M1 can run in order with no hidden critical decision.

## Scope
- In: audit of requirements/architecture/engineering docs; ADRs (open → proposed); dependency graph (modules + milestones); threat model; version candidates (not pinned); test hardware & POC fixtures; a proposed architecture skeleton (documentation, no code scaffolding); engineering checklist mapped into the backlog.
- Out: writing Rust code, creating crates/the workspace (M2), pinning the toolchain (M1), running POCs (M1), any external write, using real credentials.

## Sources (DoR — available)
README, AGENTS, CLAUDE.md, docs/product/*, docs/architecture/*, docs/engineering/*, docs/delivery/*, docs/poc/plan.md, docs/adr/decisions.md, docs/ui/*.

## Exit gate (from milestones.md)
1. No hidden critical decisions remain: every open ADR has a status + owner + which POC closes it.
2. The P01–P16 POC plan has measurable acceptance, fixtures, hardware and run order, and is reviewed.
3. M0 engineering gate: target tree, dependency allowlist, naming, data/protocol conventions reviewed; ADRs for conflicts; checklist mapped into the backlog.

## DoD
- Every deliverable in break-task.md exists, each task with evidence (file paths).
- review.md has an independent review (not by the author) of the ADRs, threat model and POC acceptance.
- Versions/APIs are only recorded once checked upstream (link + check date); unchecked ones are recorded as UNKNOWN.
- STATUS.md updated for M0 with evidence and blockers.
