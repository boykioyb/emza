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

### 1.3 Cạnh (nguồn máy đọc)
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

### 2.1 Quy ước và điều kiện đủ theo gate (rework F01, 2026-12-01)
Chính sách gate do PO chốt (`STATUS.md`, mục M0-T07). Graph dưới đây chỉ mã hóa chính sách đó; không bàn lại.

- **Cạnh cứng** `X: Y` — X cần Y **đã có kết quả ghi lại**, **không** có nghĩa Y phải PASS (quyết định PO F10, `STATUS.md` mục "M0 re-review"):
  - POC: kết quả tái lập được, ghi lại cho đúng phạm vi node (bảng phạm vi bên dưới), mang một trong năm trạng thái `PASS` / `PARTIAL` / `FAIL` / `BLOCKED-USER` / `PROVISIONAL-mock`. X chấp nhận trạng thái nào thì theo bảng "Điều kiện đủ theo gate" và quy tắc M1 bên dưới.
  - Cạnh cứng vào node `ADR-*`: Y phải có kết quả **thật** (`PASS` / `PARTIAL` / `FAIL`). ADR "xong" = accepted; quyết định có thể dựa trên `FAIL`/`PARTIAL` (chọn alternative hoặc fallback và ghi vào ADR). Đổi stack vẫn cần user duyệt (ADR-0001).
  - Milestone: đã đạt exit gate. `USER-*`: user đã cấp tài nguyên hoặc ra quyết định.
- **Cạnh mềm** `X: ~Y` — Y chưa chạy được vì thiếu tài nguyên chỉ user cấp. X chấp nhận `BLOCKED-USER` + mitigation được PO chấp nhận, hoặc kết quả thật nếu đã có. Chỉ hợp lệ khi Y bị chặn cứng bởi một node `USER-*` (script kiểm, §3).
- **Mock = PROVISIONAL.** `PROVISIONAL-mock` được dùng làm mitigation cho `BLOCKED-USER`, nhưng không thay `PASS` của POC critical và không đóng ADR. Node `ADR-*` không có cạnh mềm (script kiểm).
- `Pnn` = lần chạy M1 bằng tài nguyên đang có (máy dev, mock, loopback). `Pnn.real` = cùng POC với account provider thật và trần chi tiêu do user cấp. `Pnn.remote` = phần cần 2 Mac Mini thật.
- `ADR-NNNN` = phần chặn gate sớm nhất; `ADR-NNNN.remote` / `.<phần>` = phần đóng muộn hơn.
- `USER-*` = quyết định hoặc tài nguyên chỉ user đưa ra (audit Q1, Q2, Q4). Khối `deps usergate` ghi milestone **đầu tiên** được phép, và bắt buộc, phụ thuộc cứng vào từng node `USER-*`; milestone sớm hơn chỉ được nối mềm.
- `P17-web-runtime` = POC **đề xuất**, chưa có trong `docs/poc/plan.md` (ADR-0009).

**Phạm vi tối thiểu của node POC bị ảnh hưởng.** Acceptance chi tiết do QA ghi ở `test-checklist.md`/`fixtures.md` (F03/F04).

