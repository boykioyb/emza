# Evidence: gói provider Codex (M3-T13)

Nhánh `m3/pkg-codex`, cắt từ `3324f18`. Gói `packages/providers/codex` (crate `emza-providers-codex`). Không chạy `codex exec`, không chạy `app-server` thật, không login, không đọc `~/.codex`, không có credential thật, không mạng. Mọi test chạy trên fixture schema-valid (**PROVISIONAL-mock**) và một script shell giả làm `codex`.

## Lệnh `codex` đã chạy (chỉ lấy thông tin)

| Lệnh | Exit | Ghi chú |
|---|---|---|
| `codex --version` | 0 | `codex-cli 0.173.0` |
| `codex --help`, `codex login --help`, `codex app-server --help`, `codex app-server generate-json-schema --help` | 0 | lưu ở `fixtures/help/` |
| `codex app-server generate-json-schema --out <thư mục tạm>` | 0 | 332 file; lưu tập con ở `fixtures/schema/0.173.0/` (tên file đầy đủ ở dưới) |

**Bản CLI.** Máy này là **0.173.0**, không phải bản pin POC 0.167.0 (P03) và cũng không phải candidate 0.172.0. Binary: `~/.codex/packages/standalone/releases/0.173.0-aarch64-apple-darwin/bin/codex` (qua `~/.local/bin/codex`), SHA-256 `c1b28ffe0db1902e6b4e0c8c7df8c028cd0f4509e248ed13e0008bd3923df6f2` (chỉ băm file binary). Schema và tên method dưới đây là của **0.173.0**; schema của 0.167.0 không lấy lại được. Theo Q5, bản ngoài danh sách pin chỉ bị cảnh báo. **Owner chốt bản pin là 0.173.0 ngày 2026-12-04** ([kế hoạch M3 mục 10.2](../../plan.md)). Không có thông tin cá nhân trong help và schema (đã quét `/Users/`, tên người dùng).

**Lệnh login thật** (từ `codex login --help`, chưa chạy): `CODEX_HOME=<profile> codex login` (đăng nhập qua trình duyệt, mặc định), hoặc `codex login --device-auth`; các biến thể `--with-api-key` và `--with-access-token` đọc khóa từ stdin và **không dùng** (ADR-0031: subscription-only, không secret qua env). Kiểm trạng thái: `codex login status` (O ở P03: exit 1 "Not logged in") hoặc RPC `account/read`. Gỡ: `codex logout`. Chưa rõ: hành vi của `codex login` với `CODEX_HOME` riêng (U, ADR-0031).

## Tên method và params (từ schema 0.173.0)

| Method | Params (required) | Ghi chú adapter gửi |
|---|---|---|
| `initialize` | `clientInfo{name,version}`; `capabilities{experimentalApi}` | `experimentalApi:false` |
| `initialized` (notification) | không | chỉ notification được phép |
| `account/read` | `refreshToken` (tùy chọn) | luôn `false` |
| `account/rateLimits/read` | `GetAccountRateLimitsParams` hoặc null: `excludeResetCreditDetails`, `supportsLunaReserve` | `excludeResetCreditDetails:true` |
| `model/list` | `cursor`, `includeHidden`, `limit`, `modelProvider` (đều tùy chọn); trả `data`, `nextCursor` | chỉ `cursor`; tối đa 8 trang, 256 model |
| `modelProvider/capabilities/read` | `{}`; trả `imageGeneration`, `webSearch` (required) | luôn `{}` |
| `thread/start` | không trường bắt buộc: `model`, `approvalPolicy`, `sandbox`, `ephemeral`, ...; trả `thread.id` | `approvalPolicy:"never"`, `sandbox:"read-only"`, `ephemeral:false` |
| `thread/resume` | `threadId` (required) + cùng nhóm override | cùng policy như `thread/start` |
| `turn/start` | `threadId`, `input[]` (required); `input[0]={type:"text",text,text_elements:[]}` | thêm `model` nếu có |
| `turn/interrupt` | `threadId`, `turnId` (required) | |

Notification dùng: `turn/started`, `turn/completed` (`turn.status` ∈ completed, interrupted, failed, inProgress), `item/agentMessage/delta`, `thread/tokenUsage/updated` (`tokenUsage.total`), `error` (`willRetry`, `error.codexErrorInfo`). Notification khác: giữ và đếm, không dùng.

