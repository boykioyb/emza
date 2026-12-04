# ADR-0022: Parent thread – child thread, at most 2 levels

- **Status:** accepted (the owner chose "option B", 2026-12-02, through the parent session on behalf of the TL). The UI part is superseded by [ADR-0027](ADR-0027-no-child-threads-in-ui.md) (2026-12-03): the M2 UI does not create child threads; wire, storage and client are unchanged.
- **Owner:** TL · decided by: owner
- **Date:** 2026-12-02
- **Source:** owner request: create a thread (for example "02-12-2026") containing many child threads for the day's tasks; the bot can be chatted with in any thread. `quyet-dinh-session-cha.md` Lô 9.
- **Changes:** `docs/architecture/domain.md` (Group / Thread row), `docs/delivery/runs/M2/break-task.md` (Settled contract 8)
- **ADR numbers:** 0018–0021 are reserved by the run 2 plan.

## Context
- The sidebar is currently a flat list of threads in a group. The owner wants to group tasks by day: one "parent" thread with many "child" threads inside.
- Every thread already has its own runs, history and replay (T16c). Chatting in many threads needs no new runtime mechanism.
- The mock bot does not use context; shared context between parent and child is M3 work.

## Decision
1. **At most two levels.** A child thread (non-null `parent_id`) must have a root thread (`parent_id IS NULL`) as its parent. Child threads have no children. No deeper tree.
2. **Same group.** A child thread has the same `group_id` as its parent.
3. **One error, one sentence.** A missing parent, a parent that is a child thread, a parent in another group, a missing group, or a `parent_id` that is not a valid id all return `invalid_request` with **the same** sentence "invalid parent thread". The caller cannot tell which rule was violated (same spirit as the T16c scope rule: no oracle).
4. **Independent chat.** Runs, history and replay of each thread work as before. No context inheritance.
5. **Activity bubbles up.** When a child thread has activity (creation, `run.start`, messages), the parent's `last_activity_ms` = max(parent's, child's), in the same transaction. Time never goes backwards. On a tie, the parent comes before its child (then by id) so the day just worked on rises to the top together with its tasks.
6. **The DB enforces the invariants itself** with triggers (migration v3), not only code: every writer to the DB is blocked. `BEFORE INSERT` and `BEFORE UPDATE OF parent_id, group_id` triggers:
   - the parent must exist, be a root thread and be in the same group;
   - a thread that has children cannot become a child (prevents 3 levels);
   - a thread cannot be its own parent;
   - a thread's group cannot change if that would mismatch its parent's or children's group.
7. **Additive wire:** `thread.create{…, parent_id?}` and `ThreadSummary.parent_id?`, both `skip_serializing_if = none`, so every old frame and fixture is unchanged. `thread.list` returns roots and children flat with `parent_id`; the client builds the tree; the old limits and ordering are kept.
8. **Old daemons.** A daemon that does not know `parent_id` silently creates a root thread and returns a normal ack. The client compares `thread.parent_id` in the ack with the value sent; on mismatch it returns an `unsupported` error ("the daemon does not support child threads"), never treating it as success.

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
- **`DROP COLUMN` verified** with the SQLite bundled with rusqlite `=0.43.0` (bundled, **3.54.1**, supported since 3.35): it works even when the column has `REFERENCES`, as long as the indexes and triggers using the column are dropped first. Test: `rolling_back_v3_to_v2_…` (`crates/storage/tests/threads.rs`).
- **Rollback v3 → v2:** every child thread becomes a root thread (the parent–child relation is lost, no thread is lost); messages and runs are kept. Emergency use only, after a backup (`persistence.md`: no promised down migration when data is lost).
- **Numbering.** The run 2 plan also numbers migrations from v3; the final number is settled at merge time per run 2's `schema_step` rule.

## Consequences
- (Superseded by ADR-0027.) The sidebar (phase 2) builds the tree from the flat list; selecting a thread opens that thread's chat; "New child thread" calls `thread.create` with `parent_id`.
- Thread deletion does not exist yet (non-goal): there is no rule yet for "what happens to children when the parent is deleted".
- Moving a thread between parents (re-parenting) has no wire command yet; the DB allows valid moves (triggers) but there is no API.
- Risk: old clients (unaware of `parent_id`) see child threads as root threads in the flat list: accepted, because the old UI cannot create child threads.

## Evidence
`crates/storage/tests/threads.rs` (10 tests: triggers, one error one sentence, parent activity, atomicity, fresh v3 install, v2 → v3, rollback, a failed step keeps v2, ties); `crates/protocol/tests/fixtures.rs` (`two_level_threads`); `crates/client/tests/client.rs` (old daemon → `unsupported`); `crates/transport/tests/uds.rs`; `apps/server` (`wiring::tests::t16c`).