| Node | Phạm vi | Tài nguyên | Loại evidence |
|---|---|---|---|
| `P02`, `P03` | Phần không cần đăng nhập: `--version`, `--help`, `codex app-server generate-json-schema`, `initialize`, lỗi khi chưa auth; mock provider theo contract trong docs | Máy dev | Thật cho phần không cần account; phần mock = PROVISIONAL |
| `P04` | Keychain/LaunchAgent với secret test **của Emza**; cô lập `CLAUDE_CONFIG_DIR`/`CODEX_HOME` trên filesystem | Máy dev | Thật; phần login account provider = PROVISIONAL |
| `P05` | Env allowlist loại `ANTHROPIC_API_KEY`/`OPENAI_API_KEY`; deny method có side effect (ADR-0013) trên JSON-RPC mock | Máy dev | Thật cho cơ chế chặn; quota/billing thật = UNKNOWN |
| `P07` | Handoff qua checkpoint giữa 2 provider mock và 2 node process trên 1 máy | Máy dev | Phần provider mock = PROVISIONAL |
| `P10` | UDS local + RPC mTLS qua loopback | Máy dev | Thật cho local/loopback; remote thật nằm ở `P11.remote` |
| `P11` (local) | Control plane + 2 node process trên 1 máy: enrollment, mTLS loopback, revoke, heartbeat, capability filter, quota trung tâm (mock) | Máy dev | Thật cho phạm vi 1 máy |
| `P12` (local) | `kill -9`, partition giả lập trên 1 máy (`pfctl` hoặc chặn loopback), stale lease bị từ chối, recovery từ checkpoint, reconcile side effect | Máy dev + quyền admin | Thật cho phạm vi 1 máy |
| `P02.real`…`P05.real` | Cùng POC với account test thật; P04 = 2 account mỗi provider, login headless; P05 = quota reported vs estimated | `USER-accounts-spend` | Thật, bắt buộc trước M3 |
| `P07.real` | Handoff với provider thật | Sau `P02.real`, `P03.real` | Thật, trước M4 (ADR-0006) |
| `P11.remote`, `P12.remote` | 2 Mac Mini thật cùng LAN, MacBook ngắt kết nối, partition thật | `USER-hardware-p11` | Thật, bắt buộc trước M5 (`milestones.md:45–48`) |

**Điều kiện đủ theo gate**

| Gate | Cạnh cứng: phải có kết quả ghi lại | Chấp nhận `BLOCKED-USER` + mitigation (cạnh mềm) | Mock / PROVISIONAL |
|---|---|---|---|
| M1 | P01–P16 (node cơ sở, theo phạm vi ở bảng trên): **mỗi POC có kết quả tái lập được, được ghi lại**. Trạng thái chấp nhận theo quy tắc M1 bên dưới | `P02.real`–`P05.real`, `P11.remote`, `P12.remote` | Chỉ là mitigation cho `BLOCKED-USER`; không thay `PASS` của POC critical; không đóng ADR |
| M2 | M1 + ADR-0004/0005/0008/0010/0011/0014/0015, đóng bằng evidence 1 máy, không cần `USER-*` | Kế thừa trạng thái mềm của M1 | Không đóng ADR |
| M3 | M2 + `P02.real`–`P05.real` + ADR-0001/0002/0003/0013 | Không: account provider thật là cứng | Không |
| M4 | M3 + ADR-0006 (`P02.real`, `P03.real`, `P07.real`, `P12` local) + ADR-0007 (`P11`, `P12` local) | Phần remote chưa cần | Không |
| M5 | M4 + `P11.remote`, `P12.remote` + ADR-0003/0004/0005/0006/0007/0010 `.remote` | Không: 2 Mac Mini thật là cứng | Không |
| M6–M12 | Như khối 2.4 | — | Không |

Từ M3 (account provider) và M5 (2 Mac Mini), cạnh vào `.real`/`.remote` là cứng: cần kết quả **thật**; `BLOCKED-USER` không còn hợp lệ.

