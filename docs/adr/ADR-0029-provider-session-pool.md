# ADR-0029: Provider session model: pool sessions by (package, account)

- **Status:** proposed (pending owner decision. Until the owner responds, the Q11 default from `docs/delivery/runs/M3/plan.md` section 10.2 applies: a cap of 4 concurrent sessions, PROVISIONAL). No code has implemented this ADR yet.
- **Owner:** TL · Decision maker: owner, through the parent session
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M3/plan.md` sections 3.1, 5.1, 10.2 (Q11), 10.1 (R7, R8); task M3-T01 in `break-task.md`.
- **Related:** [ADR-0008](ADR-0008-plugin-isolation-wasm-vs-process.md) (plugins are processes), [ADR-0013](ADR-0013-cloud-cost-account-terms.md) (account pooling disabled), [ADR-0019](ADR-0019-daemon-exit-codes-and-lifecycle.md) (`provider` health, exit codes), [ADR-0021](ADR-0021-package-registry-and-manifest.md) (select packages through the registry), [ADR-0030](ADR-0030-sdk-additive-extension.md), [ADR-0031](ADR-0031-account-profile-isolation.md), [ADR-0032](ADR-0032-solo-leader-membership.md).
- **Retained:** one daemon, one socket, one SQLite writer, the run wire contract (`run.start`, `run.interrupt`, events), `SDK_PROTOCOL_VERSION`, and termination of child process groups (T05-F01).

## Context
- Today, `RunService` maintains "one provider session with one active run and a bounded FIFO" (`crates/runtime/src/service.rs`). It selects the provider at startup using `EMZA_PROVIDER` and `EMZA_PROVIDER_PROGRAM` (`apps/server/src/wiring.rs`). Threads have no provider, account, or model column yet.
- M3 requires accounts independent of bots (`domain.md`, `providers-context.md`), provider and account selection by the project Leader, and separate environments and profiles for two accounts on the same provider (G3-3). A fixed session cannot support these requirements.
- Existing constraints: one SQLite writer (`persistence.md`). ADR-0013 item 2 disables automatic pooling/routing across accounts (manual selection only). ADR-0019 health `provider=up|down|unknown` is currently a single value for the entire daemon.
- There are no measurements of real CLI load yet. The safe number of concurrent sessions per machine is **Unknown**.

## Alternatives

| # | Option | Pros | Cons |
|---|---|---|---|
| A | **Pool sessions by (package, account)** in one daemon. `RunService` keeps a bounded queue per session, and the Leader (through membership) selects the session | One daemon, one DB, one socket. Accounts remain independent of bots, and the R2-12 supervisor and lifeline stay as they are | Changes `RunService` (a stable area, regression risk R7), requires an overall concurrency limit, and needs per-session health reporting |
| B | One daemon per account | No runtime changes | Multiple sockets and DB locks, duplication of the supervisor, and conflict with the single SQLite writer rule |
| C | Keep one session and switch providers by restarting the daemon | No new code | Loses active runs and fails to meet "disconnect UI preserves run" when switching accounts |

## Decision
Choose **A**.
1. **The session key** is the pair `(package_id, account_id)`. `account_id` is absent for a provider that does not require an account (mock in the `dev`/`test` channels). In that case the key is `(package_id, none)`.
2. **Spawn sessions on demand** when the first run for that pair arrives, and close them after an idle timeout (timeout: PROVISIONAL, measure in the test phase). Spawn with the per-account environment from [ADR-0031](ADR-0031-account-profile-isolation.md).
3. **A session handles at most one run at a time** (preserving existing behavior within each session). The second run for the same session enters a **bounded per-session FIFO**. If the queue fills, reject the run with a retryable error and let the rest of the daemon continue.
4. **Daemon-wide concurrent session cap: 4 (PROVISIONAL).** Above the cap, runs enter a bounded waiting queue without spawning another session. The value 4 comes from Q11's default and has no measurement behind it. Measure during the test phase and update the value here if needed, without requiring a new ADR.
5. **Per-session `provider` health.** `system.health` (ADR-0019) keeps the aggregate `provider` field (`up` if every live session is `up`, `down` if a session has died or breached the protocol past its deadline, `unknown` if no sessions exist yet) and adds a live session count and total queue depth. Each session detail includes only a status code and short ID, **excluding** account names, paths, and env (keep the 1 KiB `HEALTH_MAX_BYTES` cap). This is additive to contract 13. If details exceed 1 KiB, move them to a separate command and record it in ADR-0019. **Finalized at integration 20:** the detail list is included in `system.health` without a separate command. The list has a row cap and an `omitted` field counting truncated sessions (the PROVISIONAL cap matches the concurrent session cap and changes with it). Each row contains only a short ID and status code. The size test builds the health response with the maximum row count, longest IDs, and every field set, then asserts that the encoded response is ≤ `HEALTH_MAX_BYTES`.
6. **A session failure does not bring down the daemon:** a crash, timeout, or out-of-protocol event fails that session's run and marks the session `down`. Other sessions continue. ADR-0019's "the supervisor restarts after the provider stays down past the timeout" applies only when **all** usable sessions are down.
7. **No automatic routing across accounts** (ADR-0013 item 2): the Leader is assigned a specific account. If it runs out of quota, return a typed error without switching accounts automatically.
8. **Orphaned processes when the daemon dies** (SIGKILL with a provider that has grandchildren) and **in-process provider respawn** are still unhandled. M3-T08 covers them using the R2-12 lifeline. This ADR claims no resolution.

## Consequences
- **Code:** M3-T07 (pool in `crates/runtime` and `apps/server/src/wiring.rs`), M3-T08 (lifecycle), M3-T15 (Leader selects session). The tasks must keep all existing `RunService` tests passing (ADR-0028 item 2 gate floor) and run mutation testing for `crates/runtime` in the test phase.
- **Migration:** No separate step for this ADR. The per-thread `native_session` column comes with `thread_session` from [ADR-0032](ADR-0032-solo-leader-membership.md) (v11 onward, number assigned at merge. Each step includes the `persistence.md` tests in the same commit).
- **Wire:** Additive health fields (contract 13), with a round-trip fixture in the same commit.
- **Risks:** R7 (`RunService` regressions), R8 (orphaned processes and spend if a real CLI keeps running). Mitigate as described in section 10.1 of the plan.
- **Non-goals:** pooling multiple concurrent workers within one session (M4), account routing or load balancing, and a hard quota cap.

## Rollback
Set the concurrent session cap to 1 and fix the session key to `(configured package, none)` to restore run 1 behavior without data changes. Reverting the M3-T07 and M3-T08 commits is the final step. The DB does not depend on the pool.

## Unknown
- Safe concurrent session count on the owner's machine: 4 is only the default and **has not been measured**.
- Session idle timeout and real CLI startup cost per spawn: unmeasured.
- Grandchild process behavior for the real CLI when the daemon receives SIGKILL, and in-process respawn: unverified with the real CLI (recorded in `run2/plan.md`).
- Whether per-session health details fit in 1 KiB: untested. Estimate: 4 rows at under 60 bytes each. The M3-T07 size test provides the evidence (item 5).
- Whether real CLIs (Claude Code, Codex app-server) can run multiple processes concurrently on one machine without internal file-lock contention: Unknown.
- Whether the `stable` channel selects the package through the registry (R2-44) or `EMZA_PROVIDER`: pending Q4 and R2-44.
