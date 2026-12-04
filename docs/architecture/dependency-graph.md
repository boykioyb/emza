# Dependency graph — crates/modules and milestones/POCs

- **Owner:** TL · M0-T02 · Date: 2026-12-01
- **Status:** proposed. F01 rework after the M0-T07 review (2026-12-01) covers hard and soft edges, `.real`/`.remote` nodes, and USER gate policy checks (§2.1, §3). This is the **target** graph. No crates have been created yet (M2 creates the workspace, see `docs/delivery/runs/M0/architecture-skeleton.md`).
- **Sources:** `docs/engineering/repository-layout.md`, `architecture-rules.md`, `plugin-conventions.md`, `protocol-events.md`, `docs/poc/plan.md`, `docs/delivery/milestones.md`, ADR-0001…0015, `runs/M0/test-checklist.md` (QA run order).
- **Cycle checks:** The ` ```deps … ``` ` blocks below are the machine-readable source. The script at the end reads this file and checks for cycles, forbidden edges, and undeclared names. In M2, xtask replaces this script and compares the output of `cargo metadata --format-version 1` (ADR-0014) against this file.

## 1. Crate/module graph

### 1.1 Layer diagram (simplified)
```mermaid
flowchart TB
  subgraph apps["apps/* — composition roots (binary)"]
    desktop["emza-desktop"]
    server["emza-server (control plane + local node role)"]
    node["emza-node"]
    cli["emza (CLI)"]
    supervisor["emza-supervisor"]
  end
  subgraph adapters["Capability / adapter crates (no calls between adapters)"]
    transport; storage; runtime; scheduler; cluster; governance; vault; security; settings; pluginhost["plugin-host"]; learning; maintenance; workbench
  end
  client["client (typed RPC client)"]
  ds["design-system (Rune)"]
  telemetry["telemetry (used only by apps)"]
  application["application (use cases + ports)"]
  domain["domain (pure)"]
  protocol["protocol (emza.v1 DTO/proto)"]
  sdk["sdk (public extension contract)"]
  packages["packages/providers/{claude-code,codex,mock}"]

  desktop --> ds & client & protocol & telemetry
  cli --> client & protocol & telemetry
  supervisor --> client & protocol & telemetry
  server --> adapters & application & domain & protocol & telemetry
  node --> transport & runtime & workbench & security & pluginhost & application & domain & protocol & telemetry
  client --> protocol
  adapters --> application --> domain
  transport --> protocol
  pluginhost --> sdk
  packages --> sdk
```
Arrows mean "depends on" (Cargo dependency). The `deps crate` block in 1.3 lists the exact edges. The diagram illustrates the layers.

