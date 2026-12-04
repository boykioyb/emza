# Evidence M2-T22: Cài đặt thành màn riêng (TL, 2026-12-02)

Chủ dự án yêu cầu: "sao cái cài đặt, layout sao không để hoàn chỉnh đi, như rune đó, để là 1 màn riêng". PO giao T22. Mẫu là demo Rune rev `71add23`, gồm `demo/settings-light.png` / `settings-dark.png` và source `examples/settings/src/main.rs`. Cài đặt giờ là một route của panel nội dung, bỏ popover của T21. Sidebar và đèn giao thông giữ nguyên. Control dựng bằng kit qua `emza_design_system::kit` (`SegmentedControl`, `Switch`, `IconButton`, `settings_card`). Làm trên `main`, không commit.

## Kết quả nhanh

- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`. Mọi gate 0: fmt, check, clippy, test, doctest, check-architecture, check-graph, cargo-deny.
  - Tổng test 336 pass / 0 fail / 1 ignored.
  - Riêng `emza-desktop` 139 pass + 1 ignored, `emza-design-system` 56 pass.
  - Log: [ci-local.log](ci-local.log). Chạy lại sau thay đổi code cuối cùng (fill panel trên route Cài đặt).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 kịch bản daemon thật + mock provider ([dev-desktop-check.log](dev-desktop-check.log)).
- 13 test headless mới, chạy riêng 19/19 pass, exit 0 ([t22-tests.log](t22-tests.log): `-- t22 prefs`, có in thứ tự Tab):
  - `apps/desktop/src/shell/tests_t22.rs`: 11 test.
  - `apps/desktop/src/shell/prefs.rs`: 2 test theme.
- 5 ảnh `--snap` @2x offscreen, mỗi ảnh có cây a11y `.tree.txt`, ở thư mục [snaps/](snaps/). Lệnh ở [snap-commands.log](snap-commands.log), 5/5 exit 0.
  - 1440x900 (2880x1800 px): [dark](snaps/dark-settings.png), [light](snaps/light-settings.png), [HC dark](snaps/hc-dark-settings.png).
  - 420x800, độ rộng tối thiểu (840x1600 px): [dark](snaps/min420-dark-settings.png), [light](snaps/min420-light-settings.png).
- Ảnh ghép 3 cột [T21 popover | màn T22 | demo Rune], cùng tỉ lệ @2x, mỗi cột có nhãn:
  - [settings-t21-t22-demo-light.png](composites/settings-t21-t22-demo-light.png)
  - [settings-t21-t22-demo-dark.png](composites/settings-t21-t22-demo-dark.png)
  - Demo 620x520 pt @2x, nên cột demo hẹp hơn: đó là kích thước cửa sổ của demo, không phải ảnh bị thu nhỏ.
- Script tái tạo ảnh: [scripts/snap.sh](scripts/snap.sh), [scripts/compose.sh](scripts/compose.sh). Chạy từ gốc repo bằng `bash`, sau `cargo build -p emza-desktop`.

## Bảng yêu cầu 1–5

| # | Yêu cầu | Trạng thái | File chính | Test / ảnh |
|---|---|---|---|---|
| 1a | Cài đặt là màn riêng trong panel nội dung (thay main + inspector), không popover hay dialog; sidebar và đèn giữ nguyên | **Xong** | `apps/desktop/src/shell/settings.rs` (mới: `header`, `screen`), `shell/view.rs` (route `settings_open`, fill panel = nền grouped), `shell/state.rs` (`settings_return`) | `t22_settings_is_a_screen_in_the_content_panel_not_a_dialog` (role `main` nằm trong `content-panel`, không có `dialog`, không còn main/inspector, rect sidebar không đổi, tiêu đề giữa panel, nút back ở đầu) |
| 1b | Mở bằng ⌘, , nút header, hàng sidebar, mục ⌘K | **Xong** | `shell/actions.rs` (`open_settings_tx`), `sidebar/view.rs` | `t22_every_entry_point_opens_the_same_screen` (4 lối vào + ở chế độ rail 700) |
| 1c | Thoát bằng Esc hoặc nút back, về thread trước, giữ draft | **Xong** | `shell/actions.rs` (`close_settings`, `SETTINGS_BACK`, Esc) | `t22_escape_and_back_return_to_the_thread_with_the_draft_and_focus` (draft "Bản nháp T22" còn nguyên, focus về composer, IME vẫn gõ được) |
| 1d | Chọn thread / thread mới / ⌘⇧I thì rời Cài đặt | **Xong** | `shell/actions.rs`, `sidebar/view.rs` (`select()` đóng Cài đặt) | `t22_thread_new_thread_and_inspector_leave_settings` |
| 1e | Hàng "Cài đặt" ở sidebar được chọn khi đang ở màn này; thread không còn được chọn | **Xong** | `sidebar/view.rs` | `t22_sidebar_marks_settings_as_the_current_place` |
| 1f | Bỏ popover T21, chuyển test | **Xong** | `shell/view.rs` (bỏ popover; `size::POPOVER` giữ lại nhưng không còn nơi dùng, xem T22-F02 trong `review.md`), `shell/tests_t21.rs` (giữ 2 test không phải popover) | Các kiểm f–j của T21 (segmented 28/13, switch phẳng, caption, Giảm chuyển động chỉ đọc) chuyển sang `t22_controls_segmented_switch_and_motion` và `t22_layout_follows_the_rune_settings_demo` |
| 2 | Chỉ setting thật: Chủ đề (Tự động/Sáng/Tối), Mật độ, Tương phản cao, Giảm chuyển động chỉ đọc "Theo hệ thống", Kết nối chỉ đọc. Không Launch at login, Accent hay mục giả. Không secret hay đường dẫn. Chưa biết thì ghi "Unknown" | **Xong** | `shell/settings.rs` (`runtime()`, `link()`, `UNKNOWN`) | `t22_only_real_settings_and_unknown_is_shown`: đúng 6 nhãn hàng; 3 caption; không chữ hay nhãn nào chứa từ cấm (Launch, login, Khởi động, Accent, Màu nhấn, `/`, `.sock`, token); Unknown khi chưa có trạng thái kết nối; các hàng chỉ đọc không focus được |
| 3 | Theme lưu qua lần mở lại app, có test round-trip | **Xong** | `shell/prefs.rs` (`Appearance {System, Dark, Light}`, khoá `theme=`), `shell/actions.rs` (`set_appearance` lưu ngay) | `theme_round_trips_and_falls_back_to_system`, `theme_survives_a_save_and_load_through_the_file`, `t22_theme_is_saved_and_read_back_after_a_restart` (chọn Tối → có trong file → runtime mới trên hệ thống light vẫn vẽ dark; rồi Sáng, Tự động) |
| 4 | Thứ tự Tab, focus ring thấy được, tên a11y, Esc đóng | **Xong (headless)** | `shell/settings.rs` (`p.focus_ring`, `label`, `role("switch")`) | `t22_tab_order_focus_ring_names_and_escape`. Thứ tự đo được: back → ⌘K → inspector → Cài đặt → Chủ đề → Mật độ → Tương phản cao → sidebar… → back (vòng lại). Mỗi điểm có `focus_visible`, tên a11y, Esc từ Mật độ thoát màn |
| 5 | Giữ T13/IME, live_source, Tab chat, ⌘K/⌘N/⌘⇧I, hover actions, safe_error, đèn; không hex/px trong view; token ghi audit §4; assert cũ đổi có lý do; mỗi thay đổi có test headless | **Xong** | Token: `crates/design-system/src/lib.rs` (`size::SETTINGS_COLUMN` 640, `SETTING_ROW` 44, `SETTING_ROW_COMPACT` 36), `theme.rs` (`grouped`, `setting_row_height`), `kit.rs` (`settings_card`), `assets/lucide/chevron-left.svg` + `icons.rs` (`CHEVRON_LEFT`). Ghi tại `docs/ui/design-system-audit.md` §4 "Bổ sung T22" | Toàn bộ test cũ xanh trong `ci-local` (T13, T14-F01, T16c, T19, T20, T20-fix lights, T21); `no_hex_color_literals_in_apps_desktop` xanh; `dev-desktop.sh --check` 3/3 |

Thêm theo mẫu Rune (bố cục): nền trang xám grouped, cột giữa ≤640, khoảng cách section 24 (`space::XL`), caption secondary thụt bằng lề hàng, card bo 12 có viền mảnh (light có shadow 1/2 rất nhẹ), hàng 44 (gọn 36), nhãn trái control phải, đường kẻ thụt giữa các hàng. Có trong `t22_layout_follows_the_rune_settings_demo` (dark, light, HC; compact 36) và `t22_minimum_width_fits_without_cut_text` (420: không chữ nào bị cắt, segmented vừa).

## Assert đã đổi (có lý do, comment trong code)

| File | Trước | Nay | Lý do |
|---|---|---|---|
| `apps/desktop/src/shell/tests.rs` (`s1_4`) | Thứ tự segment theme cũ của popover | Tự động / Sáng / Tối | Theo thứ tự Auto / Light / Dark của demo Rune |
| `apps/desktop/src/shell/tests_t19.rs` | Đóng overlay bằng `close_overlays` | Gửi Esc | `close_overlays` bị bỏ: Cài đặt không còn là overlay. Esc là đường thoát thật của người dùng |
| `apps/desktop/src/shell/tests_t21.rs` | 7 test, 5 test đo popover Cài đặt | 2 test (⌘K popover surface, inspector 1 viền) | Popover không còn. Các kiểm f–j chuyển sang `tests_t22.rs`; số đo riêng của popover (neo dưới nút, rộng 320) không còn ý nghĩa |

## Mặc định đã chọn

- Nhãn theme theo hệ thống là **"Tự động"** (khớp "Auto" của demo), tooltip "Theo giao diện của hệ thống". "Theo hệ thống" làm segmented không vừa ở 420.
- Hàng **Runtime**: bản debug không daemon ghi "Dữ liệu mô phỏng", có daemon ghi "Cục bộ", còn lại "Unknown". Không bao giờ hiện đường dẫn socket.
- Hàng **Trạng thái**: cùng chữ với status bar; chưa có trạng thái thì "Unknown". Trong ảnh snap fixture nó ghi "Đã kết nối", giống status bar ở cùng ảnh (trạng thái fixture có từ T16c, hàng Runtime ngay trên ghi rõ "Dữ liệu mô phỏng").
- Inspector bị ẩn khi ở Cài đặt nhưng pref inspector giữ nguyên; thoát Cài đặt thì inspector trở lại như cũ.

## Chỉ kiểm offscreen / headless, chưa kiểm trên cửa sổ thật

- Chưa mở cửa sổ macOS thật, chưa gõ bàn phím thật, chưa thử VoiceOver. Ảnh là `--snap` offscreen; hành vi là runtime headless.
- Phím trong headless đi qua `Runtime.on_key` (fallback cho phím control đang focus bỏ qua). App thật đăng ký `App::on_key_capture(actions::on_key)`. Cùng một hàm `actions::on_key`, nhưng đường capture trên cửa sổ thật chưa có test (hook capture là `pub(crate)` trong Rune).
- Mở Cài đặt từ ⌘K thì không có đích trả focus (lúc mở, focus đang ở mục palette nên bị lọc bỏ). Thoát ra thì không focus lại phần tử nào. Test chỉ kiểm trả focus khi mở từ composer.
- HC dark dùng viền và đường kẻ 2 pt màu strong (`Theme::hairline`), dày hơn demo; đó là chủ đích của high contrast.
- Chưa có review độc lập (đề xuất Dev-6).

## Lệnh

| Lệnh | Exit | Kết quả |
|---|---|---|
| `cargo fmt --all --check` | 0 | sạch |
| `bash scripts/ci-local.sh` | 0 | `CI-LOCAL: PASS`, 336/0/1 |
| `bash scripts/dev-desktop.sh --check` | 0 | 3/3 PASS |
| `cargo test -p emza-desktop --bin emza-desktop -- t22 prefs --nocapture` | 0 | 19 pass |
| `bash docs/delivery/runs/M2/evidence/T22-settings-screen/scripts/snap.sh` | 0 (5/5) | 5 ảnh + 5 cây a11y |
| `bash docs/delivery/runs/M2/evidence/T22-settings-screen/scripts/compose.sh` | 0 | 2 ảnh ghép 7072x1852 |
