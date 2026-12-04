# Dependency graph — crates/modules and milestones/POCs

- **Owner:** TL · M0-T02 · Date: 2026-12-01
- **Status:** proposed. F01 rework after the M0-T07 review (2026-12-01): hard/soft edges, `.real`/`.remote` nodes, USER gate policy check (§2.1, §3). This is the **target** graph; no crate existed yet at the time (M2 creates the workspace, see `docs/delivery/runs/M0/architecture-skeleton.md`).
- **Sources:** `docs/engineering/repository-layout.md`, `architecture-rules.md`, `plugin-conventions.md`, `protocol-events.md`, `docs/poc/plan.md`, `docs/delivery/milestones.md`, ADR-0001…0015, `runs/M0/test-checklist.md` (QA's run order).
- **Cycle check:** the ` ```deps … ``` ` blocks below are the machine-readable source. The script at the end of this file reads this file and checks for cycles, forbidden edges and undeclared names. M2 replaces the script with an xtask that runs on `cargo metadata --format-version 1` (ADR-0014) and compares against this file.

## 1. Graph crate/module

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
  subgraph adapters["Capability / adapter crates (do not call each other)"]
    transport; storage; runtime; scheduler; cluster; governance; vault; security; settings; pluginhost["plugin-host"]; learning; maintenance; workbench
  end
  client["client (typed RPC client)"]
  ds["design-system (Rune)"]
  telemetry["telemetry (apps only)"]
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
Reading the diagram: arrow = "depends on" (Cargo dependency). The detailed edges are the `deps crate` block in 1.3; the diagram is only an illustration.

### 1.2 Crate catalog
| Node | Path | Package | Role | Created in |
|---|---|---|---|---|
| domain | `crates/domain` | `emza-domain` | Pure entities, value objects, invariants; no I/O | M2 |
| application | `crates/application` | `emza-application` | Use case, port (trait), orchestration authorization | M2 |
| protocol | `crates/protocol` | `emza-protocol` | Wire DTO/proto `emza.v1`, handshake, error code | M2 |
| client | `crates/client` | `emza-client` | Client typed cho desktop/cli/supervisor (ADR-0015 #4) | M2 |
| transport | `crates/transport` | `emza-transport` | Server-side IPC (UDS) / RPC (mTLS) adapter, node↔control-plane link | M2 |
| storage | `crates/storage` | `emza-storage` | Repository SQLite, outbox, blob, migration | M2 |
| settings | `crates/settings` | `emza-settings` | Pure registry + resolver (ADR-0011) | M2 |
| security | `crates/security` | `emza-security` | Policy, credential broker, sandbox adapter | M2 |
| vault | `crates/vault` | `emza-vault` | Scoped knowledge/memory/artifact, ACL (M2 run 2: evaluation + gateway, pure; vocabulary and ports in `application::vault`, `Principal` in `domain`, ADR-0020) | M2 |
| plugin-host | `crates/plugin-host` | `emza-plugin-host` | Package lifecycle, capability, process isolation (ADR-0008) | M2 |
| runtime | `crates/runtime` | `emza-runtime` | Provider session, worker, process supervisor | M2 (mock) → M3 |
| telemetry | `crates/telemetry` | `emza-telemetry` | Subscriber tracing, metrics, redaction adapter | M2 |
| sdk | `sdk/` | `emza-sdk` | Public contract for plugins (ADR-0015 #13) | M2 |
| providers-mock | `packages/providers/mock` | `emza-provider-mock` | Mock provider through the SDK, dev/test only (ADR-0015 #7) | M2 |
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
| xtask | `xtask/` | `xtask` | Architecture checks, packaging | M2 |
| tests-harness | `tests/` | `emza-tests` | Contract/E2E/security/recovery cross-crate | M2 |

Composition roots gain edges as the matching crates are created (for example `server → scheduler` from M4). The block below is the target state after M7.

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

### 1.4 Forbidden rules (internal)
| # | Rule | Source | How it is checked |
|---|---|---|---|
| F1 | `domain`, `protocol`, `sdk`, `design-system` depend on no internal crate | architecture-rules (pure domain; DTOs separate from the domain; the design system does not depend on business logic; public SDK) | `deps forbid` block |
| F2 | `application` depends only on `domain`; it does not import a concrete storage/transport/UI | architecture-rules | `deps forbid` |
| F3 | Capability crates do not depend on each other; they talk through ports in `application` | architecture-rules, ADR-0015 #9 | `deps forbid` |
| F4 | Capabilities may depend only on `application` and `domain`; `transport` may also use `protocol`, `plugin-host` may also use `sdk` | architecture-rules | `deps forbid` |
| F5 | **The UI does not call the runtime/DB directly:** `desktop` does not depend on `application`, `domain` or any capability; only through `client` → `protocol` | architecture-rules ("UI calls service, never writes database"), R01 runtime independent of the UI | `deps forbid` |
| F6 | `client` depends only on `protocol` | ADR-0015 #4 | `deps forbid` |
| F7 | **Plugins do not access the DB:** `packages/*` may depend only on `sdk` (and `protocol` if really needed); never `storage`, `domain` or `application`. `plugin-host` does not depend on `storage` (F3); plugins get data only through the host API with ACLs | CLAUDE.md, plugin-conventions, ADR-0008 | `deps forbid` |
| F8 | No crate depends on `apps/*` | repository-layout (`main.rs` is wiring only) | `deps forbid` |
| F9 | Only `apps/*` (and tests-harness) depend on `telemetry`; libraries use the `tracing` facade | architecture-rules (telemetry creates no cycle), ADR-0015 #8 | `deps forbid` |
| F10 | No crate depends on `xtask`/`tests-harness` | testing-ci | `deps forbid` |
| F11 | No cycles | architecture-rules | script/xtask |

```deps forbid
# <from> -> <to> [except <allowed>]; names are crates, groups or *.
pure -> *                                                     # F1
application -> * except domain                                # F2
capability -> capability                                      # F3
capability -> * except application domain protocol sdk        # F4 (khung chung)
storage runtime scheduler cluster governance vault security settings learning maintenance workbench -> protocol sdk   # F4 in detail
transport -> sdk                                              # F4 in detail
plugin-host -> protocol                                       # F4 in detail
desktop -> core capability domain                             # F5
clientlib -> * except protocol                                # F6
package -> * except sdk protocol                              # F7
* -> app                                                      # F8
pure core capability clientlib package -> observability       # F9
* -> tooling                                                  # F10
```

### 1.5 External dependency rules (checked in M2 by xtask + `cargo deny`)
External crate names are **candidates**, not pinned (see `runs/M0/version-candidates.md`). `allow` = only the listed internal crates may depend on it directly; `deny` = the listed crates may not depend on it.
```deps external
allow sqlx: storage                                  # SQL only in storage (persistence.md)
allow rusqlite: storage                              # if P14 picks rusqlite instead of SQLx
allow rune: desktop design-system                    # anomalyco/rune, git rev pin (ADR-0001, ADR-0015 #6)
allow rune-theme-opencode: design-system              # Rune's theme (tokens + fonts), same repo and rev as rune (ADR-0026); like rune-kit, design-system only
allow unicode-normalization: desktop server vault    # NFC search/title validation (T17); the daemon stores group titles in NFC (contract 10, ADR-0023); the vault gateway normalizes document text and search queries to NFC before they reach the index (R2-32)
allow unicode-segmentation: desktop                  # grapheme-cluster title limit (T17)
allow jiff: desktop                                  # local dd-mm-yyyy date for the title of a new root thread (ADR-0022 phase 2, Lô 11)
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
deny tokio: domain                                   # MUST: the domain does not depend on the Tokio runtime
deny tokio: application sdk                          # SHOULD (proposed): async ports are not tied to a runtime; reviewed in T07
deny anyhow: domain application protocol sdk         # rust-conventions: anyhow only at binary/diagnostic edges
deny bincode: *                                      # repo archived (version-candidates §5)
```

## 2. Graph milestone / POC / ADR

### 2.1 Conventions and sufficient conditions per gate (F01 rework, 2026-12-01)
The gate policy was settled by the PO (`STATUS.md`, section M0-T07). The graph below only encodes that policy; it is not up for discussion here.

- **Hard edge** `X: Y` — X needs Y to **have a recorded result**; it does **not** mean Y must PASS (PO decision F10, `STATUS.md` section "M0 re-review"):
  - POC: a reproducible result, recorded for the node's exact scope (scope table below), with one of five statuses `PASS` / `PARTIAL` / `FAIL` / `BLOCKED-USER` / `PROVISIONAL-mock`. Which statuses X accepts follows the "Sufficient conditions per gate" table and the M1 rules below.
  - A hard edge into an `ADR-*` node: Y must have a **real** result (`PASS` / `PARTIAL` / `FAIL`). An ADR is "done" when accepted; the decision may rest on `FAIL`/`PARTIAL` (choosing an alternative or fallback and recording it in the ADR). A stack change still needs user approval (ADR-0001).
  - Milestone: its exit gate is met. `USER-*`: the user has provided the resource or made the decision.
- **Soft edge** `X: ~Y` — Y cannot run yet because it lacks a resource only the user can provide. X accepts `BLOCKED-USER` + a mitigation accepted by the PO, or the real result if there is one. Valid only when Y is hard-blocked by a `USER-*` node (checked by the script, §3).
- **Mock = PROVISIONAL.** `PROVISIONAL-mock` may be used as the mitigation for `BLOCKED-USER`, but it does not replace the `PASS` of a critical POC and does not close an ADR. `ADR-*` nodes have no soft edges (checked by the script).
- `Pnn` = the M1 run with the resources at hand (dev machine, mock, loopback). `Pnn.real` = the same POC with a real provider account and a spending cap granted by the user. `Pnn.remote` = the part that needs 2 real Mac Minis.
- `ADR-NNNN` = the part that blocks the earliest gate; `ADR-NNNN.remote` / `.<part>` = parts that close later.
- `USER-*` = decisions or resources only the user provides (audit Q1, Q2, Q4). The `deps usergate` block records the **first** milestone that is allowed, and required, to depend hard on each `USER-*` node; earlier milestones may only link softly.
- `P17-web-runtime` = a **proposed** POC, not yet in `docs/poc/plan.md` (ADR-0009).

**Minimum scope of the affected POC nodes.** Detailed acceptance is written by QA in `test-checklist.md`/`fixtures.md` (F03/F04).

| Node | Scope | Resources | Kind of evidence |
|---|---|---|---|
| `P02`, `P03` | The parts that need no login: `--version`, `--help`, `codex app-server generate-json-schema`, `initialize`, errors when not authenticated; mock provider following the documented contract | Dev machine | Real for the parts that need no account; the mock part = PROVISIONAL |
| `P04` | Keychain/LaunchAgent with an **Emza** test secret; isolating `CLAUDE_CONFIG_DIR`/`CODEX_HOME` on the filesystem | Dev machine | Real; the provider account login part = PROVISIONAL |
| `P05` | Env allowlist removing `ANTHROPIC_API_KEY`/`OPENAI_API_KEY`; deny side-effecting methods (ADR-0013) on a mock JSON-RPC | Dev machine | Real for the blocking mechanism; real quota/billing = UNKNOWN |
| `P07` | Handoff through a checkpoint between 2 mock providers and 2 node processes on 1 machine | Dev machine | The mock provider part = PROVISIONAL |
| `P10` | Local UDS + mTLS RPC over loopback | Dev machine | Real for local/loopback; real remote is in `P11.remote` |
| `P11` (local) | Control plane + 2 node processes on 1 machine: enrollment, loopback mTLS, revoke, heartbeat, capability filter, central quota (mock) | Dev machine | Real for the 1-machine scope |
| `P12` (local) | `kill -9`, simulated partition on 1 machine (`pfctl` or blocking loopback), stale lease refused, recovery from checkpoint, side-effect reconciliation | Dev machine + admin rights | Real for the 1-machine scope |
| `P02.real`…`P05.real` | The same POCs with real test accounts; P04 = 2 accounts per provider, headless login; P05 = reported vs estimated quota | `USER-accounts-spend` | Real, required before M3 |
| `P07.real` | Handoff with real providers | After `P02.real`, `P03.real` | Real, before M4 (ADR-0006) |
| `P11.remote`, `P12.remote` | 2 real Mac Minis on the same LAN, MacBook disconnected, real partition | `USER-hardware-p11` | Real, required before M5 (`milestones.md:45–48`) |

**Sufficient conditions per gate**

| Gate | Hard edges: must have a recorded result | Accepts `BLOCKED-USER` + mitigation (soft edges) | Mock / PROVISIONAL |
|---|---|---|---|
| M1 | P01–P16 (base nodes, scoped as in the table above): **every POC has a reproducible, recorded result**. Accepted statuses follow the M1 rules below | `P02.real`–`P05.real`, `P11.remote`, `P12.remote` | Only as mitigation for `BLOCKED-USER`; does not replace the `PASS` of a critical POC; does not close an ADR |
| M2 | M1 + ADR-0004/0005/0008/0010/0011/0014/0015, closed with 1-machine evidence, no `USER-*` needed | Inherits M1's soft statuses | Does not close an ADR |
| M3 | M2 + `P02.real`–`P05.real` + ADR-0001/0002/0003/0013 | No: real provider accounts are hard | No |
| M4 | M3 + ADR-0006 (`P02.real`, `P03.real`, `P07.real`, `P12` local) + ADR-0007 (`P11`, `P12` local) | The remote part is not needed yet | No |
| M5 | M4 + `P11.remote`, `P12.remote` + ADR-0003/0004/0005/0006/0007/0010 `.remote` | No: 2 real Mac Minis are hard | No |
| M6–M12 | As in block 2.4 | — | No |

From M3 (provider accounts) and M5 (2 Mac Minis), edges into `.real`/`.remote` are hard: they need a **real** result; `BLOCKED-USER` is no longer valid.

**Status rules at the M1 gate** (PO decision F10, recorded at the end of `STATUS.md`; the graph only encodes them, not up for discussion here)
1. Each of the 16 POCs (P01–P16) has a reproducible, recorded result: `PASS` / `PARTIAL` / `FAIL` / `BLOCKED-USER` / `PROVISIONAL-mock`. A POC's status combines its base node `Pnn` and its `.real`/`.remote` nodes. The script does not check statuses, since no POC had run; it checks structure: the `M1:` line has **direct** hard edges to all of P01–P16 per the `deps required` block (§2.5; a missing edge is exit 1, even when that POC is still in the transitive closure through another POC), and soft edges point only to nodes blocked by `USER-*`.
2. **Critical POCs**: P01, P02, P03, P04, P05, P08, P10, P11, P12 (`docs/poc/plan.md:23`). They must `PASS`, or be `BLOCKED-USER` + mitigation **only when** the missing part is a resource only the user can provide. Per the scope table, the parts that need such resources are in `.real`/`.remote` (soft edges), so the base node that runs on the dev machine must `PASS`. If a base node is unexpectedly blocked by a resource only the user can provide (for example admin rights for `pfctl` in P12), record `BLOCKED-USER` + mitigation for the PO to accept under the same rule.
3. **Non-critical POCs**: P06, P07, P09, P13, P14, P15, P16. `FAIL`/`PARTIAL` does not block M1, but needs an ADR update or a follow-up backlog item, and the matching capability **must not be enabled**.
4. *(Accepted by the PO, `STATUS.md:68`)*: a non-critical POC with only `PROVISIONAL-mock` or `BLOCKED-USER` is treated as `PARTIAL` under rule 3.

### 2.2 POC order: merged with QA's proposal
QA's table (`test-checklist.md`, "M1 run order") and the TL's original graph disagreed on the direction P02/P03 ↔ P08. **QA's direction was chosen:** P08 (sandbox for any process: curl, subprocess, files, secrets) runs **before** P02/P03 because Claude Code in `-p` mode runs the project's hooks/`.mcp.json` without asking (ADR-0002). P08's "Slack send through MCP" case uses an MCP client/server stub; once P02/P03 are done, that case is rerun with the real CLI (a re-check, not an edge in the graph).

QA's order 1→16 **is a valid topological order** of the `Pnn` nodes (checked by the script in section 3). `.real`/`.remote` nodes run as soon as the user provides the resources; they do not slot into the 1→16 order.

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
# USER node: the FIRST milestone allowed (and required) to depend on it HARD. Earlier ones may only link softly (~).
USER-accounts-spend: M3          # P02–P05 need real providers before M3
USER-hardware-p11: M5            # P11/P12 remote need 2 real Mac Minis before M5 (milestones.md:45–48)
```

```deps delivery
M0:
USER-accounts-spend: M0          # audit Q2/Q4, ADR-0013: test account + spending cap
USER-hardware-p11: M0            # audit Q1: 2 Mac Mini
# --- POCs run in M1 with the resources at hand (scope: table 2.1); waves computed by the script ---
P01: M0
P08: M0
P10: M0                          # UDS + mTLS loopback; real remote in P11.remote
P14: M0
P02: P08                         # the no-account part + mock (PROVISIONAL)
P03: P08                         # generate-json-schema/initialize + mock (PROVISIONAL)
P09: P10
P13: P08
P11: P08 P10                     # local: control plane + 2 node processes on 1 machine
P04: P02 P03                     # Keychain/LaunchAgent with an Emza test secret
P06: P02 P03
P15: P09 P10 P14
P16: P01 P08 P13
P05: P04                         # env allowlist + deny side-effecting methods, on a mock
P07: P02 P03 P06 P14             # provider mock = PROVISIONAL
P12: P07 P11                     # local: kill -9 + simulated partition on 1 machine
# --- Real evidence needing resources only the user provides (hard USER edges) ---
P02.real: P02 USER-accounts-spend
P03.real: P03 USER-accounts-spend
P04.real: P04 P02.real P03.real  # 2 accounts per provider, headless login
P05.real: P05 P04.real           # quota reported vs estimated; zero spend stays UNKNOWN until measured
P07.real: P07 P02.real P03.real
P11.remote: P11 USER-hardware-p11
P12.remote: P12 P11.remote
# --- ADRs: closed only by hard edges (mocks do not close ADRs) ---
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
ADR-0010: P04 P14                            # only the Keychain part for Emza's secrets, no provider account needed
ADR-0010.remote: ADR-0010 P11.remote
ADR-0011: M0
ADR-0012: P01 P14 P15
ADR-0013: P04.real P05.real USER-accounts-spend
ADR-0014: M0
ADR-0015: M0 P01
# --- Milestone ---
# M1: hard = every POC has a recorded result (not PASS); critical/non-critical per the M1 rules in §2.1 (F10)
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

### 2.5 Required edges per gate (machine-readable source, Re-review 3 follow-up)
This block encodes the "Hard edges" and "soft edges" columns of the **Sufficient conditions per gate** table (§2.1), kept separate from the `deps delivery` block so that accidentally deleting an edge in the graph does not silently weaken the requirement. The script (§3) checks that each line is a **direct** edge in `deps delivery`: `X` must be a hard edge, `~X` must be a soft edge. The transitive closure does not replace a direct edge (for example `M1 → P16 → P13` does not replace `M1 → P13`), because gates are checked per named POC/ADR in the table. M6–M12 say "as in block 2.4", so they have no line of their own. Changing this block = changing the gate policy, which needs PO approval.
```deps required
M1: P01 P02 P03 P04 P05 P06 P07 P08 P09 P10 P11 P12 P13 P14 P15 P16 ~P02.real ~P03.real ~P04.real ~P05.real ~P11.remote ~P12.remote
M2: M1 ADR-0004 ADR-0005 ADR-0008 ADR-0010 ADR-0011 ADR-0014 ADR-0015
M3: M2 P02.real P03.real P04.real P05.real ADR-0001 ADR-0002 ADR-0003 ADR-0013
M4: M3 ADR-0006 ADR-0007
ADR-0006: P02.real P03.real P07.real P12
ADR-0007: P11 P12
M5: M4 P11.remote P12.remote ADR-0003.remote ADR-0004.remote ADR-0005.remote ADR-0006.remote ADR-0007.remote ADR-0010.remote
```
The script also checks two derived conditions: (a) the set of `Pnn` nodes declared in `deps delivery` equals exactly the set of hard `Pnn` on this block's `M1:` line, so adding a new POC but forgetting the M1 gate is also exit 1; (b) every node in QA's order 1..16 (§2.2) is declared.

## 3. Checks

Command (from the repo root, needs only `python3`):
```sh
python3 -c "$(sed -n '/^```python check-graph/,/^```$/p' docs/architecture/dependency-graph.md | sed '1d;$d')" docs/architecture/dependency-graph.md
```
Self-check that the script catches errors (must exit 1): add `--inject-crate domain:storage`, `--inject-delivery M0:M2`, or an edge that violates the gate policy such as `--inject-delivery M2:P11.remote`. Soft edges are injected as `A:~B`.

The script also checks the F01 policy: (a) milestones before the gate in `deps usergate` may not depend **hard** on a `USER-*` node, and the milestone at that gate must depend on it hard; (b) soft edges point only to nodes hard-blocked by `USER-*`; (c) `ADR-*` nodes have no soft edges.

The script also checks required edges (Re-review 3 follow-up): (d) every edge in the `deps required` block (§2.5) is present **directly** in `deps delivery` with the right hard/soft kind; (e) every `Pnn` node in delivery is on the `M1:` line of `deps required`; (f) every node in QA's order is declared. Self-check for a **missing** edge (must exit 1): `--drop-delivery M1:P13`, or remove `P13` from the `M1:` line in a copy outside the repo (§4.0).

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
    # soft: set receiving soft edges (name, dep) written "~dep"; None = the block allows no soft edges
    adj = {}
    for line in lines(chunks):
        name, sep, rest = line.partition(':')
        name = name.strip()
        if not sep or not name:
            errors.append(f"{label}: invalid line: {line!r}")
            continue
        if name in adj:
            errors.append(f"{label}: duplicate declaration of {name}")
        deps = []
        for tok in rest.split():
            if tok.startswith('~'):
                tok = tok[1:]
                if soft is None:
                    errors.append(f"{label}: {name} -> ~{tok}: this block allows no soft edges")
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
                errors.append(f"{label}: {n} -> {d}: {d} is not declared")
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
    while changed:  # drop nodes that only sit "behind" a cycle, keep nodes on the cycle
        changed = False
        for n in sorted(rest):
            if not any(u in rest for u in users[n]):
                rest.discard(n)
                changed = True
    cyclic = sorted(rest)
    if cyclic:
        errors.append(f"{label}: CYCLE between nodes: {', '.join(cyclic)}")
    return level

def hard_closure(n, adj, soft, memo):
    # the set of nodes X depends on through HARD edges (including X); soft edges stop the propagation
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
        if kind == '--drop-delivery':  # self-check: drop an existing edge, the script must catch it
            z = z.lstrip('~')
            if z not in delivery.get(a, []):
                print(f"usage: --drop-delivery {a}:{z}: edge is not in deps delivery")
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
                errors.append(f"crate: {a} -> ~{z}: this block allows no soft edges")
        target.setdefault(a, []).append(z)
        print(f"INJECT {kind} {a} -> {'~' if (a, z) in soft else ''}{z}")
        i += 2

    groups = adjacency(b['groups'], errors, 'groups')
    for g, members in groups.items():
        for m in members:
            if m not in crate:
                errors.append(f"groups: {g} contains undeclared {m}")
    grouped = {m for ms in groups.values() for m in ms}
    for c in crate:
        if c not in grouped:
            errors.append(f"groups: crate {c} belongs to no group")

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
                errors.append(f"forbid: unknown name {t}")
        return s

    rules = []
    for line in lines(b['forbid']):
        lhs, arrow, rhs = line.partition('->')
        if not arrow:
            errors.append(f"forbid: missing '->': {line!r}")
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
            errors.append(f"external: invalid line: {line!r}")
            continue
        for t in m.group(3).split():
            if t != '*' and t not in crate and t not in groups:
                errors.append(f"external: {m.group(2)} references unknown crate {t}")

    crate_level = levels(crate, errors, 'crate')
    deliv_level = levels(delivery, errors, 'delivery')

    # --- Policy gate (F01): USER edges are soft before the declared gate, hard from that gate on; ADRs have no soft edges ---
    usergate = adjacency(b['usergate'], errors, 'usergate')
    gate_of = {}
    for u in sorted(n for n in delivery if n.startswith('USER-')):
        if u not in usergate:
            errors.append(f"policy: {u} has no line in deps usergate")
    for u, g in usergate.items():
        if u not in delivery:
            errors.append(f"policy: usergate {u} is not declared in delivery")
        elif len(g) != 1 or not re.fullmatch(r'M\d+', g[0]) or g[0] not in delivery:
            errors.append(f"policy: usergate {u} must point to exactly one declared milestone")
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
                    errors.append(f"policy: {m} depends HARD on {u} (allowed only from M{g}; before that it must be a soft edge)")
            elif k == g:
                errors.append(f"policy: M{g} must depend HARD on {u}")
    for a, z in sorted(soft):
        if z not in delivery:
            continue
        if a.startswith('ADR-'):
            errors.append(f"policy: {a} -> ~{z}: ADRs close only with real evidence (hard edges)")
        if not any(x.startswith('USER-') for x in hard_closure(z, delivery, soft, memo)):
            errors.append(f"policy: {a} -> ~{z}: soft edges are allowed only when {z} is blocked by USER-*")

    # --- Required edges per gate (§2.5): DIRECT edges of the right hard/soft kind; the transitive closure does not count ---
    req_soft = set()
    required = adjacency(b['required'], errors, 'required', req_soft)
    if not required:
        errors.append("required: missing the deps required block (§2.5)")
    n_req = 0
    for x, deps in required.items():
        if x not in delivery:
            errors.append(f"required: {x} is not declared in delivery")
            continue
        for d in deps:
            n_req += 1
            want_soft = (x, d) in req_soft
            kind = 'soft' if want_soft else 'hard'
            if d not in delivery[x]:
                errors.append(f"required: missing {kind} edge {x} -> {'~' if want_soft else ''}{d} (gate table §2.1)")
            elif ((x, d) in soft) != want_soft:
                errors.append(f"required: {x} -> {d} must be a {kind} edge (gate table §2.1)")
    m1_pocs = {d for d in required.get('M1', []) if re.fullmatch(r'P\d\d', d) and ('M1', d) not in req_soft}
    for p in sorted(n for n in delivery if re.fullmatch(r'P\d\d', n) and n not in m1_pocs):
        errors.append(f"required: POC {p} is in delivery but missing from the M1 line of deps required")

    qa_order = "P01 P14 P08 P10 P09 P02 P03 P04 P05 P06 P07 P11 P12 P13 P15 P16".split()
    pos = {p: i for i, p in enumerate(qa_order)}
    for p in qa_order:
        if p not in delivery:
            errors.append(f"QA order: {p} is not declared in delivery")
        for d in delivery.get(p, []):
            if d in pos and pos[d] > pos[p]:
                errors.append(f"QA order: {p} runs before its dependency {d}")

    edges_c = sum(len(v) for v in crate.values())
    edges_d = sum(len(v) for v in delivery.values())
    print(f"crate: {len(crate)} node, {edges_c} edges, {len(rules)} forbidden rules, max depth {max(crate_level.values(), default=-1)}")
    print(f"delivery: {len(delivery)} node, {edges_d} edges ({len(soft)} soft)")
    waves = defaultdict(list)
    for n, lv in deliv_level.items():
        if re.fullmatch(r'P\d\d', n):
            waves[lv].append(n)
    for k, lv in enumerate(sorted(waves), 1):
        print(f"POC wave {k}: {' '.join(sorted(waves[lv]))}")
    print("User-resource branches: " + ' '.join(sorted(n for n in delivery if re.fullmatch(r'P\d\d\.\w+', n))))
    for u in sorted(gate_of):
        print(f"{u}: declared gate M{gate_of[u]}, earliest milestone with a hard dependency = {first_hard.get(u, 'none')}")
    print("Soft edges: " + ' '.join(f"{a}->~{z}" for a, z in sorted(soft)))
    print(f"Required edges: {len(required)} gate nodes, {n_req} direct edges; M1 hard to {len(m1_pocs)} base POCs")
    print("QA order 1..16 is a valid topological order" if not any(e.startswith('QA order') for e in errors) else "QA order disagrees with the graph")
    if errors:
        for e in errors:
            print("ERROR", e)
        print(f"RESULT: FAIL ({len(errors)} errors)")
        return 1
    print("RESULT: PASS (no cycles, no forbidden edges, all names declared, USER gate policy correct, all required gate edges present)")
    return 0

sys.exit(main(sys.argv))
```

## 4. Run evidence

These runs used the earlier Vietnamese-language version of the script; quoted output is shown in the script's current English wording. Counts and exit codes are unchanged.

### 4.0 Re-review 3 follow-up: missing required edges (2026-12-01 14:21 +07, macOS 27.0, Python 3.9.6, `python3 -I`)
Context: Re-review 3 (`review.md`, "Independent verification" table) removed `P13` from the `M1:` line in a temporary copy and the script still exited 0. Cause: the script only checked the USER/soft-edge policy and cycles; P13 was still in M1's hard closure through `P16: P01 P08 P13`, so no error fired. Fix: add the `deps required` block (§2.5) and checks (d)–(f) in §3; add `--drop-delivery A:B` to self-check a missing edge without editing the file. No edge in `deps delivery` changed; lines ≤349 keep their line numbers (references `:290–312`, `:332` still hold). Commands from the repo root:
```sh
g=docs/architecture/dependency-graph.md
script="$(sed -n '/^```python check-graph/,/^```$/p' "$g" | sed '1d;$d')"
tmp="$(mktemp -d /tmp/emza-graph.XXXXXX)"                           # temporary copy outside the repo
awk '!done && /^M1: /{sub(/ P13 /," "); done=1} {print}' "$g" > "$tmp/only-delivery.md"  # only the M1: line of deps delivery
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
| 1 | Real graph | 0 | As in 4.1 (crate 30 nodes/89 edges/13 rules; delivery 64 nodes/171 edges, 6 soft; earliest hard USER account dependency M3, hardware M5; QA order valid) + `Required edges: 7 gate nodes, 57 direct edges; M1 hard to 16 base POCs` · `RESULT: PASS` |
| 2 | Temporary copy: `P13` removed only from the `M1:` line of `deps delivery` (`diff` exactly 1 line, line 332) | **1** | `ERROR required: missing hard edge M1 -> P13 (gate table §2.1)` — exactly the Re-review 3 case that used to exit 0 |
| 3 | Temporary copy: `P13` removed from both `M1:` lines (delivery + required) | 1 | `ERROR required: POC P13 is in delivery but missing from the M1 line of deps required` |
| 4 | `--drop-delivery M1:P13` | 1 | Same as case 2 |
| 5 | `--drop-delivery M3:P05.real` | 1 | `missing hard edge M3 -> P05.real` (the USER policy cannot catch it because M3 is still hard to accounts through `P02.real`) |
| 6 | `--drop-delivery M5:P12.remote` | 1 | `missing hard edge M5 -> P12.remote` (the closure still has it through `ADR-0005.remote`) |
| 7 | `--drop-delivery ADR-0007:P12` | 1 | `missing hard edge ADR-0007 -> P12` |
| 8 | `--drop-delivery 'M1:~P11.remote'` | 1 | `missing soft edge M1 -> ~P11.remote` |
| 9 | `--inject-delivery P17:M0` (new POC not yet in the M1 gate) | 1 | `POC P17 is in delivery but missing from the M1 line of deps required` |
| 10 | `--inject-delivery 'M1:~P13'` (old case, kept) | 1 | `policy: M1 -> ~P13 …` + `required: M1 -> P13 must be a hard edge` |
| 11 | `--inject-crate desktop:runtime` (old case, kept) | 1 | `FORBIDDEN desktop -> runtime` |
| 12 | `--drop-delivery M1:P99` (edge does not exist) | 2 | `usage: …: edge is not in deps delivery` — a usage error, not passed off as "caught" |

Third temporary copy: deleting the whole `deps required` block → exit 1 (`missing the deps required block (§2.5)` + 16 errors for POCs missing from M1). Regression: all 15 inject cases from 4.1–4.3 (10 delivery, 5 crate) were rerun, all exit 1 with the same errors as before; the three cases that downgrade an M1 edge to soft (`~P13`, `~P05`, `~P08`) now also report a `required` error. Python 3.12.10 gives the same results for case 1 (exit 0) and case 2 (exit 1).

Limitation: the `deps required` block is written by hand, so changing the §2.1 table, the required block and the delivery edges together still passes the script. That is a gate policy change, which must go through review/PO; it is not the script's job. The script still does not check POC PASS/FAIL statuses.

### 4.1 Re-review 2: F10 (2026-12-01 14:05 +07, macOS 27.0, Python 3.9.6, `python3 -I`)
This change is text only (§2.1: hard-edge semantics and the M1 rules; one comment line added before `M1:`). No edge in `deps` changed. Commands run from the repo root:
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
| 1 | Real graph | 0 | `crate: 30 nodes, 89 edges, 13 forbidden rules, max depth 3` · `delivery: 64 nodes, 171 edges (6 soft)` · 5 POC waves as in 4.2 · earliest hard USER account dependency M3, hardware M5 · QA order 1..16 valid · `RESULT: PASS` |
| 2 | Downgrade non-critical POC P13 to a soft edge of M1 | 1 | `ERROR policy: M1 -> ~P13: soft edges are allowed only when P13 is blocked by USER-*`. Under F10, a non-critical POC still needs a recorded result; it cannot be skipped |
| 3 | Downgrade critical POC P05 to a soft edge of M1 | 1 | `ERROR policy: M1 -> ~P05: …`. The base part of a critical POC cannot be replaced by `BLOCKED-USER` when no user resource is missing |
| 4 | Old edge `P11:USER-hardware-p11` | 1 | M1–M4 depend HARD on hardware too early (4 errors) |
| 5 | `desktop:runtime` | 1 | `ERROR FORBIDDEN desktop -> runtime` |

Limitation: the script checks structure (hard/soft edges, cycles, forbidden rules). It does **not** check POC PASS/PARTIAL/FAIL statuses, because no POC had run in M0; QA records statuses under the M1 rules in §2.1.

### 4.2 F01 rework (2026-12-01, macOS 27.0, `python3 -I`, command in §3)
| # | Appended to the §3 command | Exit | Result |
|---|---|---|---|
| 1 | *(nothing)*, real graph | 0 | `crate: 30 nodes, 89 edges, 13 forbidden rules, max depth 3` · `delivery: 64 nodes, 171 edges (6 soft)` · POC wave 1: P01 P08 P10 P14 · wave 2: P02 P03 P09 P11 P13 · wave 3: P04 P06 P15 P16 · wave 4: P05 P07 · wave 5: P12 · `USER-accounts-spend`: earliest hard M3 · `USER-hardware-p11`: earliest hard M5 · soft edges only at M1 → `P02.real P03.real P04.real P05.real P11.remote P12.remote` · "QA order 1..16 is a valid topological order" · `RESULT: PASS` |
| 2 | `--inject-delivery P11:USER-hardware-p11` (old hard edge) | 1 | policy: M1, M2, M3, M4 depend HARD on `USER-hardware-p11` |
| 3 | `--inject-delivery P02:USER-accounts-spend` (old hard edge) | 1 | policy: M1, M2 depend HARD on `USER-accounts-spend` |
| 4 | `--inject-delivery M2:P11.remote` | 1 | policy: M2, M3, M4 depend HARD on `USER-hardware-p11` |
| 5 | `--inject-delivery M4:ADR-0007.remote` | 1 | policy: M4 depend HARD on `USER-hardware-p11` |
| 6 | `--inject-delivery ADR-0006:~P11.remote` | 1 | policy: ADRs close only with hard edges |
| 7 | `--inject-delivery M1:~P08` | 1 | policy: soft edges are allowed only when the node is blocked by `USER-*` |
| 8 | `--inject-delivery P08:P02` | 1 | CYCLE P02, P08 + "QA order disagrees with the graph" |
| 9 | `--inject-delivery M0:M2` | 1 | CYCLE delivery |
| 10 | `--inject-crate desktop:runtime` | 1 | FORBIDDEN (F5) |
| 11 | `--inject-crate domain:storage` | 1 | FORBIDDEN (F1) + CYCLE application, domain, storage |

Cases 2 and 3 recreate the exact hard edges of the pre-rework graph: the new script catches the policy mismatch that the T07 review raised in F01.

### 4.3 Original M0-T02 run (pre-rework graph, kept for comparison)
| # | Command (appended to the section 3 command) | Exit | Result |
|---|---|---|---|
| 1 | *(nothing)* — real graph | 0 | `crate: 30 nodes, 89 edges, 13 forbidden rules, max depth 3` · `delivery: 55 nodes, 140 edges` · POC wave 1: P01 P08 P10 P14 · wave 2: P02 P03 P09 P11 P13 · wave 3: P04 P06 P15 P16 · wave 4: P05 P07 · wave 5: P12 · "QA order 1..16 is a valid topological order" · `RESULT: PASS` |
| 2 | `--inject-crate domain:storage` | 1 | FORBIDDEN (F1) + CYCLE application, domain, storage |
| 3 | `--inject-crate application:storage` | 1 | FORBIDDEN (F2) + CYCLE application, storage |
| 4 | `--inject-crate desktop:runtime` | 1 | FORBIDDEN (F5) |
| 5 | `--inject-crate plugin-host:storage` | 1 | FORBIDDEN (F3, F4) |
| 6 | `--inject-crate runtime:telemetry` | 1 | FORBIDDEN (F4, F9) |
| 7 | `--inject-delivery M0:M2` | 1 | CYCLE delivery |
| 8 | `--inject-delivery P08:P02` | 1 | CYCLE P02, P08 + "QA order disagrees with the graph" |

Meaning: the proposed graph has no cycles, breaks no rule and follows the USER gate policy; the script detects forbidden edges, cycles and policy mismatches. **Limitation:** this checks the graph *in the document*; there was no Cargo workspace yet, so real dependencies could not be checked — the M2 xtask must do that (ADR-0014).
