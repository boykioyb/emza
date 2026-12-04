# ADR-0016: Delivery order exception — a vertical UI slice on the mock provider before closing M1

- **Status:** proposed · no POC needed · time-boxed exception
- **Owner:** TL · decided by: owner, through the PO (assignment 92b6eb48)
- **Date:** 2026-12-01
- **Sources:** STATUS.md "2026-12-01 15:50 — Owner decision"; `docs/architecture/dependency-graph.md` §2 (milestone gates); `docs/delivery/runs/M1/plan.md` (exit gate); `docs/engineering/repository-layout.md`; `docs/engineering/review-checklist.md`; `docs/ui/slice-1-screens.md` (Design)
- **Expiry / review:** at the M2 exit gate, or earlier if A-IME fails or a new Major security finding touches the slice

## Context
The owner finds reviews too blocking and wants to prioritise UI and features. Three current rules slow this down:

1. **Milestone gates.** M2 depends on M1 (`milestones.md`; the `M2: M1 ADR-0004 …` line in `deps required`). M1 is not closed: the P04 adapter, P05, P12 (deferred), P15, P16-F02/F04 are still open; P01 IME is still BLOCKED because it has not been checked by hand.
2. **Blocking QA review.** Every M1 task needs QA to reread the evidence and rerun at least one command before it counts as done (`runs/M1/break-task.md`).
3. **Layout by milestone.** The native shell and group/thread/chat/composer/streaming belong to M3 (M3-01, M3-05, M3-06). `repository-layout.md` forbids "empty crates just to match the diagram", while the brief asks for a skeleton so Dev-7 and Dev-8 can start right away.

## Options

| # | Option | Pros | Cons |
|---|---|---|---|
| A | Keep as is: close M1 before working on M2 | Follows the process | UI cannot start, contrary to the owner's decision |
| B | Edit `deps required` so M2 does not need M1 | check-graph reflects reality | Permanent policy change; loses the edge protecting M2 from unfinished POCs |
| **C** | **Time-boxed exception: M2 may *start* and the M3 slice is pulled forward running on the mock; the M2/M3 *exit gates* are unchanged** | No policy or graph change; reversible; security blocks stay | Rework may be needed if open POCs give bad results (especially P01 IME) |

## Decision (proposed): C

1. **M1 does not block *starting* M2/M3.** Tasks in `runs/M2/break-task.md` open immediately. The P04 adapter, P05, P15, P16-F02/F04 run in parallel. P12 is deferred (`docs/poc/results/P12.md`).
   - The M2 *exit gate* still needs M1 closed and the ADRs in `deps required`.
   - `dependency-graph.md` is unchanged, so check-graph still exits 0 as before.
2. **Pulled forward into M2, mock only:** native shell (M3-01), group/thread/chat/composer (M3-05), streaming + interrupt + minimal inspector (M3-06), per `docs/ui/slice-1-screens.md` S1–S6.
   - `design-system` and `desktop` are created right away in M2.
   - Real providers, accounts, onboarding (M3-02/03) and real resume stay in M3.
3. **QA review no longer blocks.** The blocking gate is the deterministic check set in `scripts/ci-local.sh`: fmt, check, `clippy -D warnings`, test, doctest, `xtask check-architecture` with its self-test, check-graph with its self-test.
   - A failing gate means no merge.
   - QA (Dev-6, Dev-5) reviews afterwards. QA findings become new tasks and do not block closed tasks, **except** Major security findings (item 4).
   - TL review per `review-checklist.md` still happens but does not block on Minor/Nit findings.
4. **Major security findings still block the related features.**
   - An open Major/High finding about secrets, egress, sandboxing, credentials, plugin↔DB or permissions means any feature touching it must be **off** (not enabled in any build/profile) until it is fixed and Security confirms.
   - The slice currently touches **no** open finding, because it only uses the mock provider, runs no real CLI, has no egress, no external side effects and no credentials:
     - P16-F02/F04 (proxy) belong to egress and the browser;
     - P07 F1/F3 belong to checkpoints (M4);
     - P08 sandbox belongs to real CLIs.
   - Any task that connects a real provider, opens the network or runs shell commands must go through Security first.
5. **Skeleton crates (exception to "no empty crates").** Every crate in the workspace must:
   - have minimal real content with tests once it has logic;
   - have a README stating its purpose, public API, allowed deps, invariants, tests and the task that will fill it.

   `xtask check-architecture` checks the README and `[lints] workspace = true`. Any crate still without a filling task at M2 exit must be deleted.
6. **Unchanged:** every MUST standard on secrets, egress and credentials; dependency graph rules F1–F11; no hardcoded providers/models; plugins do not access the DB; the mock is never a production fallback (ADR-0015 #7); no claims about resume, quota, usage or sandboxing before verification, Unknown shown clearly.

## Consequences
- **Gained:** Dev-7 and Dev-8 start the UI immediately on a workspace that builds. Backend works in parallel through ports. The deterministic gate runs in under 2 minutes on a dev machine and needs no human approval.
- **Lost:** no independent review layer before merge (except security). Logic bugs may slip through until QA reviews later. Offset by mandatory tests and contract fixtures per task.
- **Biggest risks:**
  - P01 IME (Telex/VNI/Hiragana) has not been checked by hand. If A-IME fails, the Rune composer is blocked: per CLAUDE.md an ADR must be written and options proposed, **not** a silent switch to a web stack (ADR-0001, needs user approval).
  - Checking A-IME by hand is task M2-T00, top priority, before Dev-7 builds the composer (M2-T13).
- **Rework may happen** when P04 or P05 changes the provider contract. Mitigation: the UI depends only on `emza-protocol`, the mock goes through the SDK contract, capabilities are tri-state (`unknown`).

## Reversal
- Dropping the exception returns to the previous M1 process. M2 code is kept because the graph and rules are unchanged.
- No data migration needs rolling back: the slice only uses a local dev DB.

## Evidence
- `docs/delivery/runs/M2/evidence/ci-local-20261201.txt` (skeleton: 9/9 gates as expected).
- `docs/delivery/runs/M2/review.md`.
