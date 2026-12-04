# M2-T25 POC: `SplitView` của kit Rune có đỡ được shell của Emza không (TL, 2026-12-02)

Kit pin rev `71add23`. POC là test headless `apps/desktop/src/shell/tests_t25_poc.rs` (10 test), gọi kit qua `emza_design_system::kit` (`kit::shell::{SplitView, PaneState, SidebarToggle, SidebarPeek, Toolbar}`). Lệnh: `cargo test -p emza-desktop --bin emza-desktop poc_ --offline --locked -- --nocapture`, exit 0, 10/10 ([log](poc-tests.log)).

**Kết luận: dùng `SplitView` cho khung shell, ba cách ghép theo layout. Rail và drawer giữ tự vẽ (GAP-12, GAP-09). Hai điểm lệch cần TL/PO chốt: dải titlebar của kit cố định 48 pt (Emza đang 44), và cạnh viền HC còn 1 pt (Emza 2 pt).**

Chỉ kiểm headless/offscreen: toạ độ đèn giao thông lấy từ mô hình `Chrome::traffic_light_rects` của Rune (macOS 26), chưa nhìn trên cửa sổ macOS thật.

## Bảng trạng thái layout

| Trạng thái | App hiện tại | Kit làm được? | Bằng chứng (test POC) |
|---|---|---|---|
| Sidebar mở, rộng ≥ 800 | dock tự vẽ + tay nắm | **Có**: `SplitView::sidebar` + `toolbar_in_panel()` + `titlebar_inset(cx.titlebar_inset())`. Hàng titlebar của sidebar chừa đèn, nút thu gọn của kit (`SidebarToggle::in_header`) nằm cuối hàng đó, thẻ main bắt đầu ngay sau sidebar, không phần tử vẽ nào đè vùng đèn | `poc_docked_split_view_keeps_the_lights_clear` |
| Thu gọn (≥ 800) và 560–800 | rail 48 pt, rộng bằng đèn (T20-fix) | **Không có rail**. Ghép: rail tự vẽ (`GAP-12`) rộng `rail_width(inset)` đặt cạnh `SplitView` không có sidebar, `titlebar_inset(0)`, `hide_sidebar_toggle()`. Thẻ main cách rail đúng `PANEL_INSET` (8), đèn nằm trên rail, không phần tử vẽ nào đè đèn. `PaneState` đóng = thu gọn | `poc_rail_beside_a_sidebarless_split_view_keeps_the_lights_clear` |
| Drawer < 560 | drawer bấm mở, modal | **Không có** (`GAP-09`). `SplitView` không sidebar và không `toolbar_in_panel`: dải 48 pt nằm trên nền cửa sổ (giống header nâng lên của T20-fix), đèn nằm giữa dải, thẻ main bên dưới. Drawer giữ tự vẽ (`modal`, Esc đóng, `focus_return`) như hiện nay | `poc_narrow_window_puts_the_band_on_the_window_background` (420 và 540) |
| Inspector nổi < 1100 | overlay modal | **Không có** (`GAP-09`). Kit chỉ có inspector dock. Dưới 1100 bỏ pane inspector khỏi `SplitView`, overlay tự vẽ bên trong main như hiện nay | không cần test riêng; hành vi hiện có giữ nguyên |
| Inspector dock ≥ 1100, ⌘⇧I | tay nắm tự vẽ | **Có**: `.inspector(&PaneState::new(360).range(320, 480).collapsed(), ..)`, ⌘⇧I thành `PaneState::set_open`, thẻ main nhường chỗ | `poc_inspector_opens_through_pane_state` |
| Fullscreen | shell dịch xuống `insets.top` | **Có**: `titlebar_inset` = 0, không còn đèn để chừa. Phần dịch xuống theo `insets.top` (menu bar hiện ra) vẫn là `pt` của gốc shell, không phụ thuộc kit | `poc_titlebar_inset_tracks_the_chrome_insets` (fullscreen = 0) |
| Kéo cửa sổ, double-click zoom | vùng `titlebar-drag` tự vẽ | **Có**: dải toolbar và hàng titlebar của sidebar đều `window_drag`, double-click ra `TitlebarAction::DoubleClick`, nút trong dải giữ press | `poc_band_drags_and_double_clicks` |
| Peek khi hover | không có | **Có nhưng chỉ hover**: dừng chuột ở mép trái thì sidebar nổi vào (`PaneState::is_peeking`). Không bấm hay chạm được nên không thay drawer (`GAP-09`) | `poc_peek_is_hover_only` |

