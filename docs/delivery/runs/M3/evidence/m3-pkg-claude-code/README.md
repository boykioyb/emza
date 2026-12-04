# Evidence: M3-T12, gói `packages/providers/claude-code`

Nhánh `m3/pkg-claude-code`, cắt từ `3324f18` (đầu `m2/integration`). Không chạy CLI `claude` ở chế độ gửi prompt, không đọc `~/.claude`, Keychain hay biến credential, không mạng. Mọi test chạy trên fixture và một binary giả (script `sh` do test dựng).

## Bước 1: lệnh `claude` đã chạy (không prompt, không account)

Chỉ bốn lệnh: `claude --version`, `claude --help`, `claude auth --help`, `claude auth status --help`. Output lưu ở `packages/providers/claude-code/fixtures/help/` (`version.txt`, `help.txt`, `auth-help.txt`, `auth-status-help.txt`). Không có thông tin cá nhân trong output (đã grep email, tên, đường dẫn máy: không có), nên không thay giá trị nào.

- Version: `2.1.322 (Claude Code)`, trùng bản pin POC.
- **Lệnh login thật (O, từ `auth-help.txt`):** `claude auth login [options]` ("Sign in to your Anthropic account"). Cũng có `claude auth logout` và `claude auth status [options]` (`--json` mặc định, `--text`). Lệnh login chưa được chạy; `claude auth login --help` không nằm trong bốn lệnh được phép nên các tùy chọn của nó là U. Văn bản onboarding (M3-T24) nên là: chạy `claude auth login` ở Terminal với `CLAUDE_CONFIG_DIR=<thư mục profile của account>`.
- `claude setup-token` có trong help cấp trên ("requires Claude subscription"); không dùng.

## Tập cờ đã dùng (đều có trong `help.txt`, test `tests/flags.rs` kiểm)

`-p`, `--output-format stream-json`, `--verbose`, `--include-partial-messages`, `--setting-sources user`, `--settings '{"disableAllHooks":true}'`, `--strict-mcp-config`, `--model <id>` (chỉ khi host đưa), `--resume <session>` (chỉ khi host đưa). Prompt là đối số cuối sau `--`.

Cấm và test bảo đảm không phát: `--bare`, `--dangerously-skip-permissions`, `--mcp-config`.

## Observed và docs-only

| Hạng mục | Loại | Căn cứ |
|---|---|---|
| Hình dạng `system/init`, `system/status`, assistant giả `<synthetic>`, `result` khi chưa đăng nhập; `Not logged in` + `is_error` + `terminal_reason:"api_error"`; trường `error:"authentication_failed"` của assistant | O (fixture `real-unauth.jsonl`, chép từ POC P02) | P02 |
| `--resume` id lạ: `result` `error_during_execution`, `errors[]` chứa `No conversation found with session ID`, stderr cùng câu | O (`real-resume-notfound.*`) | P02 |
| Các cờ ở bảng trên và lệnh `claude auth login/logout/status` | O ở mức help (có trong `--help` thật của 2.1.322) | `fixtures/help/` |
| `stream_event` `content_block_delta` với `delta.text`; khối `tool_use` trong assistant, `tool_result` trong `user`; `total_cost_usd` và `usage` của lượt thành công | D: theo định dạng message công khai, **chưa từng thấy từ lần chạy thật**; fixture `doc-text-turn.jsonl` tự viết | plan 4.1, R1 |
| `disableAllHooks` trong `--settings`; `--setting-sources user` thật sự chặn hook và `.mcp.json` của repo | D, hiệu quả chưa kiểm (R5, M3-T49) | ADR-0002, help |
| `--` ngăn prompt bắt đầu bằng `-` bị đọc là cờ | D (quy ước thường của commander, không có trong `--help`) | chưa kiểm với CLI thật |
| `api_error_status` 429 là `rate_limited`, 402 là `billing` | D (ngữ nghĩa HTTP; trường quan sát là `null`) | `DocsOnly` theo ADR-0030 |
| stderr chứa `unknown option` nghĩa là `cli_unsupported_version` | D (câu lỗi của commander, chưa thấy) | `DocsOnly` |
| SIGINT dừng được lượt | chỉ trên binary giả; trên CLI thật chưa đo | plan 4.1 |
| Resume thành công giữ context; compact; quota; model discovery | U (BLOCKED-USER) | plan 4.1 |

## Quyết định tự chọn (và lý do)

