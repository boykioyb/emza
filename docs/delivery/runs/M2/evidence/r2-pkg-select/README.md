# M2-R2-44: daemon chọn provider qua registry, wire `package.*`

Nhánh `m2/r2-pkg-select` (từ `fa8523f`, đầu `m2/integration`). ADR-0028: code trước; fixture wire và vài test chính đi cùng commit, test acceptance/mutation/bảo mật dồn về pha test (R2-45).

## Đã làm
- **Chọn provider:** `ProviderConfig` có hai nhánh. `dev`/`test`: `EMZA_PROVIDER` là id gói (mặc định gói built-in đánh dấu `dev_default`), daemon seed built-in rồi gọi `launch_spec` **một lần** trong `Wiring::open_locked` (sau khi mở store, trước khi spawn), chạy từ `<db>.packages/packages/<digest>/`. `stable`: đường env như cũ, không đọc registry. Lỗi gói: thoát 78 mã `provider_package_unusable`, một câu cố định (không đường dẫn, không id): chưa cài, chưa `enabled`, `quarantined`, chờ duyệt, sai kênh, hash/layout lệch, registry không đọc được.
- **Ánh xạ id gói ↔ `hello.provider`:** id gói là danh tính trong registry; `provider_name` của manifest (đọc từ thư mục đã băm qua `launch_spec`) là chuỗi `hello.provider` phải khớp từng byte. Ghi ở ADR-0021 mục 4a.
- **Mock là gói `emza/mock-provider`:** `packages/providers/mock/emza.toml` (template, hash 64 số 0) biên dịch vào daemon; `wiring/builtin.rs` có bảng `BUILT_INS` (M3 thêm một dòng); `wiring/packages.rs` seed (install + enable, idempotent theo digest), audit `builtin:daemon` / `builtin-dev-test`.
- **Bỏ chuỗi cứng (G10):** không còn `"mock"`/`"usage"` trong đường chọn. Mock tự đọc `EMZA_MOCK_SCENARIO` làm scenario mặc định (`--scenario` thắng, không có thì `usage`). `EMZA_MOCK_SCENARIO` ra khỏi `ALLOWED_ENV`; `DEV_TEST_ENV` + `allowlisted_for(dev_or_test, ..)` (thay đổi trong `env.rs` chỉ gồm một hằng, một hàm, một dòng bỏ khỏi danh sách và test của nó).
- **Cổng stable:** `EMZA_PROVIDER` trùng id hoặc `provider_name` của built-in `dev_test_only` bị từ chối (`provider_disabled`, 78); danh sách lấy từ bảng built-in.
- **Wire hợp đồng 15:** `crates/protocol/src/package.rs`, route `Request::Package` ở transport (`wire.rs`, `server.rs` dùng `paging::fit`, `backend.rs` default `not_served`), `crates/client/src/package.rs`, fixture `package-*.json` (13 file) + `crates/protocol/tests/package.rs` (10 test) + mục "Hợp đồng 15" ở `fixtures/README.md`, cùng commit.
- **Settings của gói:** `wiring/packages.rs` chuyển `SettingDecl` của manifest sang `emza_settings::SettingDecl` (khóa luôn `<publisher>.<name>.<key>`), đăng ký lúc `enable` và lúc khởi động cho gói `enabled`, bỏ khi `disable`/`uninstall`, giữ giá trị (mồ côi).
- **Script:** `daemon-sigterm-check.sh` (provider reaped nay khớp thư mục gói của daemon này, thêm ca stable-id, dev-chưa-cài, dev-có-`EMZA_PROVIDER_PROGRAM`), `e2e-slice.sh` (mục `package-check` + kiểm tiến trình chạy từ thư mục băm), `dev-desktop.sh` (chú thích). `e2e_client` có lệnh `package-check`.

## Hợp đồng 15
- Lệnh: `package.list {after?, limit?}`, `package.install {path}`, `package.enable {package_id, grant[]}`, `package.disable {package_id}`, `package.uninstall {package_id}`. Actor = `uid:<peer uid>`; `actor` trên wire bị bỏ qua.
- Ack: `result.packages {items[], next_after?}` | `result.package` | `result.package_removed`. `PackageSummary`: `id`, `state` (tập mở, lạ thành `Unknown`), `version`, `digest`, `capabilities`, `granted`, `pending_version?`, `failure_count`. Không đường dẫn.
- Trần: `limit` mặc định 20, tối đa 50 (kẹp), trang cắt cho vừa 64 KiB; `path` tuyệt đối ≤ 1024 byte; `grant` ≤ 64 mục, mỗi mục ≤ 64 byte; cursor `after` phải là id hợp lệ.
- Lỗi: `package_unknown`, `package_invalid_id`, `package_install_disabled`, `package_channel_not_allowed`, `package_reserved_publisher`, `package_already_installed`, `package_source_invalid`, `package_manifest_invalid`, `package_hash_mismatch`, `package_too_large`, `package_invalid_transition`, `package_grant_required`, `package_conflict` (retryable), `package_unavailable`; `invalid_request` cho path tương đối/grant hỏng. Daemon cũ: `invalid_request` "unknown command type".

