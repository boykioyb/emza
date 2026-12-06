# emza-supervisor

- **Purpose:** the parent process of the local daemon (`emza-server`). It starts the daemon in a process group of its own, polls `system.health`, restarts the daemon by its exit code with backoff and jitter, and stops restarting when the crash-loop breaker opens. launchd/systemd (M8) only keep the supervisor alive. Contract: [ADR-0019](../../docs/adr/ADR-0019-daemon-exit-codes-and-lifecycle.md).
- **Public API:** the binary `emza-supervisor [--socket PATH] [--daemon PATH] [thresholds...] [--version]`. Socket default: `$EMZA_SOCKET`, else `$HOME/.emza/run/emza.sock` (the same the daemon uses; the supervisor passes it to the daemon explicitly). Daemon default: `emza-server` beside the supervisor. The daemon inherits the supervisor's environment (`EMZA_CHANNEL`, `EMZA_DB`, `EMZA_PROVIDER*`...).
  - **Exit codes:** 0 stopped on request (SIGTERM/INT/HUP) or the daemon stopped cleanly; the daemon's own 64, 69, 73, 75, 78 (a restart cannot fix them, so none is attempted); 70 `crash_loop`; 71 the daemon could not be started; 64 bad arguments; 69 no `HOME`.
  - **Thresholds (PROVISIONAL, ADR-0019 section 6):** `--poll-ms` 5000, `--probe-timeout-ms` 3000, `--unresponsive-polls` 8, `--stall-ms` 45000, `--start-timeout-ms` 300000, `--bind-timeout-ms` 30000, `--provider-down-ms` 60000, `--backoff-base-ms` 1000, `--backoff-cap-ms` 60000, `--stable-ms` 60000, `--max-crashes` 5, `--crash-window-ms` 300000, `--stop-grace-ms` 10000. `poll x unresponsive-polls` and `stall` may not go under 35 s (a worker waiting on its provider is not stuck) unless `--unsafe-thresholds` is given, which is for tests.
- **Allowed deps:** `emza-client`, `emza-protocol`, `emza-telemetry` and `nix` (`signal`). **Never** `emza-storage`, `emza-runtime` or `emza-application`: the supervisor learns about the daemon only from its exit code and `system.health` (`docs/architecture/dependency-graph.md`, checked by `cargo xtask check-architecture`).
- **Invariants:**
  - It only ever signals the process group it made for its own `Child`, while that child is unreaped. No kill by name, no pid read from a file, no adoption of a daemon that was already running (exit 75 is reported, nothing else).
  - If the supervisor dies (even by SIGKILL) the daemon stops by itself: its stdin is a pipe whose write end the supervisor holds (`--lifeline-stdin`). Behaviour checked by hand, not by a test (`evidence/r2-supervisor/README.md`).
  - Logs carry exit codes, signal numbers, attempt numbers, delays and fixed words (`reason=stalled`). No environment, no path, no daemon stderr.
  - `Judge`, `Backoff`, `Breaker` and `classify` (`src/policy.rs`) are pure: time is passed in.
- **Not done (non-goals of R2-12):** launchd/systemd packaging (M8); self-update (M11-03); crash counts across supervisor restarts; respawn of the provider inside the daemon (M3); disk-full handling (needs R2-01's retryable error); the test matrix and failure injection (R2-13, test phase of ADR-0028).
- **Tests:** unit tests cover the pure policy table, backoff/jitter/cap/reset, crash-window breaker, health judgement deadlines and CLI threshold validation. Process-level failure injection and the SUP acceptance matrix remain R2-13 test-phase work. `cargo test -p emza-supervisor --locked`; `cargo clippy -p emza-supervisor --all-targets`.
- **Filled by:** M2-R2-12 (`docs/delivery/runs/M2/run2/break-task.md`).

## Run by hand

```sh
cargo build -p emza-server -p emza-providers-mock -p emza-supervisor
workdir="$(mktemp -d)"; chmod 700 "$workdir"
EMZA_CHANNEL=test EMZA_DB="$workdir/emza.sqlite" \
  target/debug/emza-supervisor --socket "$workdir/emza.sock" --daemon target/debug/emza-server
# kill -9 the emza-server pid: it is started again after a short delay.
# kill -TERM the supervisor: the daemon stops, both exit 0.
```
