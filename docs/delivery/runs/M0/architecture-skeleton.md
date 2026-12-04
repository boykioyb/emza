# M0-T02 — Architecture skeleton đề xuất (M1/M2 → M7)

- **Owner:** TL · Ngày: 2026-12-01 · Trạng thái: proposed, chờ review M0-T07
- **Chỉ là tài liệu.** Không scaffold code, không tạo crate, không pin toolchain (non-goal của T02).
- **Đi kèm:** `docs/architecture/dependency-graph.md` (graph máy đọc được + script kiểm), ADR-0001…0015 trong `docs/adr/`.

## 0. Tóm tắt
1. M1 **không tạo crate sản phẩm**. Code POC nằm ở `poc/Pxx-<slug>/`, mỗi POC là Cargo project độc lập, không thuộc workspace (ADR-0015 #3). M1 pin toolchain thật sau khi P01 build được Rune.
2. M2 tạo workspace với **17 member** có nội dung thật cho backlog M2 (domain, application, protocol, client, transport, storage, settings, security, vault, plugin-host, runtime, telemetry, sdk, providers-mock, server, cli, supervisor) cộng `xtask` và `tests/`. Các crate còn lại tạo đúng milestone cần đến (bảng §2).
3. Target tree trong `repository-layout.md` giữ nguyên, có 5 điều chỉnh nhỏ: thêm `crates/client`, thêm `packages/providers/mock`, thêm `poc/` (tạm thời), hoãn `migrations/postgres/` tới khi có ADR Postgres, dời `packages/{integrations,infrastructure,resources}` sang M9–M12. Tất cả ghi ở ADR-0015.
4. Repo **chưa là git repository** (kiểm 2026-12-01: `git rev-parse` → "not a git repository"). M2-01 cần repo git trước khi có CI; nơi đặt remote là quyết định của user/PO.

## 1. Review target tree (`docs/engineering/repository-layout.md`)

| Mục | Đánh giá | Hành động |
|---|---|---|
| `apps/{desktop,server,node,cli,supervisor}` là composition root | Đúng architecture-rules | Giữ. Tên binary theo ADR-0015 #10 |
| `crates/*` theo capability | Đúng; khớp graph | Giữ; cấm capability gọi nhau (F3) |
| Chưa có crate client cho UI/CLI | Thiếu: desktop sẽ phải kéo `transport`/`application` → vi phạm F5 | Thêm `crates/client` (ADR-0015 #4) |
| `sdk/` ở root | Hợp lý (contract công khai, version riêng) | Giữ; package `emza-sdk` (ADR-0015 #13) |
| `packages/providers/{claude-code,codex}` | Thiếu mock cho M2-09 | Thêm `packages/providers/mock` (ADR-0015 #7) |
| `crates/storage/migrations/postgres/` | Trái ADR-0005 (Postgres hoãn) và rule "không tạo rỗng" | Không tạo cho tới ADR Postgres (M12-03) |
| `packages/{integrations,infrastructure,resources}` | Thuộc M9–M12 | Không tạo trong MVP trừ khi có package thật |
| `tests/` cross-crate harness | Đúng testing-ci | Package `emza-tests`, member workspace từ M2 |
| `deploy/{macos,linux,docker}` | macOS/linux cần ở M8 packaging; docker không có trong MVP | `deploy/macos` M8 (LaunchAgent, ADR-0003); `deploy/linux` khi có Linux node; docker sau MVP |
| `.github/workflows/` | Cần git remote (chưa có) | M2-01, sau khi có repo |
| `.DS_Store` đang có ở root | Không được commit | `.gitignore` M2-01 phải loại |
| Không có `poc/` | M1 cần chỗ cho code POC | Thêm `poc/` tạm thời, exclude khỏi workspace; lưu trữ hoặc xóa sau M1 (ADR-0015 #3) |

## 2. Kế hoạch tạo theo milestone

| Milestone | Tạo | Không tạo (lý do) | Gate liên quan |
|---|---|---|---|
| **M1** | `poc/P01-rune-ime/` … `poc/P16-ui-automation/` (Cargo project độc lập, có `rust-toolchain.toml` riêng nếu cần); `rust-toolchain.toml` ở root **sau** P01 (`1.99.1` là toolchain upstream Rune dùng tại commit `71add23e` theo `rust-toolchain.toml` của repo đó; đây **không** phải ngưỡng tối thiểu đã kiểm. MSRV và bản pin của Emza: UNKNOWN tới M1-07, chọn sau P01, xem `version-candidates.md` §2) | Mọi crate sản phẩm | ADR-0001, 0002, 0003, 0013 cần evidence POC |
| **M2** | Root: `Cargo.toml` (workspace, `[workspace.dependencies]`, `[workspace.lints]`), `Cargo.lock`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `deny.toml`, `.cargo/config.toml`, `.editorconfig`, `.gitignore`, `.github/workflows/`. `xtask/` (check-architecture đọc `cargo metadata`). Crates: `domain`, `application`, `protocol`, `client`, `transport` (UDS local), `storage` (SQLite + migrations/sqlite), `settings`, `security`, `vault`, `plugin-host`, `runtime` (chạy mock provider), `telemetry`, `sdk/`, `packages/providers/mock`. Apps: `server` (daemon), `supervisor`, `cli`. `tests/` | `design-system`, `desktop` (chưa có UI trong M2); `scheduler`, `governance`, `cluster`, `workbench`, `learning`, `maintenance`, `node` | ADR-0004, 0005, 0008, 0010, 0011, 0014, 0015 |
| **M3** | `crates/design-system`, `apps/desktop`, `packages/providers/claude-code`, `packages/providers/codex`; patch `[patch.crates-io]` cho Rune ở root | — | ADR-0001, 0002, 0003, 0013 |
| **M4** | `crates/scheduler`, `crates/governance` | — | ADR-0006, 0007 |
| **M5** | `crates/cluster`, `apps/node`; transport thêm mTLS remote | — | ADR-0003/0004/0005/0010 `.remote`, 0006, 0007 |
| **M6** | `crates/workbench` (file/editor/PTY/layout) | — | ADR-0003, 0008, 0009 |
| **M7** | `crates/learning`, `crates/maintenance` | — | ADR-0012 (retention) |
| **M8** | `deploy/macos` (LaunchAgent, packaging), `deploy/linux` nếu có Linux node | — | ADR-0012.thresholds |

Composition root chỉ thêm cạnh khi crate tương ứng tồn tại; xtask so graph thật với `dependency-graph.md`, lệch thì sửa docs trong cùng PR.

## 3. Dependency allowlist

### 3.1 Nội bộ
Nguồn chuẩn: `docs/architecture/dependency-graph.md` §1.3–1.4 (khối `deps crate`, `deps forbid`). Tóm tắt:

| Crate | Được phụ thuộc (nội bộ) |
|---|---|
| domain, protocol, sdk, design-system, telemetry, xtask | không |
| application | domain |
| storage, runtime, scheduler, cluster, governance, vault, security, settings, learning, maintenance, workbench | application, domain |
| plugin-host | application, domain, sdk |
| transport | application, domain, protocol |
| client | protocol |
| packages/providers/* | sdk (protocol được phép nhưng không dự kiến dùng) |
| desktop | design-system, client, protocol, telemetry |
| cli, supervisor | client, protocol, telemetry |
| server | mọi crate thư viện trừ client, design-system, sdk trực tiếp |
| node | application, domain, protocol, transport, runtime, workbench, security, plugin-host, telemetry |
| tests-harness | mọi crate thư viện + providers-mock; không link apps (chạy binary) |

### 3.2 External (candidate — chưa pin; version ở `version-candidates.md`)
| Crate ngoài | Chỉ ở | Ghi chú |
|---|---|---|
| `sqlx` **hoặc** `rusqlite` | storage | Chọn ở P14 (ADR-0005). Không crate nào khác chạm SQL |
| `rune` (anomalyco/rune, git rev pin) + `[patch.crates-io]` 8 crate | design-system, desktop | Ngoại lệ git dep có thời hạn (ADR-0015 #6) |
| `tonic`, `prost` | protocol, transport, client (prost chỉ protocol) | ADR-0004; xác minh UDS + streaming ở P10 |
| `rustls` | transport, client | mTLS (ADR-0004, ADR-0010) |
| `axum` | transport | Chỉ khi cần HTTP/WS |
| `portable-pty`, `alacritty_terminal` hoặc `vt100` | workbench, runtime / design-system | Chọn ở P09 |
| `tokio` | mọi crate **trừ** domain (MUST); đề xuất trừ cả application, sdk | Port async không gắn runtime |
| `thiserror` | thư viện | Lỗi có kiểu |
| `anyhow` | chỉ apps, xtask | rust-conventions |
| `tracing` (facade) | mọi crate | Subscriber chỉ ở telemetry/apps |
| `serde`, `serde_json`, `uuid` | domain (serde chỉ derive), protocol, storage… | `uuid` v7 là candidate cho ID |
| `bincode` | **cấm** | Repo archived (version-candidates §5) |

`deny.toml` (M2): `sources.allow-git = ["https://github.com/anomalyco/rune"]`; advisories deny; danh sách license cho phép (MIT, Apache-2.0, BSD-2/3, ISC, 0BSD, Unicode, Zlib…) chốt ở M2 sau khi chạy `cargo deny` thật — hiện **UNKNOWN** vì chưa cài `cargo-deny` (version-candidates §1).

## 4. Naming

| Đối tượng | Quy ước | Nguồn |
|---|---|---|
| Package / import | `emza-<name>` / `emza_<name>` | repository-layout |
| Binary | `emza-desktop`, `emza-server`, `emza-node`, `emza`, `emza-supervisor` | ADR-0015 #10 |
| Module | theo feature: `goal/{mod,entity,id,acceptance,error}.rs`; không `common/utils/helpers` | repository-layout |
| Identifier | `snake_case` / `PascalCase` / `SCREAMING_SNAKE_CASE`; bool `is_/has_/can_`; đơn vị trong tên (`timeout_ms`) hoặc `Duration` | rust-conventions |
| ID | newtype (`GoalId(Uuid)`), không truyền `Uuid`/`String` trần qua API | rust-conventions |
| Event type | `<aggregate>.<past_tense_verb>.v<major>` ví dụ `task.accepted.v1` | protocol-events, ADR-0015 #5 |
| Proto | package `emza.v1`, một service một file | ADR-0015 #11 |
| Plugin ID | `<publisher>/<name>` lowercase kebab; first-party `emza/…` | ADR-0015 #2 |
| Settings key | `<publisher>.<name>.<key>` cho plugin; core dùng `emza.<area>.<key>` | plugin-conventions, ADR-0015 #2 |
| Env var | prefix `EMZA_` | ADR-0015 #14 |
| Migration | `<UTC timestamp>_<snake_case>.sql`, bất biến sau release | persistence |
| Branch / commit | `feat/M2-T001-<slug>`; Conventional Commits | git-delivery |
| ADR file | `docs/adr/ADR-NNNN-<slug>.md` | ADR-0015 #1 |
| POC | `poc/Pxx-<slug>/` | ADR-0015 #3 |

## 5. Data conventions (đề xuất; chỗ ghi "P14" sẽ chốt bằng POC)
- **ID:** UUIDv7 (candidate). Biểu diễn trên SQLite (`BLOB(16)` hay `TEXT`): P14.
- **Thời gian:** UTC; biểu diễn trên SQLite (`INTEGER` epoch ms hay `TEXT` RFC 3339): P14. Thời gian trôi qua dùng monotonic clock; clock inject được trong test.
- **Tiền/quota:** số nguyên (ví dụ micro-USD, token count), checked arithmetic; không dùng float. Luôn kèm nguồn `measured | estimated | unknown`.
- **Bảng:** tên `snake_case` số nhiều; khóa chính `id`; khóa ngoại `<entity>_id`; `created_at`/`updated_at`; aggregate có `version` (CAS) và, khi có lease, `lease_epoch` (ADR-0007). Mỗi bảng dữ liệu người dùng có `vault_id` (và `project_id` khi áp dụng) để scope query và FTS.
- **JSON column:** chỉ cho payload có version, không cho invariant quan hệ.
- **Blob:** ngoài DB, content-addressed (thuật toán hash: SHA-256 candidate, chốt P14), ghi atomic + verify; DB giữ ref; GC theo reachability + lease (ADR-0012).
- **Secret:** không bao giờ trong DB; chỉ reference tới OS store (ADR-0010).
- **Outbox:** state + outbox cùng transaction; publish sau commit; consumer dedup theo `event_id`.

## 6. Protocol conventions
- Một contract `emza.v1`, hai binding: UDS local, mTLS remote (ADR-0004). Handshake: version range + capability.
- Mỗi request: request ID, correlation ID, deadline, idempotency key cho mutation, `expected_version` khi cập nhật aggregate. Principal lấy từ kết nối đã xác thực, không tin `actor` do caller gửi.
- Lỗi: mã máy ổn định (`NOT_FOUND`, `CONFLICT`, `FORBIDDEN`, `INVALID_INPUT`, `UNAVAILABLE`, `DEADLINE_EXCEEDED`, `CANCELLED`…) + message an toàn + cờ `retryable`; không stack trace.
- Stream: cursor, phát hiện gap → snapshot; backpressure, cancel, giới hạn kích thước/tần suất.
- Event envelope theo `protocol-events.md`; `event_type` mang major, `schema_version` là revision (ADR-0015 #5). Event domain bền tách khỏi telemetry UI tạm thời.
- Thay đổi proto mặc định additive; không tái dùng tag; field bỏ đi phải `reserved`.
- Plugin protocol (SDK) là contract riêng, có version riêng, framed message qua stdio/UDS (ADR-0008); không dùng chung `emza.v1`.

## 7. Xung đột → ADR
| Xung đột | ADR |
|---|---|
| Tên file ADR, plugin ID, POC location, client crate, event versioning, Rune git dep, mock provider, telemetry, capability cross-deps, tên binary, proto namespace, phạm vi encrypted sync/marketplace, SDK location, env prefix | ADR-0015 (#1–#14) |
| Chiều phụ thuộc P02/P03 ↔ P08 giữa TL và QA | Giải quyết trong `dependency-graph.md` §2.2 (theo chiều QA) |
| Threat model gợi ý node headless dùng API key ↔ chính sách strict subscription | ADR-0013 (Consequences). Đây là nguồn chuẩn cho thứ tự fallback headless: LaunchAgent → tắt provider OAuth → API key chỉ khi user cấp ngân sách |
| Tài nguyên chỉ user cấp (2 Mac Mini, account provider) chặn M1–M4 qua cạnh USER cứng (review T07, F01) | `dependency-graph.md` §2.1 và §2.4 (rework 2026-12-01). Tách node `Pnn.real` (account thật) và `Pnn.remote` (2 Mac Mini). Cạnh USER chỉ mềm (`~`, `BLOCKED-USER` + mitigation) ở M1/M2; cứng từ **M3** (`P02.real`–`P05.real`) và **M5** (`P11.remote`, `P12.remote`). ADR-0006/0007 local đóng ở M4 bằng evidence 1 máy; `.remote` của ADR-0003/0004/0005/0006/0007/0010 chặn M5. Script kiểm policy bằng khối `deps usergate` |
| Baseline v1.1 | ADR-0014 |

## 8. Upstream đã kiểm (2026-12-01)
| Thành phần | Link | Kết luận chính | Còn UNKNOWN |
|---|---|---|---|
| Rune UI | https://github.com/anomalyco/rune (head `71add23e500d76f4fc62802b5b8203ed111c6c03`), `README.md`, `crates/rune/README.md`, `PLAN.md`, `rust-toolchain.toml` | Pre-release, không release/tag, pin rev `dev`, `[patch.crates-io]` bắt buộc, toolchain 1.99.1, edition 2024, không nhận PR; IME qua winit "incomplete" (PLAN) | IME vi/ja thực tế, docking, terminal widget, `rune-mermaid` (README 404) |
| Claude Code | https://code.claude.com/docs/en/headless.md, `cli-reference.md`, `env-vars.md`, `sandboxing.md`, `permissions.md` (cùng thư mục); local `2.1.322`; npm latest `2.1.333` | `-p` + stream-json, resume/fork, `system/init`, `api_retry`; `ANTHROPIC_API_KEY` được ưu tiên ở `-p`; hooks/`.mcp.json` chạy không hỏi khi không `--bare` | model discovery, đọc quota, compact headless |
| Codex | https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md, https://developers.openai.com/codex/app-server; local `0.167.0`, `generate-json-schema` (106 method); npm `0.172.0` | app-server `[experimental]`, JSON-RPC stdio; có `model/list`, `thread/*`, `turn/*`. Quota tách 3 nhóm (ADR-0013): đọc (`account/rateLimits/read`, `account/usage/read`) được phép; tiêu earned reset (`account/rateLimitResetCredit/consume`) và gửi email cho workspace owner (`account/sendAddCreditsNudgeEmail`) deny mặc định vì có side effect | hành vi thật với account; billing của 2 method side effect; quota/zero spend thực tế; khác biệt 0.167 → 0.172 |
| Thư viện (SQLx, tonic, rustls, PTY…) | `version-candidates.md` (DevOps, M0-T04) | Candidate, chưa pin. License + `rust-version` tự khai báo đã đối chiếu registry đúng version ở phụ lục `version-candidates.md` (portable-pty không khai báo `rust-version`) | UDS/mTLS qua tonic, FTS5 qua SQLx; license crate transitive/vendored và advisory (chưa chạy `cargo deny`, M2) |

Chi tiết và lệnh kiểm nằm trong phần Evidence của ADR-0001/0002/0003.

## 9. Non-goals của tài liệu này
Không tạo file Cargo, không chọn version cụ thể, không chạy POC, không sửa `requirements.md`/`mvp-scope.md` (đề xuất chú thích cho PO ở T07, ADR-0015 #12), không cập nhật `STATUS.md` (PO tổng hợp ở T07).
