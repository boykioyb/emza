# Evidence: M3 provider base (M3-T02, M3-T03, M3-T09)

Nhánh `m3/provider-base`, cắt từ `fa8523f` (đầu `m2/integration`). Mỗi task một commit. Không chạy CLI thật, không credential thật, không mạng. Fixture chỉ có giá trị giả (`fixture`, `sk-FAKE...`).

## Lệnh sàn

Tất cả với `--locked --offline` khi là lệnh cargo.

| Lệnh | Exit | Kết quả |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | sạch |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | không cảnh báo |
| `cargo test -p emza-sdk -p emza-plugin-host -p emza-application -p emza-telemetry -p emza-transport -p emza-server -p emza-providers-mock` | 0 | 220 passed, 0 failed |
| `cargo test -p emza-runtime` | 0 | 14 passed (đổi một nhánh `match`) |
| `cargo run --quiet -p xtask -- check-architecture` | 0 | `OK check-architecture: 19 crates, 32 internal edges, 34 external edges` |
| `cargo deny check` | 0 | advisories, bans, licenses, sources ok |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)`, `CLEANUP: leftover=0` |
| `scripts/secret-scan.sh` | 0 | `SECRET-SCAN: PASS (0 findings)` (chạy trước từng commit) |

Test đo thời gian của plugin-host (`the_largest_file_is_read_without_waiting_a_poll_for_every_chunk`) xanh ở lần chạy đầy đủ.

## M3-T02: SDK additive (ADR-0030)

- `SDK_PROTOCOL_VERSION` giữ 1. Mọi trường mới `#[serde(default)]` và `skip_serializing_if` khi rỗng, nên dòng `start` không có `model`/`resume` mã hóa y như cũ (test `a_start_without_attachments_is_the_line_a_provider_before_them_reads` vẫn xanh nguyên văn).
- Dòng `failed` cũ (không có `kind`) vẫn decode (`kind: None`); `{"type":"future"}` vẫn là `Unknown`; `usage` thiếu số vẫn `None`.
- Câu trả lời account/models thiếu trường decode ra `support: Unknown`, danh sách rỗng, không phải `supported`.
- `ProviderErrorKind::evidence()`: `auth_required`, `session_not_found`, `cli_exited` = `Observed`; `rate_limited`, `billing`, `network`, `unknown` = `DocsOnly`. `cli_unsupported_version` cũng `DocsOnly` vì do Emza tính từ so version, không quan sát từ CLI (ADR-0030 ghi "do Emza tính").
- Mock: `ReadAccount` và `ListModels` trả `support: unsupported`, không bịa; `Start` có `model` hoặc `resume` bị từ chối bằng `E_OPTIONS_UNSUPPORTED` (không chạy run bỏ qua điều được yêu cầu). Capability `resume` của mock giữ `unknown` như cũ.
- Host: `Failed{kind}` đi ra là mã và câu cố định của kind, không có chữ của provider.

## M3-T03: env theo account (ADR-0031)

- `ALLOWED_ENV` không đổi (test bảo đảm không chứa tên bị cấm).
- Danh sách tiêm `INJECTABLE_ENV = [CLAUDE_CONFIG_DIR, CODEX_HOME]`. `HOME` và `TMPDIR` để ngoài: ADR-0031 mục 3 chỉ cho khi thử nghiệm cho thấy CLI cần (Unknown, chọn ở M3-T12/T13); `TMPDIR` còn có sẵn trong allowlist tĩnh với giá trị của daemon.
- Kiểm tại spawn, trước khi chạy chương trình: đường dẫn nằm dưới `data_root`, từng thành phần là thư mục thật (không symlink, không `..`), mode đúng 0700, owner trùng owner của `data_root`. Test chứng minh chương trình không được chạy khi bị từ chối (marker file không xuất hiện).
- Tên có hậu tố `_KEY`, `_TOKEN`, `_SECRET`, `_PASSWORD`, `_PROXY` bị từ chối ở `spec.env` thường, ai đặt cũng vậy.
- Test dùng provider là script shell in `env` ra stderr: env thực của con khác nhau giữa hai account và không có `API_KEY`/`TOKEN`/`PROXY`/`HOME=`.
- stderr: chỉ đọc qua `SpawnSpec::stderr_redactor`, giữ 4096 byte cuối; không có redactor thì vứt như cũ.
- Ngoại lệ được ghi ở `docs/engineering/plugin-conventions.md`.

## M3-T09: redact và vệ sinh log

- Một chỗ redact: `emza_telemetry::redact_text` (secret theo mẫu, `NAME=value`, đường dẫn tuyệt đối/home, ký tự điều khiển, trần 2048 ký tự), cộng `short_path` và `short_id`. `format_line` (mọi log của daemon và supervisor) dùng nó.
- `plugin-host` không phụ thuộc `telemetry` (F12, "chỉ apps dùng"): hàm redact được tiêm qua `SpawnSpec::stderr_redactor`; `ProviderConfig::new` đặt nó.
- Thông báo lỗi tới client: `wire_error` của daemon cho `message` qua `redact_text`.

## Chưa làm, ghi rõ

- Chưa có nơi nào đọc `PluginHost::stderr_tail` rồi log: pool session (M3-T07) và account service (M3-T10) sẽ dùng. Hiện stderr được chụp và redact nhưng chưa ai in.
- Runtime chưa giữ `SessionBound` (bỏ qua có chủ đích tới M3-T07), và gấp mọi loại lỗi có kiểu ngoài `auth_required`/`provider_quota`/`timeout` về `provider_failed` như trước; mã wire cho các kind khác là M3-T11.
- `error_map.rs` chưa đổi: kind khác `auth_required` chưa có hàng riêng (rơi vào `internal` nếu đi thẳng qua bảng); thêm cùng M3-T11 khi có mã wire.
- Test acceptance/mutation/bảo mật M3-T40, T42, T43 dồn về pha test (ADR-0028).
