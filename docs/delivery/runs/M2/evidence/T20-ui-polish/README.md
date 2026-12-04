# Evidence M2-T20: làm mượt UI theo demo opencode (TL, 2026-12-02)

Phản hồi của chủ dự án sau T19: "UI vẫn nhìn khá là thô". Mục tiêu: gần chất lượng demo Rune `demo/opencode` (rev `71add23e`, `docs/ui/workspace.md` dòng 3). Làm trên `main`, không commit.

## T20-fix: đèn giao thông bị che (TL, 2026-12-02)

Phản hồi của chủ dự án khi chạy `scripts/dev-desktop.sh` trên máy Mac thật: "3 button system của mac đang bị che" (sidebar thu gọn, góc panel và breadcrumb sát/dưới nút xanh).

**Nguyên nhân gốc:** ở chế độ rail (sidebar thu gọn hoặc cửa sổ < 800), rail rộng cố định 48 pt nên content panel bắt đầu ở x = 56, trong khi 3 đèn macOS chiếm x 16–76: mép và góc bo của panel chạy dưới nút zoom. Test T20 chỉ kiểm nội dung header đã chừa chỗ, không kiểm mép panel; còn overlay `--chrome` của Rune chỉ đếm chữ/icon/nút nên báo 0 chồng lấn. Review T20 đã thấy nhưng xếp Minor thay vì chặn.

**Sửa (`apps/desktop/src/shell/`):**
- `layout.rs` `rail_width(leading)`: rail rộng `max(48, chrome_insets.leading)`. Trên macOS có cửa sổ là 76 (đúng chỗ nút zoom kết thúc, số Rune báo qua `Cx::chrome_insets`, không hardcode); fullscreen và ngoài macOS vẫn 48. Panel bắt đầu ở x = 84, cách nút zoom 8 pt, góc bo 12 nguyên vẹn.
- `view.rs`, chế độ drawer (< 560, gồm cả độ rộng tối thiểu 420): không có sidebar/rail nằm dưới đèn, nên hàng header (nút mở drawer, breadcrumb, ⌘K/Inspector/Cài đặt) ra khỏi panel, nằm trên nền cửa sổ, đèn canh giữa hàng này. Panel bắt đầu ngay dưới (y = 52); hàng tab vẫn trong panel; chiều cao vùng chat không đổi.
- `view.rs` `titlebar-drag`: vùng kéo trong suốt, cao `TITLEBAR_H` (52), phủ hết bề rộng, nằm dưới mọi thứ (z thấp nhất). Khoảng trống quanh đèn, dải trên panel và khe cạnh panel đều kéo được cửa sổ; double-click ở đó chạy hành động titlebar của macOS (mặc định zoom). Nút trên hàng đó vẫn nhận click riêng.
- `view.rs` `shell-root .pt(insets.top)`: ở fullscreen, khi macOS hiện menu bar và titlebar phía trên, shell dịch xuống thay vì bị che (0 khi ẩn).
- `slice_playback.rs`: biến dev `EMZA_DEV_DRAWER=1` mở sẵn drawer để chụp `--snap` (chỉ có ở bản debug, giống `EMZA_DEV_PALETTE`).

