# Lô 14.2: bộ chuyển dự án (làn UI, nhánh `m2/shell-native`)

**Kết quả: SUBMITTED, chưa DONE.** Hàng đầu của sidebar là bộ chuyển dự án khi daemon có project (hợp đồng 11, ADR-0024); có test headless trên daemon giả và một pha thật trong `--check`. Chưa xem trên cửa sổ macOS thật. Không đổi font, không vá rune-kit, không thêm màn Home hay bộ chọn model/mode, không đụng daemon hay wire (chỉ dùng `Client::{list_projects, create_project, list_groups_in, create_group_in}` đã có trên `m2/integration`).

Commit: `5ab9502` (cài đặt), `ac7316f` (tự review), `bfa0db3` + `115d4d8` (review độc lập), `3346c9a` (`--check` chịu được máy tải), `1283b99`, `3f4a00e`, `4f08b64` (test cho mutant sống sót), commit docs cuối. Nhánh `m2/shell-native` đã gộp `m2/integration` `c5c2ace` (daemon hợp đồng 11) bằng `d05ef8b`; không push, không merge vào nhánh chung, commit không trailer.

## Việc đã làm

| Yêu cầu của owner | Kết quả | Test |
|---|---|---|
| Hàng "[E] Emza" thành menu: danh sách dự án, ✓ ở dự án đang mở | `[huy hiệu] Dự án ▾` (`Button` ghost) mở `kit::Menu` ở lớp phủ gốc: mỗi dự án một hàng (huy hiệu theo id, tên, "N group", ✓), vạch ngăn, "Dự án mới" | `the_menu_lists_the_projects_with_a_tick_…`, `the_sidebar_lists_the_groups_of_the_project_on_screen_and_names_it` |
| "Dự án mới": `Dialog`, tên bắt buộc, tạo rồi chuyển sang dự án mới (sidebar trống, main "Chưa có group") | `Dialog::NewProject` / `Request::Project` cùng khung với Group mới; tên trống không gửi gì; từ chối có câu riêng và giữ chữ đã gõ | `a_new_project_needs_a_name_opens_empty_and_is_the_one_remembered`, `a_refused_project_name_is_said_in_the_dialog_…`, `a_project_dialog_asks_for_a_project_…` |
| Sidebar chỉ hiện group của dự án đang chọn; "Group mới" tạo trong đó | `list_groups_in(project)`, `create_group_in(project)`; group của dự án vừa rời được giữ và hiện ngay khi quay lại; câu trả lời cho dự án đã rời bị bỏ | `picking_another_project_swaps_the_groups_…`, `groups_still_being_listed_for_a_project_left_…`, `a_late_group_answer_goes_to_its_own_project`, `a_late_project_answer_adds_the_project_without_moving_the_user` |
| Nhớ dự án gần nhất giữa các lần chạy (prefs) | `Prefs::last_project`, kiểm với danh sách: còn thì chọn, hết thì dự án hoạt động gần nhất | `the_project_of_last_time_is_chosen_…`, `the_last_project_is_kept_only_when_it_is_a_safe_id`, `the_project_on_screen_is_the_saved_one_…` |
| Breadcrumb có dự án đầu tiên | `[huy hiệu] Dự án / Group / Thread` (từ Lô 15), tên và màu huy hiệu lấy từ dự án đang mở | `the_sidebar_lists_the_groups_of_the_project_on_screen_and_names_it`, `t19_thread_header_…` |
| Phím tắt cho menu nếu kit có mẫu | **Không thêm:** kit không có mẫu phím tắt cho trigger của `Menu`; menu mở bằng Enter/Space trên nút, ↓/↑ đi, Enter chọn, Esc đóng và trả focus về nút | `the_menu_opens_from_the_keyboard_…`, `a_project_is_picked_from_the_keyboard_…` |
| Daemon cũ | `project.list` bị từ chối → không có bộ chuyển, group liệt kê/tạo như trước, không bao giờ gọi `*_in` (ADR mục 11) | `a_daemon_that_predates_projects_has_no_switcher_…` |
| Con trỏ cũ | "invalid cursor" ở trang sau: liệt kê lại từ trang đầu, một lần | `a_stale_cursor_lists_the_projects_and_the_groups_again_…` |
| Daemon giả trước, thật sau | Toàn bộ test trên chạy trên `Mock` transport; `--check` thêm một pha trên daemon thật: tạo dự án, tạo group trong đó, quay lại dự án mặc định, group không lẫn | `t16c_real_daemon_round_trip_through_the_composer` (ignored, `--check`) |

## Ảnh trước | sau | demo

Lệnh (offscreen, mock `normal` 10 s, cửa sổ 1280×800; `--scale 2` là 2560×1600) ở [scripts/snap.sh](scripts/snap.sh), log ở [after/snap-commands.log](after/snap-commands.log). Hook chỉ để chụp (debug): `EMZA_DEV_PROJECT_MENU=1` (menu mở), `EMZA_DEV_PROJECT=second` (dự án thứ hai, trống), `EMZA_DEV_DIALOG=project` ("Dự án mới").

