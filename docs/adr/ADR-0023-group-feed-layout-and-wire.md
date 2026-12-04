# ADR-0023: Group feed layout and the `group.list` wire

- **Status:** accepted; **item 1 superseded by [ADR-0024](ADR-0024-project-minimal-in-m2.md)** (real projects from M2), the other items unchanged; (the owner settled the MausBot-style layout 2026-12-02, through the parent session on behalf of the TL); wire and daemon done (backend lane), UI not yet
- **Owner:** TL · decided by: owner
- **Date:** 2026-12-02
- **Source:** `quyet-dinh-session-cha.md` Lô 12 (replaces Lô 10.3 and 11.2). Settled contract 10 in `docs/delivery/runs/M2/break-task.md`.
- **Changes:** `docs/architecture/domain.md` (Group / Thread row), `docs/architecture/dependency-graph.md` (external edge `emza-server → unicode-normalization`).
- **Related:** ADR-0022 (2-level threads, data unchanged); settled contract 9 (`thread.list` paging).

## Context
- The owner settled the layout: the sidebar lists **projects**; the main screen is a **feed of root threads as cards**; opening a thread replaces the main screen, and child thread cards are interleaved in the parent thread's chat stream. The tree sidebar (Lô 10.3) is cancelled.
- M2 has no Project entity yet. Existing data: `grp(id, title, created_ms)`, `thread(…, parent_id)`.
- Building the sidebar and feed needs: a list of groups with activity and thread counts; the root threads of a group; the child threads of a root thread; each card with its run count, child count and last run state.

## Decision
1. **Each group stands in for a project until M3.** When M3 has Projects, each project gets a default group and existing groups are assigned to it; the `group.*` wire keeps its meaning of "the sidebar unit". No Project table or column in M2.
2. **Three additive wire commands, `skip_serializing_if = none`:**
   - `group.list{before?, limit?}` → `groups: [GroupSummary]` + `next_before`;
   - `group.create{title}` → `group: GroupSummary`;
   - `thread.list` gains `kind` (`all` by default, `roots`, `children`) and `parent_id`; acks for `roots`/`children` carry `list_kind`.
