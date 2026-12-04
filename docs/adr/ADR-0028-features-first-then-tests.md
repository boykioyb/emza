# ADR-0028: Feature code for M2 run 2 and M3 first, tests batched at the end (time-boxed exception)

- **Status:** accepted (owner 2026-12-03) · expires when the M3 test phase is done, or when the owner withdraws it
- **Owner:** TL (parent session) · decided by: owner
- **Date:** 2026-12-03
- **Source:** owner: "spawn subagents using sonnet, prioritise feature code first, test once everything is done, complete m2 + m3"; `quyet-dinh-session-cha.md`, "Lô 23".
- **Exception to:**
  - `docs/engineering/testing-ci.md` and `review-checklist.md`: tests go with the change;
  - "Blocking gate" item 2 of `docs/delivery/runs/M2/plan.md`: a task has tests for its own acceptance.
- **Unchanged:** every other MUST standard, including architecture, security, no real credentials and no hardcoding.

## Context
- M2 run 2 (supervisor, settings, vault ACL, package registry, CI, exit gate scoring) has had a plan since 2026-12-02 ([run2/plan.md](../delivery/runs/M2/run2/plan.md)) but no code yet. M3 has no plan yet.
- The owner wants speed:
  - feature code for both milestones first, tests later;
  - code written by subagents running the sonnet model;
  - the parent session reviews diffs and merges.
- The run 2 plan was written against baseline `d99be2c`. Since then v3, v4, v5 have been used for child threads, projects and attachments, so the migration number ledger must be reissued.

## Decision
1. **Order:**
   - M2 run 2 feature code, in waves;
   - M3 planning (docs only) in parallel with wave 1;
   - M3 code after run 2 wave 2 is merged;
   - finally the **test phase**: acceptance tests per task, negative security tests (R2-33, R2-45), mutation, the exit gate scoring harness (R2-60, R2-61), then the M3 test items.
2. **The floor for every merge, no exceptions:**
   - `cargo fmt --check`;
   - `clippy -D warnings`;
   - workspace build and check;
   - **every existing test stays green**;
   - `check-architecture`, `check-ui-kit`, `cargo deny`;
   - `scripts/secret-scan.sh`;
   - no `Co-Authored-By` trailer.

   The parent session runs the full `scripts/ci-local.sh`, `--check`, the release check and e2e `--real` on `m2/integration` after every merge wave.
3. **What may not be deferred to the end:**
   - every migration step comes with its `persistence.md` tests (fresh install, upgrade from the previous step, newer DB refused, step interrupted midway) in the same commit, because migration steps are one-way and a late-found bug forces deleting every dev and e2e DB;
   - new wire commands have round-trip fixtures in `crates/protocol/tests/fixtures`, like every previous contract.
4. **No task goes beyond SUBMITTED before the test phase.** `STATUS.md` states clearly "code done, no acceptance tests yet".
5. **Who does the work:**
   - sonnet-model subagents (the owner's choice), one worktree and one `m2/r2-<chain>` branch per chain;
   - adding an external dependency needs the parent session's approval first (name, version, licence, reason);
   - commits authored by `boykioyb`, no push.
6. **Run 2's open questions:**
   - Q1 is answered by the owner's "complete m2";
   - Q2 to Q15 take the defaults recorded in `run2/plan.md` section 12;
   - Q12 specifically uses `toml` 0.9.8 already checked in P13, no `proptest`.
7. **Reissued migration number ledger.** Replaces table 6.2 of `run2/plan.md`; merge in exactly this order:

| Number | Task | Content |
|---|---|---|
| v1 to v5 | shipped | threads and messages; `message.run_id`; child threads; projects; attachments |
| v6 | R2-01 | `schema_step` and the names of steps v1 to v5 |
| v7 | R2-02 | append-only `audit_event` |
| v8 | R2-21 | settings |
| v9 | R2-42 | package registry |
| v10 | R2-32 | vault and FTS5 |

8. **Limits subagents cannot pass:** the following items are BLOCKED-USER, with defaults.

| Item | Needs | Default until provided |
|---|---|---|
| R2-52 off-machine CI (Q3) | the owner chooses where the repo lives, public or private, a cost cap | local gate R2-53 only |
| R2-51 Linux headless (Q13) | permission to download container images | no download |
| M3 exit gate with a real provider | the owner allows running a logged-in Claude Code or Codex, with a cost cap | adapters only run on the recorded P02, P03 fixtures |
| A-IME, VoiceOver, real windows | a person checking on the machine | unchanged |

   Without these items, the real final state is "code done and tested", not "M2 and M3 closed".

## Consequences
- **Risk:** bugs surface late, in the test phase; fixing them then costs more.
  - Mitigated by the gate floor in item 2 and the two non-deferrable parts in item 3.
  - No correctness bug is skipped to keep the schedule.
- **Review:** the parent session reviews each chain's diff before merging. Independent QA review is batched into the test phase.
- **Mutation and harness:** only run in the test phase.

## Rollback
If the owner withdraws it, return to the process where every task has its own tests. Merged code is kept; tests are written to catch up before DONE.