**Quy tắc trạng thái ở gate M1** (quyết định PO F10, ghi cuối `STATUS.md`; graph chỉ mã hóa, không bàn lại)
1. Mỗi POC trong 16 POC (P01–P16) có kết quả tái lập được, được ghi lại: `PASS` / `PARTIAL` / `FAIL` / `BLOCKED-USER` / `PROVISIONAL-mock`. Trạng thái của một POC gộp node cơ sở `Pnn` và các node `.real`/`.remote` của nó. Script không kiểm trạng thái, vì chưa POC nào chạy; script kiểm cấu trúc: dòng `M1:` có **trực tiếp** đủ cạnh cứng tới P01–P16 theo khối `deps required` (§2.5; thiếu một cạnh là exit 1, kể cả khi POC đó vẫn nằm trong bao đóng bắc cầu qua POC khác), và cạnh mềm chỉ trỏ tới node bị `USER-*` chặn.
2. **POC critical**: P01, P02, P03, P04, P05, P08, P10, P11, P12 (`docs/poc/plan.md:23`). Phải `PASS`, hoặc `BLOCKED-USER` + mitigation **chỉ khi** phần thiếu là tài nguyên chỉ user cấp. Theo bảng phạm vi, phần cần tài nguyên đó nằm ở `.real`/`.remote` (cạnh mềm), nên phần node cơ sở chạy trên máy dev phải `PASS`. Nếu node cơ sở bị chặn ngoài dự kiến bởi tài nguyên chỉ user cấp (ví dụ quyền admin cho `pfctl` ở P12), ghi `BLOCKED-USER` + mitigation để PO chấp nhận theo cùng quy tắc.
3. **POC non-critical**: P06, P07, P09, P13, P14, P15, P16. `FAIL`/`PARTIAL` không chặn M1, nhưng phải có cập nhật ADR hoặc backlog follow-up, và capability tương ứng **không được bật**.
4. *(PO đã chấp nhận, `STATUS.md:68`)*: POC non-critical chỉ có `PROVISIONAL-mock` hoặc `BLOCKED-USER` thì xử lý như `PARTIAL` ở mục 3.

### 2.2 Thứ tự POC: hợp nhất với đề xuất của QA
Bảng của QA (`test-checklist.md`, "Thứ tự chạy M1") và graph ban đầu của TL lệch nhau ở chiều P02/P03 ↔ P08. **Chọn chiều của QA:** P08 (sandbox cho process bất kỳ: curl, subprocess, file, secret) chạy **trước** P02/P03 vì Claude Code ở chế độ `-p` tự chạy hooks/`.mcp.json` của project mà không hỏi (ADR-0002). Ca "Slack send qua MCP" của P08 dùng MCP client/server stub; sau khi P02/P03 xong chạy lại ca đó với CLI thật (re-check, không phải cạnh trong graph).

Thứ tự 1→16 của QA **là một topological order hợp lệ** của các node `Pnn` (script kiểm ở mục 3). Node `.real`/`.remote` chạy ngay khi user cấp tài nguyên, không chen vào thứ tự 1→16.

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
  USERacc["USER: test account + trần chi tiêu"] --> P0xr["P02.real / P03.real"] --> P04r["P04.real"] --> P05r["P05.real"]
  P02 & P03 --> P0xr
  P0xr & P07 --> P07r["P07.real"]
  USERhw["USER: 2 Mac Mini"] --> P11r["P11.remote"] --> P12r["P12.remote"]
  P11 --> P11r
  P12 --> P12r
  P0xr & P04r & P05r & P11r & P12r -. "mềm (M1)" .-> M1
  P05r == "cứng" ==> M3
  P12r == "cứng" ==> M5
```

### 2.3 Gate ADR → milestone
```mermaid
flowchart LR
  M1 --> M2 --> M3 --> M4 --> M5 --> M6 --> M7 --> M8
  M8 --> M9 & M10 & M11 & M12
  A4["ADR-0004/0005/0008/0010/0011/0014/0015 (1 máy)"] --> M2
  A1["ADR-0001/0002/0003/0013 + P02–P05.real"] --> M3
  A6["ADR-0006/0007 local (1 máy)"] --> M4
  A4r["ADR-0003/0004/0005/0006/0007/0010 .remote + P11/P12.remote"] --> M5
  A9["ADR-0009 (MVP viewer)"] --> M6
  A12["ADR-0012 retention"] --> M7
  A12t["ADR-0012.thresholds"] --> M8
  A9w["ADR-0009.web + P17"] --> M9
  A10s["ADR-0010.sync"] --> M11
  A13c["ADR-0013.cloud"] --> M12