## Lệnh sàn (`--locked --offline`; exit đo trực tiếp)
| Lệnh | Exit | Kết quả |
|---|---|---|
| `cargo test --workspace --locked --offline` | 0 | toàn workspace xanh (kể cả `apps/supervisor`, `apps/desktop`, `packages/providers/mock`, `tests/`) |
| `cargo fmt --all -- --check` | 0 | |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | cả `apps/desktop` vẫn biên dịch |
| `cargo test -p emza-server -p emza-plugin-host -p emza-protocol -p emza-transport -p emza-client -p emza-settings --locked --offline` | 0 | tất cả ok; mới: server 11 (`wiring::tests::packages`, gồm quét G10 đã kiểm là cắn được: thêm tạm `== "mock"` vào `LocalBackend` thì test đỏ), protocol 10 (`tests/package.rs`), plugin-host 1 (`env`) |
| `cargo run --quiet --locked --offline -p xtask -- check-architecture` | 0 | 19 crate, 32 cạnh nội bộ, 34 cạnh ngoài |
| `cargo deny check` | 0 | advisories, bans, licenses, sources ok |
| `scripts/e2e-slice.sh --real` | 0 | **55 PASS, 0 FAIL** (trong đó 2 dòng mới của mục packages) |
| `scripts/dev-desktop.sh --check` | 0 | PASS (usage, no_usage, slow, attachments) |
| `scripts/daemon-sigterm-check.sh` | 0 | PASS (11 kiểm) |
| `scripts/secret-scan.sh` | 0 | PASS, 0 findings |

## Test cũ đổi assert
- `wiring/tests.rs::provider_env_is_the_allowlist_not_the_parent_environment`: truy cập `config.spec.env` đổi thành `config.env` (`ProviderConfig` giờ giữ env riêng cho cả hai nhánh) và danh sách hợp lệ gồm `DEV_TEST_ENV` (kênh `test` cho phép `EMZA_MOCK_SCENARIO`; kênh khác thì không, test mới ở `plugin-host/src/env.rs`).
- Các test `ProviderConfig::new("test", "mock", ..)` giữ nguyên: nhánh `Direct` vẫn có cho test và cho `stable`. `production_channel_refuses_mock_provider_configuration`, `explicit_mock_on_stable_is_refused_as_disabled`, `stable_channel_without_provider_names_the_real_cause` giữ nguyên và vẫn xanh.
- `daemon-sigterm-check.sh`: kiểm "provider reaped" đổi từ `pgrep "emza-providers-mock.*--scenario"` (không còn cờ `--scenario`, và khớp cả tiến trình mock của worktree khác) sang thư mục gói của chính daemon này.

## Quyết định tự chọn
1. **Dev/test từ chối `EMZA_PROVIDER_PROGRAM`/`EMZA_PROVIDER_ARGS`** (thoát 78): hai cách nói "chạy gì" dễ gây nhầm; trước đây dev vẫn dùng được. Hệ quả: chưa có đường chạy CLI provider thật ở dev bằng env (M3 sẽ thêm gói built-in).
2. **Gói built-in bị `package.disable` được bật lại ở lần khởi động kế** (grant built-in, audit như lúc seed lần đầu). Lý do: daemon thoát 78 không còn ai để bật lại, và DB dev mặc định chứa thread/run, nên giữ `disabled` sẽ buộc xóa DB; mock chỉ chạy ở dev/test nên thu hồi quyền của nó có giá trị bảo mật thấp. Gói người dùng cài qua wire thì giữ nguyên trạng thái (`disabled` + được chọn làm provider = 78 "not enabled"; test dùng ca này). Ghi để Security biết.
3. **Capability của mẫu built-in đổi giữa hai build thì gói sang `pending_approval`** và daemon thoát 78 (không tự duyệt). Chưa có `package.approve` trên wire. Cũng chờ Security.
4. **Capability của mock là `provider.run`** (tên theo ví dụ của ADR-0021; danh mục capability do M3 định nghĩa).
5. **`Quarantined`, `PendingApproval`:** seed không đụng; launch trả đúng câu cố định tương ứng.
6. **Seed mọi built-in mỗi lần khởi động**; built-in không được chọn mà thiếu binary chỉ log cảnh báo, không chặn daemon.
7. **`package.install` kiểm `stable` trước, rồi mới kiểm `path`;** `enable`/`disable`/`uninstall` vẫn chạy trên stable (`enable` bị `PackageService` từ chối vì kênh).
8. **Giá trị `EMZA_CHANNEL` lạ coi là `stable`** (như `matches!(.., "dev"|"test")` trước đây).
9. **Dùng `emza_protocol::sha256_hex`** để băm binary lúc seed (không thêm crate `sha2` cho `apps/server`).

## Chưa làm
- Test acceptance/mutation đầy đủ và R2-45 (SEC-P-01…P-12). Test mutation cho G10 chưa chạy (chỉ có test quét hình dạng so sánh).
- `package.update/approve/reject/release` trên wire; GC thư mục `retired` của gói người dùng; gọi `report_provider_failure/success` từ runtime (quarantine chưa kích hoạt); working directory cho `SpawnSpec`.
- Test transport ở mức socket cho `package.*` (đã phủ bằng fixture protocol, test daemon và e2e thật với client).
- Không cần migration; không thêm crate.

## Cần Security duyệt bảo mật
- **Cổng dev/test là giá trị runtime `EMZA_CHANNEL`**, không phải cổng lúc build (như trước R2-44). Không nới, nhưng cũng chưa mạnh hơn.
- **`package.install` qua wire = chạy mã người dùng chọn với quyền người dùng** ở dev/test (ADR-0008 #1, chưa sandbox; Q6): đường dẫn do client chọn, TOCTOU từ `launch_spec` tới `exec` vẫn còn.
- **Tự cấp grant cho gói built-in** (audit `builtin:daemon`/`builtin-dev-test`), kể cả khi gói đã bị `disable` (quyết định 2), và quyết định 3 ở trên.
- Thông điệp lỗi wire là bảng cố định theo mã, không chép `Display` của `InstallError`/`PortError`.