3. **Why `kind` + echo, not two new commands (`thread.roots`, `thread.children`).** The lane spec asks for new modes on `thread.list`; one place for `before`/`limit`, frame budget and errors. The risk of this approach: an old daemon **ignores** `kind` and returns the old flat list, a perfectly valid ack. The guard: a new daemon always echoes `list_kind` for the two new modes; the client treats an ack to a `roots`/`children` request that does **not** echo the right kind as `unsupported` (even an empty list). `group.*` is different: an old daemon returns `invalid_request` "unknown command type" (already exists), and the client maps exactly that sentence to `unsupported`; content rejections from a new daemon ("invalid group title", "invalid cursor") are kept as is.
4. **Invalid combinations are one sentence.** Missing `group_id` for `roots`, missing `parent_id` for `children`, `parent_id` with `all`/`roots`, an unknown `kind`, a missing group or parent, a parent that is a child thread, a `group_id` different from the parent's group: all the same `invalid_request` "invalid list request". A missing group for `roots` is also an error (not an empty list): symmetric with an unknown parent for `children`, and it tells the UI its group list is stale. `all` mode is unchanged (an unknown group still yields an empty list).
5. **Ordering and cursors.**
   - Groups: `last_activity` descending (the latest activity of a thread in the group; `created_ms` if it has no thread), then `id` ascending. The cursor `<activity_ms>:<group_id>` is a **position** (the full sort key), as in contract 9: a group jumping up while pages are fetched may be missed, never duplicated.
   - Feed (`roots`, `children`): `created_ms` descending, then `id` **descending** (exactly the reverse of the displayed feed order, oldest on top, like T16c's `thread.history`). Cursor `<created_ms>:<thread_id>`. Creation time never changes, so no thread jumps past the cursor; the cursor is also checked against the creation time, so a real thread with the wrong creation time is also an unknown cursor.
   - Invalid cursors (unreadable, not pointing at a thread/group of this list, a thread of another group, the wrong root/child kind, or a cursor of another list): the same "invalid cursor". A flat-list cursor (three parts) cannot be read as a feed/group cursor (two parts) and vice versa.
6. **Card fields of `ThreadSummary`** (`created_at`, `last_activity_at`, `run_count`, `child_count`, `last_run_state`, all optional): present only for `roots`/`children` and in the `thread.create` ack. **`all` mode does not fill them** so its frames keep the size old clients were written for: an extra ~120 bytes per thread (calculated, not measured) would split a ~200-thread list that used to fit one frame into two pages, and old clients ignore `next_before`, silently losing threads. `None` means "not stated", not 0.
7. **`GroupSummary`:** `group_id, title, created_at, last_activity_at, thread_count` (root threads only), `latest_thread_title?` (the title of the root thread with the latest activity; child activity pulls the parent up, so it is always a root thread).
8. **`group.create`.** The daemon generates `group_id` = `g-<32 hex>` (same scheme as threads). The title is **NFC-normalised in the daemon** before checking: not empty after `trim`, not over `MAX_TITLE_BYTES` (512) **measured in NFC form** (NFC can be longer or shorter than the original). Every rejection reason is the same "invalid group title". Normalise rather than reject: different keyboards and IMEs send NFD, and rejecting would only push the error onto the user; the ack returns exactly what was stored. Titles are not unique. **`thread.create` thread titles are also NFC-normalised in the daemon with the same rules** (the parent session's suggestion, for consistency with groups; previously only the desktop applied NFC on send): stored, measured against the 512-byte limit and echoed in NFC form, with the same single error sentence "invalid thread title". The cost: **a new external edge `emza-server → unicode-normalization`** (already a workspace dependency used by the desktop; no new package, `Cargo.lock` gains one line), recorded in the `dependency-graph.md` allowlist, `check-architecture` exit 0.
9. **`thread.create` with a missing group still creates the group** (titled with the id itself), because the desktop's "general" bootstrap relies on it. Unlike child threads: never creates a group (ADR-0022).
10. **Page limits:** `group.list` default 100, max 256; feeds default 50, max 256; `thread.list` `all` stays 256/256 (contract 9). The 64 KiB frame is cut by bytes as for `thread.history`, one shared helper for all three (`server/paging.rs`).
11. **Performance, no index.** Rule set **before measuring**: if a page of any of the four shapes below exceeds 10 ms (release, 20,000 threads), add an index and migration v4. Measured: `group.list` (201 groups, 45,000 threads): 2.2 ms per page, slowest 4.6 ms; roots of a group with 20,000 root threads: 2.5 ms, slowest 8.9 ms in the run recorded in `measure.log` (one outlier page out of 401, the mean still 2.5 ms) and 2.8 to 2.9 ms in three reruns in `measure-repeat.log`; children of a parent with 5,000 children: 0.57 ms, slowest 0.65 ms (figures from those two logs, at `d0a9b85`). One page once spiked close to the threshold, so the safety margin is thinner than the 2.5 ms mean suggests; per-row statistics (run count, child count, last run state) use the existing `run_by_thread`, `thread_by_parent`, `run_by_thread_created` indexes. All four are under the threshold, so **no migration v4**; the roots query plan is still `SEARCH thread USING INDEX thread_by_group` then `TEMP B-TREE`: time grows linearly with the number of root threads in **one** group (20,000 roots is the bad case), so an index `(group_id, created_ms DESC, id DESC) WHERE parent_id IS NULL` is the first step if a group goes far beyond that.

## Rejected options
- **Two commands `thread.roots` / `thread.children`:** safer with old daemons (a natural error), but deviates from the "add modes to `thread.list`" requirement and duplicates the paging code. Echoing `list_kind` gives the same safety.
- **Cursor as an id only:** looking up the current sort key makes the cursor move with activity (see contract 9). Not used.
- **Filling card fields in `all` too:** see item 6.
- **Rejecting non-NFC titles:** see item 8.
- **Moving `group.*` into its own command enum:** the desktop's mock transport already catches every `thread.*` command through `send_thread`; sharing the enum lets UI tests see group commands too. The cost: the new variant broke an exhaustive `match` in a desktop test (one arm added).

## Consequences
- The UI lane builds the sidebar with `group.list`, the feed with `kind: roots`, child cards in the chat with `kind: children`; new cards come from the `thread.create` ack.
- Deleting groups, renaming groups, moving threads between groups: not yet (non-goal).
- Children arriving without their parent in the loaded set only remain possible in the flat list (contract 9); the `roots` feed has no children, and `children` names its parent explicitly.
- When M3 adds Projects: `group.list` can filter by project without changing field meanings; `GroupSummary` only gains optional fields.

## Evidence
`docs/delivery/runs/M2/evidence/group-feed-wire/` (README mapping requirements → tests, gate logs, mutations, measurements).