## Các câu hỏi con

| # | Câu hỏi | Kết quả |
|---|---|---|
| 1 | `cx.titlebar_inset()` headless có theo `set_chrome_insets(..).leading`? | **Không tự theo.** `Cx::titlebar_inset` là giá trị riêng (`Runtime::set_titlebar_inset`), cửa sổ thật đặt cả hai cùng `leading` (`window/chrome.rs`). Test lights của shell phải gọi thêm `r.set_titlebar_inset(insets.leading)` ngoài `set_chrome_insets`, nếu không chúng chạy với inset 0 và không kiểm đường kit |
| 2 | Vùng đèn không bị panel/header che | Đạt ở cả ba cách ghép (docked, rail, drawer), vùng đèn = nút + 4 pt, giống `tests_lights.rs` |
| 3 | Prefs độ rộng map vào `PaneState::range`? | **Có.** `range(200, 360)` cho sidebar, `range(320, 480)` cho inspector, `with_width(saved)` kẹp vào dải; double-click tay nắm về mặc định 260/360. Kit không có callback "thả tay": app lưu prefs khi `!is_resizing()` (so sánh trong `poll`). **Hành vi mới:** kéo tay nắm xuống dưới nửa mức tối thiểu (100 px sidebar, 160 px inspector) thì pane đóng và giữ nguyên độ rộng (kiểu AppKit); map tự nhiên sang rail / đóng inspector. `poc_pane_state_maps_the_prefs_ranges_and_collapses_on_a_deep_drag` |
| 4 | Tay nắm | `grip_tab_stop(true)`, `grip_step(16.0, 64.0)` (khớp `KEY_STEP` 16), `grip_labels` tiếng Việt; ←/→ đổi 16, Shift 64, Home về mặc định, End về tối đa. **Đổi key và role:** `sidebar-resize`/`inspector-resize` role `button` thành `sidebar-grip`/`inspector-grip` role `separator` (có `range_value`). Test hiện có phải đổi key; xem `review.md` mục T25 |
| 5 | ⌘⇧I | Qua `PaneState::set_open`, inspector bắt đầu `.collapsed()` |
| 6 | Hình ảnh / HC | Preset kit (`k.c.bg_deep = sidebar`, `bg_base = window`, `border_muted = border`, `radius.lg = radius::XL`) cho đúng nền, thẻ main radius 12, viền đúng màu. **Còn lệch:** thẻ của kit vẽ cứng viền 1 pt; HC của Emza là 2 pt. Màu HC giữ nguyên (đủ 7:1) nên đọc vẫn rõ, nhưng nét mảnh hơn. `poc_visuals_match_emza_except_the_hc_edge_width` (dark, light, HC dark) |
| 7 | Chiều cao dải | **48 pt, không đổi được** (`TOOLBAR_HEIGHT` là `pub const` dùng nội bộ; có cả khi không gắn toolbar). Header của Emza (`docs/ui/workspace.md`: "Header 44") thành 48, `TITLEBAR_H` 52 → 56, toạ độ đèn y 23 → 25 (kit: `(16, 8 + (48 - 14) / 2)` khi `toolbar_in_panel`). `tests_lights.rs` dùng hằng `TITLEBAR_H`/`TRAFFIC_LIGHTS` nên assert rail giữ nguyên |
| 8 | Nút thu gọn của kit | Mặc định hiện ⇧⌘B và nhãn tiếng Anh. Dùng `SidebarToggle::new().in_header().shortcut("").labels("Mở thanh bên", "Thu gọn thanh bên")`: không hiện phím chưa nối. Nối ⇧⌘B (`kit::shell::is_sidebar_toggle`) là phím tắt mới, chưa làm |

## Việc POC không đo
- Chi phí frame của `SplitView` (animation lò xo) so với bản tự vẽ: chưa đo; `snap` ghi frame cpu trong `snap-commands.log`.
- Cửa sổ macOS thật, trackpad, fullscreen thật, VoiceOver đọc `separator` có `range_value`: BLOCKED-USER.
