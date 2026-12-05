# M4 — Review

Under ADR-0016 #3 and ADR-0028, implementation reviews must record PASS/FAIL/BLOCKED verdicts, findings (severity + file:line + evidence + impact + fix), tests run, remaining risks, and next steps. `SUBMITTED` is not DONE.

No M4 implementation tasks had run at this point. The sections below provide a self-review of the **plan** and space for later reviews.

## 0. Plan self-review (2026-12-05, author: Devin)

**Verdict:** PROPOSED, independent owner/TL review pending. Commands were limited to reading documentation and repository state.

### 0.1 Items checked by inspection

| Item | Source | Notes |
|---|---|---|
| M4 scope and exit gate | `docs/delivery/milestones.md` | Copied without changing goals |
| Backlog coverage | `docs/delivery/backlog.md` | M4-01…M4-08 and M4-03a all map to tasks |
| Scheduler/governance crates | `docs/architecture/dependency-graph.md` | Both are reserved for M4 and absent today |
| Goal/task/worker entities | `docs/architecture/domain.md` | Entity names/relations reflected in proposed schema |
| Adaptive execution rules | `docs/architecture/execution.md` | No mandatory per-task token cap; deterministic detection first |
| Audit/self-approval threat | `docs/architecture/threat-model.md` TC-T09-01a | Treated as hard gate before delegation |
| Real-provider dependency | `docs/architecture/dependency-graph.md` P07.real | Marked BLOCKED-USER rather than assumed |

### 0.2 Items that cannot be verified from documentation (Unknown)

- Whether the final merged M3 account/session-pool interfaces will match this plan without rework.
- Safe local worker concurrency beyond the two-worker exit-gate minimum.
- Real provider handoff quality, native resume portability, quota accuracy, and cost behavior.
- Whether git worktree cleanup can be made robust for every provider-spawned process without OS-specific sandboxing.
- Whether semantic goal-drift checking is useful enough to automate beyond deterministic evidence checks.

### 0.3 Known weaknesses for reviewers

1. The schema in plan.md is a design sketch, not yet an ADR-numbered migration contract.
2. M4 starts before M3 is merged; final integration must be rebased after M3 lands.
3. Worktree integration semantics may need an ADR once implementation reveals exact git boundaries.
4. Quota policy can be tested for provenance and scheduling behavior, but exact provider quota remains external/unknown.
5. UI scope is intentionally minimal; full workforce management UX may need M6 workbench integration.

## 1. TL / owner review
_Pending._ Confirm Q1–Q6 defaults, local-only scope, initial worker concurrency, and whether M4 implementation may proceed in parallel with open M3 PRs.

## 2. Security review
_Pending._ Must review audit enforcement, delegation policy, worktree path isolation, approval payload redaction, and the conditions under which delegation is enabled.

## 3. Per-task review

Template:

```
### M4-Txx — <title> (<reviewer>, <date>)
Verdict: PASS | FAIL | BLOCKED | PROVISIONAL-mock
Tests run: <command> → exit <n>, <pass/fail counts>
Data type: real | schema | handwritten mock | sentinel | synthetic
Finding: <ID> · <Major|Minor|Info> · <file:line> · <evidence> · <impact> · <fix>
Remaining risks:
Next steps:
```

| Task | Review | Verdict | Open findings |
|---|---|---|---|
| M4-T00…T33 | pending | — | — |