```

### 2.4 Cạnh (nguồn máy đọc)
```deps usergate
# USER node: milestone ĐẦU TIÊN được phép (và bắt buộc) phụ thuộc CỨNG. Sớm hơn chỉ được nối mềm (~).
USER-accounts-spend: M3          # P02–P05 cần provider thật trước M3
USER-hardware-p11: M5            # P11/P12 remote cần 2 Mac Mini thật trước M5 (milestones.md:45–48)
```

```deps delivery
M0:
USER-accounts-spend: M0          # audit Q2/Q4, ADR-0013: test account + trần chi tiêu
USER-hardware-p11: M0            # audit Q1: 2 Mac Mini
# --- POC chạy ở M1 bằng tài nguyên đang có (phạm vi: bảng 2.1); đợt tính tự động bởi script ---
P01: M0
P08: M0
P10: M0                          # UDS + mTLS loopback; remote thật ở P11.remote
P14: M0
P02: P08                         # phần không cần account + mock (PROVISIONAL)
P03: P08                         # generate-json-schema/initialize + mock (PROVISIONAL)
P09: P10
P13: P08
P11: P08 P10                     # local: control plane + 2 node process trên 1 máy
P04: P02 P03                     # Keychain/LaunchAgent với secret test của Emza
P06: P02 P03
P15: P09 P10 P14
P16: P01 P08 P13
P05: P04                         # env allowlist + deny method có side effect, trên mock
P07: P02 P03 P06 P14             # provider mock = PROVISIONAL
P12: P07 P11                     # local: kill -9 + partition giả lập trên 1 máy
# --- Evidence thật cần tài nguyên chỉ user cấp (cạnh USER cứng) ---
P02.real: P02 USER-accounts-spend
P03.real: P03 USER-accounts-spend
P04.real: P04 P02.real P03.real  # 2 account mỗi provider, login headless
P05.real: P05 P04.real           # quota reported vs estimated; zero spend vẫn UNKNOWN tới khi đo
P07.real: P07 P02.real P03.real
P11.remote: P11 USER-hardware-p11
P12.remote: P12 P11.remote
# --- ADR: chỉ đóng bằng cạnh cứng (mock không đóng ADR) ---
ADR-0001: P01 P09 P16
ADR-0002: P02.real P03.real P04.real P05.real
ADR-0003: P04.real P08 P16
ADR-0003.remote: ADR-0003 P11.remote
ADR-0004: P10
ADR-0004.remote: ADR-0004 P11.remote
ADR-0005: P14
ADR-0005.remote: ADR-0005 P11.remote P12.remote
ADR-0006: P02.real P03.real P07.real P12     # P12 = local, 1 máy
ADR-0006.remote: ADR-0006 P11.remote P12.remote
ADR-0007: P11 P12                            # local, 1 máy
ADR-0007.remote: ADR-0007 P11.remote P12.remote
ADR-0008: P08 P13
ADR-0009: P01
ADR-0010: P04 P14                            # chỉ phần Keychain cho secret của Emza, không cần account provider
ADR-0010.remote: ADR-0010 P11.remote
ADR-0011: M0
ADR-0012: P01 P14 P15
ADR-0013: P04.real P05.real USER-accounts-spend
ADR-0014: M0
ADR-0015: M0 P01
# --- Milestone ---
# M1: cứng = mỗi POC có kết quả ghi lại (không phải PASS); critical/non-critical theo quy tắc M1 ở §2.1 (F10)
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

