# ADR-0002: Provider protocol, auth, model discovery, quota và compact (Claude Code, Codex)

- **Status:** proposed · needs-POC (P02, P03, P04, P05)
- **Owner:** TL · POC executor đề xuất: Dev-1 (Backend tích hợp) · Liên quan: ADR-0003 (sandbox), ADR-0013 (account terms/chi phí)
- **Nguồn:** decisions.md (open ADR #2), R06, R08, `docs/architecture/providers-context.md`
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** đóng trước M3 (real provider end-to-end); quota phần M4

## Context
Provider là plugin (`packages/providers/{claude-code,codex}`) theo contract: auth, profile isolation, model discovery, start/resume/stream/interrupt/compact/fork, tool approval, usage/quota, health, normalized events; thao tác không hỗ trợ phải hiển thị rõ. Không parse TUI, không hardcode model, không fallback đắt âm thầm.

Sự thật upstream (đọc tài liệu + `--help` + schema sinh local, **chưa chạy với account thật**):

**Claude Code** — local `claude --version` = `2.1.322`; docs code.claude.com kiểm 2026-12-01. Upstream mới nhất lúc kiểm: npm latest `2.1.333`, dist-tag `stable` `2.1.330` (theo `version-candidates.md` §6) → P02 phải pin một bản và ghi fixture theo bản đó.
| Capability | Trạng thái | Ghi chú |
|---|---|---|
| Headless stream | Có | `-p --output-format stream-json`, `--input-format stream-json`, `--include-partial-messages` |
| Session metadata | Có | event `system/init` (model, tools, MCP servers, plugins) |
| Resume / fork | Có | `--resume <session-id>`, `--continue`, `--fork-session` |
| Interrupt | Có, có điều kiện | SIGINT kết thúc turn; SIGTERM → exit 143, turn dang dở không có result; `CLAUDE_CODE_RESUME_INTERRUPTED_TURN=1` |
| Retry/lỗi | Có | event `system/api_retry` với `error` gồm `rate_limit`, `billing_error`, `authentication_failed`, … |
| Cost | Ước tính | `total_cost_usd` là client-side estimate, có thể khác hóa đơn |
| Model discovery | **UNKNOWN** | Không thấy API máy đọc; chỉ có `--model` |
| Quota còn lại | **UNKNOWN** | Không thấy endpoint headless đọc quota |
| Compact headless | **UNKNOWN** | Dev-7 headless không mô tả |
| Multi-account | Có (chưa kiểm cô lập) | `CLAUDE_CONFIG_DIR` (settings, session history, plugins); credential lưu ở đâu theo từng config dir → P04 |
| Auth headless | Có | `CLAUDE_CODE_OAUTH_TOKEN` (từ `claude setup-token`) ưu tiên hơn keychain |

Rủi ro phát hiện từ docs:
1. Ở `-p`, `ANTHROPIC_API_KEY` **luôn được dùng nếu có trong env**, thay subscription → nguy cơ chi tiền API ngoài ý muốn. Adapter phải spawn với env allowlist.
2. `--bare` bỏ hooks/plugins/MCP/CLAUDE.md nhưng **không đọc OAuth/keychain** → chỉ dùng API key (tính tiền theo usage), mâu thuẫn chính sách subscription-only.
3. Không `--bare`, `-p` **chạy hooks trong `.claude/settings.json` của project và kết nối server trong `.mcp.json` mà không hỏi**, kể cả folder chưa trust → repo độc hại có thể chạy lệnh trên node. Ứng viên giảm thiểu: `--setting-sources`, `--strict-mcp-config`, `--settings`; phải kiểm trong P02/P08.

**Codex** — local `codex-cli 0.167.0`. Upstream mới nhất lúc kiểm: npm `0.172.0` (theo `version-candidates.md` §6). Danh sách method bên dưới sinh từ 0.167.0; có thể khác ở 0.172.0 → P03 sinh lại schema với bản đã pin.
| Capability | Trạng thái | Ghi chú |
|---|---|---|
| App-server | Có, **experimental** | `codex app-server` ghi "[experimental]" trong `--help`; một số tính năng cần `initialize.capabilities.experimentalApi` |
| Transport | Có | stdio JSON-RPC; docs có "WebSocket mode" |
| Contract máy đọc | Có | `codex app-server generate-json-schema --out <dir>` sinh schema (thư mục `v1`, `v2`), 106 client method |
| Initialize / model list | Có | `initialize`, `model/list`, `modelProvider/capabilities/read` |
| Thread/turn | Có | `thread/start`, `thread/resume`, `thread/fork`, `thread/compact/start`, `turn/start`, `turn/interrupt`, `turn/steer` |
| Account (auth) | Có | `account/read`, `account/login/start` |
| (1) Đọc quota, không side effect | Có | `account/rateLimits/read` (rate limit + danh sách `rateLimitResetCredits`), `account/usage/read` → **cho phép** |
| (2) Tiêu một earned reset | Có, **side effect** | `account/rateLimitResetCredit/consume`: params `idempotencyKey` (bắt buộc), `creditId` (tùy chọn); outcome `reset` / `nothingToReset` / `noCredit` / `alreadyRedeemed`. Tiêu một lượt reset rate limit đã được cấp (có `expiresAt`), không hoàn lại. Upstream không nói có tính tiền → billing **UNKNOWN**. **Deny mặc định** |
| (3) Gửi email cho workspace owner | Có, **side effect** | `account/sendAddCreditsNudgeEmail`: params `creditType` = `credits` / `usage_limit`; status `sent` / `cooldown_active`. Nhờ ChatGPT gửi email cho workspace owner khi hết credit hoặc chạm usage limit, tức liên lạc ra ngoài thay mặt user. Upstream không nói có tính tiền → billing **UNKNOWN**. **Deny mặc định** |
| Multi-account | Có (chưa kiểm cô lập) | `CODEX_HOME` (config.toml, profiles, log, sqlite_home) → P04 |

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Claude: process `claude -p` stream-json hai chiều sống theo session; Codex: `codex app-server` stdio JSON-RPC | Dùng interface máy đọc chính thức; streaming; resume native | Codex app-server experimental; Claude thiếu model/quota API |
| B | Gọi Anthropic/OpenAI HTTP API trực tiếp (provider API) | Ổn định, có usage chuẩn | Không dùng subscription CLI; mất tool/agent loop của CLI; trái hướng R06 |
| C | Agent SDK (TypeScript/Python) làm bridge | API cao hơn | Thêm runtime Node/Python vào core — trái R01 (chỉ được là external CLI) |
| D | Điều khiển TUI qua PTY | Không phụ thuộc API | Cấm (không parse TUI), dễ vỡ |

## Trade-offs
A giữ đúng R06 và "external CLI được phép", đổi lại phải pin version CLI theo node và có contract test theo version. B có thể là provider plugin riêng sau này (API provider) nhưng không thay A.

## Decision dự kiến
1. Chọn **A**. Mỗi provider plugin khai báo capability map ba trạng thái `supported | unsupported | unknown` cho từng thao tác; core xử lý `unknown` như `unsupported` với thao tác ảnh hưởng chi phí/an toàn.
2. Pin version CLI theo node; mỗi version có fixture: Codex = schema sinh bởi `generate-json-schema` + transcript mẫu; Claude = event stream mẫu (đã redact). CLI đổi version → contract test chạy lại trước khi bật.
3. Spawn với **env sạch + allowlist**: chỉ `CLAUDE_CONFIG_DIR`/`CODEX_HOME` theo account và biến cần thiết; loại `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` trừ khi account khai báo là API-key account và policy cho phép trả tiền.
4. Claude: chặn nội dung repo tự chạy (hooks, `.mcp.json`) bằng setting-sources/strict MCP/settings tường minh; nếu P02 cho thấy không chặn được mà vẫn dùng subscription → chỉ chạy Claude trong sandbox ADR-0003, ghi blocker.
5. Model: Codex dùng `model/list`; Claude dùng danh sách người dùng cấu hình với nhãn `entitlement unknown` cho tới khi có API được hỗ trợ.
6. Usage/quota: Codex = measured (sau khi `P05.real` xác nhận ngữ nghĩa); Claude = estimated + quota unknown. Policy strict fail closed (ADR-0013 là nguồn chuẩn): nhóm (1) cho phép; nhóm (2) và (3) deny mặc định vì có side effect, không phải vì đã biết chúng tính tiền. Quota và zero spend thực tế giữ UNKNOWN cho tới khi có evidence thật.
7. Compact: Codex `thread/compact/start`; Claude unknown → dùng portable summary/checkpoint (ADR-0006).

## Consequences
Provider adapter là process-plugin (ADR-0008), chạy trong sandbox (ADR-0003). UI hiển thị rõ measured/estimated/unknown. Không cam kết resume/compact/quota cho tới khi P02–P05 có evidence.

## POC để đóng
- **P02** Claude: stream-json hai chiều, init/result event, resume/fork, SIGINT interrupt, compact (unknown), chặn hooks/MCP của repo.
- **P03** Codex: initialize, `model/list`, thread/turn stream, resume, interrupt, compact; lưu schema version làm fixture. Sinh lại schema với bản pin và xác nhận lại contract 3 nhóm account/quota ở trên (tên method, params, outcome).
- **P04** Hai account/provider: cô lập `CLAUDE_CONFIG_DIR`/`CODEX_HOME`, keychain, headless login.
- **P05** Quota/billing: chứng minh env allowlist chặn API-key billing; adapter từ chối nhóm (2) và (3), có test cho từng method (chạy trên mock ở M1). `P05.real` (trước M3): đối chiếu reported vs estimated trên account thật. Quota/zero spend chỉ được ghi measured khi có evidence.

## Evidence (kiểm 2026-12-01)
- https://code.claude.com/docs/en/headless.md — bare mode, SIGTERM/SIGINT, stream-json, `system/api_retry`, `system/init`, `total_cost_usd`.
- https://code.claude.com/docs/en/cli-reference.md, https://code.claude.com/docs/en/env-vars.md — `ANTHROPIC_API_KEY`, `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CONFIG_DIR`.
- https://code.claude.com/docs/en/permissions.md — mục "What runs before you trust a folder".
- Local: `claude --version` → `2.1.322 (Claude Code)`; `claude --help`.
- https://developers.openai.com/codex/app-server (kiểm 2026-12-01): danh sách method account, mục "Notify a workspace owner about a limit" (`account/sendAddCreditsNudgeEmail`) và mục consume reset credit (`account/rateLimitResetCredit/consume`); không có câu nào nói hai method này tính tiền.
- Local schema 0.167.0: `v2/ConsumeAccountRateLimitResetCreditParams.json`, `…Response.json`, `v2/SendAddCreditsNudgeEmailParams.json`, `…Response.json` (sinh bằng lệnh ở dòng dưới).
- Local: `codex --version` → `codex-cli 0.167.0`; `codex app-server --help`; `codex app-server generate-json-schema --out /tmp/emza-upstream/codex-schema` (exit 0, 39 file; method lấy từ `ClientRequest.json`).
- https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md, https://developers.openai.com/codex/app-server, https://developers.openai.com/codex/config-reference.
