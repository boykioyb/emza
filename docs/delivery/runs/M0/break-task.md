# M0 — Break task

| ID | Task | Owner | Depends | Output | Acceptance | Non-goals |
|---|---|---|---|---|---|---|
| M0-T01 | Audit requirements + traceability (requirements ↔ architecture ↔ backlog ↔ milestones); conflicts, gaps, open questions | BA-1 | — | runs/M0/audit-requirements.md | Every requirement has a trace ID; the conflict/gap list has severities and proposals | Rewriting requirements |
| M0-T02 | ADRs: move open ADRs to proposed (context, alternatives, trade-offs, expected decision, POC needed to close) + module & milestone dependency graph + proposed architecture skeleton + review of boundaries/naming/data/protocol | TL | T01 (in parallel, final cross-check) | docs/adr/ADR-*.md, docs/architecture/dependency-graph.md, runs/M0/architecture-skeleton.md | No critical decision lacks an owner/POC; the graph has no cycles; Rune/provider upstream has source links | Scaffolding crates, pinning the toolchain |
| M0-T03 | Threat model (STRIDE: assets, trust boundaries, provider CLI, plugins, vault, remote nodes, sandbox) | Security | — | docs/architecture/threat-model.md | Every threat has a mitigation + a verifying POC/test (mapped to P08/P12/P13/P14) | Real pen-testing |
| M0-T04 | Version candidates (Rust, Rune, SQLite crate, PTY, IPC/RPC, provider CLIs) + test hardware/platform matrix | DevOps | — | runs/M0/version-candidates.md, runs/M0/test-hardware.md | Every candidate has an upstream link, check date, licence, maturity; unchecked = UNKNOWN | Pinning versions, installing |
| M0-T05 | POC acceptance + fixtures + M1 run order for P01–P16 | QA-1 | T02, T04 (cross-check) | docs/poc/fixtures.md, runs/M0/test-checklist.md | Every P has measurable pass/fail, fixtures, environment, evidence format; critical Ps are marked | Running POCs |
| M0-T06 | Map the engineering checklist (review-checklist + gates) into the backlog | BA-2 | — | runs/M0/engineering-backlog-map.md | Every MUST item maps to ≥1 backlog item/milestone | Changing MUST standards |
| M0-T07 | Independent review + gate summary | QA-2 reviews; PO summarises | T01–T06 | runs/M0/review.md, STATUS.md | Findings have severities; the exit gate is assessed PASS/FAIL with evidence | — |
