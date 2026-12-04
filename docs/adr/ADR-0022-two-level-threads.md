# ADR-0022: Parent and child threads, up to 2 levels

- **Status:** accepted (the owner chose "option B" on 2026-12-02 through the parent session acting for TL). [ADR-0027](ADR-0027-no-child-threads-in-ui.md) superseded the UI portion (2026-12-03): the M2 UI does not create child threads. Wire, storage, and client behavior remain unchanged.
- **Owner:** TL · Decision maker: owner
- **Date:** 2026-12-02
- **Sources:** Owner request: create a thread (for example, "02-12-2026") containing multiple child threads for the day's work, with bot chat available in each thread. Batch 9 in `quyet-dinh-session-cha.md`.
- **Changes:** `docs/architecture/domain.md` (Group / Thread row), `docs/delivery/runs/M2/break-task.md` (Finalized Contract 8)
- **ADR numbering:** The run 2 plan reserved 0018–0021.

## Context
- The sidebar currently shows a flat list of threads in a group. The owner wants to group tasks by day with a "parent" thread and multiple "child" threads inside.
- Each thread already has its own runs, history, and replay (T16c). Chatting in multiple threads requires no new runtime mechanism.
- The mock bot does not use context. Shared context between parents and children is M3 work.

## Decision
1. **Two levels at most.** A child thread (non-null `parent_id`) must have a root thread (`parent_id IS NULL`) as its parent. A child cannot have children. Deeper trees are unsupported.
2. **Same group.** A child thread shares its parent's `group_id`.
3. **One error, one message.** A missing parent, a parent that is itself a child, a parent from a different group, a missing group, or an invalid `parent_id` all return `invalid_request` with **the same** message "invalid parent thread". Callers cannot tell which rule was violated (as with T16c's scoping rule, there is no oracle).
4. **Independent chat.** Each thread retains its own runs, history, and replay. It inherits no context.
5. **Surface active threads.** When a child thread has activity (creation, `run.start`, or a message), the parent's `last_activity_ms` is the maximum of the parent's and child's values, updated in the same transaction. Time never moves backward. On a tie, the parent sorts ahead of its children (before sorting by ID), so the most recently active day rises to the top with its tasks.
6. **The DB enforces the invariants** with triggers (migration v3), so they apply to all writers, including those outside the application. The `BEFORE INSERT` and `BEFORE UPDATE OF parent_id, group_id` triggers enforce:
   - the parent must exist, be a root thread, and belong to the same group;
   - a thread with children cannot become a child (avoiding 3 levels);
   - a thread cannot be its own parent;
   - a thread cannot change groups if this would separate it from its parent or children.
7. **Additive wire changes:** `thread.create{…, parent_id?}` and `ThreadSummary.parent_id?` both use `skip_serializing_if = none`, preserving old frames and fixtures. `thread.list` returns a flat list of roots and children with `parent_id`. The client builds the tree. Existing limits and sorting are retained.
8. **Older daemons.** A daemon that does not recognize `parent_id` silently creates a root thread and returns a normal ack. The client compares `thread.parent_id` in the ack with the value sent and returns `unsupported` ("the daemon does not support child threads") on mismatch. A mismatch is never treated as success.

## Schema (migration v3, on top of T16c's v2)
```sql
ALTER TABLE thread ADD COLUMN parent_id TEXT REFERENCES thread(id);
CREATE INDEX thread_by_parent ON thread(parent_id, last_activity_ms DESC, id);
CREATE TRIGGER thread_parent_insert BEFORE INSERT ON thread WHEN NEW.parent_id IS NOT NULL …;
CREATE TRIGGER thread_parent_update BEFORE UPDATE OF parent_id, group_id ON thread …;
-- down (v3 → v2)
DROP TRIGGER thread_parent_update; DROP TRIGGER thread_parent_insert;
DROP INDEX thread_by_parent; ALTER TABLE thread DROP COLUMN parent_id;
```
- **`DROP COLUMN` verified** with the SQLite version shipped with rusqlite `=0.43.0` (bundled, **3.54.1**, supported since 3.35). It works even when the column has `REFERENCES` if the index and triggers that use the column are removed first. Test: `rolling_back_v3_to_v2_…` (`crates/storage/tests/threads.rs`).
- **Rollback v3 → v2:** all child threads become root threads (parent-child links are lost, all threads are retained). Messages and runs are unchanged. Use only in an emergency, after backing up (`persistence.md` makes no guarantee of a down migration when data would be lost).
- **Numbering.** The run 2 plan also numbers migrations from v3. Set the final number at merge using the run 2 `schema_step` rule.

## Consequences
- (Superseded by ADR-0027.) The sidebar (phase 2) builds a tree from the flat list. Selecting a thread opens its chat. "New child thread" calls `thread.create` with `parent_id`.
- Thread deletion is a non-goal. There is no rule for what happens to children if a parent is deleted.
- There is no wire command to move a thread between parents (re-parent). The DB allows valid changes (enforced by triggers), but there is no API yet.
- Risk: older clients (unaware of `parent_id`) see child threads as root threads in the flat list. This is acceptable because the old UI cannot create child threads.

## Evidence
`crates/storage/tests/threads.rs` (10 tests: triggers, one error and one message, parent activity, atomicity, fresh v3 install, v2 → v3, rollback, preserving v2 on a failed step, tie handling); `crates/protocol/tests/fixtures.rs` (`two_level_threads`); `crates/client/tests/client.rs` (older daemon → `unsupported`); `crates/transport/tests/uds.rs`; `apps/server` (`wiring::tests::t16c`).
