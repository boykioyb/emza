# ADR-0004: IPC/RPC transport and versioning

- **Status:** proposed · needs-POC — before M2: `P10` (UDS + mTLS loopback); remote portion (`ADR-0004.remote`) before M5: `P11.remote` (node as defined in `dependency-graph.md` §2.4)
- **Owner:** TL · Proposed POC executor: Dev-1 (Backend integrations and queues)
- **Sources:** decisions.md (open ADR #4), R02, `docs/architecture/system.md`, `cluster.md`, `docs/engineering/protocol-events.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** closes before M2 (daemon, protocol crate); remote portion closes before M5

## Context
Local IPC and remote RPC share the same application contract. Jobs continue when the UI closes. On reconnect, replay events from the cursor, detect gaps, and resync from a snapshot. Authenticate every request and derive the principal from the authenticated connection. The spec lists Tokio, Axum, tonic, rustls, and Unix sockets as candidates, with tonic/gRPC marked "validate M1". Nodes initiate outbound connections and open no public ports.

Library versions and APIs remain **UNKNOWN** until M0-T04 (DevOps) and P10. No upstream tonic/axum checks have been performed for this ADR.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | gRPC (tonic + prost) over a Unix domain socket (local) and mTLS TCP (remote), proto `emza.v1` | Clear schema evolution (reserved tags), server streaming, typed code generation, standard deadlines and metadata | More complex code generation and builds, harder to debug than JSON |
| B | JSON-RPC 2.0 over UDS/WebSocket (serde) | Simple, easy to debug, similar to Codex app-server | Requires custom versioning, streaming, and backpressure. Weaker schema |
| C | HTTP REST + SSE (Axum) | Familiar | Poor bidirectional streaming, two kinds of contract |
| D | Cap'n Proto / custom framing | Performance | Small ecosystem and custom implementation cost |

## Trade-offs
A already matches the rules in `protocol-events.md` (reserved fields, unknown enums, deadlines, streams). B costs less initially but requires building features that A already provides. Use the same transport locally and remotely to avoid two code paths (rule "no duplicated local/remote logic").

## Proposed decision
1. **A**: one proto contract, `emza.v1`, with two bindings: UDS (local, with peer credential and file permission checks) and mTLS TCP (remote, using TLS even over LAN/VPN).
2. Require a handshake. The client sends its version range and capabilities, and the server returns the selected version and capabilities. A mismatch produces an error with a stable code.
3. Event stream: use server streaming with a `cursor`. The client reconnects using its last cursor and fetches a snapshot if the server reports a `gap`. Limit message size and rate, enforce backpressure, and propagate cancellation.
4. Node → control plane uses an outbound connection from the node. Terminal and file streams go through the control plane, with no open node port.
5. Local mode: one daemon (`emza-server`) also hosts the node role in-process. The UI runs in a separate process and connects over UDS. Finalize after P10.
6. Wire DTOs live in `crates/protocol`, and the typed client lives in `crates/client` (proposed in ADR-0015) so desktop, CLI, and supervisor do not pull in the application layer.
7. *(M1 proposal from P11, pending PO decision.)* Use the Dev-1 P11 implementation as the reference and the DevOps scripts for measurements. The node process follows a common contract for exit codes and wire codes. The enum lives in `crates/protocol` starting in M2, and `apps/node` uses it in M5. See "POC evidence / risks" for details.

## Consequences
Requires `protoc` and a build script, or pure-Rust code generation (to be checked in M1). Provide contract fixtures for old and new versions, duplicates, reconnects, and stale leases (P10/P12). If tonic falls short of the UDS and streaming requirements → consider B and update the ADR.

## POCs required for closure
- **P10**: close the UI while a job runs, reconnect, replay from the cursor, detect gaps, and measure latency and backpressure over UDS.
- **P11**: two Mac Minis, mTLS enrollment, heartbeat, and an outbound node connection. *The remote portion (`ADR-0004.remote`) blocks only M5. P10 closes the local portion (UDS, handshake, cursor) before M2.*

## POC evidence / risks (M1, updated 2026-12-01)
Status remains **proposed · needs-POC**. This section records only P11 local. P10 results (`docs/poc/results/P10.md`) have yet to be incorporated into this ADR. P10.md explicitly states that option A (tonic) has yet to be tested.

### P11 local: two overlapping implementations
According to `docs/poc/results/P11.md`, both implementations received PASS on 1 machine and carry the PROVISIONAL label. `P11.remote` is BLOCKED-USER, so `ADR-0004.remote` remains open.
- **Dev-1**, `poc/P11-multinode/` (crate `p11-multinode`). TL reran it at 2026-12-01 ~15:15 +07 with `CARGO_TARGET_DIR=<tmp> cargo test --offline -- --nocapture`: **exit 0**, `4 passed`, and the revoked node exited with `Some(77)`. All exit 78 assertions passed (invalid token, expired token, previously used token, and re-enrollment of a revoked ID).
- **DevOps**, `poc/P11-multinode/harness/` + `scripts/`. TL reviewed the source only because `run-local.sh` overwrites `evidence/last-run.txt`. That file currently contains the 08:04:48Z run (detection 1621/1879/1902 ms, revocation 256 ms), which differs from the P11.md table (08:02Z run: 1666/1871/1961 ms, 182 ms).

| Criterion | Dev-1 | DevOps |
|---|---|---|
| Framing | Reuses the P10 crate `p10-daemon-ipc` (JSON lines, 64 KiB) | Custom framing (`harness/src/util.rs`) |
| Blocking revoked certificates | During the handshake (verifier wrapping `WebPkiClientVerifier`, `src/pki.rs:113-137`) **and** on every request | After the handshake: a valid CA-signed certificate still passes TLS, then the CP closes the connection (`harness/src/bin/p11-control.rs:300-305`) |
| Structure | Library (`cp.rs`, `node.rs`) + thin binaries. Rust tests spawn real processes | Monolithic binary (`p11-control.rs`, 459 lines) + bash |
| Exit code checks | Asserts actual exit codes (77, 78) | Greps for the log line `REVOKED by control plane` (`scripts/run-local.sh:108`) without asserting exit code 3 |
| Enrollment token | Test-grade (time + counter) | `/dev/urandom` |
| Liveness measurement | 1 sample (618 ms, heartbeat 100 ms / threshold 700 ms) | 5 kill cycles, min/median/max, with an expected window |
| Revocation measurement | CP-side (0.08–0.09 ms) | Node-side, driven by the heartbeat interval |
| Admin | UDS 0600, CLI pending | UDS 0600 + `p11-ctl`, JSON status for scripts |

Both implementations have three gaps (identified in source review, with no individual test runs):
- **A revoked node retries indefinitely after restart and never exits.** In Dev-1's version, the handshake fails with a generic `HandshakeFailure` alert, and `src/node.rs` treats it as a network failure. In the DevOps version, the CP closes the connection without sending a frame. P11.md reports that the DevOps version has `rejected_after_revoke>=2` after 1.2 s, consistent with this loop.
- **Transient errors are treated as permanent.** If the CP is unreachable at enrollment, the Dev-1 version exits with 78. The DevOps version panics on an `unwrap` of the TCP connection (exit 101).
- **Extraneous files.** `src/bin/p11-control.rs` and `src/bin/p11-ctl.rs` in the Dev-1 crate are older copies from the DevOps harness and are absent from `[[bin]]` (`autobins = false`).

### Proposal 1: reference implementation for M2/M5 (proposed, pending PO decision)
**Deliberate consolidation:** use **Dev-1** as the reference implementation and point the **DevOps scripts** at the Dev-1 binaries for measurements. The `harness/` crate is excluded from the reference.

Rationale:
1. The Dev-1 version reuses P10 framing, so local and remote share a code path (see Trade-offs above, rule "no duplicated local/remote logic"). The DevOps version uses its own framing.
2. The Dev-1 version blocks revoked certificates during the handshake, before they can reach the application layer. This matches `protocol-events.md`: "principal derived from verified connection".
3. The library and binaries are separate, and the tests assert actual exit codes. The tests can therefore be carried over directly as contract tests for `crates/protocol` (M2) and `crates/cluster` (M5).
4. The DevOps scripts test at the process level as a black box (start/stop/kill, detection-time distribution, and node-side revocation measurement). This is what `P11.remote` needs on 2 Mac Minis, where a Rust test under a single parent process will not work.
5. The reference implementation takes on two strengths of the DevOps version: CSPRNG-generated tokens and measurements across multiple rounds.

The following decisions remain **open** after selecting a reference implementation:
- JSON lines in place of gRPC: #1 is still pending, and tonic has yet to be tested.
- Heartbeat thresholds: both use experimental values. This belongs to ADR-0007 / P12.
- CSR-based enrollment with a key generated on the node (ADR-0010 #2): both versions currently have the CP generate the node key.

Follow-up work (Dev-1/DevOps implement, TL reviews):
- **Dev-1:**
  - Add a thin `p11-ctl` over the admin UDS, with every JSON status field the scripts need (`nodes.*.revoke_ms`, `first_rejected_ms`, `last_accepted_ms`, `rejected_after_revoke`, `counters.*`).
  - Apply the contract in Proposal 2.
  - Switch to CSPRNG-generated tokens.
  - Delete the 2 extraneous files in `src/bin/`.
- **DevOps:**
  - Point `scripts/lib.sh` at the Dev-1 binaries.
  - Assert actual exit codes without grepping logs.
  - Record timestamped evidence without overwriting earlier runs.
  - Once the scripts run against the Dev-1 version, mark `harness/` as archived.

### Proposal 2: node process exit code contract, v1 (proposed, pending PO decision)
Principles:
1. **Use exit codes only for terminal states**, where human intervention or an upgrade is required for the node to proceed. For transient errors (unreachable CP, network loss, handshake timeout), the node **keeps running**. It retries with capped backoff and jitter and reports `cp_unreachable` through logs and health status.
2. **Use `sysexits.h` codes** (in the macOS SDK, `usr/include/sysexits.h`). The header states: "Error numbers begin at EX__BASE to reduce the possibility of clashing with other exit statuses". This range avoids 1/2 (general error, usage), 101 (Rust panic, verified by TL: `panic!` → exit 101 with rustc 1.94.1), and 126/127/128+n (shell). Retain Dev-1's 77 because it matches `EX_NOPERM`.
3. **Each exit has a stable wire code** (`protocol-events.md`: "stable machine code + safe message + retryable flag") and a structured log line written immediately before exit. Keep the wire codes that both implementations already use: `token_invalid`, `token_expired`, `token_used`, `revoked`.
4. **The node must be able to recognize revocation during the handshake.** The CP verifier returns `rustls::Error::InvalidCertificate(CertificateError::Revoked)` in place of `Error::General`. rustls 0.23.46 maps this error to the TLS alert `certificate_revoked` (`src/error.rs:639`, source reviewed, execution pending). The node exits with 77 on receiving that alert.
5. **Persist terminal state** as a tombstone in the node's state directory. If the supervisor restarts it, the node immediately exits with the same code without contacting the CP.

| Exit | Name (`sysexits.h`) | When | Wire code | Supervisor | Current Dev-1 | Current DevOps |
|---:|---|---|---|---|---|---|
| 0 | `EX_OK` | Clean shutdown: SIGTERM, drain completes, shutdown command | — | No restart | Absent (runs until killed) | Absent |
| 64 | `EX_USAGE` | Invalid CLI arguments | — | No restart, report error | 2 | `expect` panic (101) |
| 65 | `EX_DATAERR` | CP rejects enrollment: invalid, expired, or used token, or invalid or already used node ID (including a revoked ID) | `token_invalid`, `token_expired`, `token_used`, `node_id_invalid_or_taken` | No restart, requires a new token or ID | 78 | 4 |
| 76 | `EX_PROTOCOL` | No protocol version overlap with the CP (#2), or the CP returns an invalid frame | `version_unsupported`, `bad_frame` (P10 codes) | No restart until upgrade | Absent | 4 ("bad response") |
| 77 | `EX_NOPERM` | Revoked certificate: receives `revoked` on an open connection or the TLS alert `certificate_revoked` | `revoked` | No restart, admin investigates and enrolls a new ID | 77 (open connection only) | 3 (open connection only) |
| 78 | `EX_CONFIG` | Invalid local configuration or state: missing or unreadable CA or CP address, invalid identity, neither identity nor token present, or key file mode other than 0600 | — | No restart | `expect("ca")` panic (101) | 5 |
| 70 | `EX_SOFTWARE` | Self-detected internal error (broken invariant) | — | Restart with backoff | — | — |
| 101 | (Rust panic) | Uncaught panic | — | Restart with backoff and count crash loops | `expect` | `unwrap` |
| No exit | — | CP unreachable, network loss, timeout | `cp_unreachable` (health/log) | — | Exits 78 at enrollment, reconnects indefinitely during operation | Panics with 101 at enrollment, reconnects indefinitely during operation |

Supervisor mapping:
- **`apps/supervisor`** (M2), when running the node as a child process: apply the table directly. Restart with backoff after 70, 101, and crash signals. Stop and alert on 64, 65, 76, 77, 78.
- **systemd** (Linux node): `Restart=on-failure` + `RestartPreventExitStatus=64 65 76 77 78`. According to `systemd.service` (systemd 262, freedesktop.org, checked 2026-12-01), this setting "will prevent automatic service restarts, regardless of the restart setting configured with `Restart=`" and accepts numeric codes or names.
- **launchd:** `KeepAlive.SuccessfulExit` only distinguishes 0 from exit codes other than 0. There is no per-code option. When there are multiple keys, launchd ORs them and throttles at 10 s by default (`man launchd.plist`, macOS 27.0, checked 2026-12-01). The tombstone (principle 5) is therefore required. Another candidate is `KeepAlive.PathState` pointing at `run.enabled`, which the node deletes on entering a terminal state. This has yet to be tested.

**Still to verify:**
- Whether the `certificate_revoked` alert reaches the node as the source suggests.
- Tombstones and `PathState` under launchd.
- Linux/systemd.
- Neither P11 implementation has applied the contract yet.
- The shared wire codes with P10's `version_unsupported` / `bad_frame` have yet to be adopted.

Check in P11 round 2 (local) and `P11.remote` (M5).

## Evidence
This ADR has no upstream check for tonic/axum (UNKNOWN) and is based on the internal spec. M0-T04 records versions and licenses. P11 local: `docs/poc/results/P11.md` and "POC evidence / risks" above. Upstream sources checked on 2026-12-01: `sysexits.h` (macOS SDK), `man launchd.plist` (macOS 27.0), systemd.service (systemd 262), and rustls 0.23.46 source.
