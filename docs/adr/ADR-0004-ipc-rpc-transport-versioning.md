# ADR-0004: IPC/RPC transport and versioning

- **Status:** proposed · needs-POC — before M2: `P10` (UDS + loopback mTLS); the remote part (`ADR-0004.remote`) before M5: `P11.remote` (nodes per `dependency-graph.md` §2.4)
- **Owner:** TL · proposed POC executor: Dev-1 (Backend integration & queues)
- **Sources:** decisions.md (open ADR #4), R02, `docs/architecture/system.md`, `cluster.md`, `docs/engineering/protocol-events.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** closed before M2 (daemon, protocol crate); the remote part before M5

## Context
Local IPC and remote RPC share the application contract. Closing the UI does not stop jobs; reconnecting must replay events by cursor, detect gaps, and resync snapshots. Every request is authenticated, with the principal derived from the authenticated connection. The spec lists Tokio, Axum, tonic, rustls and Unix sockets as candidates; tonic/gRPC is a "validate in M1" candidate. Nodes open outbound connections (no public ports).

Library versions and APIs: **UNKNOWN** until M0-T04 (DevOps) and P10. This ADR has not checked tonic/axum upstream.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | gRPC (tonic + prost) over Unix domain sockets (local) and mTLS TCP (remote), proto `emza.v1` | Clear schema evolution (reserved tags), server streaming, typed codegen, standard deadlines/metadata | More complex codegen/build; harder to debug than JSON |
| B | JSON-RPC 2.0 over UDS/WebSocket (serde) | Simple, easy to debug; like the Codex app-server | Versioning/streaming/backpressure must be built by hand; weak schema |
| C | HTTP REST + SSE (Axum) | Familiar | Poor bidirectional streaming; two contract styles |
| D | Cap'n Proto / custom framing | Performance | Small ecosystem, build-it-yourself cost |

## Trade-offs
A already matches the rules in `protocol-events.md` (reserved fields, unknown enums, deadlines, streams). B is cheaper at first but must build what A already has. Local and remote use the same transport to avoid two code paths (the "no duplicated local/remote logic" rule).

## Proposed decision
1. **A**: one proto contract `emza.v1`, two bindings: UDS (local, checking peer credentials + file permissions) and mTLS TCP (remote, over LAN/VPN, still TLS).
2. Mandatory handshake: the client sends a version range + capabilities; the server returns the chosen version + capabilities; a mismatch → an error with a stable code.
3. Event streams: server streaming with a `cursor`; clients reconnect with the last cursor, the server reports a `gap` → the client fetches a snapshot. Limits on message size, rate, backpressure; cancellation propagates.
4. Node → control plane is an outbound connection from the node; terminal/file streams go through the control plane (no node ports opened).
5. Local mode: one daemon (`emza-server`) that also contains the node role in-process; the UI is a separate process connecting over UDS. Settled after P10.
6. Wire DTOs live in `crates/protocol`; the typed client in `crates/client` (proposed in ADR-0015) so desktop/cli/supervisor do not pull in application.
7. *(M1 proposal from P11, awaiting the PO.)* Take Dev-1's P11 version as the reference and use DevOps' measurement scripts. Node processes follow a shared exit code + wire code contract; the enum lives in `crates/protocol` from M2, used by `apps/node` in M5. Details in "POC evidence / risks".

## Consequences
Needs `protoc`/a build script or pure-Rust codegen (checked in M1). Contract fixtures for old/new versions, duplicates, reconnects, stale leases (P10/P12). If tonic does not support UDS/streaming well enough → consider B and update the ADR.

## POC to close
- **P10**: close the UI while a job runs, reconnect, replay by cursor, detect gaps, measure latency/backpressure over UDS.
- **P11**: two Mac Minis, mTLS enrollment, heartbeats, outbound nodes. *The remote part (`ADR-0004.remote`): only blocks M5; the local part (UDS, handshake, cursor) closes with P10 before M2.*

## POC evidence / risks (M1, updated 2026-12-01)
Status stays **proposed · needs-POC**. This section only records local P11. P10 results (`docs/poc/results/P10.md`) are not recorded in this ADR yet; P10.md states clearly that option A (tonic) was not tried.

### Local P11: two overlapping implementations
Per `docs/poc/results/P11.md`, both versions PASS at 1-machine scope, labelled PROVISIONAL. `P11.remote` is BLOCKED-USER, so `ADR-0004.remote` cannot close.
- **Dev-1**, `poc/P11-multinode/` (crate `p11-multinode`). The TL reran it at 2026-12-01 ~15:15 +07 with `CARGO_TARGET_DIR=<tmp> cargo test --offline -- --nocapture`: **exit 0**, `4 passed`, the revoked node exits `Some(77)`. The exit 78 asserts (bad token, expired token, used token, re-enrolling a revoked id) all pass.
- **DevOps**, `poc/P11-multinode/harness/` + `scripts/`. The TL only read the source without rerunning, because `run-local.sh` overwrites `evidence/last-run.txt`. That file currently holds the 08:04:48Z run (detect 1621/1879/1902 ms, revoke 256 ms), different from the numbers in P11.md's table (the 08:02Z run: 1666/1871/1961 ms, 182 ms).

| Criterion | Dev-1 | DevOps |
|---|---|---|
| Framing | reuses the P10 crate `p10-daemon-ipc` (JSON lines, 64 KiB) | hand-written (`harness/src/util.rs`) |
| Blocking revoked certs | in the handshake (a verifier wrapping `WebPkiClientVerifier`, `src/pki.rs:113-137`) **and** on every request | after the handshake: a valid CA cert still passes TLS, then the CP closes the connection (`harness/src/bin/p11-control.rs:300-305`) |
| Structure | lib (`cp.rs`, `node.rs`) + thin bins; Rust tests spawn real processes | a monolithic binary (`p11-control.rs`, 459 lines) + bash |
| Exit code checks | asserts real exit codes (77, 78) | greps the log line `REVOKED by control plane` (`scripts/run-local.sh:108`), does not assert code 3 |
| Enroll tokens | test-grade (time + counter) | `/dev/urandom` |
| Liveness measurement | 1 sample (618 ms, hb 100 ms / threshold 700 ms) | 5 kill rounds, min/median/max, with an expected window |
| Revoke measurement | CP side (0.08–0.09 ms) | node side, per heartbeat period |
| Admin | UDS 0600, no CLI yet | UDS 0600 + `p11-ctl`, status JSON for scripts |

Both versions share three weaknesses (from reading the source, each case not run separately):
- **A revoked node that is restarted reconnects forever and never exits.** Dev-1's version: the handshake is refused with the generic `HandshakeFailure` alert, and `src/node.rs` treats that as a network loss. DevOps' version: the CP closes the connection without sending a frame. P11.md records `rejected_after_revoke>=2` after 1.2 s for the DevOps version, consistent with this loop.
- **Transient errors are treated as permanent.** When the CP is unreachable during enrollment, Dev-1's version exits 78; DevOps' version panics on an `unwrap` of the TCP connection (exit 101).
- **Leftover files.** `src/bin/p11-control.rs` and `src/bin/p11-ctl.rs` in Dev-1's crate are old copies of the DevOps harness, not listed in `[[bin]]` (`autobins = false`).

### Proposal 1: the reference implementation for M2/M5 (proposed, the PO settles it)
**A deliberate merge:** the reference code is **Dev-1's** version; the measurement tools are **DevOps' scripts**, pointed at Dev-1's binary. The `harness/` crate is not the reference.

Reasons:
1. Dev-1's version reuses P10 framing, so local and remote share one code path (Trade-offs above, the "no duplicated local/remote logic" rule). DevOps' version has its own framing.
2. Dev-1's version blocks revoked certs inside the handshake, so such certs never reach the application layer. This matches `protocol-events.md`: "principal derived from verified connection".
3. Lib/bin are separate and tests assert real exit codes, so they convert directly into contract tests for `crates/protocol` (M2) and `crates/cluster` (M5).
4. DevOps' scripts are process-level black boxes (start/stop/kill, detection time distributions, node-side revoke measurement). This is exactly what `P11.remote` needs on 2 Mac Minis, where Rust tests running under one parent process cannot be used.
5. The reference adopts two strengths of the DevOps version: CSPRNG tokens and multi-round measurement.

Choosing the reference does **not** settle:
- JSON lines instead of gRPC: #1 is still pending, tonic not tried.
- Heartbeat thresholds: both are trial values; they belong to ADR-0007 / P12.
- Enrollment by CSR with a node-generated key (ADR-0010 #2): both versions currently have the CP generate the node's key.

Follow-up work (done by Dev-1/DevOps, reviewed by the TL):
- **Dev-1:**
  - Add a thin `p11-ctl` over the admin UDS, with status JSON containing every field the scripts need (`nodes.*.revoke_ms`, `first_rejected_ms`, `last_accepted_ms`, `rejected_after_revoke`, `counters.*`).
  - Apply the contract in Proposal 2.
  - Move tokens to a CSPRNG.
  - Delete the 2 leftover files in `src/bin/`.
- **DevOps:**
  - Point `scripts/lib.sh` at Dev-1's binary.
  - Assert real exit codes instead of grepping logs.
  - Write evidence by timestamp, without overwriting.
  - Once the scripts run against Dev-1's version, mark `harness/` as archived.

### Proposal 2: the node process exit code contract, v1 (proposed, the PO settles it)
Principles:
1. **Exit codes are only for terminal states**, i.e. states where the node can only continue after human intervention or an upgrade. For transient errors (CP unreachable, network loss, handshake timeout), the node **does not exit**: it retries with capped backoff plus jitter, and reports `cp_unreachable` through logs/health.
2. **Use `sysexits.h` codes** (in the macOS SDK, `usr/include/sysexits.h`). The header says: "Error numbers begin at EX__BASE to reduce the possibility of clashing with other exit statuses". This range avoids 1/2 (generic, usage), 101 (Rust panic; the TL checked that `panic!` → exit 101 with rustc 1.94.1) and 126/127/128+n (shell). Dev-1's 77 is kept because it matches `EX_NOPERM`.
3. **Every exit comes with a stable wire code** (`protocol-events.md`: "stable machine code + safe message + retryable flag") and a structured log line written just before exiting. The wire codes keep the names both versions already share: `token_invalid`, `token_expired`, `token_used`, `revoked`.
4. **Revocation must be recognisable right at the handshake.** The CP's verifier returns `rustls::Error::InvalidCertificate(CertificateError::Revoked)` instead of `Error::General`. rustls 0.23.46 maps this error to the TLS alert `certificate_revoked` (`src/error.rs:639`; source read, not run). A node receiving that alert exits 77.
5. **Terminal states are persisted** as a tombstone in the node's state directory. When the supervisor restarts it, the node exits immediately with the same code without contacting the CP.

| Exit | Name (`sysexits.h`) | When | Wire code | Supervisor | Dev-1 today | DevOps today |
|---:|---|---|---|---|---|---|
| 0 | `EX_OK` | clean stop: SIGTERM, drain finished, shutdown command | — | no restart | none (runs until killed) | none |
| 64 | `EX_USAGE` | bad CLI arguments | — | no restart, report the error | 2 | `expect` panic (101) |
| 65 | `EX_DATAERR` | the CP refuses enrollment: bad / expired / used token; invalid or taken node id (including revoked ids) | `token_invalid`, `token_expired`, `token_used`, `node_id_invalid_or_taken` | no restart; needs a new token or id | 78 | 4 |
| 76 | `EX_PROTOCOL` | the protocol version does not overlap with the CP (#2), or the CP returns an invalid frame | `version_unsupported`, `bad_frame` (P10 codes) | no restart until upgraded | not yet | 4 ("bad response") |
| 77 | `EX_NOPERM` | the cert has been revoked: `revoked` received on an open connection, or the TLS alert `certificate_revoked` | `revoked` | no restart; the admin investigates, enrolls a new id | 77 (only on an open connection) | 3 (only on an open connection) |
| 78 | `EX_CONFIG` | broken local configuration or state: missing / unreadable CA or CP address; broken identity; neither identity nor token; key file not 0600 | — | no restart | `expect("ca")` panic (101) | 5 |
| 70 | `EX_SOFTWARE` | a self-detected internal error (broken invariant) | — | restart with backoff | — | — |
| 101 | (Rust panic) | uncaught panic | — | restart with backoff; count crash loops | `expect` | `unwrap` |
| no exit | — | CP unreachable, network loss, timeout | `cp_unreachable` (health/log) | — | exits 78 during enrollment; reconnects forever while running | panics 101 during enrollment; reconnects forever while running |

Mapping to supervisors:
- **`apps/supervisor`** (M2), when running the node as a child process: applies the table above directly. Restart with backoff for 70, 101 and crash signals. Stop and alert for 64, 65, 76, 77, 78.
- **systemd** (Linux nodes): `Restart=on-failure` + `RestartPreventExitStatus=64 65 76 77 78`. Per `systemd.service` (systemd 262, freedesktop.org, checked 2026-12-01), this setting "will prevent automatic service restarts, regardless of the restart setting configured with `Restart=`" and accepts numbers or names.
- **launchd:** `KeepAlive.SuccessfulExit` only distinguishes 0 from non-zero. There is no per-code option. With several keys launchd ORs them, and throttles 10 s by default (`man launchd.plist`, macOS 27.0, checked 2026-12-01). Hence the tombstone (principle 5). Another candidate is `KeepAlive.PathState` pointing at a `run.enabled` file that the node deletes on entering a terminal state; not tried.

**Not checked:**
- That the `certificate_revoked` alert reaches the node as the source suggests.
- Tombstones and `PathState` under launchd.
- Linux/systemd.
- Neither P11 version applies the contract yet.
- The wire codes shared with P10's `version_unsupported` / `bad_frame` are not applied either.

Checked in P11 round 2 (local) and `P11.remote` (M5).

## Evidence
No upstream check for tonic/axum in this ADR yet (UNKNOWN); based on the internal spec. Versions/licences recorded by M0-T04. Local P11: `docs/poc/results/P11.md` and the "POC evidence / risks" section above. Upstream checked 2026-12-01: `sysexits.h` (macOS SDK), `man launchd.plist` (macOS 27.0), systemd.service (systemd 262), rustls 0.23.46 source.
