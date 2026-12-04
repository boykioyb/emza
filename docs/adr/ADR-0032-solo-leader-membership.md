# ADR-0032: Solo leader and membership

- **Status:** proposed (awaiting the owner; the Q6 and Q10 defaults from `docs/delivery/runs/M3/plan.md` section 10.2 apply while the owner has not answered: no `project.vault_id` binding in M3; the bot definition can be renamed during onboarding, with the default name taken from the catalog). No code follows this ADR yet.
- **Owner:** TL · decided by: owner, through the parent session
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M3/plan.md` sections 3 (M3-04), 5.4, 6.2, 8.1 (G3-8); `docs/architecture/domain.md`; tasks M3-T05, T06, T15, T26 in `break-task.md`.
- **Partly supersedes:** [ADR-0024](ADR-0024-project-minimal-in-m2.md): its "Leader, membership, vault, permissions: still M3" part becomes the decision here (Leader and membership; vault is still **not** in M3, per Q6). The other ADR-0024 parts are unchanged.
- **Ends:** the temporary exception in item 8 of [ADR-0027](ADR-0027-no-child-threads-in-ui.md) (the bot name and avatar written in one place in `apps/desktop`, expiring when M3 has a project Leader). The exception closes when M3-T26 is merged.
- **Related:** [ADR-0029](ADR-0029-provider-session-pool.md), [ADR-0030](ADR-0030-sdk-additive-extension.md) (`native_session`), [ADR-0031](ADR-0031-account-profile-isolation.md), [ADR-0018](ADR-0018-schema-migration-conventions-run2.md) (migration conventions).
- **Unchanged:** the existing `project.*`, `group.*`, `thread.*` wire; the "Leader took this thread" row remains a display convention (ADR-0027 item 7), only its data source changes.

## Context
- `domain.md`: the Primary Leader must reference an active membership of the project; solo has one membership, no team; "Live definition references resolved to immutable run snapshot". Teams and multiple memberships only arrive in M4.
- Today the bot name is the constant `NAME = "Leader"` in `apps/desktop/src/chat/bot.rs`, read in `chat/view.rs`, `chat/head.rs` and the shell's empty-state sentence. Project rules forbid hardcoding roles/providers/models.
- The minimal v4 project (ADR-0024) only has an id, a title, timestamps and activity. Threads have no provider, account or model column. The daemon chooses one provider at startup (ADR-0029).
- Without a Leader there is no way to know which provider, account or model to run with.

## Options

| # | Option | Pros | Cons |
|---|---|---|---|
| A | **`bot_definition` + `membership` + `project.primary_leader_membership_id`** from M3, using only one membership | Matches the `domain.md` model; M4 extends it without changing column meanings; runs carry an explicit snapshot | Two more tables and a `project` rebuild in M3 for a single bot |
| B | `leader_provider`, `leader_account`, `leader_model` columns directly on `project` | One small migration | M4 must change their meaning or drop them; multiple Leaders or handoff break it |
| C | Keep the constant in code, choose the provider through env | No migration | Fails G3-8 (no bot name constant); nowhere to bind an account |

## Decision
Choose **A**.
1. **Tables (proposed):**
   - `bot_definition(id, name, provider, default_model, avatar_key, version)`;
   - `membership(id, project_id, bot_definition_id, role, created_ms)`;
   - column `project.primary_leader_membership_id`, nullable until onboarding creates it.
   A solo project has **one** membership with role `leader`, **no** team. Constraints: the Primary Leader references an active membership of **that same project**; a solo project never has two Leaders.
2. **Accounts are not in `bot_definition`** (accounts are independent of bots, ADR-0031). The membership chooses the account: column `membership.account_id` (settled at integration 20, item 10). **No** tokens or credential references go into `bot_definition`.
3. **`thread_session(thread_id, membership_id, native_session, bound_ms)`**, indexed by thread: keeps the provider session's native id for resume (ADR-0030's `SessionBound`). Two rows for the same (thread, membership) are not allowed yet.
4. **Immutable run snapshot:** every run carries the provider, account, model and bot name **at run time**. Changing the Leader or renaming the bot does not rewrite history. The storage form is settled at integration 20, item 11.
5. **No Leader means the thread does not run;** the UI leads to onboarding. Sending a message in a project without a Leader returns a typed error, never a guessed provider.
6. **The `dev`/`test` channels seed a Leader using `mock`** so `scripts/dev-desktop.sh` and e2e keep running, clearly marked as a seed in the data and the UI. The `stable` channel seeds no Leader.
7. **The UI reads from data:** the name and avatar of bot messages and of the "Leader took this thread" row come from the project's primary leader membership. After M3-T26, `rg` finds no hardcoded "Leader" in `apps/desktop/src/chat/bot.rs` (G3-8). "Leader" as a **role** and UI labels go through localization keys ([ADR-0033](ADR-0033-localization.md)); the bot definition's default name comes from the catalog, not a constant.
8. **Existing data:** existing projects upgrade with a null `primary_leader_membership_id`; no Leader is created automatically. Onboarding creates the bot definition and membership and binds them.
9. **M4 extensions** (teams, multiple memberships, handoff) **do not change the meaning** of the columns above.

### Settled at integration 20 (parent session, 2026-12-04)
Items 2 and 4 left two points open; they are settled before coding M3-T05/T06 so the migration does not have to be rewritten.

10. **The membership → account link.**
    - **Column:** `membership.account_id TEXT NULL REFERENCES account(id)`, no cascade. `account` exists from M3-T04, before M3-T05, so the foreign key can be declared when the table is created.
    - **When it may be null:** only when the package manifest declares that the package needs no account (the mock, `dev`/`test` channels). For packages that need an account (`emza/claude-code`, `emza/codex`) with a null `account_id`:
      - `leader.set` refuses with the typed error `account_required`;
      - `run.start` also refuses with `account_required` and does not spawn. Reason: spawning without `CLAUDE_CONFIG_DIR`/`CODEX_HOME` makes the CLI fall back to the machine owner's default profile, i.e. real credentials and real cost, contradicting ADR-0031 and the owner's cost gate. This gate is part of M3-T05 and M3-T15 acceptance and **must exist before** real provider packages are merged.
    - **Removing an account used by a membership:** refused with the typed error `account_in_use`. Removing an unused account deletes the record as in ADR-0031 item 8. Run history is not lost because the snapshot (item 11) stores values, not references. This error appears on the wire in M3-T11.
    - **Model:** M3 takes `bot_definition.default_model`; membership has no model override column yet (M4 if needed).
11. **Run snapshot: its own table, storing values.**
    - **Table:** `run_snapshot(run_id TEXT PRIMARY KEY REFERENCES run(id), package_id TEXT NOT NULL, package_version TEXT, account_id TEXT, model_id TEXT, bot_name TEXT NOT NULL, membership_id TEXT, created_ms INTEGER NOT NULL) STRICT`.
    - **No foreign keys to `account`, `membership`, `bot_definition`:** the snapshot keeps run-time values, so changing or removing those rows does not touch history. `account_id` and `membership_id` are only lookup values; if the lookup finds nothing, the UI shows "removed".
    - **No account label stored.** Labels are user-typed text and may contain an email. When the UI needs a label it looks it up by `account_id`, showing "removed" once removed. As a result nothing in this table needs to go through the redactor (M3-T09).
    - **Immutable:** a `BEFORE UPDATE ON run_snapshot` trigger stops with `RAISE(ABORT)`. There is no trigger blocking DELETE, so a future thread deletion path can still clean up.
    - **Optional at the storage layer:** a run without a snapshot row is an old run (before the migration) or a run inserted directly by a test, and the UI shows **Unknown**. The runtime **must** write the snapshot in the same transaction that creates the run from M3-T15. This keeps the existing `RunService` and storage tests green (the ADR-0028 item 2 gate floor).
    - **Thread deletion:** there is no thread delete command yet (checked when settling: no `DELETE FROM run` in `crates/storage`), and v1's `run.thread_id` does not cascade. When a thread deletion path exists, it must delete `thread_session` and `run_snapshot` in the same transaction, with tests. M3-T06 adds no delete command.
12. **Migration numbers:** expected v11 account (M3-T04), v12 leader (M3-T05), v13 `thread_session` with `run_snapshot` (M3-T06). These numbers are **not official** until run 2's v10 is merged and R2-44 confirms no schema step is needed. Real numbers are assigned at merge, per the single storage writer rule.

## Consequences
- **Migrations** (v11 onwards, **numbers assigned at merge**, sequential; each step with its `persistence.md` tests in the same commit, ADR-0028 item 3):
  - M3-T05: `bot_definition`, `membership`, `project.primary_leader_membership_id`. SQLite cannot add an FK to an existing table, so `project` may be rebuilt as in v4, using the `rebuilds_tables` runner (ADR-0024 item 4). This task only merges after M3-T04 (account) has taken the preceding number.
  - M3-T06: `thread_session` and `run_snapshot` (item 11).
  - One-way for old binaries like v4 (ADR-0024 item 12): the machine owner copies `~/.emza/emza.sqlite` before the first run of a build with a new migration.
- **Wire:** commands to read and create Leaders and bot definitions in M3-T11, with round-trip fixtures in the same commit.
- **Code:** `crates/application/src/leader.rs` (new), `crates/storage`, the runtime choosing the session by Leader (M3-T15), UI (M3-T26).
- **Older ADRs:** add a "see ADR-0032" line to the status of ADR-0024 and ADR-0027.
- **Tests:** upgrade from a DB with data; correct foreign keys; old projects have a null `primary_leader`; a solo project never has two Leaders; the old test forbidding "Leader" in empty threads (`t14_s3_10`), already rewritten in ADR-0027, now reads the name from data.
- **Non-goals:** teams, bot definitions reused across projects, multiple Leaders, handoff (M4); binding a vault to a project (Q6); per-membership permissions.

## Rollback
Before real data exists: revert M3-T05/T06/T15/T26 and restore the bot name constant; nobody reads the new tables. The migration is one-way for old binaries (as in ADR-0024 item 12), so data rollback relies on the machine owner's DB copy, not on a `down` step. Whether there is a `down` is decided by M3-T05.

## Unknown
- ~~Where the membership → account link lives and the shape of the run snapshot table~~: settled in items 10 and 11 (integration 20).
- Whether `project` must be rebuilt or only `ALTER TABLE ADD COLUMN` (SQLite cannot add an FK to an existing table): settled in M3-T05 after reading the `rebuilds_tables` runner.
- Q10: whether the Leader's display name can be renamed in M3 or waits for M4: renaming allowed by default; the owner has not answered.
- Q9: the Batch 13 wording table (default project title "Emza", labels) is still awaiting approval (ADR-0024 item 5).
- Real migration numbers: depend on whether all of run 2 (R2-21 v8, R2-42 v9, R2-32 v10) is merged.
