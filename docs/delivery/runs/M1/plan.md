# M1 — Technical POC: plan
Owner: PO · Started: 2026-12-01 · Status: IN PROGRESS (planning; POCs not run yet)

## Goal
Run P01–P16 in dependency order to get reproducible results for each POC, close or redirect the ADRs that need POCs, and pin the toolchain before M2 sets up the workspace.

## Scope
- In: M1-01..M1-06 (16 POCs, grouped by work package in backlog.md) + **M1-07** (pin the Rust/Rune toolchain, record the real lint/test/platform commands). POC code is throwaway code under `poc/Pnn-<slug>/` at the root, **not** a workspace crate, never imported by product crates. Results are recorded in `docs/poc/results/Pnn.md`.
- Out: Rust workspace/CI/xtask (M2-01, M2-01a, M2-01b), product UI, real providers needing accounts/spend (`P02.real`–`P05.real`, `P07.real` → BLOCKED-USER until M3), 2 real Mac Minis (`P11.remote`, `P12.remote` → BLOCKED-USER until M5), any external write, git init/push (start of M2).

## Sources (DoR — available, M0 conditional PASS 2026-12-01)
- Acceptance + run order: `docs/delivery/runs/M0/test-checklist.md` (the single source for scoring criteria), fixtures: `docs/poc/fixtures.md`, dependencies: `docs/architecture/dependency-graph.md` §2.4–§2.5 (check-graph script §3), threats: `docs/architecture/threat-model.md`, versions: `docs/delivery/runs/M0/version-candidates.md`, hardware: `runs/M0/test-hardware.md`, ADRs: `docs/adr/`.
- M0 follow-ups are done and checked on disk by the PO (STATUS.md 2026-12-01 ~15:00).

## Exit gate (milestones.md + PO decision F10)
1. 16/16 POCs have recorded, reproducible results (commands, OS/hardware/versions, redacted logs, expected/actual): PASS / PARTIAL / FAIL / BLOCKED-USER / PROVISIONAL-mock.
2. Critical POCs (P01 P02 P03 P04 P05 P08 P10 P11 P12): only **PASS** or **BLOCKED-USER + mitigation** (when missing resources only the user can provide). PARTIAL is not enough.
3. Non-critical POCs FAIL/PARTIAL/PROVISIONAL-mock/BLOCKED-USER: not blocking, but with an ADR update or backlog follow-up, and the capability stays off.
4. M1 engineering gate: Rust/Rune/toolchain pinned (M1-07); lint/test/platform matrix and sandbox checked; real commands recorded.
5. No unsafe capability enabled; no real credentials in fixtures/logs.
6. The check-graph script must exit 0 on the final M1 graph, and the independent review (QA-2) must return PASS.

## Run rules
- Order by wave (M0 test-checklist): **Wave 0** M1-07 toolchain · **Wave 1** P01 P08 P10 P14 · **Wave 2** P02 P03 P09 P13 P11 · **Wave 3** P04 P06 P15 P16 · **Wave 4** P05 P07 · **Wave 5** P12. A POC only starts once every POC it depends on has recorded results.
- Mocks are always PROVISIONAL and never close ADRs. No claims of hard token caps, sandbox, resume, quota or zero spend without measurement; unknowns are recorded as UNKNOWN.
- Failed POCs: record an ADR (change status/propose alternatives), never silently replace Rust/Rune with Electron/a web stack.
- No paid software, no spend, no real accounts. Installing free toolchains (rustup) is allowed.

## Defaults applied to the 8 decisions awaiting the user
Per the list already sent; M1 impact: #2 no test accounts/spend → `.real` BLOCKED-USER; #3 no 2 Mac Minis yet → P11/P12 run 2 processes on 1 machine, the remote part labelled PROVISIONAL; #8 runner → runs on the macOS dev machine, environment recorded.

## DoD
- break-task.md: every task has evidence (`docs/poc/results/Pnn.md` path + command + exit code).
- test-checklist.md (M1) filled in for 16/16 + M1-07.
- Related ADRs update their status from the results; `docs/adr/decisions.md` matches.
- review.md has an independent review; STATUS.md records commands, exit codes, changed files, blockers.
- M2–M8 estimates are made after M1 (milestones.md), not before.
