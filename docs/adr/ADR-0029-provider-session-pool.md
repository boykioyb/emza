# ADR-0029: Provider session model: a session pool keyed by (package, account)

- **Status:** proposed (awaiting the owner; the Q11 default from `docs/delivery/runs/M3/plan.md` section 10.2 applies while the owner has not answered: a cap of 4 concurrent sessions, PROVISIONAL). No code follows this ADR yet.
- **Owner:** TL · decided by: owner, through the parent session
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M3/plan.md` sections 3.1, 5.1, 10.2 (Q11), 10.1 (R7, R8); task M3-T01 in `break-task.md`.
- **Related:** [ADR-0008](ADR-0008-plugin-isolation-wasm-vs-process.md) (plugins are processes), [ADR-0013](ADR-0013-cloud-cost-account-terms.md) (account pooling off), [ADR-0019](ADR-0019-daemon-exit-codes-and-lifecycle.md) (`provider` health, exit codes), [ADR-0021](ADR-0021-package-registry-and-manifest.md) (package selection through the registry), [ADR-0030](ADR-0030-sdk-additive-extension.md), [ADR-0031](ADR-0031-account-profile-isolation.md), [ADR-0032](ADR-0032-solo-leader-membership.md).
- **Unchanged:** one daemon, one socket, one SQLite writer; the run wire contract (`run.start`, `run.interrupt`, events); `SDK_PROTOCOL_VERSION`; killing the child process group (T05-F01).

## Context
- Today `RunService` holds "one provider session with one active run and a bounded FIFO" (`crates/runtime/src/service.rs`). The provider is chosen at startup with `EMZA_PROVIDER` and `EMZA_PROVIDER_PROGRAM` (`apps/server/src/wiring.rs`). Threads have no provider, account or model column.
- M3 needs: accounts independent of bots (`domain.md`, `providers-context.md`); the project's Leader decides the provider and account; two accounts of the same provider do not mix env and profile (G3-3). One fixed session cannot express that.
- Existing constraints: one SQLite writer (`persistence.md`); ADR-0013 item 2 turns off automatic pooling/routing between accounts (manual selection only); ADR-0019's `provider=up|down|unknown` health is currently a single value for the whole daemon.
- There are no measurements of real CLI load: the number of safe concurrent sessions on one machine is **Unknown**.

## Options

| # | Option | Pros | Cons |
|---|---|---|---|
| A | **A session pool keyed by (package, account)** in one daemon. `RunService` keeps a bounded queue per session; the Leader (through membership) decides the session | One daemon, one DB, one socket; matches "accounts independent of bots"; keeps R2-12's supervisor and lifeline | Changes `RunService` (a stable area, regression risk R7); a global concurrency limit must be kept; health must report per session |
| B | One daemon per account | No runtime change | Many sockets and DB locks; duplicated supervisors; contradicts "one SQLite writer" |
| C | Keep one session, switch providers by restarting the daemon | No code | Running runs are lost; fails "disconnect UI preserves run" when switching accounts |

## Decision
Choose **A**.
1. **The session key** is the pair `(package_id, account_id)`. `account_id` is absent for providers that need no account (the mock in the `dev`/`test` channels); the key is then `(package_id, none)`.
2. **Sessions are spawned on demand** when the first run for that pair arrives, and closed after an idle timeout (timeout: PROVISIONAL, measured in the test phase). Spawning uses the per-account env of [ADR-0031](ADR-0031-account-profile-isolation.md).
3. **A session runs at most one run at a time** (keeping each session's current behaviour). A second run on the same session goes into a **bounded per-session FIFO queue**; when full it is rejected with a retryable error, without blocking the whole daemon.
4. **Daemon-wide concurrent session cap: 4 (PROVISIONAL).** Above the cap, runs wait in a bounded queue and no extra session is spawned. 4 is the Q11 default with no measured basis; the test phase re-measures it and may change it without a new ADR (only the number here is updated).
5. **`provider` health per session.** `system.health` (ADR-0019) keeps the aggregate `provider` field (`up` if every live session is `up`, `down` if a session died or violated the protocol past the timeout, `unknown` if there is no session yet), and adds the number of live sessions and the total queue depth. Per-session details carry only a status code and a short id, **no** account names, paths or env (keeping the 1 KiB `HEALTH_MAX_BYTES` cap). This change is additive on contract 13; if it exceeds the 1 KiB cap, the details move to a separate command, recorded in ADR-0019. **Settled at integration 20:** the detail list lives directly in `system.health`, no separate command. The list has a row cap and an `omitted` field counting truncated sessions (cap PROVISIONAL, equal to the concurrent session cap; changing the session cap changes this cap). Each row has only a short id and a status code. The size test builds health at the maximum row count, the longest id, every field present, and asserts the encoding is ≤ `HEALTH_MAX_BYTES`.
6. **A failing session does not bring the daemon down**: a crash, timeout or protocol-violating event fails that session's run and marks the session `down`; other sessions keep running. ADR-0019's rule "a provider down past the timeout makes the supervisor restart" applies when **every** usable session is down, not one session.
7. **No automatic routing between accounts** (ADR-0013 item 2): the Leader binds a specific account; when its quota runs out, a typed error is reported, with no automatic switch to another account.
8. **Orphan processes when the daemon dies** (SIGKILL with a provider that has grandchild processes) and **in-process provider respawn** are not handled yet; they belong to M3-T08, building on R2-12's lifeline. This ADR does not claim they are solved.

## Consequences
- **Code:** M3-T07 (the pool in `crates/runtime`, `apps/server/src/wiring.rs`), M3-T08 (lifecycle), M3-T15 (the Leader decides the session). Tasks must keep every existing `RunService` test green (the ADR-0028 item 2 gate floor) and run `crates/runtime` mutations in the test phase.
- **Migration:** no separate step for this ADR. The per-thread `native_session` column goes with [ADR-0032](ADR-0032-solo-leader-membership.md)'s `thread_session` (v11 onwards, number assigned at merge; each step with its `persistence.md` tests in the same commit).
- **Wire:** additive health fields (contract 13), with round-trip fixtures in the same commit.
- **Risks:** R7 (`RunService` regression), R8 (stray processes, costing money if a real CLI keeps running). Mitigated as in plan section 10.1.
- **Non-goals:** a pool of parallel workers within one session (M4); account routing or load balancing; hard quota caps.

## Rollback
Setting the concurrent session cap to 1 and a fixed session key `(configured package, none)` restores run 1 behaviour without changing data. Reverting the M3-T07 and M3-T08 commits is the last step; the DB does not depend on the pool.

## Unknown
- The number of safe concurrent sessions on the owner's machine: 4 is only a default, **not measured**.
- The idle timeout for closing sessions, and the CLI startup cost per spawn: not measured.
- Grandchild processes of real CLIs when the daemon is SIGKILLed, and in-process respawn: not checked with real CLIs (recorded in `run2/plan.md`).
- Whether per-session health details fit in 1 KiB: not tried. Estimate: 4 rows, each under 60 bytes. The size test in M3-T07 is the evidence (item 5).
- Whether real CLIs (Claude Code, Codex app-server) can run many concurrent processes on the same machine without hitting internal file locks: Unknown.
- Whether the `stable` channel selects packages through the registry (R2-44) or `EMZA_PROVIDER`: awaiting Q4 and R2-44.
