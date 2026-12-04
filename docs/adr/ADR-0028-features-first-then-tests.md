# ADR-0028: Implement M2 run 2 and M3 features first, then test (time-limited exception)

- **Status:** accepted (owner, 2026-12-03) · expires when the M3 test phase ends or the owner withdraws it
- **Owner:** TL (parent session) · decision maker: owner
- **Date:** 2026-12-03
- **Sources:** owner: "spawn subagents using Sonnet, prioritize feature work, finish it all before testing, and complete M2 + M3"; `quyet-dinh-session-cha.md`, "Batch 23".
- **Exceptions to:**
  - `docs/engineering/testing-ci.md` and `review-checklist.md`: tests accompany changes;
  - "Blocking gates" in section 2 of `docs/delivery/runs/M2/plan.md`: each task has tests for its own acceptance criteria.
- **Requirements in force:** all other MUST requirements, including architecture, security, the ban on real credentials, and the ban on hardcoding.

## Context
- M2 run 2 (supervisor, settings, vault ACL, package registry, CI, and exit gate assessment) has had a plan since 2026-12-02 ([run2/plan.md](../delivery/runs/M2/run2/plan.md)), but implementation has not started. M3 has no plan yet.
- The owner wants to move quickly:
  - implement features for both milestones first, then test;
  - have subagents running the Sonnet model write the code;
  - have the parent session review and merge the diffs.
- The run 2 plan used baseline `d99be2c`. Since then, v3, v4, and v5 have been used for child threads, projects, and attachments, so the migration number ledger must be reissued.

## Decision
1. **Order:**
   - implement M2 run 2 features in batches;
   - plan M3 (documentation only) in parallel with batch 1;
   - implement M3 after run 2 batch 2 has been merged;
   - finish with the **test phase**: acceptance tests for each task, negative security tests (R2-33, R2-45), mutation testing, the exit gate harness (R2-60, R2-61), and then M3 testing.
2. **Minimum requirements for every merge, without exception:**
   - `cargo fmt --check`;
   - `clippy -D warnings`;
   - build and check the workspace;
   - **all existing tests still pass**;
   - `check-architecture`, `check-ui-kit`, `cargo deny`;
   - `scripts/secret-scan.sh`;
   - omit the `Co-Authored-By` trailer.

   After each merge batch, the parent session runs the full `scripts/ci-local.sh`, `--check`, release check, and e2e `--real` on `m2/integration`.
3. **Work that cannot be deferred:**
   - each migration step includes the tests from `persistence.md` (fresh install, upgrade from the immediately preceding step, rejection of a newer DB, and interruption midway) in the same commit. Migrations are one-way, and discovering a defect late requires deleting all dev and e2e DBs;
   - new wire commands include round-trip fixtures in `crates/protocol/tests/fixtures`, as with all previous contracts.
4. **No task goes beyond SUBMITTED before the test phase.** `STATUS.md` explicitly records "implementation complete, acceptance tests pending".
5. **Contributors:**
   - subagents running the Sonnet model (chosen by the owner), with one worktree and one `m2/r2-<workstream>` branch per workstream;
   - ask the parent session before adding an external dependency (name, version, license, rationale);
   - use `boykioyb` as the commit author and do not push.
6. **Open run 2 questions:**
   - the owner answered Q1 with "complete M2";
   - for Q2 through Q15, use the defaults in `run2/plan.md` section 12;
   - for Q12 specifically, use `toml` 0.9.8, which was verified in P13, and omit `proptest`.
7. **Reissued migration number ledger.** Replaces table 6.2 in `run2/plan.md`. Merge in this order:

| Number | Task | Contents |
|---|---|---|
| v1 through v5 | released | threads and messages; `message.run_id`; child threads; projects; attachments |
| v6 | R2-01 | `schema_step` and the names of steps v1 through v5 |
| v7 | R2-02 | append-only `audit_event` |
| v8 | R2-21 | settings |
| v9 | R2-42 | package registry |
| v10 | R2-32 | vault and FTS5 |

8. **Limits subagents cannot override:** The following items are BLOCKED-USER, with defaults listed below.

| Item | Required | Default if unavailable |
|---|---|---|
| R2-52 off-machine CI (Q3) | Owner chooses repository hosting, public or private visibility, and a cost ceiling | R2-53 local gate only |
| R2-51 headless Linux (Q13) | Permission to download the container image | Do not download |
| M3 exit gate with a real provider | Owner authorizes running authenticated Claude Code or Codex and sets a cost ceiling | Adapters run only on the recorded fixtures from P02 and P03 |
| A-IME, VoiceOver, real window | A person to run the checks on the machine | No change |

   While those items remain outstanding, the actual end state is "implementation and tests complete" and M2 and M3 remain open.

## Consequences
- **Risk:** Defects surface later, in the test phase, when they cost more to fix.
  - The minimum merge checks in section 2 and the two non-deferrable items in section 3 reduce this risk.
  - Correctness defects must be addressed even if it delays delivery.
- **Review:** The parent session reviews each workstream's diff before merging. Independent QA review moves to the test phase.
- **Mutation testing and harness:** Run only in the test phase.

## Rollback
If the owner withdraws the exception, return to the process in which each task has its own tests. Keep merged code and add missing tests before marking tasks DONE.