**Test headless mới** (`apps/desktop/src/shell/tests_lights.rs`, 4 test, cộng 1 test `layout::rail_widens_to_clear_the_window_controls`). Đây là **kiểm bằng số**: vị trí đèn lấy từ mô hình nút macOS 26 của Rune (`Chrome::traffic_light_rects`, 14 pt, bước 23), inset là số một cửa sổ thật báo (leading 76). Vùng kiểm = 3 nút + 4 pt mỗi phía = `[12, 19, 68, 22]`.
- `lights_sit_on_the_window_background_in_every_layout`: 12 độ rộng (420, 480, 559, 560, 640, 700, 799, 800, 900, 1100, 1280, 1440) × sidebar mở/thu gọn. Rect panel và header không giao vùng đèn. Từ 560 trở lên: sidebar/rail phủ hết 3 nút và panel bắt đầu sau vùng đèn. Dưới 560: header nằm ngoài panel, chứa vùng đèn, đèn canh giữa header. Không phần tử chữ/icon/nút/ô nhập nào giao vùng đèn.
- `collapsed_rail_clears_the_traffic_lights`: trường hợp chủ dự án gặp (700 và 1440, thu gọn). Rail rộng 76, panel x = 84, góc bo `radius::XL`, nút rail canh giữa rail và nằm dưới titlebar.
- `full_screen_keeps_the_rail_narrow_and_moves_below_the_reveal`: leading 0, top 40. Rail về 48, panel và header nằm dưới vùng menu bar hiện ra; top 0 thì về sát mép.
- `titlebar_height_drags_and_double_clicks_in_every_layout`: 1440 mở, 1440 thu gọn, 700, 420. Ở 6 điểm (trái đèn, trên đèn, trên panel, phải panel, khe header, sau đèn): nhấn cho `TitlebarAction::Drag`, nhấn lần hai cho `DoubleClick`. Vùng kéo không vẽ gì. Nút Cài đặt trên hàng đó không kéo và vẫn mở Cài đặt.
- Kiểm ngược (tạm gỡ từng phần sửa rồi chạy lại, sau đó khôi phục): rail 48 làm 2 test đỏ; header về lại trong panel ở drawer làm 1 test đỏ; bỏ `window_drag` làm test kéo đỏ; bỏ `pt(insets.top)` làm test fullscreen đỏ.
- Test cũ giữ nguyên assert. `shell/tests.rs` `window_controls_stay_clear_of_sidebar_top_and_panel_header` chỉ sửa comment: comment cũ ghi panel nằm trong vùng đèn ở rail.

**Lệnh (sau sửa):**
- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 315 pass / 0 fail / 1 ignored; riêng `emza-desktop` 124 pass, 1 ignored ([ci-local-fix.log](ci-local-fix.log)).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 ([dev-desktop-check-fix.log](dev-desktop-check-fix.log)).
- Ảnh `--snap` dark có `--chrome` (khung xanh lơ = 3 nút + 4 pt), lệnh và dòng `rune: chrome: … 0 overlapping elements` ở cuối [snap-commands.log](snap-commands.log), 6/6 exit 0:
  - [1440x900 sidebar mở](snaps/fix-lights-dark-1440-open.png), [1440x900 sidebar thu gọn](snaps/fix-lights-dark-1440-collapsed.png), [700x900 rail](snaps/fix-lights-dark-700-rail.png);
  - độ rộng tối thiểu 420x900: [drawer đóng](snaps/fix-lights-dark-420-min.png), [drawer mở](snaps/fix-lights-dark-420-min-drawer-open.png), [pref thu gọn](snaps/fix-lights-dark-420-min-collapsed.png). Ở 420, pref thu gọn không đổi layout vì luôn là drawer.
  - Ảnh ghép: [trước/sau ở 700](compare-lights-before-after-700.png) (trái: mép panel chạy qua nút xanh; phải: panel bắt đầu sau đèn), [5 trạng thái sau sửa](compare-lights-states-after.png).

**Chưa kiểm chứng (cần chủ dự án xem trên cửa sổ thật):**
- AppKit có vẽ đèn đúng chỗ Rune mô hình hoá không.
- Menu bar hiện ra khi fullscreen.
- Double-click zoom thật theo cài đặt hệ thống.
- Kéo cửa sổ thật.
- Chưa có review độc lập.

**Lệch spec:** `slice-1-screens.md` §2 ghi rail 48 px. Trên macOS có cửa sổ, rail giờ rộng 76 để đèn nằm trên nền rail; fullscreen và ngoài macOS vẫn 48. Ở drawer, header nằm ngoài panel. Hai điểm này cần Design (UX) xác nhận.

## Kết quả nhanh

- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 310 pass / 0 fail / 1 ignored; riêng `emza-desktop` 119 pass, 1 ignored ([ci-local.log](ci-local.log)).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 kịch bản daemon thật + mock provider ([dev-desktop-check.log](dev-desktop-check.log)).
- 12 test headless mới `t20_*`: `apps/desktop/src/shell/tests_t20.rs` (8), `apps/desktop/src/chat/tests_t20.rs` (4); thêm 1 test layout `collapsed_sidebar_folds_to_the_rail_only_when_docked`.
- 9 ảnh `--snap` 1440x900 (dark/light/HC dark × chat đã trả lời, ⌘K mở, inspector mở) + cây a11y: [snaps/](snaps/), lệnh ở [snap-commands.log](snap-commands.log) (9/9 exit 0).
- Ảnh ghép so sánh với demo: [compare-dark-opencode-vs-emza.png](compare-dark-opencode-vs-emza.png) (`session-top.png`), thêm [compare-light-opencode-vs-emza.png](compare-light-opencode-vs-emza.png) (`session-light.png`).

## Bảng 8 điểm

| # | Yêu cầu | Trạng thái | File chính | Test / ảnh |
|---|---|---|---|---|
| 1 | Bỏ layout hộp: không dải titlebar/status bar riêng; sidebar hoà nền cửa sổ, đèn giao thông nằm trên sidebar; content là panel bo 12, viền mảnh, cách mép 8; bỏ tiêu đề lặp; icon ⌘K/Inspector/Cài đặt vào header panel; nút thu gọn sidebar ở đầu sidebar | **Đã sửa** | `apps/desktop/src/shell/view.rs` (`content`, `content_header`, `sidebar_top`, `TITLEBAR_H`, `TRAFFIC_LIGHTS`), `shell/mod.rs` (Titlebar trong suốt + vị trí đèn), `shell/layout.rs` (`compute_with`, thu gọn → rail), `shell/prefs.rs` (`sidebar_collapsed`) | `t20_content_is_an_inset_rounded_panel_without_titlebar_band`, `t20_actions_breadcrumb_and_tabs_share_the_panel_header`, `t20_sidebar_collapses_to_the_rail_and_expands_back`, `window_controls_stay_clear_of_sidebar_top_and_panel_header` |
| 2 | Cột chat giữa, tối đa 760 (danh sách + composer); bubble user tối đa 560 | **Đã sửa** | `apps/desktop/src/chat/view.rs`, `chat/composer.rs`, `crates/design-system/src/components/message_bubble.rs` | `t20_messages_and_composer_share_a_centred_reading_column` |
| 3 | Composer trong cột, cao hơn (placeholder trên, toolbar dưới), bo 16, Gửi nhỏ góc phải dưới, placeholder ngắn, gợi ý Enter/Shift+Enter vào tooltip, Gửi màu emerald | **Đã sửa** | `chat/composer.rs` (`MIN_LINES` 2, `KEY_HINT` → `.help`), `components/composer_frame.rs` (padding), `components/icon.rs` (Primary = accent) | `t20_composer_is_taller_with_short_placeholder_and_accent_send`, test T13 cũ |
| 4 | Sidebar ít meta: bỏ "Sắp có", "Ghim", số đếm/giờ trên mọi dòng, bỏ nhãn "Cá nhân"/"Groups"; dòng icon+nhãn; thread = avatar + tên + chấm trạng thái, meta chỉ khi hover/chọn; mục disabled mờ + tooltip; ô tìm viền mảnh; chọn = pill bo | **Đã sửa** | `apps/desktop/src/sidebar/view.rs` (`action_row`, `search`), `components/thread_row.rs` (meta `group_opacity`) | `t20_sidebar_has_no_section_labels_or_soon_tags`, `t20_thread_meta_rests_hidden_unless_selected_or_hovered`, `t19_sidebar_uses_kit_rows_and_icon_actions` (cập nhật) |
| 5 | Header thread: tab chữ phẳng, cùng hàng; bỏ "Dữ liệu mô phỏng" khỏi header | **Đã sửa** | `components/tab_bar.rs` (mới), `shell/header.rs`, `components/breadcrumb.rs` (`crumb`) | `t20_flat_tabs_keep_tablist_semantics_and_wrap_on_narrow_panels` |
| 6 | Tin bot: bỏ nhãn "Hoàn tất"; dòng tool thành "Đã dùng N công cụ ›" thu gọn màu phụ; footer caption 11/16 phụ | **Đã sửa** | `chat/view.rs` (`tools`, status ẩn khi Completed), `chat/state.rs` (`tools_open`) | `t20_finished_reply_has_quiet_status_and_collapsible_tools`, `all_seven_protocol_fixtures_project_into_headless_chat` (cập nhật) |
| 7 | Status bar thành footer của content panel, caption phụ | **Đã sửa** | `shell/view.rs` (`status_bar`, ghi chú "Dữ liệu mô phỏng" chuyển vào đây) | `t20_status_bar_is_inside_the_content_panel` |
| 8 | Token: reading 14/22, UI 13/20, caption 11/16, lưới 4px; không hardcode hex/px trong view; thiếu token thì thêm tối thiểu và ghi audit mục 4 | **Đã sửa** | `crates/design-system/src/lib.rs` (`size::USER_BUBBLE` 560, `TAB_INDICATOR` 2, `CAPTION_ICON` 12, `PANEL_INSET` 8), `docs/ui/design-system-audit.md` mục 4 | `t20_type_scale_reading_ui_caption`; quét `rg` không còn hex trong view đã đổi |