### 2.5 Cạnh bắt buộc theo gate (nguồn máy đọc, follow-up Re-review 3)
Khối này mã hóa cột "Cạnh cứng" và "cạnh mềm" của bảng **Điều kiện đủ theo gate** (§2.1), tách khỏi khối `deps delivery` để xóa nhầm một cạnh trong graph không tự làm yếu yêu cầu. Script (§3) kiểm từng dòng là cạnh **trực tiếp** trong `deps delivery`: `X` phải là cạnh cứng, `~X` phải là cạnh mềm. Bao đóng bắc cầu không thay được cạnh trực tiếp (ví dụ `M1 → P16 → P13` không thay `M1 → P13`), vì gate được kiểm theo từng POC/ADR có tên trong bảng. M6–M12 ghi "như khối 2.4", nên không có dòng riêng. Đổi khối này = đổi chính sách gate, cần PO duyệt.
```deps required
M1: P01 P02 P03 P04 P05 P06 P07 P08 P09 P10 P11 P12 P13 P14 P15 P16 ~P02.real ~P03.real ~P04.real ~P05.real ~P11.remote ~P12.remote
M2: M1 ADR-0004 ADR-0005 ADR-0008 ADR-0010 ADR-0011 ADR-0014 ADR-0015
M3: M2 P02.real P03.real P04.real P05.real ADR-0001 ADR-0002 ADR-0003 ADR-0013
M4: M3 ADR-0006 ADR-0007
ADR-0006: P02.real P03.real P07.real P12
ADR-0007: P11 P12
M5: M4 P11.remote P12.remote ADR-0003.remote ADR-0004.remote ADR-0005.remote ADR-0006.remote ADR-0007.remote ADR-0010.remote
```
Script còn kiểm hai điều kiện suy ra: (a) tập node `Pnn` khai báo trong `deps delivery` trùng đúng tập `Pnn` cứng ở dòng `M1:` của khối này, nên thêm POC mới mà quên gate M1 cũng là exit 1; (b) mọi node trong thứ tự QA 1..16 (§2.2) đều đã khai báo.

## 3. Kiểm tra

Lệnh (từ root repo, chỉ cần `python3`):
```sh
python3 -c "$(sed -n '/^```python check-graph/,/^```$/p' docs/architecture/dependency-graph.md | sed '1d;$d')" docs/architecture/dependency-graph.md
```
Tự kiểm script bắt được lỗi (phải exit 1): thêm `--inject-crate domain:storage`, `--inject-delivery M0:M2`, hoặc cạnh vi phạm policy gate như `--inject-delivery M2:P11.remote`. Cạnh mềm khi inject viết `A:~B`.

Script kiểm thêm policy F01: (a) milestone trước gate trong `deps usergate` không được phụ thuộc **cứng** vào node `USER-*`, và milestone ở gate đó phải phụ thuộc cứng; (b) cạnh mềm chỉ trỏ tới node bị chặn cứng bởi `USER-*`; (c) node `ADR-*` không có cạnh mềm.

Script kiểm thêm cạnh bắt buộc (follow-up Re-review 3): (d) mỗi cạnh trong khối `deps required` (§2.5) có mặt **trực tiếp** trong `deps delivery` và đúng loại cứng/mềm; (e) mọi node `Pnn` trong delivery có ở dòng `M1:` của `deps required`; (f) mọi node trong thứ tự QA đã khai báo. Tự kiểm cạnh bị **thiếu** (phải exit 1): `--drop-delivery M1:P13`, hoặc bỏ `P13` khỏi dòng `M1:` trên bản sao ngoài repo (§4.0).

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
    # soft: set nhận cạnh mềm (name, dep) viết "~dep"; None = khối không cho cạnh mềm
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
    while changed:  # bỏ node chỉ "đứng sau" vòng, giữ node nằm trên vòng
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
    # tập node X phụ thuộc qua cạnh CỨNG (gồm chính X); cạnh mềm dừng lan truyền
    if n in memo:
        return memo[n]
    memo[n] = {n}  # chặn đệ quy vô hạn khi có cycle (cycle đã báo lỗi riêng)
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
        if kind == '--drop-delivery':  # tự kiểm: bỏ một cạnh có sẵn, script phải bắt được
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

    # --- Policy gate (F01): cạnh USER mềm trước gate khai báo, cứng từ gate đó; ADR không có cạnh mềm ---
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

    # --- Cạnh bắt buộc theo gate (§2.5): cạnh TRỰC TIẾP, đúng loại cứng/mềm; bao đóng bắc cầu không thay được ---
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

## 4. Evidence lần chạy

