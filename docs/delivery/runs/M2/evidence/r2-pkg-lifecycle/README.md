# M2-R2-43: staging, cài đặt và vòng đời gói

Nhánh `m2/r2-pkg-lifecycle` (từ `0b8d970`). Theo ADR-0028: code trước, test acceptance và mutation dồn về pha test.

## Đã làm
- `crates/plugin-host/src/package/install.rs`: `PackageStore` (thư mục `packages/` và `staging/`, quyền 0700), `install_dir` (đọc manifest, kiểm kênh, quét cây nguồn, copy vào staging, băm **bản copy**, digest theo ADR-0021 mục 2, rename nguyên tử sang `packages/<digest>`), `verify`, `read_manifest`, `cleanup_staging`, `remove_package_dir`.
- `crates/plugin-host/src/package/lifecycle.rs`: `PackageService<R: PackageRegistry>` với `install`, `update`, `enable`, `disable`, `approve`, `reject`, `release`, `uninstall`, `report_provider_failure/success`, `launch_spec`, `cleanup_staging`. Mọi chuyển trạng thái là một `PackageCommand` gửi qua `PackageRegistry::apply`; module này không tự quyết trạng thái.
- `sha2` thêm cho `plugin-host` (bản `=0.11.3` của workspace); `dependency-graph.md` dòng `allow sha2` thêm `plugin-host`; `Cargo.lock` thêm đúng một cạnh.

## Thứ tự và an toàn
- install/update: file trước, registry sau (crash giữa chừng chỉ để lại thư mục không ai tham chiếu). uninstall/reject: registry trước, thư mục sau.
- Từ chối: symlink (kể cả thư mục gốc nguồn), FIFO/socket/thiết bị (mở bằng `O_NOFOLLOW|O_NONBLOCK` rồi `fstat`, nên FIFO không treo), mọi file hay thư mục không có trong `files`, file thiếu, đường dẫn trùng vai file/thư mục.
- Nguồn bị đổi giữa lúc copy chỉ làm install thất bại, không đổi được nội dung cài: digest lấy từ bản copy và mỗi bản copy phải khớp sha256 trong manifest.
- `launch_spec` chỉ cho `Enabled`; băm lại toàn bộ thư mục, kiểm digest khớp registry, kênh, rồi `canonicalize` entrypoint và bắt buộc nằm trong thư mục gói.

## Trần PROVISIONAL (chưa đo)
| Hằng | Giá trị |
|---|---|
| `MAX_FILE_BYTES` | 64 MiB |
| `MAX_TOTAL_BYTES` | 256 MiB |
| `MAX_FILES` | 257 (256 trong manifest và `emza.toml`) |
| `MAX_TREE_ENTRIES` | 1024 |
| `MAX_TREE_DEPTH` | 32 |
| `DEFAULT_FAILURE_THRESHOLD` | 3 lỗi liên tiếp |

## Lệnh sàn (`--locked --offline`)
Mã thoát đo trực tiếp (không qua pipe):
| Lệnh | Exit | Kết quả |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | |
| `cargo clippy -p emza-plugin-host --all-targets --locked --offline -- -D warnings` | 0 | |
| `cargo test -p emza-plugin-host --locked --offline` | 0 | 4 + 2 + 25 test pass |
| `cargo run --quiet --locked --offline -p xtask -- check-architecture` | 0 | 19 crate, 30 cạnh nội bộ, 31 cạnh ngoài |
| `cargo deny check` | 0 | advisories, bans, licenses, sources ok |
| `scripts/secret-scan.sh` | 0 | PASS, 0 findings |

Bổ sung sau review: `PackageStore::verify` từ chối `packages/<digest>` không phải thư mục thật (symlink); `launch_spec` bắt buộc thư mục gói canonical nằm trong `packages/` canonical; `uninstall` xóa thêm thư mục của các digest đang được pin.

## Chưa làm / ghi chú
- Chưa viết test acceptance (`install_interrupted_leaves_nothing_visible`, `update_with_new_capability_needs_approval`, `crash_loop_quarantines_package`) và test bảo mật R2-45: pha test. Một smoke test tạm đã chạy tay (FIFO, symlink, file thừa, hash sai, staging dọn, sửa thư mục đã cài) rồi bị xóa.
- Thư mục của phiên bản `retired` không được pin không bị xóa khi gỡ (port không liệt kê chúng: khoảng trống của port R2-42); chưa có GC.
- `launch_spec` băm lại tối đa 256 MiB mỗi lần gọi; R2-44 cân nhắc nếu daemon gọi nhiều.
- Dùng thêm hằng `nix::libc::{O_NOFOLLOW, O_NONBLOCK, ELOOP, ENOENT}` (nix đã được phép cho plugin-host, không thêm crate).
- Thư mục `packages/<digest>` mồ côi (crash sau rename, trước `apply`) vô hình với registry nhưng không bị quét; GC cần danh sách digest từ registry.
- Giữ settings khi gỡ và đánh dấu mồ côi: ở R2-44 (plugin-host không thấy settings).
- Không có sandbox: sau `launch_spec` tới `exec` vẫn có cửa sổ TOCTOU với tiến trình cùng uid (ADR-0008, P08 Unknown).