### 1.2 Crate inventory
| Node | Path | Package | Role | Introduced in |
|---|---|---|---|---|
| domain | `crates/domain` | `emza-domain` | Pure entities, value objects, and invariants, with no I/O | M2 |
| application | `crates/application` | `emza-application` | Use case, port (trait), orchestration authorization | M2 |
| protocol | `crates/protocol` | `emza-protocol` | Wire DTO/proto `emza.v1`, handshake, error code | M2 |
| client | `crates/client` | `emza-client` | Typed client for desktop/cli/supervisor (ADR-0015 #4) | M2 |
| transport | `crates/transport` | `emza-transport` | Server-side IPC (UDS) / RPC (mTLS) adapter, node↔control-plane link | M2 |
| storage | `crates/storage` | `emza-storage` | Repository SQLite, outbox, blob, migration | M2 |
| settings | `crates/settings` | `emza-settings` | Pure registry + resolver (ADR-0011) | M2 |
| security | `crates/security` | `emza-security` | Policy, credential broker, sandbox adapter | M2 |
| vault | `crates/vault` | `emza-vault` | Scoped knowledge/memory/artifact, ACL (M2 run 2: evaluation + gateway, pure; vocabulary and ports in `application::vault`, `Principal` in `domain`, ADR-0020) | M2 |
| plugin-host | `crates/plugin-host` | `emza-plugin-host` | Package lifecycle, capability, process isolation (ADR-0008) | M2 |
| runtime | `crates/runtime` | `emza-runtime` | Provider session, worker, process supervisor | M2 (mock) → M3 |
| telemetry | `crates/telemetry` | `emza-telemetry` | Subscriber tracing, metrics, redaction adapter | M2 |
| sdk | `sdk/` | `emza-sdk` | Public plugin contract (ADR-0015 #13) | M2 |
| providers-mock | `packages/providers/mock` | `emza-provider-mock` | Mock provider via the SDK, for dev/test only (ADR-0015 #7) | M2 |
| design-system | `crates/design-system` | `emza-design-system` | Token + component Rune | M3 |
| providers-claude-code | `packages/providers/claude-code` | `emza-provider-claude-code` | Adapter Claude Code (ADR-0002) | M3 |
| providers-codex | `packages/providers/codex` | `emza-providers-codex` | Adapter Codex app-server (ADR-0002); depends on `sdk` only, std process APIs, no `nix` | M3 |
| scheduler | `crates/scheduler` | `emza-scheduler` | Durable job, DAG, placement | M4 |
| governance | `crates/governance` | `emza-governance` | Goal, adaptive execution, quota, quality gate | M4 |
| cluster | `crates/cluster` | `emza-cluster` | Node registry, lease, heartbeat | M5 |
| workbench | `crates/workbench` | `emza-workbench` | File/editor/PTY/layout service | M6 |
| learning | `crates/learning` | `emza-learning` | Proposal, evaluation, version | M7 |
| maintenance | `crates/maintenance` | `emza-maintenance` | GC, health, recovery, retention | M7 |
| desktop | `apps/desktop` | `emza-desktop` | Composition root Rune | M3 |
| server | `apps/server` | `emza-server` | Composition root control plane (+ local node role, ADR-0004 #5) | M2 |
| node | `apps/node` | `emza-node` | Composition root execution node | M5 |
| cli | `apps/cli` | `emza-cli` (binary `emza`) | Admin commands | M2 |
| supervisor | `apps/supervisor` | `emza-supervisor` | Lifecycle/update/rollback | M2 |
| xtask | `xtask/` | `xtask` | Architecture checks and packaging | M2 |
| tests-harness | `tests/` | `emza-tests` | Contract/E2E/security/recovery cross-crate | M2 |

Composition roots gain additional edges when the corresponding crates are created (for example, `server → scheduler` starting in M4). The block below shows the target state after M7.

### 1.3 Edges (machine-readable source)
```deps crate
# node: dependencies (space-separated). Internal crates only.
domain:
protocol:
sdk:
telemetry:
design-system:
application: domain
storage: application domain
runtime: application domain
scheduler: application domain
cluster: application domain
governance: application domain
vault: application domain
security: application domain
settings: application domain
learning: application domain
maintenance: application domain
workbench: application domain
plugin-host: application domain sdk
transport: application domain protocol
client: protocol
providers-mock: sdk protocol                       # protocol: only the SHA-256 helper, so the mock can say what it read (contract 12, F7 allows it)
providers-claude-code: sdk
providers-codex: sdk
desktop: design-system client protocol telemetry
server: application domain protocol transport storage runtime scheduler cluster governance vault security settings plugin-host learning maintenance workbench telemetry
node: application domain protocol transport runtime workbench security plugin-host telemetry
cli: client protocol telemetry
supervisor: client protocol telemetry
xtask:
tests-harness: domain application protocol client transport storage runtime scheduler cluster governance vault security settings plugin-host learning maintenance workbench telemetry sdk providers-mock
```

```deps groups
pure: domain protocol sdk design-system
core: application
capability: transport storage runtime scheduler cluster governance vault security settings plugin-host learning maintenance workbench
clientlib: client
observability: telemetry
app: desktop server node cli supervisor
package: providers-mock providers-claude-code providers-codex
tooling: xtask tests-harness
```

### 1.4 Internal dependency restrictions
| # | Rule | Source | How it is checked |
|---|---|---|---|
| F1 | `domain`, `protocol`, `sdk`, and `design-system` have no internal crate dependencies | architecture-rules (pure domain, DTOs separate from the domain, design system independent of business logic, public SDK) | `deps forbid` block |
| F2 | `application` depends only on `domain` and imports no concrete storage/transport/UI implementations | architecture-rules | `deps forbid` |
| F3 | Capability crates do not depend on each other. They communicate through ports in `application` | architecture-rules, ADR-0015 #9 | `deps forbid` |
| F4 | Capability crates may depend only on `application` and `domain`, with `protocol` also allowed for `transport` and `sdk` also allowed for `plugin-host` | architecture-rules | `deps forbid` |
| F5 | **No direct UI access to runtime/DB:** `desktop` has no dependency on `application`, `domain`, or any capability crate. It accesses services only via `client` → `protocol` | architecture-rules ("UI calls service, never writes database"), R01 UI-independent runtime | `deps forbid` |
| F6 | `client` depends only on `protocol` | ADR-0015 #4 | `deps forbid` |
| F7 | **No plugin access to the DB:** `packages/*` may depend only on `sdk` (and `protocol` if strictly necessary). `storage`, `domain`, and `application` are forbidden. `plugin-host` does not depend on `storage` (F3). Plugins access data only through the host API with ACLs | CLAUDE.md, plugin-conventions, ADR-0008 | `deps forbid` |
| F8 | No crate depends on `apps/*` | repository-layout (`main.rs` only wires components together) | `deps forbid` |
| F9 | Only `apps/*` (and tests-harness) depend on `telemetry`. Libraries use the `tracing` facade | architecture-rules (telemetry introduces no cycles), ADR-0015 #8 | `deps forbid` |
| F10 | No crate depends on `xtask`/`tests-harness` | testing-ci | `deps forbid` |
| F11 | No cycles | architecture-rules | script/xtask |

```deps forbid
# <from> -> <to> [except <allowed>]; names are crates, groups, or *.
pure -> *                                                     # F1
application -> * except domain                                # F2
capability -> capability                                      # F3
capability -> * except application domain protocol sdk        # F4 (general rule)
storage runtime scheduler cluster governance vault security settings learning maintenance workbench -> protocol sdk   # F4 details
transport -> sdk                                              # F4 details
plugin-host -> protocol                                       # F4 details
desktop -> core capability domain                             # F5
clientlib -> * except protocol                                # F6
package -> * except sdk protocol                              # F7
* -> app                                                      # F8
pure core capability clientlib package -> observability       # F9
* -> tooling                                                  # F10
```

### 1.5 External dependency rules (checked in M2 by xtask + `cargo deny`)
External crates are **candidates** pending version pins (see `runs/M0/version-candidates.md`). `allow` = only the listed internal crates may depend on the external crate directly. `deny` = the listed internal crates must not depend on it.
```deps external
allow sqlx: storage                                  # SQL in storage only (persistence.md)
allow rusqlite: storage                              # if P14 selects rusqlite instead of SQLx
allow rune: desktop design-system                    # anomalyco/rune, git rev pin (ADR-0001, ADR-0015 #6)
allow rune-theme-opencode: design-system              # Rune theme (tokens + font), same repo and rev as rune (ADR-0026); design-system only, like rune-kit
allow unicode-normalization: desktop server vault    # NFC search/title validation (T17); the daemon stores group titles in NFC (contract 10, ADR-0023); the vault gateway normalizes document text and search queries to NFC before they reach the index (R2-32)
allow unicode-segmentation: desktop                  # grapheme-cluster title limit (T17)
allow jiff: desktop                                  # local date dd-mm-yyyy for new root thread titles (ADR-0022 phase 2, Batch 11)
allow base64: protocol sdk                          # chunks of an attachment on the wire and on a provider's stdio (contract 12, ADR-0025); `emza-protocol` and `emza-sdk` offer the codec, client, daemon, host and mock use that
allow sha2: protocol storage plugin-host                      # SHA-256 of an attachment: the shared helper (protocol) and the blob store that hashes what it receives (storage), contract 12, ADR-0025; plugin-host also hashes package files and computes the package digest (ADR-0021, R2-43)
allow toml: plugin-host                              # parses the package manifest `emza.toml` (ADR-0021, R2-41); 0.9.8 as proven offline in P13
allow semver: plugin-host                            # package version and SDK compatibility range (ADR-0021, R2-41)
allow tonic: protocol transport client               # gRPC candidate (ADR-0004)
allow prost: protocol
allow axum: transport                                # only if HTTP/WS is needed
allow rustls: transport client
allow nix: server plugin-host transport client supervisor # libc wrappers, unsafe_code stays forbidden: sigwait (server), killpg provider group (plugin-host, T05-F01), peer uid (transport, T08a), send buffer size of the client's UDS (client, contract 12: 8 KiB by default on macOS makes a 20 MiB attachment take 21 s at one flush per frame), SIGTERM and killpg of the daemon's own process group, and sigwait of the shutdown signals (supervisor, ADR-0019)
allow portable-pty: workbench runtime                # PTY candidate (P09)
allow alacritty_terminal: workbench design-system    # emulator candidate (P09)
deny tokio: domain                                   # MUST: domain has no dependency on the Tokio runtime
deny tokio: application sdk                          # SHOULD (proposed): async ports are runtime-agnostic; review in T07
deny anyhow: domain application protocol sdk         # rust-conventions: anyhow only at the binary/diagnostic boundary
deny bincode: *                                      # repo archived (version-candidates §5)
```

## 2. Milestone / POC / ADR graph

### 2.1 Conventions and gate criteria (F01 rework, 2026-12-01)
The PO approved the gate policy (`STATUS.md`, M0-T07 section). The graph below encodes that decision.

- **Hard edge** `X: Y` — X requires Y to have **a recorded outcome**. Y **does not** necessarily have to PASS (PO decision F10, `STATUS.md` section "M0 re-review"):
  - POC: a reproducible result recorded for the node's scope (see the scope table below), with one of five statuses: `PASS` / `PARTIAL` / `FAIL` / `BLOCKED-USER` / `PROVISIONAL-mock`. The "Gate criteria" table and M1 rules below specify which statuses X accepts.
  - Hard edge to an `ADR-*` node: Y must have a **real** result (`PASS` / `PARTIAL` / `FAIL`). An ADR is "done" when accepted. The decision may rely on `FAIL`/`PARTIAL` (choose an alternative or fallback and record it in the ADR). Changing the stack still requires user approval (ADR-0001).
  - Milestone: the exit gate has been met. `USER-*`: the user has provided the resource or made the decision.
- **Soft edge** `X: ~Y` — Y cannot run yet because it lacks a resource only the user can provide. X accepts `BLOCKED-USER` + a mitigation approved by the PO, or a real result if available. A soft edge is valid only if Y has a hard dependency on a `USER-*` node (checked by the script, §3).
- **Mock = PROVISIONAL.** `PROVISIONAL-mock` can mitigate `BLOCKED-USER`, but cannot replace `PASS` for a critical POC or close an ADR. `ADR-*` nodes have no soft edges (checked by the script).
- `Pnn` = M1 run using available resources (dev machine, mocks, loopback). `Pnn.real` = the same POC with a real provider account and a spending cap set by the user. `Pnn.remote` = the scope that requires 2 physical Mac Mini machines.
- `ADR-NNNN` = the scope that blocks the earliest gate. `ADR-NNNN.remote` / `.<part>` = the scope closed later.
- `USER-*` = a decision or resource only the user can provide (audit Q1, Q2, Q4). `deps usergate` lists the **first** milestone permitted and required to have a hard dependency on each `USER-*` node. Earlier milestones may only depend on it through soft edges.
- `P17-web-runtime` = a **proposed** POC that is not yet in `docs/poc/plan.md` (ADR-0009).

**Minimum scope of affected POC nodes.** QA records detailed acceptance criteria in `test-checklist.md`/`fixtures.md` (F03/F04).

| Node | Scope | Resources | Evidence type |
|---|---|---|---|
| `P02`, `P03` | No-login scope: `--version`, `--help`, `codex app-server generate-json-schema`, `initialize`, unauthenticated error behavior. Mock provider follows the documented contract | Dev machine | Real evidence for the no-account scope. Mock scope = PROVISIONAL |
| `P04` | Keychain/LaunchAgent with **Emza** test secrets. Filesystem isolation of `CLAUDE_CONFIG_DIR`/`CODEX_HOME` | Dev machine | Real evidence. Provider account login = PROVISIONAL |
| `P05` | Environment allowlist excludes `ANTHROPIC_API_KEY`/`OPENAI_API_KEY`. Deny methods with side effects (ADR-0013) on mock JSON-RPC | Dev machine | Real evidence for enforcement. Actual quota/billing = UNKNOWN |
| `P07` | Checkpoint handoff between 2 mock providers and 2 node processes on 1 machine | Dev machine | Mock provider scope = PROVISIONAL |
| `P10` | Local UDS + mTLS RPC over loopback | Dev machine | Real evidence for local/loopback. Real remote coverage is in `P11.remote` |
| `P11` (local) | Control plane + 2 node processes on 1 machine: enrollment, loopback mTLS, revocation, heartbeat, capability filtering, central quota (mock) | Dev machine | Real for the 1-machine scope |
| `P12` (local) | `kill -9`, simulated partition on 1 machine (`pfctl` or blocking loopback), stale lease rejection, checkpoint recovery, side effect reconciliation | Dev machine + admin privileges | Real for the 1-machine scope |
| `P02.real`…`P05.real` | Same POC with real test accounts. P04 = 2 accounts per provider with headless login. P05 = reported vs. estimated quota | `USER-accounts-spend` | Real evidence required before M3 |
| `P07.real` | Handoff with real providers | After `P02.real`, `P03.real` | Real evidence before M4 (ADR-0006) |
| `P11.remote`, `P12.remote` | 2 physical Mac Mini machines on the same LAN, MacBook disconnect, real network partition | `USER-hardware-p11` | Real evidence required before M5 (`milestones.md:45–48`) |

**Gate criteria**

| Gate | Hard edges: recorded outcomes required | Accepts `BLOCKED-USER` + mitigation (soft edges) | Mock / PROVISIONAL |
|---|---|---|---|
| M1 | P01–P16 (base nodes, within the scope in the table above): **each POC has a recorded, reproducible outcome**. Acceptable statuses follow the M1 rules below | `P02.real`–`P05.real`, `P11.remote`, `P12.remote` | Only mitigates `BLOCKED-USER`. Cannot replace `PASS` for a critical POC or close an ADR |
| M2 | M1 + ADR-0004/0005/0008/0010/0011/0014/0015, closed with evidence from 1 machine without `USER-*` resources | Inherits the soft-edge statuses from M1 | Cannot close an ADR |
| M3 | M2 + `P02.real`–`P05.real` + ADR-0001/0002/0003/0013 | No. Real provider accounts are hard dependencies | No |
| M4 | M3 + ADR-0006 (`P02.real`, `P03.real`, `P07.real`, local `P12`) + ADR-0007 (local `P11`, `P12`) | Remote scope is not yet required | No |
| M5 | M4 + `P11.remote`, `P12.remote` + ADR-0003/0004/0005/0006/0007/0010 `.remote` | No. 2 physical Mac Mini machines are a hard dependency | No |
| M6–M12 | As specified in §2.4 | — | No |

Starting at M3 for provider accounts and M5 for the 2 Mac Mini machines, edges to `.real`/`.remote` are hard and require **real** results. `BLOCKED-USER` no longer qualifies.

**M1 gate status rules** (PO decision F10, recorded at the end of `STATUS.md` and encoded here)
1. Each of the 16 POCs (P01–P16) has a recorded, reproducible result: `PASS` / `PARTIAL` / `FAIL` / `BLOCKED-USER` / `PROVISIONAL-mock`. A POC's status combines its base `Pnn` node and its `.real`/`.remote` nodes. The script does not check statuses because none of the POCs have run yet. It checks graph structure: the `M1:` line has all the **direct** hard edges to P01–P16 specified in `deps required` (§2.5; a missing edge causes exit 1 even if that POC is still transitively reachable via another POC), and soft edges only point to nodes blocked by `USER-*`.
2. **Critical POCs**: P01, P02, P03, P04, P05, P08, P10, P11, P12 (`docs/poc/plan.md:23`). These must `PASS` or be `BLOCKED-USER` + mitigation **only when** the missing resource can only be provided by the user. In the scope table, resource-dependent work is in `.real`/`.remote` (soft edges), so the base nodes run on the dev machine must `PASS`. If a base node is unexpectedly blocked on a resource only the user can provide (for example, admin privileges for `pfctl` in P12), record `BLOCKED-USER` + mitigation for the PO to accept under the same rule.
3. **Non-critical POCs**: P06, P07, P09, P13, P14, P15, P16. `FAIL`/`PARTIAL` do not block M1, but require an ADR update or backlog follow-up, and the corresponding capability **must stay disabled**.
4. *(PO accepted, `STATUS.md:68`)*: treat a non-critical POC whose only result is `PROVISIONAL-mock` or `BLOCKED-USER` as `PARTIAL` under item 3.

### 2.2 POC order: alignment with the QA proposal
The QA table (`test-checklist.md`, "M1 run order") and the TL's initial graph disagreed on the direction of P02/P03 ↔ P08. **Use QA's direction:** run P08 (sandboxing arbitrary processes: curl, subprocess, file, secret) **before** P02/P03 because Claude Code in `-p` mode runs the project's hooks/`.mcp.json` without prompting (ADR-0002). The P08 "send to Slack via MCP" case uses an MCP client/server stub. Rerun it with the real CLI after P02/P03 as a recheck outside the graph.

QA's 1→16 order **is a valid topological order** for the `Pnn` nodes (checked by the script in section 3). Run the `.real`/`.remote` nodes as soon as the user provides resources, outside the 1→16 order.

```mermaid
flowchart LR
  M0 --> P01 & P08 & P10 & P14
  P08 --> P02 & P03 & P13
  P10 --> P09
  P08 & P10 --> P11
  P02 & P03 --> P04 & P06
  P04 --> P05
  P02 & P03 & P06 & P14 --> P07
  P09 & P10 & P14 --> P15
  P01 & P08 & P13 --> P16
  P07 & P11 --> P12
  USERacc["USER: test account + spending cap"] --> P0xr["P02.real / P03.real"] --> P04r["P04.real"] --> P05r["P05.real"]
  P02 & P03 --> P0xr
  P0xr & P07 --> P07r["P07.real"]
  USERhw["USER: 2 Mac Mini"] --> P11r["P11.remote"] --> P12r["P12.remote"]
  P11 --> P11r
  P12 --> P12r
  P0xr & P04r & P05r & P11r & P12r -. "soft (M1)" .-> M1
  P05r == "hard" ==> M3
  P12r == "hard" ==> M5
```

### 2.3 Gate ADR → milestone
```mermaid
flowchart LR
  M1 --> M2 --> M3 --> M4 --> M5 --> M6 --> M7 --> M8
  M8 --> M9 & M10 & M11 & M12
  A4["ADR-0004/0005/0008/0010/0011/0014/0015 (1 machine)"] --> M2
  A1["ADR-0001/0002/0003/0013 + P02–P05.real"] --> M3
  A6["ADR-0006/0007 local (1 machine)"] --> M4
  A4r["ADR-0003/0004/0005/0006/0007/0010 .remote + P11/P12.remote"] --> M5
  A9["ADR-0009 (MVP viewer)"] --> M6
  A12["ADR-0012 retention"] --> M7
  A12t["ADR-0012.thresholds"] --> M8
  A9w["ADR-0009.web + P17"] --> M9
  A10s["ADR-0010.sync"] --> M11
  A13c["ADR-0013.cloud"] --> M12
```

### 2.4 Edges (machine-readable source)
```deps usergate
# USER node: FIRST milestone permitted and required to have a HARD dependency. Earlier milestones may use only soft edges (~).
USER-accounts-spend: M3          # P02–P05 need real providers before M3
USER-hardware-p11: M5            # P11/P12 remote require 2 physical Mac Mini machines before M5 (milestones.md:45–48)
```

```deps delivery
M0:
USER-accounts-spend: M0          # audit Q2/Q4, ADR-0013: test account + spending cap
USER-hardware-p11: M0            # audit Q1: 2 Mac Mini
# --- POCs run in M1 with available resources (scope: §2.1 table); the script computes waves automatically ---
P01: M0
P08: M0
P10: M0                          # UDS + mTLS loopback; real remote coverage in P11.remote
P14: M0
P02: P08                         # no-account scope + mock (PROVISIONAL)
P03: P08                         # generate-json-schema/initialize + mock (PROVISIONAL)
P09: P10
P13: P08
P11: P08 P10                     # local: control plane + 2 node processes on 1 machine
P04: P02 P03                     # Keychain/LaunchAgent with Emza test secrets
P06: P02 P03
P15: P09 P10 P14
P16: P01 P08 P13
P05: P04                         # env allowlist + deny methods with side effects, on mock
P07: P02 P03 P06 P14             # provider mock = PROVISIONAL
P12: P07 P11                     # local: kill -9 + simulated partition on 1 machine
# --- Real evidence requires resources only the user can provide (hard USER edges) ---
P02.real: P02 USER-accounts-spend
P03.real: P03 USER-accounts-spend
P04.real: P04 P02.real P03.real  # 2 accounts per provider, headless login
P05.real: P05 P04.real           # reported vs. estimated quota; zero spend remains UNKNOWN until measured
P07.real: P07 P02.real P03.real
P11.remote: P11 USER-hardware-p11
P12.remote: P12 P11.remote
# --- ADRs close only through hard edges (mocks do not close ADRs) ---
ADR-0001: P01 P09 P16
ADR-0002: P02.real P03.real P04.real P05.real
ADR-0003: P04.real P08 P16
ADR-0003.remote: ADR-0003 P11.remote
ADR-0004: P10
ADR-0004.remote: ADR-0004 P11.remote
ADR-0005: P14
ADR-0005.remote: ADR-0005 P11.remote P12.remote
ADR-0006: P02.real P03.real P07.real P12     # P12 = local, 1 machine
ADR-0006.remote: ADR-0006 P11.remote P12.remote
ADR-0007: P11 P12                            # local, 1 machine
ADR-0007.remote: ADR-0007 P11.remote P12.remote
ADR-0008: P08 P13
ADR-0009: P01
ADR-0010: P04 P14                            # Keychain for Emza secrets only, no provider account needed
ADR-0010.remote: ADR-0010 P11.remote
ADR-0011: M0
ADR-0012: P01 P14 P15
ADR-0013: P04.real P05.real USER-accounts-spend
ADR-0014: M0
ADR-0015: M0 P01
# --- Milestone ---
# M1: hard = each POC has a recorded outcome (PASS is not implicit); critical/non-critical follow the M1 rules in §2.1 (F10)
M1: P01 P02 P03 P04 P05 P06 P07 P08 P09 P10 P11 P12 P13 P14 P15 P16 ~P02.real ~P03.real ~P04.real ~P05.real ~P11.remote ~P12.remote
M2: M1 ADR-0004 ADR-0005 ADR-0008 ADR-0010 ADR-0011 ADR-0014 ADR-0015
M3: M2 ADR-0001 ADR-0002 ADR-0003 ADR-0013 P02.real P03.real P04.real P05.real
M4: M3 ADR-0006 ADR-0007
M5: M4 ADR-0003.remote ADR-0004.remote ADR-0005.remote ADR-0006.remote ADR-0007.remote ADR-0010.remote P11.remote P12.remote
M6: M5 ADR-0003 ADR-0008 ADR-0009
M7: M6 ADR-0012
ADR-0012.thresholds: ADR-0012 M7
M8: M7 ADR-0012.thresholds
P17-web-runtime: M8
ADR-0009.web: ADR-0009 P17-web-runtime
M9: M8 ADR-0009.web
M10: M8 ADR-0008 ADR-0013
ADR-0010.sync: ADR-0010 M8
M11: M8 ADR-0010.sync
ADR-0013.cloud: ADR-0013 M8
M12: M8 ADR-0013.cloud ADR-0005.remote
```

### 2.5 Required edges by gate (machine-readable source, Re-review 3 follow-up)
This block encodes the hard and soft edge columns of the **Gate criteria** table (§2.1). Keeping it separate from `deps delivery` prevents an accidental deletion in the graph from silently weakening a requirement. The script (§3) checks that each edge appears **directly** in `deps delivery`: `X` must be hard and `~X` must be soft. Transitive reachability cannot satisfy a direct-edge requirement (for example, `M1 → P16 → P13` does not satisfy `M1 → P13`) because each gate checks the specific POCs and ADRs named in the table. M6–M12 use §2.4 and have no separate rows. Changing this block changes gate policy and requires PO approval.
```deps required
M1: P01 P02 P03 P04 P05 P06 P07 P08 P09 P10 P11 P12 P13 P14 P15 P16 ~P02.real ~P03.real ~P04.real ~P05.real ~P11.remote ~P12.remote
M2: M1 ADR-0004 ADR-0005 ADR-0008 ADR-0010 ADR-0011 ADR-0014 ADR-0015
M3: M2 P02.real P03.real P04.real P05.real ADR-0001 ADR-0002 ADR-0003 ADR-0013
M4: M3 ADR-0006 ADR-0007
ADR-0006: P02.real P03.real P07.real P12
ADR-0007: P11 P12
M5: M4 P11.remote P12.remote ADR-0003.remote ADR-0004.remote ADR-0005.remote ADR-0006.remote ADR-0007.remote ADR-0010.remote
```
The script also checks two derived conditions. (a) The `Pnn` nodes declared in `deps delivery` match exactly the hard `Pnn` dependencies on the `M1:` line in this block. A new POC missing from the M1 gate therefore causes exit 1. (b) All nodes in QA order 1..16 (§2.2) are declared.

## 3. Validation

Run from the repo root with only `python3` required:
```sh
python3 -c "$(sed -n '/^```python check-graph/,/^```$/p' docs/architecture/dependency-graph.md | sed '1d;$d')" docs/architecture/dependency-graph.md
```
To test that the script catches errors (expected exit 1), add `--inject-crate domain:storage`, `--inject-delivery M0:M2`, or a gate policy violation such as `--inject-delivery M2:P11.remote`. Use `A:~B` to inject a soft edge.

The script also checks F01 policy. (a) A milestone before the gate in `deps usergate` must not have a **hard** dependency on that `USER-*` node, and the milestone at that gate must have one. (b) Soft edges point only to nodes with a hard dependency on `USER-*`. (c) `ADR-*` nodes have no soft edges.

The script also checks required edges (Re-review 3 follow-up). (d) Each edge in `deps required` (§2.5) appears **directly** in `deps delivery` with the correct hard or soft type. (e) Every delivery node `Pnn` appears on the `M1:` line in `deps required`. (f) All nodes in the QA order are declared. To test a **missing** edge (expected exit 1), use `--drop-delivery M1:P13` or remove `P13` from the `M1:` line in a copy outside the repo (§4.0).

```python check-graph
import re, sys
from collections import defaultdict

def blocks(text):
    out = defaultdict(list)
    for m in re.finditer(r'^```deps (\w+)[ \t]*\n(.*?)^```[ \t]*$', text, re.S | re.M):
        out[m.group(1)].append(m.group(2))
    return out

def lines(chunks):
    for chunk in chunks:
        for raw in chunk.splitlines():
            line = raw.split('#', 1)[0].strip()
            if line:
                yield line

def adjacency(chunks, errors, label, soft=None):
    # soft: set that collects soft edges (name, dep) written as "~dep"; None means the block forbids soft edges
    adj = {}
    for line in lines(chunks):
        name, sep, rest = line.partition(':')
        name = name.strip()
        if not sep or not name:
            errors.append(f"{label}: dòng không hợp lệ: {line!r}")
            continue
        if name in adj:
            errors.append(f"{label}: khai báo trùng {name}")
        deps = []
        for tok in rest.split():
            if tok.startswith('~'):
                tok = tok[1:]
                if soft is None:
                    errors.append(f"{label}: {name} -> ~{tok}: khối này không cho cạnh mềm")
                else:
                    soft.add((name, tok))
            deps.append(tok)
        adj[name] = deps
    return adj

def levels(adj, errors, label):
    indeg = {n: 0 for n in adj}
    users = defaultdict(list)
    for n, deps in adj.items():
        for d in deps:
            if d not in adj:
                errors.append(f"{label}: {n} -> {d}: {d} chưa khai báo")
                continue
            if d == n:
                errors.append(f"{label}: self-loop {n}")
            indeg[n] += 1
            users[d].append(n)
    level, frontier, depth = {}, sorted(n for n, k in indeg.items() if k == 0), 0
    while frontier:
        nxt = []
        for n in frontier:
            level[n] = depth
            for u in users[n]:
                indeg[u] -= 1
                if indeg[u] == 0:
                    nxt.append(u)
        frontier, depth = sorted(nxt), depth + 1
    rest = {n for n in adj if n not in level}
    changed = True
    while changed:  # remove nodes only downstream of a cycle, keeping nodes in the cycle itself
        changed = False
        for n in sorted(rest):
            if not any(u in rest for u in users[n]):
                rest.discard(n)
                changed = True
    cyclic = sorted(rest)
    if cyclic:
        errors.append(f"{label}: CYCLE giữa các node: {', '.join(cyclic)}")
    return level

def hard_closure(n, adj, soft, memo):
    # Set of nodes that X depends on via HARD edges, including X itself; soft edges stop propagation.
    if n in memo:
        return memo[n]
    memo[n] = {n}  # prevent infinite recursion on a cycle (cycles are reported separately)
    out = {n}
    for d in adj.get(n, []):
        if (n, d) not in soft and d in adj:
            out |= hard_closure(d, adj, soft, memo)
    memo[n] = out
    return out

def main(argv):
    path = argv[1]
    args = argv[2:]
    text = open(path, encoding='utf-8').read()
    b = blocks(text)
    errors = []
    soft = set()
    crate = adjacency(b['crate'], errors, 'crate')
    delivery = adjacency(b['delivery'], errors, 'delivery', soft)
    i = 0
    while i < len(args):
        kind, edge = args[i], args[i + 1] if i + 1 < len(args) else ''
        a, _, z = edge.partition(':')
        if kind not in ('--inject-crate', '--inject-delivery', '--drop-delivery') or not a or not z:
            print(f"usage: {argv[0]} FILE [--inject-crate A:B | --inject-delivery A:[~]B | --drop-delivery A:B]...")
            return 2
        if kind == '--drop-delivery':  # self-check: remove an existing edge and verify the script catches it
            z = z.lstrip('~')
            if z not in delivery.get(a, []):
                print(f"usage: --drop-delivery {a}:{z}: cạnh không có trong deps delivery")
                return 2
            delivery[a] = [d for d in delivery[a] if d != z]
            soft.discard((a, z))
            print(f"DROP --drop-delivery {a} -> {z}")
            i += 2
            continue
        target = crate if kind == '--inject-crate' else delivery
        if z.startswith('~'):
            z = z[1:]
            if kind == '--inject-delivery':
                soft.add((a, z))
            else:
                errors.append(f"crate: {a} -> ~{z}: khối này không cho cạnh mềm")
        target.setdefault(a, []).append(z)
        print(f"INJECT {kind} {a} -> {'~' if (a, z) in soft else ''}{z}")
        i += 2

    groups = adjacency(b['groups'], errors, 'groups')
    for g, members in groups.items():
        for m in members:
            if m not in crate:
                errors.append(f"groups: {g} chứa {m} chưa khai báo")
    grouped = {m for ms in groups.values() for m in ms}
    for c in crate:
        if c not in grouped:
            errors.append(f"groups: crate {c} không thuộc group nào")

    def expand(tokens):
        s = set()
        for t in tokens:
            if t == '*':
                s |= set(crate)
            elif t in groups:
                s |= set(groups[t])
            elif t in crate:
                s.add(t)
            else:
                errors.append(f"forbid: tên lạ {t}")
        return s

    rules = []
    for line in lines(b['forbid']):
        lhs, arrow, rhs = line.partition('->')
        if not arrow:
            errors.append(f"forbid: thiếu '->': {line!r}")
            continue
        rhs, _, exc = rhs.partition(' except ')
        rules.append((line, expand(lhs.split()), expand(rhs.split()), expand(exc.split())))

    for a, deps in crate.items():
        for z in deps:
            for text_rule, L, R, E in rules:
                if a in L and z in R and z not in E and a != z:
                    errors.append(f"FORBIDDEN {a} -> {z} (rule: {text_rule})")

    for line in lines(b['external']):
        m = re.match(r'(allow|deny)\s+([\w-]+)\s*:\s*(.+)$', line)
        if not m:
            errors.append(f"external: dòng không hợp lệ: {line!r}")
            continue
        for t in m.group(3).split():
            if t != '*' and t not in crate and t not in groups:
                errors.append(f"external: {m.group(2)} tham chiếu crate lạ {t}")

    crate_level = levels(crate, errors, 'crate')
    deliv_level = levels(delivery, errors, 'delivery')

    # --- Gate policy (F01): USER edges are soft before the declared gate and hard from that gate on; ADRs have no soft edges ---
    usergate = adjacency(b['usergate'], errors, 'usergate')
    gate_of = {}
    for u in sorted(n for n in delivery if n.startswith('USER-')):
        if u not in usergate:
            errors.append(f"policy: {u} thiếu dòng trong deps usergate")
    for u, g in usergate.items():
        if u not in delivery:
            errors.append(f"policy: usergate {u} chưa khai báo trong delivery")
        elif len(g) != 1 or not re.fullmatch(r'M\d+', g[0]) or g[0] not in delivery:
            errors.append(f"policy: usergate {u} phải trỏ đúng một milestone đã khai báo")
        else:
            gate_of[u] = int(g[0][1:])
    memo = {}
    first_hard = {}
    for k, m in sorted((int(n[1:]), n) for n in delivery if re.fullmatch(r'M\d+', n)):
        hc = hard_closure(m, delivery, soft, memo)
        for u, g in gate_of.items():
            if u in hc:
                first_hard.setdefault(u, m)
                if k < g:
                    errors.append(f"policy: {m} phụ thuộc CỨNG {u} (chỉ được từ M{g}; trước đó phải là cạnh mềm)")
            elif k == g:
                errors.append(f"policy: M{g} phải phụ thuộc CỨNG {u}")
    for a, z in sorted(soft):
        if z not in delivery:
            continue
        if a.startswith('ADR-'):
            errors.append(f"policy: {a} -> ~{z}: ADR chỉ đóng bằng evidence thật (cạnh cứng)")
        if not any(x.startswith('USER-') for x in hard_closure(z, delivery, soft, memo)):
            errors.append(f"policy: {a} -> ~{z}: cạnh mềm chỉ dùng khi {z} bị chặn bởi USER-*")

    # --- Required gate edges (§2.5): DIRECT edges of the correct hard/soft type; transitive reachability does not qualify ---
    req_soft = set()
    required = adjacency(b['required'], errors, 'required', req_soft)
    if not required:
        errors.append("required: thiếu khối deps required (§2.5)")
    n_req = 0
    for x, deps in required.items():
        if x not in delivery:
            errors.append(f"required: {x} chưa khai báo trong delivery")
            continue
        for d in deps:
            n_req += 1
            want_soft = (x, d) in req_soft
            kind = 'mềm' if want_soft else 'cứng'
            if d not in delivery[x]:
                errors.append(f"required: thiếu cạnh {kind} {x} -> {'~' if want_soft else ''}{d} (bảng gate §2.1)")
            elif ((x, d) in soft) != want_soft:
                errors.append(f"required: {x} -> {d} phải là cạnh {kind} (bảng gate §2.1)")
    m1_pocs = {d for d in required.get('M1', []) if re.fullmatch(r'P\d\d', d) and ('M1', d) not in req_soft}
    for p in sorted(n for n in delivery if re.fullmatch(r'P\d\d', n) and n not in m1_pocs):
        errors.append(f"required: POC {p} có trong delivery nhưng thiếu ở dòng M1 của deps required")

    qa_order = "P01 P14 P08 P10 P09 P02 P03 P04 P05 P06 P07 P11 P12 P13 P15 P16".split()
    pos = {p: i for i, p in enumerate(qa_order)}
    for p in qa_order:
        if p not in delivery:
            errors.append(f"QA order: {p} chưa khai báo trong delivery")
        for d in delivery.get(p, []):
            if d in pos and pos[d] > pos[p]:
                errors.append(f"QA order: {p} chạy trước dependency {d}")

    edges_c = sum(len(v) for v in crate.values())
    edges_d = sum(len(v) for v in delivery.values())
    print(f"crate: {len(crate)} node, {edges_c} cạnh, {len(rules)} rule cấm, max depth {max(crate_level.values(), default=-1)}")
    print(f"delivery: {len(delivery)} node, {edges_d} cạnh ({len(soft)} mềm)")
    waves = defaultdict(list)
    for n, lv in deliv_level.items():
        if re.fullmatch(r'P\d\d', n):
            waves[lv].append(n)
    for k, lv in enumerate(sorted(waves), 1):
        print(f"POC đợt {k}: {' '.join(sorted(waves[lv]))}")
    print("Nhánh tài nguyên user: " + ' '.join(sorted(n for n in delivery if re.fullmatch(r'P\d\d\.\w+', n))))
    for u in sorted(gate_of):
        print(f"{u}: gate khai báo M{gate_of[u]}, milestone sớm nhất phụ thuộc cứng = {first_hard.get(u, 'không có')}")
    print("Cạnh mềm: " + ' '.join(f"{a}->~{z}" for a, z in sorted(soft)))
    print(f"Cạnh bắt buộc: {len(required)} node gate, {n_req} cạnh trực tiếp; M1 cứng tới {len(m1_pocs)} POC cơ sở")
    print("QA order 1..16 là topological order hợp lệ" if not any(e.startswith('QA order') for e in errors) else "QA order lệch graph")
    if errors:
        for e in errors:
            print("ERROR", e)
        print(f"RESULT: FAIL ({len(errors)} lỗi)")
        return 1
    print("RESULT: PASS (không cycle, không cạnh bị cấm, tên đều đã khai báo, policy gate USER đúng, đủ cạnh bắt buộc theo gate)")
    return 0

sys.exit(main(sys.argv))
```

## 4. Run evidence

### 4.0 Re-review 3 follow-up: missing required edge (2026-12-01 14:21 +07, macOS 27.0, Python 3.9.6, `python3 -I`)
In Re-review 3 (`review.md`, "Independent verification" table), removing `P13` from the `M1:` line in a temporary copy still yielded exit 0. The script checked only USER and soft-edge policy and cycles. P13 remained reachable from M1 through hard edges via `P16: P01 P08 P13`, so the script reported no error. The fix adds the `deps required` block (§2.5), checks (d)–(f) in §3, and `--drop-delivery A:B` to test a missing edge without editing the file. All edges in `deps delivery` stayed the same, and lines ≤349 kept their original numbering (references `:290–312` and `:332` still apply). Run from the repo root:
```sh
g=docs/architecture/dependency-graph.md
script="$(sed -n '/^```python check-graph/,/^```$/p' "$g" | sed '1d;$d')"
tmp="$(mktemp -d /tmp/emza-graph.XXXXXX)"                           # temporary copy outside the repo
awk '!done && /^M1: /{sub(/ P13 /," "); done=1} {print}' "$g" > "$tmp/only-delivery.md"  # only the M1: line in deps delivery
sed -E '/^M1: /s/ P13 / /' "$g" > "$tmp/both.md"                    # the M1: line in both delivery and required
python3 -I -c "$script" "$g"                                        # 1
python3 -I -c "$script" "$tmp/only-delivery.md"                     # 2
python3 -I -c "$script" "$tmp/both.md"                              # 3
python3 -I -c "$script" "$g" --drop-delivery M1:P13                 # 4
python3 -I -c "$script" "$g" --drop-delivery M3:P05.real            # 5
python3 -I -c "$script" "$g" --drop-delivery M5:P12.remote          # 6
python3 -I -c "$script" "$g" --drop-delivery ADR-0007:P12           # 7
python3 -I -c "$script" "$g" --drop-delivery 'M1:~P11.remote'       # 8
python3 -I -c "$script" "$g" --inject-delivery P17:M0               # 9
python3 -I -c "$script" "$g" --inject-delivery 'M1:~P13'            # 10
python3 -I -c "$script" "$g" --inject-crate desktop:runtime         # 11
python3 -I -c "$script" "$g" --drop-delivery M1:P99                 # 12
```

| # | Case | Exit | Result |
|---|---|---:|---|
| 1 | Actual graph | 0 | Same as 4.1 (crate graph: 30 nodes/89 edges/13 rules, delivery: 64 nodes/171 edges, 6 soft, earliest hard USER edges in M3 for accounts and M5 for hardware, valid QA order) + `Cạnh bắt buộc: 7 node gate, 57 cạnh trực tiếp; M1 cứng tới 16 POC cơ sở` · `RESULT: PASS` |
| 2 | Temporary copy: remove `P13` only from the `M1:` line of `deps delivery` (`diff` shows exactly 1 changed line, line 332) | **1** | `ERROR required: thiếu cạnh cứng M1 -> P13 (bảng gate §2.1)` — the same Re-review 3 case that previously exited 0 |
| 3 | Temporary copy: remove `P13` from both `M1:` lines (delivery + required) | 1 | `ERROR required: POC P13 có trong delivery nhưng thiếu ở dòng M1 của deps required` |
| 4 | `--drop-delivery M1:P13` | 1 | Same as case 2 |
| 5 | `--drop-delivery M3:P05.real` | 1 | `thiếu cạnh cứng M3 -> P05.real` (USER policy does not flag this because M3 still has a hard dependency on accounts via `P02.real`) |
| 6 | `--drop-delivery M5:P12.remote` | 1 | `thiếu cạnh cứng M5 -> P12.remote` (still transitively reachable via `ADR-0005.remote`) |
| 7 | `--drop-delivery ADR-0007:P12` | 1 | `thiếu cạnh cứng ADR-0007 -> P12` |
| 8 | `--drop-delivery 'M1:~P11.remote'` | 1 | `thiếu cạnh mềm M1 -> ~P11.remote` |
| 9 | `--inject-delivery P17:M0` (new POC absent from the M1 gate) | 1 | `POC P17 có trong delivery nhưng thiếu ở dòng M1 của deps required` |
| 10 | `--inject-delivery 'M1:~P13'` (retained existing case) | 1 | `policy: M1 -> ~P13 …` + `required: M1 -> P13 phải là cạnh cứng` |
| 11 | `--inject-crate desktop:runtime` (retained existing case) | 1 | `FORBIDDEN desktop -> runtime` |
| 12 | `--drop-delivery M1:P99` (edge does not exist) | 2 | `usage: …: cạnh không có trong deps delivery` — a syntax error, so it does not count as a detected violation |

Third temporary copy: remove the entire `deps required` block → exit 1 (`thiếu khối deps required (§2.5)` + 16 errors for POCs missing from M1). Regression check: reran all 15 injection cases from 4.1–4.3 (10 delivery, 5 crate). All exited 1 with the same errors as before. The three cases that downgrade an M1 edge to soft (`~P13`, `~P05`, `~P08`) now also produce a `required` error. Python 3.12.10 gave the same results for case 1 (exit 0) and case 2 (exit 1).

Limitation: `deps required` is maintained by hand, so simultaneous updates to the §2.1 table, required block, and delivery edges can still pass the script. Such a change modifies gate policy and requires review and PO approval. The script still does not check POC PASS/FAIL status.

### 4.1 Re-review 2: F10 (2026-12-01 14:05 +07, macOS 27.0, Python 3.9.6, `python3 -I`)
This update changed only text (§2.1 clarified hard edges and the M1 rules, and one comment was added before `M1:`). All `deps` edges stayed the same. Run from the repo root:
```sh
g=docs/architecture/dependency-graph.md
script="$(sed -n '/^```python check-graph/,/^```$/p' "$g" | sed '1d;$d')"
python3 -I -c "$script" "$g"                                       # 1
python3 -I -c "$script" "$g" --inject-delivery 'M1:~P13'           # 2
python3 -I -c "$script" "$g" --inject-delivery 'M1:~P05'           # 3
python3 -I -c "$script" "$g" --inject-delivery P11:USER-hardware-p11  # 4
python3 -I -c "$script" "$g" --inject-crate desktop:runtime        # 5
```

| # | Case | Exit | Result |
|---|---|---:|---|
| 1 | Actual graph | 0 | `crate: 30 node, 89 cạnh, 13 rule cấm, max depth 3` · `delivery: 64 node, 171 cạnh (6 mềm)` · 5 POC waves as in 4.2 · earliest hard USER edges in M3 for accounts and M5 for hardware · QA order 1..16 is valid · `RESULT: PASS` |
| 2 | Downgrade non-critical P13 to a soft M1 edge | 1 | `ERROR policy: M1 -> ~P13: cạnh mềm chỉ dùng khi P13 bị chặn bởi USER-*`. Under F10, non-critical POCs still require a recorded outcome and cannot be skipped |
| 3 | Downgrade critical P05 to a soft M1 edge | 1 | `ERROR policy: M1 -> ~P05: …`. The base scope of a critical POC cannot use `BLOCKED-USER` when all required user-provided resources are available |
| 4 | Original edge `P11:USER-hardware-p11` | 1 | M1–M4 have hard hardware dependencies too early (4 errors) |
| 5 | `desktop:runtime` | 1 | `ERROR FORBIDDEN desktop -> runtime` |

Limitation: the script checks structure (hard and soft edges, cycles, forbidden rules). It **does not** check POC PASS/PARTIAL/FAIL status because no POCs had run in M0. QA records status using the M1 rules in §2.1.

### 4.2 F01 rework (2026-12-01, macOS 27.0, `python3 -I`, command in §3)
| # | Append to the §3 command | Exit | Result |
|---|---|---|---|
| 1 | *(nothing)*, actual graph | 0 | `crate: 30 node, 89 cạnh, 13 rule cấm, max depth 3` · `delivery: 64 node, 171 cạnh (6 mềm)` · POC wave 1: P01 P08 P10 P14 · wave 2: P02 P03 P09 P11 P13 · wave 3: P04 P06 P15 P16 · wave 4: P05 P07 · wave 5: P12 · `USER-accounts-spend`: earliest hard edge in M3 · `USER-hardware-p11`: earliest hard edge in M5 · soft edges only in M1 → `P02.real P03.real P04.real P05.real P11.remote P12.remote` · "QA order 1..16 là topological order hợp lệ" · `RESULT: PASS` |
| 2 | `--inject-delivery P11:USER-hardware-p11` (original hard edge) | 1 | Policy: M1, M2, M3, M4 have hard dependencies on `USER-hardware-p11` |
| 3 | `--inject-delivery P02:USER-accounts-spend` (original hard edge) | 1 | Policy: M1, M2 have hard dependencies on `USER-accounts-spend` |
| 4 | `--inject-delivery M2:P11.remote` | 1 | Policy: M2, M3, M4 have hard dependencies on `USER-hardware-p11` |
| 5 | `--inject-delivery M4:ADR-0007.remote` | 1 | Policy: M4 has a hard dependency on `USER-hardware-p11` |
| 6 | `--inject-delivery ADR-0006:~P11.remote` | 1 | Policy: ADRs close only through hard edges |
| 7 | `--inject-delivery M1:~P08` | 1 | Policy: soft edges are allowed only for nodes blocked by `USER-*` |
| 8 | `--inject-delivery P08:P02` | 1 | CYCLE P02, P08 + "QA order lệch graph" |
| 9 | `--inject-delivery M0:M2` | 1 | CYCLE delivery |
| 10 | `--inject-crate desktop:runtime` | 1 | FORBIDDEN (F5) |
| 11 | `--inject-crate domain:storage` | 1 | FORBIDDEN (F1) + CYCLE application, domain, storage |

Cases 2 and 3 reproduce the exact hard edges from before the rework. The new script catches the policy violations identified in F01 of the T07 review.

### 4.3 Original M0-T02 run (graph before rework, retained for comparison)
| # | Command arguments (append to the command in section 3) | Exit | Result |
|---|---|---|---|
| 1 | *(none)* — actual graph | 0 | `crate: 30 node, 89 cạnh, 13 rule cấm, max depth 3` · `delivery: 55 node, 140 cạnh` · POC wave 1: P01 P08 P10 P14 · wave 2: P02 P03 P09 P11 P13 · wave 3: P04 P06 P15 P16 · wave 4: P05 P07 · wave 5: P12 · "QA order 1..16 là topological order hợp lệ" · `RESULT: PASS` |
| 2 | `--inject-crate domain:storage` | 1 | FORBIDDEN (F1) + CYCLE application, domain, storage |
| 3 | `--inject-crate application:storage` | 1 | FORBIDDEN (F2) + CYCLE application, storage |
| 4 | `--inject-crate desktop:runtime` | 1 | FORBIDDEN (F5) |
| 5 | `--inject-crate plugin-host:storage` | 1 | FORBIDDEN (F3, F4) |
| 6 | `--inject-crate runtime:telemetry` | 1 | FORBIDDEN (F4, F9) |
| 7 | `--inject-delivery M0:M2` | 1 | CYCLE delivery |
| 8 | `--inject-delivery P08:P02` | 1 | CYCLE P02, P08 + "QA order lệch graph" |

The proposed graph has no cycles or rule violations and satisfies USER gate policy. The script detects forbidden edges, cycles, and policy violations. **Limitation:** this check covers the graph *as documented*. Checking actual dependencies requires a Cargo workspace and is assigned to xtask in M2 (ADR-0014).