**Server request** (CLI hỏi ngược): schema có 10 loại (duyệt lệnh/sửa file/quyền, tool call, nhập liệu, MCP elicitation, refresh token ChatGPT, attestation, 2 loại legacy). Adapter **từ chối tất cả**: duyệt lệnh và sửa file trả `{"decision":"decline"}`, MCP trả `{"action":"decline"}` (cả ba là giá trị có trong schema phản hồi đã lưu), còn lại trả lỗi JSON-RPC `-32601`. Không bao giờ duyệt, không bao giờ đưa token.

## Quan sát (O), docs-only (D), chưa biết (U)

- **O (thật, 0.167.0, P03; đo lại trên bản pin 0.173.0 ngày 2026-12-04 và vẫn đúng, chi tiết ở [codex-pin-0.173.0](../codex-pin-0.173.0/README.md); `model/list` ở 0.173.0 có 11 entry, `account/read` thêm `userId` và `workspaceRouting` null; app-server 0.173.0 đồng bộ plugin từ GitHub với `config.toml` mà gói tạo lúc đầu; từ 2026-12-04 profile mới tắt bốn flag plugin, profile có sẵn chờ M3-T14 và Security):** khung JSON-RPC không có `jsonrpc`; `initialize` trả 4 trường; `account/read` khi chưa login ra `account:null, requiresOpenaiAuth:true`; `account/rateLimits/read` chưa login ra lỗi `-32600` + "codex account authentication required to read rate limits"; `model/list` trả danh sách offline; `modelProvider/capabilities/read` cần `params:{}`.
- **D (help hoặc schema 0.173.0):** mọi tên method và params ở bảng trên; enum `AskForApproval`, `SandboxMode`, `CodexErrorInfo`, `CliAuthCredentialsStoreMode`; `--strict-config` chỉ báo lỗi khi `config.toml` có khóa lạ, **không** tắt analytics (help: analytics tắt sẵn cho app-server trừ khi có `--analytics-default-enabled`, adapter không bao giờ truyền cờ đó). Mô tả "analytics tắt qua `--strict-config`" trong break-task là chưa chính xác. Khóa `cli_auth_credentials_store = "file"` và `[analytics] enabled = false` lấy từ probe P03 (config.toml chạy được với `--strict-config` ở 0.167.0).
- **U (PROVISIONAL-mock):** toàn bộ phản hồi và notification của `thread/*`, `turn/*` thật; tổng usage `total` có phải cộng dồn theo thread không (adapter giả định có và chỉ trừ cho thread mà process này tự tạo hoặc đã thấy); phát hiện auth ở method ngoài `account/rateLimits/read` (adapter khái quát hóa cặp `-32600` + cụm "authentication required", chưa ai xác nhận); thông báo lỗi "không tìm thấy session" khi resume (đoán theo chữ "not found", docs-only); `HOME` có cần hay không (đã đo: các RPC đọc khi chưa đăng nhập chạy đúng không có `HOME`; lượt suy luận thật vẫn U); egress khi đã đăng nhập; mọi ánh xạ `codexErrorInfo` sang `ProviderErrorKind` là cách đọc của Emza, docs-only.

## Kết quả kiểm thử

| Lệnh (`--locked --offline`) | Exit | Kết quả |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | sạch |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | sạch (chạy trước khi dọn ổ đĩa, mã không đổi sau đó); sau khi đĩa đầy chạy lại `-p emza-providers-codex`: exit 0 |
| `cargo test -p emza-providers-codex --locked --offline` | 0 | 57 passed: 17 đơn vị, 24 replay, 12 schema, 4 spawn |
| `cargo run --quiet --locked --offline -p xtask -- check-architecture` | 0 | `OK check-architecture: 20 crates, 33 internal edges, 35 external edges` |
| `cargo deny check` | 0 | advisories, bans, licenses, sources ok |
| `scripts/secret-scan.sh` | 0 | `SECRET-SCAN: PASS (0 findings)` (lần chạy hợp lệ, sau khi đĩa có chỗ) |
| `python3 -I fixtures/validate.py --schema-dir <schema sinh lại> --sent <các dòng adapter đã gửi>` | 0 | 97 hợp lệ, 0 sai, 3 bỏ qua có chủ đích (1 dòng không phải JSON, 1 method không có trong schema, 1 notification chưa có schema trong script) |
| manifest `emza.toml` qua `parse_manifest` của plugin-host (test tạm đã xóa) | ok | `emza/codex`, 0 cảnh báo |

