# ADR-0019: Daemon exit code and lifecycle contract (supervisor, `system.health`)

- **Status:** proposed (written by the `m2/r2-supervisor` chain subagent following section 5.1 of `run2/plan.md`; settled by the TL through Q7 and Q8, defaults per the plan) · the exit code table and wire contract are **settled**, time thresholds are **PROVISIONAL** (not measured under real load)
- **Owner:** TL
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M2/run2/plan.md` sections 5.1, 7 (R1, R5), 12 (Q7, Q8); [ADR-0004](ADR-0004-ipc-rpc-transport-versioning.md) (proposal 2, the node exit code table); [ADR-0028](ADR-0028-features-first-then-tests.md).
- **Unchanged:** existing wire commands; the daemon cleaning up its socket on stop; how the provider is chosen; `emza-server --version`.
- **Not verified (Unknown/PARTIAL, stated in section 6):** a daemon SIGKILLed together with a real provider that has grandchild processes; a full disk; exit codes when storage reports corruption/permissions at the DB open step.

## Context
- Since run 1, the daemon exits with 0/64/69/70/73/75/78 but no table says **what the supervisor does** with each code. launchd only distinguishes exit code 0 from codes other than 0 (ADR-0004), so a corrupt DB or another running instance would be restarted forever.
- The daemon cannot yet say whether it is `starting`, `ready` or stuck. A legitimately blocked worker (a provider write waits up to 30 s, SQLite `busy_timeout` 5 s) looks like a hung worker if only "does it answer or not" is observed.
- The daemon opens the DB and migrates **before** `bind`: during a long migration, the supervisor only sees "connection refused", indistinguishable from a dead daemon.

## Decision

### 1. Option
**B from plan 5.1:** `apps/supervisor` (`emza-supervisor`) is the daemon's parent process; launchd/systemd (M8) only keeps the supervisor alive. Not A (launchd alone: no health, no crash-loop counting), not C (the daemon supervising itself: a hung process cannot see that it is hung).

### 2. Daemon exit code table (`emza-server`)

| Code | sysexits name | Source | Supervisor |
|---|---|---|---|
| 0 | `EX_OK` | Clean stop: SIGTERM/SIGINT/SIGHUP, or the supervisor died (lifeline EOF, section 5) | **No restart.** The supervisor treats it as "stopped on request" and exits 0 |
| 64 | `EX_USAGE` | Bad arguments | No restart, report the error |
| 69 | `EX_UNAVAILABLE` | `HOME` missing and no `--socket` | No restart, report the error |
| 70 | `EX_SOFTWARE` | Broken invariant, accept loop failure, **storage wedge** (a non-retryable storage error at runtime), unclassified startup failure (section 6) | **Restart with backoff + jitter**, count crash loops |
| 73 | `EX_CANTCREAT` | Cannot create/open the socket or the private DB path (permissions, path) | No restart, report the error |
| 75 | `EX_TEMPFAIL` | Another daemon is running (someone answers on the socket) or the DB lock is held | **No restart, no kill, no adoption**; report "another instance" |
| 78 | `EX_CONFIG` | Bad configuration (provider cannot be configured, bad `EMZA_ATTACH_*`); DB newer than this build (`schema_newer`); (reserved) corrupt DB / missing migration step | No restart, report the error: restarting cannot fix it |
| 101 | (Rust panic) | `panic!` | Restart with backoff, count crash loops |
| killed by signal | | SIGKILL/SIGSEGV/SIGABRT… not sent by the supervisor | Restart with backoff, count crash loops |
| other codes | | Not in the table | Treated as a crash (restart with backoff), log the code |
| (health overdue) | | `system.health` does not answer K times in a row, `last_tick_age_ms` over threshold, `starting` too long, or `provider=down` overdue | The supervisor **SIGTERMs, waits a bounded time, SIGKILLs the process group**, then handles it as a crash |
| (disk full) | | `SQLITE_FULL` | **Reserved, no code yet:** R2-01 will map it to a separate retryable error. Once that mapping is in place, the daemon will stay running and the supervisor will leave it running, since restarting cannot help with a full disk |

**Deviation from `sysexits.h` and ADR-0004:** `sysexits.h` defines 75 as `EX_TEMPFAIL` (retry later). This table uses 75 for "another instance is running, **do not** restart", exactly as run 1 already used it. Consequence: an external tool reading `sysexits.h` will think 75 means "retry"; our supervisor does not. 75 is kept so a shipped code does not change. ADR-0004 assigns 77 (revoked) and 65/76 for nodes: they belong to `apps/node` (M5) and are not used by the local daemon.

**Separate storage initialisation codes from 70** (plan 5.1 proposal): DB open failures due to permissions/paths → 73; newer, corrupt, missing-migration-step DBs → 78; 70 remains only for broken invariants, the accept loop and wedges. Done: `schema_newer` → 78; `private_db_path` (permissions, paths) → 73 before opening the DB. **Not doable in this chain**: `crates/storage` only reports `E_STORAGE` for every other DB open failure (corrupt, missing step, SQLite refusal), so the daemon cannot distinguish them yet and uses 70. The daemon already accepts the reserved code names `E_DB_CORRUPT`, `E_MIGRATION` (→ 78) and `E_DB_ACCESS` (→ 73) so the storage chain (R2-01) only needs to emit them. Until then, a corrupt DB is restarted until the breaker stops (section 4): slow but no data loss.

### 3. The `system.health` contract (contract 13)
- The `system.health` command (type `SystemCommand`, separate from `ThreadCommand` so the UI's `match`es do not change), with the ack carrying `result.health`. Additive, no existing command changes; old daemons answer "unknown command type" and the client turns that into `HealthError::Unsupported`.
- Reply: `protocol`, `daemon_version`, `schema_version?`, `phase` (`starting|ready|draining`), `admitting`, `provider` (`up|down|unknown`), `queue_depth?`, `queue_capacity?`, `last_tick_age_ms?`, `uptime_ms`. Unknown fields are **absent**, never 0; an unknown `phase` or `provider` (newer daemon) decodes to `Unknown`.
- ≤ 1 KiB (`HEALTH_MAX_BYTES`); no paths, env, provider names or run content.
- **Does not go through the worker's command mailbox.** The reply reads atomics updated by the worker loop on every iteration. Going through the mailbox (`CALL_TIMEOUT` deadline 10 s) would make "busy" indistinguishable from "hung".
- `Backend::health` has **no default implementation**: every backend, including `MemoryBackend`, implements it explicitly. A `starting` default would make the supervisor kill a healthy backend; a `ready` default would hide a broken one.
- **Health answers when the 64 normal connections are full:** **reserved slots** are chosen (no second socket, because a second socket needs another path, permissions, cleanup and one more attack surface). When the 64 normal slots are full, at most `HEALTH_RESERVED_CONNECTIONS` = 2 further connections are accepted in health-only mode: they only answer `system.health` then close, live at most 5 s, and every other command is refused with "too many connections". Limitation: a same-uid client continuously holding the 2 reserved slots (each connection ≤ 5 s) can still make the supervisor see `Refused`; the supervisor does **not** count `Refused` as a hung daemon (it only logs).
- `phase`:
  - `starting`: the socket is bound, the DB lock is held, the store is being opened/migrated and the provider spawned; `system.health` answers immediately, other commands **wait for `ready` up to 10 s** (the same `CALL_TIMEOUT` as normal commands) before being refused with the retryable error "daemon is starting". Reason: `scripts/e2e-slice.sh` and `scripts/dev-desktop.sh` treat "the socket exists" as "the daemon can serve"; the window between `listening` and `ready` measured 18 to 85 ms on an empty DB, and a command arriving in it must not get an error;
  - `ready`: serving commands;
  - `draining`: stopping; no new runs accepted.

### 4. Startup order and error classification in the daemon (R2-11, Q8)
- **Order:** parse configuration (78) → private DB path (73) → **DB lock** (75/73) → **`bind`** (75/73) → health `starting` → open store + migrate + `lost` sweep + spawn provider → `ready`. Failures after `bind` are written to the atomics and the daemon exits with the matching code (78 or 70).
- **Provider failures** (crash, timeout, `invalid_provider_event`, oversized event, auth, quota): **fail the run, the daemon does not exit**; consecutive failures are counted (logging only); `provider=down` when the provider process has died or violated the protocol. The next run on a dead provider also fails immediately. In-process provider respawn is deferred to M3 (Q8).
- **Storage/invariant failures:** retry up to 3 times in a row for retryable errors. If retries fail, or immediately for a non-retryable error, set `admitting=false` and `phase=draining`, log only the code and exit **70**.
- `Wiring::start` checks `admission_error`: after that error `run.start` returns a clear error and does **not** leave the run `Queued`.
- If `provider=down` lasts past its deadline, the supervisor restarts the daemon (the same recovery path: restart, `lost` sweep, replay). A deterministically broken provider makes the `crash_loop` breaker stop and report.

### 5. Process cleanup: the supervisor → daemon lifeline
- The supervisor creates a `std::io::pipe()` (stable since Rust 1.87, no extra crate, works on macOS and Linux) for each spawn, keeps the write end and gives the read end to the daemon as **stdin**. A daemon run with `--lifeline-stdin` has a thread blocking on stdin reads; EOF (the supervisor died, including SIGKILL, since the kernel closes the write end) → the daemon stops cleanly as on SIGTERM (exit 0). Without the flag the daemon does not read stdin (running it by hand in a terminal is unaffected).
- macOS has no `PDEATHSIG`. The kqueue candidate (`nix` feature `event`) is **not used**: it needs another feature on the `nix` pin and its API has not been read.
- The supervisor only kills the `Child` it holds itself: `Command::process_group(0)` for the daemon, `killpg` of that group (a group it created, whose leader is not yet reaped, so the pid cannot be reused). No killing by name or by a pid stored in a file. **No adoption** of an already running daemon: code 75 is only reported.
- Daemon → provider: the daemon `killpg`s the provider group on stop (T05-F01, already in `PluginHost`).
- **PARTIAL/Unknown:** a daemon SIGKILLed (not a clean stop) together with a real provider that has grandchild processes: the provider is in its own group, so the supervisor's `killpg` does not reach it. With the mock, the provider exits on stdin EOF, so this case PASSes without proving anything for real providers. Group identity + start time are needed before killing (never kill by an old pid); solved in M3 together with T05-F01. Not claimed as solved.

### 6. Thresholds and breaker (PROVISIONAL, configurable through supervisor flags)
| Parameter | Default | Reason |
|---|---|---|
| Health poll period | 5 s | Sparse enough not to add load, dense enough to see a hang within a minute |
| Deadline per probe | 3 s | The reply is small and read from atomics |
| K consecutive unanswered health probes | 8 times (40 s) | **Floor > 35 s**: a worker may be legitimately blocked 30 s (provider write) + 5 s (`busy_timeout`). The flag only allows K × period below 35 s with `--unsafe-thresholds` (for tests) |
| Maximum `last_tick_age_ms` while `ready` | 45 s | Same floor, plus a 10 s margin |
| Maximum `starting` | 300 s | Long migrations are legitimate; beyond that it is considered stuck |
| Wait for the socket after spawn | 30 s | The daemon binds right after taking the DB lock |
| Continuous `provider=down` | 60 s | Allows one transient failure, then restarts |
| Backoff | 1 s base, doubling, 60 s cap, ±20% jitter | Jitter taken from std's `RandomState`, no extra crate |
| Backoff counter reset | after the daemon has been `ready` for 60 s continuously | |
| `crash_loop` breaker | 5 crashes within a 300 s window | Beyond that, **stop restarting**, log, the supervisor exits 70 |
| Wait after SIGTERM before SIGKILLing the group | 10 s | |

No threshold has been measured under real load; when measurements exist (R2-13, M8 soak) this table is updated, not the code silently.

### 7. The supervisor's own exit codes
0 = stopped on request (SIGTERM/INT/HUP, or the daemon exited 0); the daemon's code (64, 69, 73, 75, 78) when the daemon exits with a no-restart code; 70 = the `crash_loop` breaker; 71 (`EX_OSERR`) = the daemon could not be spawned; 64 = bad arguments.

### 8. Logs
The supervisor only logs **codes** and fixed reasons (`exit`, `signal`, `reason`, `attempt`, `delay_ms`): no env, no paths, no run content, and the daemon's stderr is not forwarded into its log (the daemon's stderr still flows to the shared stderr). The daemon keeps run 1's logging, where the transport's `listening` line includes the socket path (a path the user chooses with `--socket`/`EMZA_SOCKET`; unchanged, recorded here to avoid overclaiming).

## Consequences
- The supervisor only depends on `emza-client`, `emza-protocol`, `emza-telemetry` and `nix`; **not** `storage` or `runtime` (checked with `cargo xtask check-architecture`).
- `crates/client` gains a single function, `system_health`, outside `Client`: a short connection with a hard deadline per probe.
- Verification (R2-13: kill -9 in each phase, SIGSTOP, a long-dead provider, a newer DB, the supervisor killed with -9, long migrations) belongs to the test phase (ADR-0028). Until then, the tables in sections 2 and 6 are not considered verified.

## Rejected options
- **A separate health socket:** more surface (path, permissions, socket cleanup, a second uid check) for what a reserved slot already solves.
- **Health through the worker mailbox:** cannot distinguish busy from hung.
- **kqueue for the lifeline:** macOS only, needs another `nix` feature, API not read; the `std::io::pipe` pipe works on both OSes.
- **The daemon respawning the provider itself:** deferred to M3 (Q8).