### 4.0 Follow-up Re-review 3: cạnh bắt buộc bị thiếu (2026-12-01 14:21 +07, macOS 27.0, Python 3.9.6, `python3 -I`)
Bối cảnh: Re-review 3 (`review.md`, bảng "Kiểm chứng độc lập") bỏ `P13` khỏi dòng `M1:` trên bản tạm mà script vẫn exit 0. Nguyên nhân: script chỉ kiểm policy USER/cạnh mềm và cycle; P13 vẫn nằm trong bao đóng cứng của M1 qua `P16: P01 P08 P13`, nên không lỗi nào kích hoạt. Sửa: thêm khối `deps required` (§2.5) và kiểm (d)–(f) ở §3; thêm `--drop-delivery A:B` để tự kiểm cạnh bị thiếu mà không cần sửa file. Không đổi cạnh nào trong `deps delivery`; dòng ≤349 giữ nguyên số dòng (dẫn chiếu `:290–312`, `:332` vẫn đúng). Lệnh từ root repo:
```sh
g=docs/architecture/dependency-graph.md
script="$(sed -n '/^```python check-graph/,/^```$/p' "$g" | sed '1d;$d')"
tmp="$(mktemp -d /tmp/emza-graph.XXXXXX)"                           # bản tạm ngoài repo
awk '!done && /^M1: /{sub(/ P13 /," "); done=1} {print}' "$g" > "$tmp/only-delivery.md"  # chỉ dòng M1: của deps delivery
sed -E '/^M1: /s/ P13 / /' "$g" > "$tmp/both.md"                    # dòng M1: ở cả delivery và required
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

| # | Ca | Exit | Kết quả |
|---|---|---:|---|
| 1 | Graph thật | 0 | Như 4.1 (crate 30 node/89 cạnh/13 rule; delivery 64 node/171 cạnh, 6 mềm; USER account cứng sớm nhất M3, hardware M5; thứ tự QA hợp lệ) + `Cạnh bắt buộc: 7 node gate, 57 cạnh trực tiếp; M1 cứng tới 16 POC cơ sở` · `RESULT: PASS` |
| 2 | Bản tạm: bỏ `P13` chỉ ở dòng `M1:` của `deps delivery` (`diff` đúng 1 dòng, dòng 332) | **1** | `ERROR required: thiếu cạnh cứng M1 -> P13 (bảng gate §2.1)` — đúng ca Re-review 3 trước đây exit 0 |
| 3 | Bản tạm: bỏ `P13` ở cả hai dòng `M1:` (delivery + required) | 1 | `ERROR required: POC P13 có trong delivery nhưng thiếu ở dòng M1 của deps required` |
| 4 | `--drop-delivery M1:P13` | 1 | Như ca 2 |
| 5 | `--drop-delivery M3:P05.real` | 1 | `thiếu cạnh cứng M3 -> P05.real` (policy USER không bắt được vì M3 vẫn cứng tới account qua `P02.real`) |
| 6 | `--drop-delivery M5:P12.remote` | 1 | `thiếu cạnh cứng M5 -> P12.remote` (bao đóng vẫn có qua `ADR-0005.remote`) |
| 7 | `--drop-delivery ADR-0007:P12` | 1 | `thiếu cạnh cứng ADR-0007 -> P12` |
| 8 | `--drop-delivery 'M1:~P11.remote'` | 1 | `thiếu cạnh mềm M1 -> ~P11.remote` |
| 9 | `--inject-delivery P17:M0` (POC mới chưa vào gate M1) | 1 | `POC P17 có trong delivery nhưng thiếu ở dòng M1 của deps required` |
| 10 | `--inject-delivery 'M1:~P13'` (ca cũ, giữ) | 1 | `policy: M1 -> ~P13 …` + `required: M1 -> P13 phải là cạnh cứng` |
| 11 | `--inject-crate desktop:runtime` (ca cũ, giữ) | 1 | `FORBIDDEN desktop -> runtime` |
| 12 | `--drop-delivery M1:P99` (cạnh không tồn tại) | 2 | `usage: …: cạnh không có trong deps delivery` — lỗi cú pháp, không giả làm "bắt được" |

Bản tạm thứ ba: xóa cả khối `deps required` → exit 1 (`thiếu khối deps required (§2.5)` + 16 lỗi POC thiếu ở M1). Hồi quy: chạy lại toàn bộ 15 ca inject của 4.1–4.3 (10 delivery, 5 crate), tất cả exit 1 với lỗi như trước; ba ca hạ cạnh M1 thành mềm (`~P13`, `~P05`, `~P08`) nay có thêm lỗi `required`. Python 3.12.10 cho cùng kết quả ở ca 1 (exit 0) và ca 2 (exit 1).

Giới hạn: khối `deps required` do người viết, nên sửa đồng thời cả bảng §2.1, khối required và cạnh delivery vẫn qua được script. Đó là đổi chính sách gate, phải qua review/PO, không phải việc của script. Script vẫn không kiểm trạng thái PASS/FAIL của POC.

### 4.1 Re-review 2: F10 (2026-12-01 14:05 +07, macOS 27.0, Python 3.9.6, `python3 -I`)
Thay đổi lần này chỉ ở văn bản (§2.1: ngữ nghĩa cạnh cứng và quy tắc M1; thêm một dòng comment trước `M1:`). Không đổi cạnh nào trong `deps`. Lệnh chạy từ root repo:
```sh
g=docs/architecture/dependency-graph.md
script="$(sed -n '/^```python check-graph/,/^```$/p' "$g" | sed '1d;$d')"
python3 -I -c "$script" "$g"                                       # 1
python3 -I -c "$script" "$g" --inject-delivery 'M1:~P13'           # 2
python3 -I -c "$script" "$g" --inject-delivery 'M1:~P05'           # 3
python3 -I -c "$script" "$g" --inject-delivery P11:USER-hardware-p11  # 4
python3 -I -c "$script" "$g" --inject-crate desktop:runtime        # 5
```

| # | Ca | Exit | Kết quả |
|---|---|---:|---|
| 1 | Graph thật | 0 | `crate: 30 node, 89 cạnh, 13 rule cấm, max depth 3` · `delivery: 64 node, 171 cạnh (6 mềm)` · 5 đợt POC như 4.2 · USER account cứng sớm nhất M3, hardware M5 · thứ tự QA 1..16 hợp lệ · `RESULT: PASS` |
| 2 | Hạ POC non-critical P13 thành cạnh mềm của M1 | 1 | `ERROR policy: M1 -> ~P13: cạnh mềm chỉ dùng khi P13 bị chặn bởi USER-*`. Theo F10, POC non-critical vẫn phải có kết quả ghi lại; không được bỏ qua |
| 3 | Hạ POC critical P05 thành cạnh mềm của M1 | 1 | `ERROR policy: M1 -> ~P05: …`. Phần cơ sở của POC critical không được thay bằng `BLOCKED-USER` khi không thiếu tài nguyên user |
| 4 | Cạnh cũ `P11:USER-hardware-p11` | 1 | M1–M4 phụ thuộc CỨNG vào hardware quá sớm (4 lỗi) |
| 5 | `desktop:runtime` | 1 | `ERROR FORBIDDEN desktop -> runtime` |

Giới hạn: script kiểm cấu trúc (cạnh cứng/mềm, cycle, rule cấm). Script **không** kiểm trạng thái PASS/PARTIAL/FAIL của POC, vì ở M0 chưa POC nào chạy; trạng thái do QA ghi theo quy tắc M1 ở §2.1.

### 4.2 Rework F01 (2026-12-01, macOS 27.0, `python3 -I`, lệnh ở §3)
| # | Thêm sau lệnh ở §3 | Exit | Kết quả |
|---|---|---|---|
| 1 | *(không thêm)*, graph thật | 0 | `crate: 30 node, 89 cạnh, 13 rule cấm, max depth 3` · `delivery: 64 node, 171 cạnh (6 mềm)` · POC đợt 1: P01 P08 P10 P14 · đợt 2: P02 P03 P09 P11 P13 · đợt 3: P04 P06 P15 P16 · đợt 4: P05 P07 · đợt 5: P12 · `USER-accounts-spend`: cứng sớm nhất M3 · `USER-hardware-p11`: cứng sớm nhất M5 · cạnh mềm chỉ ở M1 → `P02.real P03.real P04.real P05.real P11.remote P12.remote` · "QA order 1..16 là topological order hợp lệ" · `RESULT: PASS` |
| 2 | `--inject-delivery P11:USER-hardware-p11` (cạnh cứng cũ) | 1 | policy: M1, M2, M3, M4 phụ thuộc CỨNG `USER-hardware-p11` |
| 3 | `--inject-delivery P02:USER-accounts-spend` (cạnh cứng cũ) | 1 | policy: M1, M2 phụ thuộc CỨNG `USER-accounts-spend` |
| 4 | `--inject-delivery M2:P11.remote` | 1 | policy: M2, M3, M4 phụ thuộc CỨNG `USER-hardware-p11` |
| 5 | `--inject-delivery M4:ADR-0007.remote` | 1 | policy: M4 phụ thuộc CỨNG `USER-hardware-p11` |
| 6 | `--inject-delivery ADR-0006:~P11.remote` | 1 | policy: ADR chỉ đóng bằng cạnh cứng |
| 7 | `--inject-delivery M1:~P08` | 1 | policy: cạnh mềm chỉ dùng khi node bị chặn bởi `USER-*` |
| 8 | `--inject-delivery P08:P02` | 1 | CYCLE P02, P08 + "QA order lệch graph" |
| 9 | `--inject-delivery M0:M2` | 1 | CYCLE delivery |
| 10 | `--inject-crate desktop:runtime` | 1 | FORBIDDEN (F5) |
| 11 | `--inject-crate domain:storage` | 1 | FORBIDDEN (F1) + CYCLE application, domain, storage |

Ca 2 và 3 tái tạo đúng cạnh cứng của graph trước rework: script mới bắt được lệch chính sách mà review T07 nêu ở F01.

### 4.3 Lần chạy gốc M0-T02 (graph trước rework, giữ để đối chiếu)
| # | Lệnh (thêm sau lệnh ở mục 3) | Exit | Kết quả |
|---|---|---|---|
| 1 | *(không thêm)* — graph thật | 0 | `crate: 30 node, 89 cạnh, 13 rule cấm, max depth 3` · `delivery: 55 node, 140 cạnh` · POC đợt 1: P01 P08 P10 P14 · đợt 2: P02 P03 P09 P11 P13 · đợt 3: P04 P06 P15 P16 · đợt 4: P05 P07 · đợt 5: P12 · "QA order 1..16 là topological order hợp lệ" · `RESULT: PASS` |
| 2 | `--inject-crate domain:storage` | 1 | FORBIDDEN (F1) + CYCLE application, domain, storage |
| 3 | `--inject-crate application:storage` | 1 | FORBIDDEN (F2) + CYCLE application, storage |
| 4 | `--inject-crate desktop:runtime` | 1 | FORBIDDEN (F5) |
| 5 | `--inject-crate plugin-host:storage` | 1 | FORBIDDEN (F3, F4) |
| 6 | `--inject-crate runtime:telemetry` | 1 | FORBIDDEN (F4, F9) |
| 7 | `--inject-delivery M0:M2` | 1 | CYCLE delivery |
| 8 | `--inject-delivery P08:P02` | 1 | CYCLE P02, P08 + "QA order lệch graph" |

Ý nghĩa: graph đề xuất không có cycle, không vi phạm rule và đúng policy gate USER; script phát hiện được cạnh cấm, cycle và lệch policy. **Giới hạn:** đây là kiểm graph *trên tài liệu*; chưa có Cargo workspace nên chưa kiểm được dependency thật — M2 xtask phải làm việc đó (ADR-0014).
