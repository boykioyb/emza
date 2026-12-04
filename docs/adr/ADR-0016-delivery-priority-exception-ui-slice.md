# ADR-0016: Delivery order exception — vertical UI slice on a mock provider before M1 closes

- **Status:** proposed · no POC required · time-limited exception
- **Owner:** TL · Decision maker: owner, through the PO (assignment 92b6eb48)
- **Date:** 2026-12-01
- **Sources:** STATUS.md "2026-12-01 15:50 — Owner's decision"; `docs/architecture/dependency-graph.md` §2 (milestone gates); `docs/delivery/runs/M1/plan.md` (exit gate); `docs/engineering/repository-layout.md`; `docs/engineering/review-checklist.md`; `docs/ui/slice-1-screens.md` (Design)
- **Expiry / review:** at the M2 exit gate, or earlier if A-IME fails or a new Major security finding affects the slice

## Context
The owner considers review too restrictive and wants to prioritize the UI and features. Three current rules slow that work:

1. **Milestone gate.** M2 depends on M1 (`milestones.md`, row `M2: M1 ADR-0004 …` in `deps required`). M1 is still open. P04 adapter, P05, P12 (deferred), P15, and P16-F02/F04 remain open. P01 IME remains BLOCKED pending manual checks.
2. **Blocking QA review.** Every M1 task requires QA to review the evidence and rerun at least one command before it is considered complete (`runs/M1/break-task.md`).
3. **Layout by milestone.** The native shell and group/thread/chat/composer/streaming belong to M3 (M3-01, M3-05, M3-06). `repository-layout.md` prohibits "empty crates created solely to match the diagram", while the brief calls for a skeleton so Dev-7 and Dev-8 can start immediately.

## Alternatives

| # | Option | Pros | Cons |
|---|---|---|---|
| A | Keep the current order: close M1 before starting M2 | Follows the process | UI work cannot start yet, contrary to the owner's decision |
| B | Change `deps required` so M2 does not require M1 | check-graph reflects the new requirements | Permanent policy change that removes the dependency protecting M2 from incomplete POCs |
| **C** | **Time-limited exception: allow M2 to *start* and bring forward an M3 slice that runs on a mock. Keep the M2/M3 *exit gates*** | Preserves policy, the graph, and the security gate, and remains reversible | Potential rework if open POCs produce unfavorable results (especially P01 IME) |

## Proposed decision: C

1. **M1 does not block *starting* M2/M3.** Open the tasks in `runs/M2/break-task.md` immediately. Run P04 adapter, P05, P15, and P16-F02/F04 in parallel. P12 is temporarily deferred (`docs/poc/results/P12.md`).
   - The M2 *exit gate* still requires M1 closure and the ADRs in `deps required`.
   - `dependency-graph.md` stays as it is, so check-graph still exits 0.
2. **Bring forward to M2, on the mock only:** native shell (M3-01), group/thread/chat/composer (M3-05), and streaming + interrupt + a minimal inspector (M3-06), per `docs/ui/slice-1-screens.md` S1–S6.
   - Create `design-system` and `desktop` in M2.
   - The real provider, accounts, onboarding (M3-02/03), and real resume remain in M3.
3. **QA review is no longer a gate.** The blocking gate is the deterministic suite in `scripts/ci-local.sh`: fmt, check, `clippy -D warnings`, test, doctest, `xtask check-architecture` with its self-test, and check-graph with its self-test.
   - Merge only if the gate passes.
   - QA (Dev-6, Dev-5) reviews afterward. QA findings become new tasks and do not block closed tasks, **except** Major security findings (item 4).
   - TL review under `review-checklist.md` still takes place. Minor/Nit findings are non-blocking.
4. **Major security findings still block affected features.**
   - If a Major/High finding remains open for secrets, egress, sandboxing, credentials, plugin↔DB access, or authorization, any affected feature must be **disabled** in all builds and profiles until the fix is complete and Security confirms it.
   - The slice currently **does not** touch any open finding because it uses only a mock provider, runs no real CLI, has no egress or external side effects, and uses no credentials:
     - P16-F02/F04 (proxy) concern egress and the browser;
     - P07 F1/F3 concern checkpoints (M4);
     - P08 sandboxing concerns the real CLI.
   - Any task that connects to a real provider, enables network access, or runs shell commands must go through Security first.
5. **Crate skeletons (exception to "no empty crates").** Each workspace crate must:
   - contain a minimal working implementation, with tests when it contains logic;
   - have a README describing its purpose, public API, allowed deps, invariants, tests, and the task that will flesh it out.

   `xtask check-architecture` checks the README and `[lints] workspace = true`. Remove any crate that still lacks a task to flesh it out at M2 exit.
6. **Requirements that still apply:** all MUST standards for secrets, egress, and credentials, rules F1–F11 of the dependency graph, the ban on hardcoding providers/models, the prohibition on plugin DB access, and the rule that a mock can never be a production fallback (ADR-0015 #7). Make claims about resume, quota, usage, or sandboxing only after verification, and display Unknown clearly.

## Consequences
- **Benefit:** Dev-7 and Dev-8 can start UI work immediately in a buildable workspace. Backend work proceeds in parallel through ports. The deterministic gate runs in under 2 minutes on the dev machine and requires no reviewer.
- **Cost:** Independent pre-merge review is removed except for security. Logic errors may go undetected until QA reviews afterward. Required tests and contract fixtures for each task help mitigate this.
- **Biggest risk:**
  - P01 IME (Telex/VNI/Hiragana) has not been checked manually. If A-IME fails, the Rune composer is blocked. CLAUDE.md requires recording an ADR and proposing options, with **no** silent switch to a web stack (ADR-0001, user approval required).
  - The manual A-IME check is M2-T00, the highest-priority task, before Dev-7 works on the composer (M2-T13).
- **Rework is possible** if P04 or P05 changes the provider contract. Mitigation: the UI depends only on `emza-protocol`, the mock uses the SDK contract, and capabilities are tri-state (`unknown`).

## Reversal
- Removing the exception restores the original M1 process. M2 code can be kept because the graph and rules are unchanged.
- No data migration needs rollback. The slice uses only a local dev DB.

## Evidence
- `docs/delivery/runs/M2/evidence/ci-local-20261201.txt` (skeleton: 9/9 gates met expectations).
- `docs/delivery/runs/M2/review.md`.