- **Trước:** [before/](before/) là `shell-native/after/` của Lô 15 (cùng mã, chưa có bộ chuyển): `feed`, `thread`, `empty` × sáng/tối × 1x/2x.
- **Sau:** [after/](after/): 18 snap exit 0 trên 18: `feed`, `menu`, `second`, `dialog` × sáng/tối × 1x/2x, và `drawer-menu` (420×800) sáng/tối ở 1x.
- **Ghép cạnh ảnh demo** (`scripts/compare.py`, mỗi ảnh co về 1280 rộng; trái = trước, giữa = sau, phải = demo Rune). **Demo opencode không có bộ chuyển dự án**, nên ảnh demo là chuẩn cho các hàng sidebar quanh nút mới (huy hiệu, hàng một dòng, chữ mờ):

| Ảnh | Nội dung |
|---|---|
| [compare/switcher-dark.png](compare/switcher-dark.png) | nút `[huy hiệu] Emza ▾` ở đầu sidebar, so với `home.png` |
| [compare/menu-dark.png](compare/menu-dark.png), [compare/menu-light.png](compare/menu-light.png) | menu mở, so với `sidebar-status.png` / `session-light.png` |
| [compare/second-project-dark.png](compare/second-project-dark.png) | dự án thứ hai, trống ("Chưa có group") |

Khác demo, có chủ ý: bộ chuyển dự án không có trong demo; menu là `kit::Menu` (hàng có huy hiệu, tên, "N group", ✓).

## Review độc lập (opus, chỉ đọc) và cách xử lý

4 lỗi thật, 2 rủi ro, vài nit và test yếu; bảng đầy đủ ở [review.md](../../review.md) (mục "Làn UI — Lô 14.2"). Đã sửa ở `bfa0db3` (và `ac7316f` cho lỗi tôi tự tìm trước), mỗi mục có test và mutation; sau lần chạy mutation đầu còn thêm test ở `1283b99`, `3f4a00e`, `4f08b64` cho các mutant sống sót. Nặng nhất: (1) câu trả lời `group.list` của dự án vừa rời, đọc cùng poll với cú chọn, lấp sidebar dự án mới và mở feed của dự án cũ; (2) `group.create` trả lời muộn vào sai dự án; (3) `project.create` không bao giờ hết hạn; (4) Esc/⌘[ đóng thứ khác thay vì menu đang mở.

## Lệnh và kết quả

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS` ở `4f08b64`: fmt, check, clippy `-D warnings`, test (**798 pass, 0 fail**), doctest, architecture + self-test, kit-guard + self-test, graph + self-test, **cargo-deny** "advisories ok, bans ok, licenses ok, sources ok" | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | 3/3 kịch bản với daemon thật, **mỗi kịch bản có pha Lô 14.2** (tạo dự án, tạo group trong đó, quay lại dự án mặc định) | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)` | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | | [release-check.log](release-check.log) |
| `cargo xtask check-ui-kit` | 0 | "56 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | trong ci-local |
| `scripts/secret-scan.sh` (trước mỗi commit) | 0 | `SECRET-SCAN: PASS (0 findings)` | |
| `mutate.py L142` | 0 | **20/20 đỏ** (15 ở lần chạy đầu + 5 chạy lại: 2 mutant sống sót khiến tôi thêm test, 3 neo bị rustfmt đổi chỗ); 0 mutant tương đương | [mutation.log](mutation.log) |
| `scripts/snap.sh after`, `scripts/compare.py` | 0 | 18 snap exit 0; 4 ảnh ghép | `after/snap-commands.log` |

## Rủi ro và việc để lại

- **Chưa xem trên cửa sổ macOS thật** (menu, focus, VoiceOver đọc nút/menu/✓, A-IME ở ô tên dự án).
- **Sidebar thu về rail không có bộ chuyển** (rail chỉ có icon): muốn đổi dự án phải mở sidebar. Chưa có nút dự án trên rail.
- **`menuitemcheckbox`:** kit không có hàng radio, nên dự án đang chọn là một hàng có ✓ kiểu checkbox; ghi là kit gap.
- **Không có phím tắt toàn cục** cho menu (kit không có mẫu); ⌘K vẫn tìm group (không tìm dự án).
- **Chưa có UI đổi tên dự án** (`project.rename` mới có kiểu và client). Tên dự án mặc định "Emza" là hằng số chờ owner duyệt (ADR-0024 mục 5).
- Nhiều trang project/group trên daemon thật chỉ phủ bằng `Mock`; `--check` phủ một dự án mặc định và một dự án mới.
- Cờ "menu mở" còn lại nếu đổi cỡ cửa sổ sang rail lúc menu đang mở (hiếm); mở drawer luôn bắt đầu với menu đóng.

