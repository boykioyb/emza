# Tích hợp lần 11 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp nhánh siết pha đổi tên dự án trong `scripts/dev-desktop.sh --check` (M2-T36, Lô 14.3). Lần 10 ghi giới hạn: pha này chấp nhận cả thành công lẫn từ chối, nên đường thành công qua UI trên daemon thật chưa được chứng minh. Nhánh này đóng giới hạn đó.

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `m2/rename-check` (cắt từ `m2/integration` `2017242`): `41e4c63` (test), `5a70bea` (evidence) | `5a70bea` | `9fa0872` |

- **Nội dung:**
  - `apps/desktop/src/chat/tests_live_daemon.rs`: pha đổi tên **bắt buộc thành công** trên daemon thật. Dialog đóng, không có câu từ chối. Tên mới hiện ở hàng của bộ chuyển, nhãn nút, breadcrumb và trong menu. Liệt kê lại dự án thì daemon trả đúng tên mới, và `last_activity_at` giữ nguyên giá trị trước khi đổi tên (đổi tên không tính là hoạt động).
  - Đường từ chối ("Runtime chưa hỗ trợ đổi tên dự án") vẫn được kiểm bằng daemon `Mock` trong `chat/tests_projects.rs`.
  - Evidence `rename-ui/real-daemon/`: 3/3 đột biến UI làm `--check` đỏ (`R143/ui-ignores-the-ack`, `R143/rename-sent-with-swapped-arguments`, `R143/name-shown-is-not-the-daemons`). Script `rename-ui/scripts/check-mutate.py`.
- **Gộp:** không có xung đột. Tác giả `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' 2017242..5a70bea` trống).

## Gate (`target/` riêng của worktree này, trên `9fa0872`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 811 pass, 0 fail, 4 ignored; advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow PASS; mỗi kịch bản giờ bắt buộc đổi tên dự án thành công trên daemon thật | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 39 PASS; mục `[project]` có `project.rename` qua UDS thật; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt). Số test không đổi so với lần 10 (811): nhánh này siết một test sẵn có, không thêm test mới.

## Giới hạn
- **Chưa xem trên cửa sổ macOS thật** ở màn 1x của owner; VoiceOver đọc mục menu "Đổi tên dự án" vẫn BLOCKED-USER.
- **Desktop chưa có màn riêng khi daemon thoát 78 lúc khởi động** (DB do bản mới hơn tạo). R2-11/HLT-11 `schema_newer_exits_78` vẫn NOT RUN.
- Tên dự án mặc định "Emza" vẫn chờ owner duyệt; đổi được trong app bằng "Đổi tên dự án".
