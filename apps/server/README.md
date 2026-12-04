# emza-server

- **Purpose:** local daemon composition root: wires transport, storage, runtime, plugin-host.
- **Public API (M2-T08a):** binary `emza-server [--socket PATH] [--lifeline-stdin]`; socket default `$EMZA_SOCKET` or `$HOME/.emza/run/emza.sock`; `EMZA_LOG_DEBUG=1`. Exit: 0 ok, 64 bad args, 69 no HOME, 73 cannot create socket, 75 already running, 78 config or local state a restart cannot fix (a provider that cannot be configured; a database written by a newer version of Emza, reported in one fixed sentence on stderr and left untouched), 70 any other failure to start or accept loop failed. Backend comes from `wiring::backend()` (T08b).
  - **Lifecycle (R2-10, R2-11, [ADR-0019](../../docs/adr/ADR-0019-daemon-exit-codes-and-lifecycle.md)):** Startup processes configuration (78), checks the private DB path (73), acquires the DB lock (75), and calls `bind` on the socket. The worker thread then opens the store, runs migrations, scans for `lost`, spawns the provider, and reaches `ready`. Before `ready`, `system.health` immediately returns `phase=starting`. Other commands wait up to 10 s for `ready` (so a script waiting for the socket does not fail in the first few tens of ms), and receive a retryable rejection if the wait expires. `system.health` reads the atomics in `wiring/lifecycle.rs` directly, bypassing the worker mailbox.
  - **Error classification:** Provider errors (crashes, timeouts, `invalid_provider_event`, oversized events) fail the run and leave the daemon running. The daemon reports `provider=down` when the provider process has died or violated the protocol. A storage error or invariant violation sets `admitting=false` and `phase=draining` and causes exit 70. Subsequent `run.start` requests are rejected.
  - `--lifeline-stdin`: stdin is the read end of a pipe whose write end is held by the supervisor. EOF triggers a clean shutdown (exit 0). The daemon reads stdin only when the flag is set.
- **Allowed deps:** internal: see `deps crate` line for server (`docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** main.rs only wires; no business logic.
- **Tests:** `cargo test -p emza-server`.
- **Filled by:** M2-T08 (`docs/delivery/runs/M2/break-task.md`).

## T08b wiring configuration

- **Provider selection (R2-44, [ADR-0021](../../docs/adr/ADR-0021-package-registry-and-manifest.md)):** The `dev`/`test` channels select a provider **through the package registry**. `EMZA_PROVIDER` is the package ID (`emza/mock-provider` when unset). The daemon seeds the built-in package from the binary beside `emza-server` (or from `EMZA_MOCK_BIN`), requests `launch_spec` **once** at startup, then runs the binary from the digest-based directory `<DB path>.packages/packages/<digest>/`. The dev/test channels reject `EMZA_PROVIDER_PROGRAM` and `EMZA_PROVIDER_ARGS` (exit 78). The `stable` channel retains environment-based configuration through `EMZA_PROVIDER` (the name in `hello`) + `EMZA_PROVIDER_PROGRAM` (+ `EMZA_PROVIDER_ARGS`) and rejects dev/test providers by name or ID (exit 78). A package that is not `enabled`, `quarantined`, pending approval, on the wrong channel, or has a mismatched hash causes exit 78 with a fixed sentence (`provider_package_unusable`).
- `EMZA_MOCK_SCENARIO` (dev/test only, excluded from the production provider's environment allowlist) selects the mock scenario. The mock defaults to `usage`. `EMZA_MOCK_BIN` specifies the absolute path to the mock binary.
- **`package.*` wire API (contract 15):** `package.list|install|enable|disable|uninstall`. The actor is the peer UID. The `install` operation is limited to dev/test and accepts only absolute local directory paths. It rejects the `emza` publisher. The daemon registers package settings declarations when the package becomes `enabled` and at startup for already `enabled` packages. It removes those declarations on `disable`/`uninstall`. Stored values remain as orphans, and `get_effective` returns `setting_unknown`.
- `EMZA_DB` is the absolute path to the SQLite database and defaults to `$HOME/.emza/emza.sqlite`. The containing directory requires private permissions. The daemon creates new directories with 0700 and new databases with 0600.
- **Attachments (contract 12, ADR-0025):** Files are stored in `<DB path>.attachments/` (0700 for directories and 0600 for files, with one attachments directory per DB to keep databases in the same directory from colliding). `uploads/<id>.part` holds in-progress uploads (cleaned up at startup), and `blobs/<aa>/<sha256>` holds stored files (identical content shares one blob). Environment variables configure the limits. Invalid or out-of-range numbers cause exit 78 with exactly one sentence and no fallback default. The limits are `EMZA_ATTACH_MAX_BYTES` (1 to 1073741824, default 20971520), `EMZA_ATTACH_MAX_FILES` (1 to 16, default 10), and `EMZA_ATTACH_TTL_SECONDS` (60 to 2592000, default 86400, after which an uploaded file that has not been attached to a message expires and is removed along with its blob). Up to 16 upload sessions can be open at once. Sessions idle for more than 10 minutes are discarded. The DB v5 upgrade is one-way with respect to older versions (`E_SCHEMA_NEWER`), as with v4.
- The worker owns SQLite and the provider. The command queue is bounded. Replay uses an exclusive cursor and pagination. Run handles are treated as opaque strings and are reusable when the SQLite database is opened again. Recovery of in-progress runs after a daemon crash and automatic provider restart have yet to be verified.

```sh
cargo build --offline --locked -p emza-server -p emza-providers-mock
workdir="$(mktemp -d)"
EMZA_CHANNEL=test EMZA_MOCK_SCENARIO=usage \
  EMZA_DB="$workdir/emza.sqlite" \
  target/debug/emza-server --socket "$workdir/emza.sock"
```

## Run the daemon (MVP, dev/test channel)

```
cargo build -p emza-server -p emza-providers-mock
mkdir -p ~/.emza && chmod 700 ~/.emza
EMZA_CHANNEL=dev EMZA_MOCK_SCENARIO=usage target/debug/emza-server
# socket: $EMZA_SOCKET or ~/.emza/run/emza.sock ; DB: $EMZA_DB or ~/.emza/emza.sqlite (dir 0700)
```
- `EMZA_MOCK_SCENARIO`: `usage` (default of the mock), `no_usage`, `error`, `slow`, `disconnect`, `no_interrupt` (scenario is fixed per daemon).
- `stable` has no default provider: set `EMZA_PROVIDER` and `EMZA_PROVIDER_PROGRAM` (the dev/test provider is refused there, exit 78).
- SIGTERM/SIGINT/SIGHUP: stops accepting, removes the socket, reaps the provider, exit 0 (`scripts/daemon-sigterm-check.sh`).
- Provider env is the fixed allowlist `emza_plugin_host::env::ALLOWED_ENV`; the parent environment is not forwarded.
