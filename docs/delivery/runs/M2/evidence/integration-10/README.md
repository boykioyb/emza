# Tích hợp lần 10 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp phần còn lại của hợp đồng 11 (`project.rename` chạy thật, câu lỗi rõ khi DB do bản mới hơn tạo), cùng nhánh giao diện `m2/shell-native`. Nhánh giao diện gồm ba phần:
- **Lô 15 (M2-T34):** giao diện theo demo opencode của Rune;
- **Lô 14.2 (M2-T35):** bộ chuyển dự án ở đầu sidebar;
- **Lô 14.3 (M2-T36):** mục "Đổi tên dự án".

## Gộp gì
| Bước | Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|---|
| 1 | `m2/project-wire`: `9e8c7ef` (`project.rename` end to end), `7bdcda2` (DB mới hơn: một câu, thoát 78), `491411d` (đột biến, ADR-0024), `61630ce` (evidence) | `61630ce` | `fb71903` |
| 2 | `m2/shell-native` (đã gộp `m2/integration` `c5c2ace` bằng `d05ef8b`) | `cb62f13` | `d27ebf0` |

- **Bước 1:** không có xung đột.
- **Bước 2:** chỉ `STATUS.md` xung đột. Phía tích hợp có mục "Project (làn backend)" bản mới; phía `m2/shell-native` mang bản cũ của chính mục đó (chép từ `c5c2ace`), kèm ba mục mới của làn UI.
  - Giữ mục backend bản mới, bỏ ba dòng cũ của nó (đã bị thay); giữ nguyên ba mục của làn UI.
  - `scripts/dev-desktop.sh` tự gộp: làn UI đổi cách in lỗi, làn backend thêm nhãn mã 78. `bash -n` sạch.
- **Tác giả:** `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' c5c2ace..61630ce c5c2ace..cb62f13` trống).

## Gate (`target/` riêng của worktree này, trên `d27ebf0`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 811 pass, 0 fail, 4 ignored; advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow PASS (mỗi kịch bản: tạo dự án, tạo group trong đó, đổi tên, quay lại dự án mặc định) | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 39 PASS; mục `[project]` có `project.rename` qua UDS thật; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt).

## Giới hạn
- **Pha đổi tên của `--check` chấp nhận cả hai đường:** thành công, hoặc câu từ chối có chữ "đổi tên" (`tests_live_daemon.rs:358`). Đây là lần đầu UI chạy chung với daemon có `project.rename`, nhưng test không cho biết đường nào đã chạy. Như vậy đường thành công qua UI trên daemon thật **chưa được chứng minh**; e2e mới chứng minh daemon đổi tên được qua UDS. Đã giao làn UI siết pha này: trên nhánh tích hợp, bắt buộc đổi tên thành công.
- **Chưa xem trên cửa sổ macOS thật** ở màn 1x của owner. Ảnh ghép với demo nằm ở `shell-native/compare/` và `project-ui/compare/`.
- **Desktop chưa có màn riêng khi daemon thoát 78 lúc khởi động** (DB do bản mới hơn tạo). R2-11/HLT-11 `schema_newer_exits_78` vẫn NOT RUN.
- Tên dự án mặc định "Emza" vẫn chờ owner duyệt; giờ đổi được trong app bằng "Đổi tên dự án".
