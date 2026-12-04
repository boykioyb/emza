# ADR-0027: M2 UI stops creating child threads and shows a Leader row at the top of each thread

- **Status:** accepted (owner confirmed on 2026-12-03: "I agree with both") · item 8: see [ADR-0032](ADR-0032-solo-leader-membership.md) (proposal to end the temporary exception)
- **Owner:** TL · Decision maker: owner, through the parent session
- **Date:** 2026-12-03
- **Sources:**
  - Owner: "I think the child-thread levels are redundant since we already have group -> thread. I can create a group for each day, right? And when I create a new thread, the lead bot takes it right away, so why doesn't it show an avatar like this?"
  - `quyet-dinh-session-cha.md`, "Batch 22".
- **Supersedes:** The UI portion of [ADR-0022](ADR-0022-two-level-threads.md): the first line of "Consequences" and item 7 of Finalized Contract 8 (`break-task.md`).
- **Retained:**
  - wire (`thread.create{parent_id?}`, `ThreadSummary.parent_id?`, `thread.list` by `kind`);
  - storage v3 and triggers;
  - `Client::create_thread_in(group, Some(parent), title)`;
  - contract 10 (the feed lists only root threads).

## Context
- ADR-0022 exists because the owner wanted a daily thread (for example, "02-12-2026") with the day's tasks as child threads. The requirements and milestones do not require child threads. Leader delegation in M3 is a separate mechanism.
- As of ADR-0023 and ADR-0024, groups can have any name, so a group per day serves the same purpose as a daily thread. The owner considers the child-thread level redundant.
- **Where child threads exist today:**
  - The owner's real DB (`~/.emza/emza.sqlite`) was last modified on 01/12 and is at `user_version` 1, before v3. It has no child threads.
  - `scripts/dev-desktop.sh` uses a `mktemp` directory for each run. The mock demo scenario does not create child threads.
  - Child threads exist only in temporary DBs from those runs, in tests and e2e tests, and when a client sends `parent_id` over the wire.
- **Bot name:** Bot messages currently show the name "Leader", hardcoded in `apps/desktop/src/chat/view.rs`. M2 has no real Leader: ADR-0024 reserves Leader, membership, and vault for M3. Project rules prohibit hardcoding roles.

## Alternatives

| # | Option | Pros | Cons |
|---|---|---|---|
| A | Hide child-thread creation and counts in the UI, keep the DB, wire, and client, and continue showing links from root threads to any existing children | No daemon changes or migration, re-enabled with a revert, and every thread remains reachable | Retains the code that displays child-thread links for legacy data |
| B | Show child threads in the feed like ordinary threads | One kind of thread on the screen | Changes the feed SQL (currently using partial index `thread_roots_by_created`), contract 10, and the `group.list` count. Adds a non-partial index (one migration step) for data the owner does not have |
| C | Drop the `parent_id` column in a migration | Simplest code | One-way change that affects wire, client, and e2e tests and cannot be undone |

**Choose A.** The parent session initially told the owner that existing child threads would "appear like ordinary threads in the feed" (B). The owner was told why A keeps them accessible through the parent thread.

## Decision
1. **The UI no longer creates child threads.** Remove:
   - the "Thread con" button from the top bar;
   - the "+ Child thread" dialog (`Dialog::NewChild`, `begin_child`, `dialogs::open_child`);
   - the `child` mode of `slice_playback`.
2. **Hide child-thread counts in the UI.** Remove the "N child threads" count from the feed row, its accessibility label, and the thread header's secondary line.
3. **Existing child threads remain accessible.** If a root thread already has children, its timeline retains the read-only child-thread links from Batch 21 (flat links, one row per child thread). The feed still lists only root threads.
4. **Retain the layers below the UI:** wire, storage v3, triggers, client, and e2e tests. The daemon still accepts `parent_id` from other clients. Revert the Batch 22 UI commits to re-enable child-thread creation.
5. **The date goes in the group.** "New group" prefills today's date in `dd-mm-yyyy` (`workspace/today.rs`) and selects it so typing replaces it. "New thread" starts blank.
6. **A Leader row at the top of every thread,** immediately after the "You created this thread…" event line:
   - show the bot avatar (size 28, the same badge and color as in bot messages) in the avatar column;
   - display "**Leader** took this thread": the name is 14/600 in `text-strong` and the remaining text is 14 in `text-base`;
   - use no separate timestamp, because the event line immediately above already shows it;
   - show the row in empty threads and threads with messages, make it unfocusable, and use the accessibility label "Leader took this thread".
7. **The Leader row is a display convention.**
   - M2 has exactly one bot that replies in every thread. The row identifies that bot.
   - The DB stores no "task accepted" event, and the row must not imply that one exists.
   - In M3, the name and avatar come from the project's primary leader membership (`domain.md`).
8. **Keep the bot name and avatar in one place** in `apps/desktop`. Bot messages and the Leader row share the same source, the only place that hardcodes "Leader".
   - This is a **temporary exception** to the rule against hardcoding roles, because M2 has no data source for the bot's name.
   - The exception expires when M3 has a project Leader.

## Consequences
- **Tests:**
  - `t14_s3_10_an_empty_thread_shows_the_composer_and_nothing_invented` currently prohibits "Leader" in an empty thread. Rewrite it for decision 6 and keep the test:
    - an empty thread has exactly one Leader row;
    - it still has no invented run metrics, token counts, or copy button.
  - Keep the child-thread link tests and mutants (Batch 21) for the legacy data case in decision 3. Update the tests to assert that both the "Thread con" button and the child-thread dialog are gone.
- **Mockups:** Redraw screen 1 (group by day, empty thread with a Leader row) and screen 2 (no child threads) in `docs/ui/mockups/owner-1x/`.
- **Risks:**
  - Another client can still create child threads over the wire. The UI can open them from the parent thread and does not count them.
  - If child threads are later needed in the feed, use option B and add the index.

## Rollback
Revert the Batch 22 UI commits. There is no data step.

## Evidence
Batch 22 (UI track, T47, branch `m2/ui-no-child-threads`): `docs/delivery/runs/M2/evidence/no-child-threads/README.md`: 1x light-mode snap at 1108×716 matching the mockup, rewritten `t14_s3_10` test, legacy parent thread with children test, and mutation results L22 17/17 and L21 19/19.
