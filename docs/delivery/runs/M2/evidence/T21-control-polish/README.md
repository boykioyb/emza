# Evidence M2-T21: control polish lần 3 (TL, 2026-12-02)

Phản hồi của chủ dự án sau T20: "UI vẫn chưa đạt nhìn quá thô", kèm 2 ảnh chụp cửa sổ thật @2x (composer + footer, popover Cài đặt, light). PO giao 10 điểm a–j. Mỗi control được so với demo Rune rev `71add23` cùng tỉ lệ @2x: `demo/opencode/session-bottom.png` cho composer và footer, `demo/settings-light.png` / `settings-dark.png` cho Cài đặt. Control dựng bằng preset của kit (`popover`, `SegmentedControl`, `Switch`, `IconButton`) qua `emza_design_system::kit`, không vẽ tay. Làm trên `main`, không commit.

## Kết quả nhanh

- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`. Mọi gate 0 (fmt, check, clippy, test, doctest, check-architecture, check-graph, cargo-deny). Test: 328 pass / 0 fail / 1 ignored; riêng `emza-desktop` 131 pass + 1 ignored, `emza-design-system` 56 pass ([ci-local.log](ci-local.log)).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 kịch bản daemon thật + mock provider ([dev-desktop-check.log](dev-desktop-check.log)).
- 13 test headless mới:
  - `apps/desktop/src/shell/tests_t21.rs`: 7 test.
  - `crates/design-system/src/components/tests.rs`: 6 test `t21_*`.
- 1 assert UI cũ được đổi, có ghi lý do (xem mục "Assert đã đổi").
- 12 ảnh `--snap` @2x 1440x900, mỗi ảnh có cây a11y `.tree.txt`, ở thư mục [snaps/](snaps/). Lệnh ở [snap-commands.log](snap-commands.log), 12/12 exit 0.
  - 3 theme: dark, light, HC dark.
  - 4 cảnh: chat đã trả lời, Cài đặt mở, ⌘K mở, inspector mở.
- Ảnh ghép [trước | sau | demo], ở thư mục [composites/](composites/):
  - [composer-before-after-demo.png](composites/composer-before-after-demo.png): 4 hàng là owner light, app light, app dark, demo opencode. Cùng crop 1706x320 @2x.
  - [settings-before-after-demo.png](composites/settings-before-after-demo.png): 4 cột là owner light, app light, app dark, demo `settings-light.png`.
  - [footer-before-after-demo.png](composites/footer-before-after-demo.png): footer theo dải.
- Script tái tạo ảnh: [scripts/snap.sh](scripts/snap.sh), [scripts/compose.sh](scripts/compose.sh). Chạy từ gốc repo bằng `bash`, sau `cargo build -p emza-desktop`.

## Bảng a–j

| # | Yêu cầu | Trạng thái | File chính | Test / ảnh |
|---|---|---|---|---|
| a | Composer: fill nhạt (hoặc bằng panel), viền 1px, radius 16, không shadow | **Đã sửa** | `crates/design-system/src/components/composer_frame.rs` (`Theme::field`, `Theme::hairline`, `radius::XXL`, không elevation), `crates/design-system/src/theme.rs` (`field`, `hairline`) | `t21_composer_frame_is_a_flat_field_with_a_hairline` (2 theme); ảnh ghép composer |
| b | "Context: Unknown ⓘ" thành 1 chip caption màu secondary | **Đã sửa** | `crates/design-system/src/components/unknown.rs` (`UnknownValue::caption_chip`), `apps/desktop/src/chat/composer.rs` | `t21_context_chip_is_one_caption_line_with_unknown` (1 dòng, cùng cỡ caption, màu secondary, giữ chữ "Unknown", không còn glyph ⓘ). Tooltip lý do thấy trong cây a11y `snaps/light-chat.tree.txt` (`help` của `composer-context`), test chưa assert |
| c | Gửi disabled: nhỏ, fill neutral muted, mũi tên secondary; emerald chỉ khi bật | **Đã sửa** | `crates/design-system/src/components/icon.rs` (Primary disabled = `Theme::muted_control`, không sheen/shadow/dim), `theme.rs` (`muted_control`) | `t21_send_is_muted_when_disabled_and_accent_only_when_enabled` (2 theme, 28x28); assert đổi trong `chat/tests_t20.rs` |
| d | Kẹp giấy 16, màu secondary, thẳng hàng toolbar | **Đã sửa** | `components/icon.rs`: glyph Ghost = `theme.text_secondary`; Ghost disabled không bị kit dim 50%, bỏ overlay hover/press. `icons.rs` sinh lại với stroke 1.5 (`scripts/gen-lucide-icons.py`) | `t21_attach_glyph_is_16` (glyph 16, nút 28, canh giữa); `t21_disabled_attach_is_secondary_ink_and_inert` (layer opacity 1, ink secondary, không focus, không hover). Kiểm ngược: dùng nút Ghost đang bật thì assert hover đỏ |
| e | Footer: icon folder + caption 11/16 secondary, cách mép bằng padding panel | **Đã sửa** | `crates/design-system/src/components/status_bar.rs` (glyph `FOLDER`, key `status-folder`), `assets/lucide/folder.svg`, `icons.rs` | `t21_status_bar_has_folder_glyph_and_panel_padding`; [footer-before-after-demo.png](composites/footer-before-after-demo.png) |
| f | Popover Cài đặt: nền nổi sáng, viền mảnh, shadow mềm, radius 8–10, neo dưới nút Cài đặt góc phải header | **Đã sửa** | `apps/desktop/src/shell/view.rs` (`settings`: `kit::popover::anchored(.., "settings-open", Placement::BottomEnd, XS)`), `crates/design-system/src/kit.rs` (`popover_surface` = `popover::raised` + viền HC), `lib.rs` (`size::POPOVER` 320) | `t21_settings_is_a_raised_popover_under_the_settings_button` (dưới nút XS, mép phải trùng nút, rộng 320, radius `LG`, fill `surface_raised`, có viền) |
| g | Segmented cao 28, chữ 13, lựa chọn rõ | **Đã sửa** | `kit.rs` (`segmented`: height 28, padding_x 12, radius `MD`, inset 2), `view.rs` (`SegmentedControl::fit`) | `t21_segmented_is_28_tall_with_13pt_text_and_a_clear_selection` |
| h | "Tương phản cao": setting row, nhãn 13 primary bên trái, toggle phẳng bên phải (track rõ, knob trắng phẳng) | **Đã sửa** | `view.rs` (`setting_row` + `Switch::flat().hide_label().control_size(Small)`; cả hàng là `role("switch")`), `kit.rs` (`switch`: không sheen/knob depth, viền track khi tắt, knob trắng ở cả 2 theme) | `t21_high_contrast_is_a_setting_row_with_a_flat_switch` (bố cục, knob trắng, track tắt có viền, bấm switch → bật `bg_accent`, bấm nhãn → tắt) |
| i | Tiêu đề section thành caption secondary; Reduced motion thành dòng chỉ đọc "Giảm chuyển động · Theo hệ thống"; bỏ câu "Các mục cài đặt khác chưa có trong bản này." | **Đã sửa** | `view.rs` (`section_title`, dòng `settings-motion-row`; hệ thống đang bật thì ghi "Theo hệ thống · đang bật") | `t21_settings_spacing_and_section_captions`, `t21_motion_is_a_read_only_row_and_no_filler` |
| j | Lưới 4px: padding 16, khoảng cách section 16, trong section 8 | **Đã sửa** | `view.rs` (`padding(space::LG)`, `gap(space::LG)`, section `gap(space::SM)`) | `t21_settings_spacing_and_section_captions` (đo rect thật) |

## Rà các control khác (sửa thêm)

| Control | Thấy gì | Trạng thái | File / test |
|---|---|---|---|
| ⌘K palette | Vẫn dùng hộp xám `elevated` + viền dày, đúng kiểu chủ dự án chê ở Cài đặt. Tiêu đề nhóm "Chuyển thread" là chữ muted thường | **Đã sửa:** cùng `popover_surface` với Cài đặt; tiêu đề nhóm là caption secondary | `view.rs` (`overlay_box`, palette); `t21_palette_uses_the_popover_surface_and_a_caption_title` |
| Inspector dock | 2 đường kẻ sát nhau: divider của tay kéo resize cạnh viền trái inspector | **Đã sửa:** tay kéo không vẽ gì, chỉ còn viền inspector | `view.rs` (`handle`); `t21_docked_inspector_has_a_single_edge` |
| Hover actions (Sao chép / Thử lại / Xem run) và icon header (⌘K / Inspector / Cài đặt) | Glyph dùng `icon_muted` của kit (#727377 light), nhạt hơn chữ secondary cạnh đó | **Đổi theo (d):** mọi glyph Ghost dùng `theme.text_secondary`, đồng bộ với `Icon`, chip caption và footer | `components/icon.rs`; snap chat/inspector |
| Tabs header thread | Tab chữ phẳng từ T20, gạch dưới accent | Không đổi | Test T20 vẫn xanh |
| Dòng sidebar | Pill chọn, meta ẩn khi nghỉ (T20) | Không đổi | Test T19/T20 vẫn xanh |

## Assert đã đổi (có lý do)

- `apps/desktop/src/chat/tests_t20.rs`, test `t20_composer_is_taller_with_short_placeholder_and_accent_send`:
  - **Assert cũ:** nút Gửi luôn là emerald, kể cả khi draft rỗng.
  - **Lý do đổi:** yêu cầu (c) muốn emerald chỉ khi Gửi dùng được.
  - **Assert mới:** draft rỗng thì fill = `muted_control`. Có chữ và runtime đã kết nối thì fill = `accent` và nút focus được. Fill có chuyển tiếp nên test chờ 30 frame trước khi đo.
  - Lý do đã ghi trong comment của test.

## Quyết định nhỏ

- **Nhãn segmented "Theo hệ thống" → "Tự động".**
  - Lý do: ở bề rộng 320 với `.fit()` (3 cột bằng nhau), "Theo hệ thống" bị cắt chữ.
  - "Tự động" khớp "Auto" của demo `settings-light.png`; test kiểm nhãn không bị cắt.
  - Chữ "Theo hệ thống" vẫn dùng ở dòng Giảm chuyển động.
- **Popover rộng 320** (token `size::POPOVER`), nhỏ hơn 360 trước đây; không còn số px trong view.
- **Knob switch trắng ở cả light lẫn dark.**
  - Palette của kit để knob = màu chữ, nên ở light knob ra màu đen.
  - Preset `kit::switch` ghi đè thành `white`, giống demo Rune và NSSwitch.
- **Ghost disabled không dim (d).**
  - Kit mặc định dim 50% nên kẹp giấy thành vệt mờ. Giờ nút disabled giữ ink secondary, không hover/press, ra khỏi thứ tự Tab, tooltip ghi lý do "Chưa có trong bản này", và cây a11y vẫn báo `states: ["disabled"]` (`snaps/light-chat.tree.txt`).
  - **Đánh đổi:** nhìn bằng mắt, nút disabled giống nút Ghost đang bật. Hiện chỉ có kẹp giấy là Ghost disabled.

## Còn khác demo / chưa đạt

- **Popover dark:** `surface_raised` chỉ sáng hơn nền cửa sổ một chút, nên phần tách khỏi nền chủ yếu dựa vào viền mảnh và shadow. Light và HC rõ.
- **Bố cục Cài đặt khác demo.** Demo Cài đặt là trang có nhóm dòng dạng card. Emza là popover theo yêu cầu (f), không có card nhóm.
- **Toolbar composer khác demo.** Demo có selector Build/model/High. Slice 1 chỉ có chip Context và nút Đính kèm disabled, nên toolbar thưa hơn demo.
- **Số px cũ trong `overlay_box`** (`view.rs:602`, `:613`: 420/32/200/64). Các số này có từ trước T21, chưa chuyển sang token; xem finding T21-F01 trong review.

## Chưa kiểm chứng

- Tất cả ảnh "sau" là `--snap` render offscreen của Rune, **chưa** chụp trên cửa sổ macOS thật. Chủ dự án cần chạy lại `scripts/dev-desktop.sh` và so với 2 ảnh đã gửi.
- Shadow và độ trong của popover trên compositor thật.
- Hover thật của chuột trên nút disabled; headless đã kiểm tiến trình hover = 0.
- VoiceOver đọc hàng "Tương phản cao" là switch.
- Chưa có review độc lập (đề xuất Dev-6).