Chưa chạy lại `cargo test --workspace` (đĩa máy đầy trong lúc làm, đã xóa `target/` của worktree này để lấy chỗ). Không file nào ngoài phạm vi bị sửa.

## Các test chính

- **Allowlist:** `tests/schema.rs` sinh từ `ClientRequest.json` đã lưu: mọi method ngoài 9 method được phép (khoảng 100) bị từ chối; hai method side-effect có test riêng; tên được phép đều có trong schema; danh sách notification client của schema chỉ có `initialized`. Điểm nghẽn duy nhất là `Outbox` (kiểu `Line` không có hàm tạo công khai).
- **Replay:** stream, interrupt, resume, thread không thấy, turn lỗi (không rò chữ của CLI), server request bị từ chối, auth lỗi, models phân trang, quota nhóm (1), usage thiếu số là `None`, hết thời gian, CLI thoát, lệnh gửi trong lúc handshake.
- **`turn/interrupt`:** run giữ `inProgress` sau phản hồi interrupt tới khi có `turn/completed` (test `the_run_stays_in_progress_...`).
- **Spawn:** script giả ghi argv và env: argv đúng `app-server --strict-config --listen stdio://`; env chỉ có biến trong danh sách và `CODEX_HOME`; `OPENAI_API_KEY`, `*_TOKEN`, `HTTPS_PROXY`, `HOME` không tới CLI; không có `CODEX_HOME` thì CLI không chạy (exit 78).

## Quyết định tự chọn

1. `approvalPolicy:"never"` + `sandbox:"read-only"` và từ chối mọi approval: an toàn trước, có thể nới ở bản sau theo quyết định sản phẩm.
2. Ghi `config.toml` (file auth store) vào profile bằng cách tạo mới, không ghi đè, thay vì truyền `-c`: đường này đã được P03 quan sát; `-c` chưa ai thử. Profile có `config.toml` thiếu khóa file auth store bị từ chối.
3. `emza.toml`: `channels = ["dev","test"]` (đóng cho tới khi Security duyệt Q4; M3-T14 quyết định), `files[].sha256` là 64 số 0 làm chỗ giữ chỗ nêu rõ trong file: không bao giờ khớp file thật nên gói fail-closed tới khi M3-T14 seed hash.
4. Tên crate `emza-providers-codex` (xtask yêu cầu `emza-<node>`, node là `providers-codex`); sửa cột tên crate ở dòng của gói trong `dependency-graph.md`.
5. Hello: interrupt, resume, usage = `unknown`; steer, queue, attachments = `unsupported` (adapter không làm). Resume `unknown` nghĩa là M3-T16 chưa bật resume cho Codex cho tới khi có bằng chứng thật.
6. Usage theo run = hiệu giữa tổng thread và mốc đã biết; không có mốc thì `None`.
7. stderr của CLI bỏ hẳn (`Stdio::null`), không đọc.

## Chưa làm

- Test acceptance, contract (M3-T40), M3-T43, M3-T49 (chạy thật).
- Cảnh báo/nhận biết version CLI (`cli_unsupported_version`): adapter chưa so version, vì SDK không có chỗ báo version CLI; để T14 hoặc T40.
- Hash thật trong `emza.toml` (T14).

## Chỗ SDK/host còn thiếu (báo, không tự sửa)

1. Không có `ProviderEvent` cho quota; Codex `account/rateLimits/read` được đọc và giữ trong `Adapter::quota()` nhưng chưa ra khỏi process (M3-T17 cần chỗ mang).
2. `Capabilities` không có chỗ cho `imageGeneration`, `webSearch` của `modelProvider/capabilities/read`; hiện giữ ở `Adapter::provider_flags()`.
3. Host không truyền `EMZA_CODEX_BIN` (không có trong `ALLOWED_ENV`/`INJECTABLE_ENV`); phải truyền `--codex-bin <đường dẫn tuyệt đối>` qua `SpawnSpec::args`. T14 cần chọn nguồn của đường dẫn đó (cấu hình, không đoán).
4. `ProviderErrorKind::evidence()` là toàn cục: `auth_required` ghi Observed nhưng với Codex chỉ cặp `-32600` của một method là O (0.167.0).
5. Không có chỗ báo version CLI trong Hello hoặc event.
6. Hello gửi trước khi spawn xong `codex`; egress của P03-F01 (`chatgpt.com`, `github.com`) bắt đầu ở `initialize`, ngay khi gói chạy.