Lỗi phát hiện từ ảnh và đã sửa trong T20: nền của pane `main` vẽ đè viền trái/phải của content panel (thấy rõ ở HC). Panel giờ đệm đúng bằng độ dày viền; assert mới trong `t20_content_is_an_inset_rounded_panel_without_titlebar_band` đỏ khi bỏ bản sửa, xanh khi có.

## Assert UI cũ đã đổi (kèm lý do, ghi trong comment ở test)

- `chat/tests.rs` (`all_seven_protocol_fixtures_…`): run Completed không còn chữ "Hoàn tất" nhìn thấy; element `run-status-0` vẫn giữ label "Hoàn tất" (role status, live region) cho trình đọc màn hình. Đã dừng/Lỗi vẫn hiện chữ.
- `chat/tests_composer.rs` s4_2: chiều cao một dòng = viewport / `MIN_LINES` (composer nghỉ ở 2 dòng).
- `slice_tests.rs` s5_9: mép phải inspector so với `panel-body` (inspector nằm trong panel, không còn sát mép cửa sổ).
- `shell/tests.rs`: s1_1 dùng `content-header` thay `titlebar`; test titlebar cũ thay bằng `window_controls_stay_clear_of_sidebar_top_and_panel_header` (đèn giao thông giờ nằm trên sidebar).
- `shell/tests_t19.rs`: giới hạn nút trong `content-header`; sidebar không còn `groups-header`/`personal-header`, Tạo group/Thread mới là dòng icon+nhãn; màu nền đọc từ `content-panel`.

## So sánh với demo (ảnh ghép)

Đã giống về cấu trúc: sidebar hoà nền, panel bo inset, breadcrumb + tab phẳng trên header, cột đọc giữa, bubble user bên phải, dòng "Đã dùng N công cụ ›", composer hai tầng, footer trạng thái trong panel.

Khác biệt còn lại (không thuộc 8 điểm hoặc ngoài phạm vi slice 1):
- Nội dung fixture ngắn (một câu trả lời), demo có markdown/code block dài; renderer markdown đầy đủ chưa có trong slice 1.
- Toolbar composer của demo có chọn agent/model/effort; Emza chỉ có Đính kèm (disabled) và "Context: Unknown".
- Demo có "Thought for 4s" và chỉ số token/chi phí trên header; Emza không hiển thị chi phí chưa kiểm chứng.
- Sidebar Emza vẫn có heading project, nhóm `# general`/`# research` và các mục Inbox/My Work/Calendar (disabled), nên dày hơn danh sách session của demo.

## Chưa kiểm chứng

- Vị trí đèn giao thông trên cửa sổ macOS thật (test dùng inset của cửa sổ thật: 76; `--chrome` vẽ đèn theo mô hình macOS 26 của Rune).
- ~~Chế độ rail (cửa sổ < 800): đèn giao thông đè lên góc trái trên viền panel~~ → đã sửa ở T20-fix (mục trên).
- VoiceOver đọc trạng thái "Hoàn tất" ẩn; IME trên bàn phím thật; bàn phím trên cửa sổ thật.
- Focus ring của ô tìm nằm ở input bên trong, không ở cả hộp viền.
- Ảnh là render offscreen `--snap`, không phải capture cửa sổ thật.
- Chưa có review độc lập (đề xuất Dev-6).
