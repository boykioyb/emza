# Lô 14.3 (UI): đổi tên dự án (T36, làn UI, nhánh `m2/shell-native`)

**Kết quả: SUBMITTED, chưa DONE.** Theo yêu cầu của session cha khi `project.rename` có kiểu (có từ `m2/integration` `c5c2ace`, đã gộp ở `d05ef8b`). Daemon thật chưa phục vụ lệnh này (trả `unsupported`), nên UI hiện câu tiếng Việt rõ ràng thay vì im lặng; đường thành công chỉ thử bằng `Mock`. Không đụng daemon hay wire, không đổi font, không vá rune-kit.

Commit: `15fbf2c` (tính năng) và commit docs cuối; commit không trailer, không push, không merge.

## Việc đã làm

| Yêu cầu | Kết quả | Test |
|---|---|---|
| Mục "Đổi tên dự án" trong menu dự án | Mục cuối (icon `square-pen`, khoá `project-rename`), mở cùng `kit::Dialog` với tên dự án đang mở được chọn sẵn | `renaming_the_project_on_screen_asks_the_daemon_and_shows_the_new_name_everywhere` |
| Gọi `project.rename` | `Client::rename_project(id, title)`; câu trả lời đổi tên ở nút, menu, breadcrumb; `last_activity_at` giữ nguyên | cùng test + `a_rename_dialog_needs_a_project_on_screen_and_a_rename_changes_the_title_only` |
| Daemon chưa đổi tên được → câu tiếng Việt rõ ràng | "Runtime chưa hỗ trợ đổi tên dự án. Hãy cập nhật runtime."; dialog giữ chữ đã gõ, gửi lại được, tên không đổi | `a_daemon_that_cannot_rename_says_so_and_nothing_changes` |
| Tên sai, dự án không còn | Câu riêng cho từng loại; "Dự án này không còn nữa" liệt kê lại danh sách dự án | `a_refused_new_name_and_a_project_that_is_gone_each_get_their_own_sentence` |
| Tên trống hoặc giữ nguyên | Không gửi gì (trống: ô báo lỗi; giữ nguyên: dialog đóng) | `a_blank_name_or_the_same_name_asks_the_daemon_for_nothing` |
| Hết hạn, rớt link | Như các lần tạo khác ("Runtime chưa trả lời", "Mất kết nối…") | `a_rename_that_is_never_answered_times_out` |
| Chế độ fixture | Đổi tên tại chỗ | `in_fixture_mode_the_switcher_swaps_projects_and_a_new_one_is_made_here` (phần cuối) |
| Daemon thật | Pha trong `--check`: đổi tên rồi chấp nhận trả lời thành công hoặc câu từ chối có chữ "đổi tên"; không bao giờ dialog im lặng | `t16c_real_daemon_round_trip_through_the_composer` |

## Ảnh

[after/](after/): dialog "Đổi tên dự án" (tên hiện tại chọn sẵn, nút "Đổi tên") và menu có mục mới, sáng/tối ở 2x (dialog cả 1x). Hook chụp ảnh `EMZA_DEV_DIALOG=rename-project` (debug). Demo opencode không có chức năng này, nên không có ảnh ghép.

## Lệnh và kết quả (trên `15fbf2c` cộng hook chụp ảnh)

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS`, **804 pass, 0 fail**; "advisories ok, bans ok, licenses ok, sources ok" | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | 3/3 kịch bản, mỗi kịch bản có pha dự án + đổi tên (đường từ chối) | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)` | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | | [release-check.log](release-check.log) |
| `cargo xtask check-ui-kit` | 0 | "56 files, 0 baseline hits…" | trong ci-local |
| `mutate.py L143` | 0 | **7/7 đỏ** | [mutation.log](mutation.log) |

## Rủi ro và việc để lại

- **Đã siết lại khi daemon phục vụ `project.rename`:** pha thật bắt buộc đổi tên thành công (xem [real-daemon/README.md](real-daemon/README.md)). Bản ban đầu chấp nhận cả thành công lẫn từ chối nên không chứng minh đường thành công.
- Không chạy review độc lập riêng (phần thêm nhỏ, dùng lại dialog và đường `Pending`/`ticket` đã qua hai lượt review ở Lô 14.2).
- VoiceOver đọc mục menu mới: chưa kiểm.
