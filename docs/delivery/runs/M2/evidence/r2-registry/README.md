# Evidence: chuỗi registry, đợt 1 (R2-40, R2-41)

Trạng thái theo ADR-0028: **code xong, chưa có test acceptance.** Chưa tuyên bố PASS cho R2-40/R2-41.

## Đã làm
| Task | Kết quả | File |
|---|---|---|
| R2-40 | ADR-0021 (proposed, chờ Security duyệt): registry trong `plugin-host`, manifest v1, máy trạng thái, `pending_approval` fail-closed, mô hình tin cậy (Q6/Q15 mặc định), digest gói, ánh xạ `provider_name` ↔ `hello.provider` | `docs/adr/ADR-0021-package-registry-and-manifest.md`, hàng mới ở `docs/adr/decisions.md` |
| R2-41 | `package::parse_manifest(bytes, host_sdk)`: parse và validate `emza.toml` v1, lỗi có mã ổn định, khóa lạ thành cảnh báo, SDK kiểm bằng `semver` | `crates/plugin-host/src/package/{mod,manifest}.rs`, `crates/plugin-host/src/lib.rs` (`pub mod package`), `crates/plugin-host/README.md` |
| Dependency | `toml` `=0.9.8` (tắt feature mặc định, bật `std`, `serde`, `parse`) và `semver` `=1.0.28`, chỉ cho `plugin-host`; chạy `--offline --locked` | `Cargo.toml`, `crates/plugin-host/Cargo.toml`, `Cargo.lock`, `docs/architecture/dependency-graph.md` (hai dòng `allow`) |

`Cargo.lock` thêm: `toml` 0.9.8, `serde_spanned` 1.1.3, `toml_datetime` 0.7.5, `toml_writer` 1.2.0 (chỉ ghi trong lock, `display` tắt nên không biên dịch), `winnow` 0.7.15. `semver` 1.0.28 đã có sẵn. Các dòng còn lại là đổi tên tham chiếu `toml_datetime`/`winnow` sang dạng có phiên bản vì nay có hai bản.

## Lệnh sàn (`--locked --offline`)
| Lệnh | Exit |
|---|---:|
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy -p emza-plugin-host --all-targets --locked --offline -- -D warnings` | 0 |
| `cargo test -p emza-plugin-host --locked --offline` | 0 ở lần chạy riêng (4 + 2 + 25 test); xem ghi chú |
| `cargo run --locked -p xtask -- check-architecture` | 0 (16 crate, 25 cạnh trong, 29 cạnh ngoài) |
| `cargo deny check` | 0 (advisories, bans, licenses, sources đều ok) |
| `scripts/secret-scan.sh` | 0 (0 findings) |

Ghi chú: test `attachments::the_largest_file_is_read_without_waiting_a_poll_for_every_chunk` đo thời gian (ngưỡng 6,4 s cho 20 MiB) và từng fail một lần (6,01 s) khi chạy cùng lúc với `secret-scan.sh` và `cargo deny`; chạy riêng thì pass. Không liên quan thay đổi này (không đụng đường stdio).

## Schema manifest v1 (rút gọn)
`manifest_version=1`, `id=<publisher>/<name>`, `version` SemVer, `sdk` khoảng SemVer chứa SDK của host, `type=provider`, `provider_name`, `channels` (không rỗng), `entrypoint` (tương đối, nằm trong `files`), `description?`, `capabilities?` (tập tên chấm), `settings?` (integer/boolean/text, `apply_mode`), `files` (`path`, `sha256`), `signature?` (chỉ parse). Chi tiết ở ADR-0021 mục 1.

## Test đã có và chưa có
- Có: hai smoke test trong `manifest.rs` (manifest hợp lệ kèm cảnh báo khóa lạ; mã lỗi của SDK lệch, loại lạ, `..`, `channels` rỗng, TOML hỏng, quá lớn).
- **Chưa có (pha test, ADR-0028):** `manifest_rejects_path_escape`, `manifest_unknown_type_is_unsupported`, `manifest_size_capped`, `manifest_empty_channels_refused`, fixture `tests/fixtures/manifests/**`, bảng ca bẩn với PRNG seed cố định (TOML lồng sâu, nhiều khóa, chuỗi dài).

## Chưa biết
- Hành vi bộ parse `toml` với input lồng sâu hoặc nhiều khóa trong trần 64 KiB (không panic được bảo đảm bởi thiết kế, chưa kiểm bằng ca bẩn).
- Các trần số mục và độ dài trong parser là PROVISIONAL.