1. **Tên crate `emza-providers-claude-code`** (cùng dạng `emza-providers-mock`); `dependency-graph.md` đã có đúng nút `providers-claude-code: sdk` (cột "crate" ghi `emza-provider-claude-code`, lệch cả với mock ở cùng bảng), nên không sửa file đó; `check-architecture` xanh.
2. **Binary và model đến bằng đối số dòng lệnh** `--claude-bin`, `--models`, rồi mới tới `EMZA_CLAUDE_BIN`, `EMZA_CLAUDE_MODELS`: allowlist env của host không chứa hai biến này (`ALLOWED_ENV`), nên host phải đưa qua `SpawnSpec::args` (M3-T14). Đường dẫn phải tuyệt đối và là file; không tìm trong `PATH`.
3. **Từ chối chạy nếu thiếu `CLAUDE_CONFIG_DIR` tuyệt đối** (`E_NO_ACCOUNT_PROFILE`): thiếu biến này CLI sẽ dùng profile mặc định, tức login thật của chủ máy. Chủ động chặn thay vì trông vào host.
4. **Tự kiểm env trước spawn** (R6): tên dạng `ANTHROPIC_*`, `CLAUDE_CODE_OAUTH*`, `*_KEY/_TOKEN/_SECRET/_PASSWORD/_PROXY` trong env của chính provider thì từ chối (`E_FORBIDDEN_ENV`), không âm thầm lọc. Env của CLI chỉ gồm `PATH LANG LC_ALL LC_CTYPE TZ TMPDIR CLAUDE_CONFIG_DIR`; không `HOME` (ADR-0031 mục 3: chỉ thêm khi thử nghiệm cho thấy cần; chưa đo).
5. **Hello:** interrupt `Supported` (SIGINT rồi SIGKILL sau 5 s nên run luôn kết thúc; chỉ thấy trên binary giả), usage `Supported` (nguồn `Estimate`), steer/queue/attachments `Unsupported`, **resume `Unknown`** (đường thành công chưa thấy, nên host chưa được truyền `resume` theo cổng của M3-T16).
6. **Usage:** `Estimate` khi dòng `result` có số `total_cost_usd`; `Provider` nếu chỉ có số token; `Unknown` nếu không có gì; token thiếu là `None`. Không phát usage cho lượt lỗi.
7. **Lỗi dòng:** dòng không phải JSON hay không phải object chỉ được đếm (`bad_lines`) và run đi tiếp; dòng > 4 MiB là lỗi có kiểu (`line_too_long`, kind `unknown`), bỏ dòng, dừng CLI, run `Failed`. Đọc dòng có chặn bộ nhớ (không nạp cả dòng lớn).
8. **Nội dung của CLI không bao giờ ra ngoài:** `Failed.message` là câu cố định của kind; text assistant giả (`Not logged in ...`) không thành `Delta`; log stderr của provider chỉ có số đếm.
9. **Tách text assistant và delta:** có partial thì không phát lại text của message `assistant` (tránh nhân đôi).
10. **Interrupt không dùng `nix`** (không nằm trong danh sách cho phép của gói): `kill -INT <pid>` qua `PATH`, chỉ khi `try_wait` báo con chưa bị thu (tránh pid tái dùng). Con CLI ở lại cùng nhóm tiến trình của provider để `killpg` của host (T05-F01) vẫn với tới.
11. **Prompt qua argv**, trần 120 000 byte (`E_BAD_PROMPT` nếu quá), vì stdin ở chế độ `-p` chưa quan sát. Đổi sang stdin là việc của lần chạy thật.
12. **`ReadAccount` trả `unsupported`/`login: unknown`.** Kiểm trạng thái đăng nhập thật là việc của **M3-T10** qua `claude auth status` (chưa chạy ở đây).
13. **`ListModels`:** chỉ danh sách người dùng cấu hình (`source: user_configured`, mỗi mục `entitlement: "unknown"`, tối đa 64, id được kiểm ký tự); chưa cấu hình thì rỗng và `support: unknown`. Không có danh sách model viết cứng.
14. **Manifest `emza.toml`** (schema v1): `provider_name = "claude-code"` khớp `hello.provider`, `capabilities = ["provider.run"]`, `channels` cả ba kênh (quyết định thật là M3-T14/Q4). Không có `[[files]]`: hash tính lúc seed, nên file này **chưa qua parser của host cho tới M3-T14**, có chủ ý (không đặt hash giả).

## Lệnh sàn

Mọi lệnh cargo với `--locked --offline`. `Cargo.lock` cập nhật bằng `cargo update --offline --workspace` (thêm đúng một gói `emza-providers-claude-code`, không gói ngoài mới).

| Lệnh | Exit | Kết quả |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | sạch |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | không cảnh báo |
| `cargo test -p emza-providers-claude-code --locked --offline` | 0 | 46 unit + 6 `flags` + 14 `process` = 66 passed, 0 failed (test SIGKILL fallback chờ ~5 s) |
| `cargo run --quiet --locked --offline -p xtask -- check-architecture` | 0 | `OK check-architecture: 20 crates, 33 internal edges, 35 external edges` |
| `cargo deny check` | 0 | advisories, bans, licenses, sources ok |
| `scripts/secret-scan.sh` | 0 | chạy trước commit (kết quả ở commit) |

## Chỗ SDK còn thiếu (không sửa, ghi cho người tích hợp)

- `ProviderEvent::Usage` chỉ có `input/output/source`, **không có chỗ cho `total_cost_usd`**: số tiền ước tính hiện bị bỏ; M3-T17 cần thêm trường (additive) nếu muốn hiển thị chi phí.
- `Capabilities` không có `compact`, `quota`, `model_discovery`: không khai báo được "Unknown" cho chúng ở `hello`; hiện chỉ thể hiện qua `ModelList.support` và việc không phát sinh.
- `HostCommand::Start` không có `cwd`: gói dùng cwd của chính tiến trình provider; host phải đặt thư mục làm việc do Emza chọn khi spawn.
- Host cần truyền `--claude-bin` (và `--models`) qua `SpawnSpec::args` (M3-T14), vì env của provider bị allowlist.
- `idle_timeout` của host ("giữa các cập nhật hợp lệ của run") có thể ngắn hơn một lượt Claude không phát gì (tool chạy lâu, không có partial); chưa đo.

## Chưa làm

- Test contract đầy đủ (M3-T40), egress/env (M3-T43), chạy thật (M3-T49): dồn về pha test (ADR-0028).
- Kiểm trạng thái đăng nhập (M3-T10), seed registry và hash manifest (M3-T14).
- Cảnh báo version CLI so với danh sách pin: theo Q5 mặc định chỉ cảnh báo; chưa làm (version đọc từ `system/init` đã nằm trong `Summary`, chưa ai dùng).
