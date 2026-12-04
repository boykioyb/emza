# Rune kit gap audit (M2-T24, TL, 2026-12-02)

Quét toàn bộ `apps/desktop/src` và `crates/design-system/src` (trừ file test) để biết chỗ nào đang tự vẽ, chỗ nào đã dùng kit, và component kit nào thay được. Quy định nền: ADR-0017. Tra cứu component: `docs/ui/rune-kit-catalog.md`. Kit pin rev `71add23`.

File này có hai khối máy đọc (`kit-gaps`, `kit-baseline`) do `cargo xtask check-ui-kit` dùng. Sửa hai khối đó cùng diff với code.

## 1. Tổng quan

| Chỉ số | Giá trị | Cách đếm |
|---|---|---|
| Thành phần đang tự vẽ toàn phần | **6** sau T31 (T24: 23): #3, 4, 7, 11, 12, 18 | Bảng mục 3, cột "Hiện tại" = Tự vẽ |
| Thành phần lai (khung tự dựng, control bên trong là kit) | **3** sau T31 (T24: 8): #15, 34, 37 | Cột "Hiện tại" = Lai |
| Đã là kit (đã migrate hoặc vốn là kit) | **26** sau T31 (T24: 4) | Cột "Hiện tại" = Kit |
| Giữ core Rune / khác | #19 transcript (core), #6 (giữ), #38 trang demo | #35 toast đã là kit từ T30 |
| Dòng code guard bắt được | **0 dòng (khối `kit-baseline` rỗng)** sau T31 (T30: 2 dòng; T29: 3; T28: 4; T27: 8; T26: 10; T25: 13; T24: 26 dòng / 12 file): `hand-role` 17 → 0, `abs-overlay` 4 → 0, `hand-modal` 3 → 0, `raw-text-input` 2 → 0, `hand-scrim` 0 | `cargo xtask check-ui-kit`, khối `kit-baseline` mục 5 |
| Gap kit không có | **14** (`GAP-01` … `GAP-11` ở T24, `GAP-12`, `GAP-13`, `GAP-14` ở T25, chờ TL duyệt) | Mục 4 |

Guard chỉ bắt được control/overlay tự dựng (role tương tác, modal, overlay tuyệt đối, ô nhập thô). Component chỉ vẽ chữ và khung (bubble, breadcrumb, status bar) không có pattern để grep, nên được theo dõi bằng bảng mục 3 và review (checklist `docs/engineering/review-checklist.md`).

## 2. Cách đọc bảng

- **Hiện tại:** Tự vẽ = dựng bằng `row/col/el/text` + style tay; Lai = khung tự dựng nhưng control bên trong là kit; Kit = đã dùng component kit.
- **Effort:** S ≤ nửa ngày, M 1–2 ngày, L > 2 ngày (gồm test và ảnh evidence).
- **Rủi ro** chỉ ghi các rủi ro brief yêu cầu theo dõi: IME (T13), traffic lights (T20-fix, `shell/tests_lights.rs`), `live_source`, `safe_error`, phím tắt; cộng rủi ro riêng nếu có.
- **Lát:** lát migrate ở `docs/delivery/runs/M2/plan.md` mục "T24 → kế hoạch migrate".

## 3. Bảng gap

### 3.1 Shell, sidebar, header (lát T25)

| # | Thành phần Emza | File | Hiện tại | Kit thay thế | Effort | Rủi ro |
|---|---|---|---|---|---|---|
| 1 | Khung 3 cột + tay nắm đổi độ rộng sidebar/inspector | `apps/desktop/src/shell/view.rs:80-95`, `:619-649` (`handle()`, `role("button")`, `on_key`/`on_drag`) | Kit (T25): `SplitView` + `PaneState`; rail `GAP-12`, drawer và inspector nổi `GAP-09` | `SplitView` + `PaneState` (độ rộng px, kẹp `range`, grip có phím `grip_step`, nhãn `grip_labels`) | L | Traffic lights: `SplitView::titlebar_inset`, `SidebarToggle::past_lights` phải giữ đúng vị trí T20-fix (`tests_lights.rs`). Prefs px 320–480 cho inspector phải map vào `PaneState::range`. Region label cố định "Sidebar"/"Inspector" (`GAP-07`). Phím ⌘⇧I |
| 2 | Vùng kéo cửa sổ trên cùng | `shell/view.rs:69-75` (`.absolute` + `window_drag`) | Kit (T25): dải toolbar và hàng titlebar của `SplitView`; lề quanh thẻ `GAP-13` | `SplitView::titlebar_inset` / `WindowTitlebar` | M | Traffic lights, double-click zoom (T20-fix) |
| 3 | Drawer sidebar (< 800 pt) | `shell/view.rs:108-113` (`.absolute` + `.modal`) | Tự vẽ (T25), `GAP-09` | `SplitView::sidebar_peek` chỉ mở theo hover; drawer bấm mở không có (`GAP-09`) | M | Esc, focus return về nút drawer, phím tắt |
| 4 | Inspector nổi (< 1100 pt) | `shell/view.rs:178`, `:597-610` (`.absolute` + `.modal` + `focus_return`) | Tự vẽ (T25), `GAP-09` | `SplitView::inspector` không có chế độ nổi (`GAP-09`); POC trong T25 | M | Focus return về `message-list`/nút gọi; phím ⌘⇧I |
| 5 | Header panel (breadcrumb + tab + nút ⌘K/Inspector/Cài đặt) | `shell/view.rs:298-412`, `shell/header.rs` | Kit (T25): `Toolbar` + `SegmentedControl::as_tabs`; `Breadcrumb` của DS (`GAP-10`) | `Toolbar` (`leading`/`center`/`trailing`/`title`) + `TabStrip` hoặc `SegmentedControl::as_tabs` | M | Traffic lights (header chừa `chrome_insets`); phím ⌘K, ⌘⇧I, ⌘, trong tooltip |
| 6 | DS `TabBar` (tab Chat/Tasks/…) | `crates/design-system/src/components/tab_bar.rs:31`, `:58` (`role tablist/tab`) | Đã xoá (T25): `TabBar` → `SegmentedControl::as_tabs` | `TabStrip` + `TabItem` hoặc `SegmentedControl::as_tabs` | S | Key `segment{i}` mà test T19–T21 dùng |
| 7 | DS `Breadcrumb` | `components/breadcrumb.rs` | Tự vẽ (T25 giữ), `GAP-10`, đặt trong `Toolbar::leading` | Kit không có breadcrumb; dùng `Toolbar::title` (`GAP-10`) | S | Không |
| 8 | Dòng sidebar (Inbox/My Work/Calendar, Tạo group, Thread mới, nhóm, Cài đặt) | `sidebar/view.rs:50-60`, `:65-87`, `:222-232`; `shell/view.rs:500-510` | Kit (T25): `Sidebar` + `SidebarRow` | `Sidebar` + `SidebarSection`/`SidebarHeader::on_toggle` + `SidebarRow::on_select` | M | Mô hình phím: kit là một Tab stop + mũi tên (`focus_follows`), S2-3 hiện là nhiều Tab stop. Cần Design/BA-1 chốt lại S2-3 trước khi đổi |
| 9 | Ô tìm kiếm sidebar | `sidebar/view.rs:89-113`, `:369-389` (`text_input` thô trong khung viền tay) | Kit (T25): `TextInput` + `leading_icon` + `clear_button` | `TextInput::new(..).leading_icon(SEARCH).clear_button()` | S | IME tiếng Việt trong ô tìm (T13); Esc xoá |
| 10 | DS `ThreadRow` | `components/thread_row.rs` (đã xoá ở T31) | Kit (T25); T31: DS `ThreadRow` đã xoá, dữ liệu hàng chuyển sang `apps/desktop/src/sidebar/row.rs` | `SidebarRow` (`subtitle`, `badge`, `status` Unread/Busy/Attention, `avatar`) | S | Chiều cao dòng theo density |
| 11 | DS `Avatar` | `components/avatar.rs` | Tự vẽ (T25 giữ), `GAP-03`, cắm vào `SidebarRow::avatar` | Không có (`GAP-03`); cắm vào `SidebarRow::avatar` | S | Không |
| 12 | Skeleton đang tải | `shell/view.rs:437-449` | Tự vẽ (T25 giữ), `GAP-10`, tĩnh (S1-6) | Không có skeleton (`GAP-10`); thay được bằng `Loader` + chữ | S | Reduced motion (S1-6) |
| 13 | Trạng thái trống | `shell/view.rs:513-530` | Kit (`Button`), phần chữ là text | Giữ | – | Không |

### 3.2 Chat và composer (lát T26)

| # | Thành phần Emza | File | Hiện tại | Kit thay thế | Effort | Rủi ro |
|---|---|---|---|---|---|---|
| 14 | Ô soạn tin | `apps/desktop/src/chat/composer.rs:56-70`, `:99` (`text_input` + `auto_grow` của core) | Kit (T26): `TextArea::plain` + `auto_grow`; khung vẫn là DS `ComposerFrame` (#15) | `TextArea::new(&draft).plain().auto_grow(2, 8)` + `on_edit`/`on_submit`; kit bọc đúng `rune::text_input` + `auto_grow` | M | **IME T13**: Enter khi đang gõ dấu không được gửi. Kit có test commit IME cho `TextArea::plain` nhưng chưa có test preedit/candidate. Giữ key `chat/composer/composer-input` cho focus và test |
| 15 | DS `ComposerFrame` | `components/composer_frame.rs` | Lai (T26): `ComposerFrame` còn là khung của `TextArea::plain`; T31 giữ làm khung của Emza (không có hit guard) | Khung của `TextArea` (bỏ `plain`) + `trailing` cho toolbar | M | Focus ring, density |
| 16 | Markdown tự viết | `chat/format.rs` (parser đoạn văn + bảng) | Kit (T26): `Markdown` (feature `markdown`); `chat/format.rs` đã xoá | `Markdown` (feature `markdown`): `streaming`, `selectable`, `copy_source`, bảng, code block | M | Link: `on_link` phải đi qua policy mở ngoài, không tự mở. `rune-highlights` thêm chi phí build (chưa đo) |
| 17 | DS `StreamText` | `components/stream_text.rs` (đã xoá ở T31) | Kit (T26): `Markdown::streaming`; T31: DS `StreamText` đã xoá | `Markdown::streaming(true)` | S | `live_source`: delta stream phải giữ batch như cũ |
| 18 | DS `MessageBubble` | `components/message_bubble.rs` | Tự vẽ | Không có (`GAP-01`); bên trong dùng `Markdown` | S | Không |
| 19 | Transcript ảo hoá, bám đáy | `chat/view.rs:23-84` (`virtual_rows` + `ScrollSpec::stick_bottom`) | Core Rune | Không có trong kit (`GAP-02`); giữ core | – | `live_source` append-only |
| 20 | Dòng "Đã dùng N công cụ" mở/đóng | `chat/view.rs:261-296` (`role("button")` + `expanded`) | Kit (T26): `Collapsible::ghost` | `Collapsible::new(title, open).ghost()` | S | Key `run-tools-{id}` trong test T20 |
| 21 | Khung lỗi run | `chat/view.rs:176-195` (radius + border danger) | Kit (T26): `Card::accent(danger)`, chỉ mã và câu đã map | `Card::new().accent(..)` hoặc `Note` | S | **safe_error**: chỉ hiện mã + câu đã map, không lộ payload |
| 22 | DS `RunFooter` | `components/run_footer.rs:27` (`role button`) | Kit (T26): `Button` (`GhostMuted`, Small), giữ "Unknown" | Kit `Button` (`GhostMuted`) bọc nội dung, `RollingText` cho thời gian nếu cần | S | Phải giữ "Unknown" khi provider không báo (quy tắc Unknown của dự án) |
| 23 | Chip "Context: Unknown" | `chat/composer.rs:71-93`, DS `unknown.rs` | Kit (T26): `Badge` (Subtle) + tooltip lý do, `GAP-08` cho khái niệm Unknown | Không có khái niệm Unknown (`GAP-08`); dựng trên `Badge` (`Subtle`) + `Tooltip` | S | Không được bịa số |
| 24 | Hover actions, nút Tin mới, Gửi/Dừng | `chat/view.rs:314-360`, `:86-98`; `composer.rs:134-179` | Kit (`IconButton`, `Button`) | Giữ | – | Phím Enter/Esc |

### 3.3 Inspector (lát T27)

| # | Thành phần Emza | File | Hiện tại | Kit thay thế | Effort | Rủi ro |
|---|---|---|---|---|---|---|
| 25 | Thanh tab Inspector | `apps/desktop/src/inspector/view.rs:144-170` (`role("tablist")`) + DS `InspectorTab` (`inspector_tab.rs:22`, `role tab`) | Kit (T27): `SegmentedControl::as_tabs`; DS `InspectorTab` đã xoá | `SegmentedControl::as_tabs` hoặc `TabStrip` | S | Thứ tự Tab (T19), phím mũi tên |
| 26 | Timeline, raw event, chi tiết tool | `inspector/view.rs:242-345` (kit `Button` cho từng dòng, mở/đóng bằng nút) | Kit (T27): `Collapsible` cho chi tiết tool; dòng timeline/raw giữ kit `Button` (kit `List` là danh sách chọn có ô tìm, không phải log); `GAP`: không | `List`/`ListItem` cho dòng chọn được, `Collapsible` cho chi tiết | M | **safe_error**/raw JSON: chỉ hiện `SafeEvent` đã lọc; copy JSON giữ nguyên |
| 27 | Overview (metric, timing) | `inspector/view.rs:183-240` | Kit (T27): `Card` + `Divider`; giá trị Unknown theo `GAP-08` | `Card`, `Divider`, `Badge`; Unknown theo `GAP-08` | S | Không bịa số |

### 3.4 Command palette ⌘K (lát T28)

| # | Thành phần Emza | File | Hiện tại | Kit thay thế | Effort | Rủi ro |
|---|---|---|---|---|---|---|
| 28 | Khung palette | `apps/desktop/src/shell/view.rs` (trước T28: `role("dialog")` + `.absolute` + `.modal`, bề mặt `kit::popover_surface`; nay `shell/palette.rs`) | Kit (T28; code nay ở `shell/palette.rs`, đã gỡ khỏi `shell/view.rs`) | `kit::dialog` (Dialog) mount qua `kit::root`, thân là `TextInput` + `PopupList::build_list` (`GAP-05`: kit không có component palette riêng) | M | Phím ⌘K/Esc/mũi tên/Enter; focus return |
| 29 | Tiêu đề + nút đóng | `shell/view.rs` (trước T28; nay `Dialog` trong `shell/palette.rs`) | Kit (T28; code nay ở `shell/palette.rs`, đã gỡ khỏi `shell/view.rs`) | Tiêu đề và nút đóng có sẵn trong `Dialog` | S | Esc |
| 30 | Dòng lệnh | `shell/view.rs` (trước T28: kit `SidebarRow` + `role("button")`; nay `PopupItem` trong `shell/palette.rs`) | Kit (T28; code nay ở `shell/palette.rs`, đã gỡ khỏi `shell/view.rs`) | `PopupItem` (`leading` icon, `trailing` = `Keybind`) | S | Phím tắt hiện trên dòng phải khớp phím thật (⌘N, ⌘,) |

### 3.5 Settings (lát T29)

| # | Thành phần Emza | File | Hiện tại | Kit thay thế | Effort | Rủi ro |
|---|---|---|---|---|---|---|
| 31 | Màn Settings (header, section, card, SegmentedControl, Switch) | `apps/desktop/src/shell/settings.rs` | Kit (`SegmentedControl`, `Switch`, `kit::settings_card`, `IconButton`) | `Page`/`grouped` rà ở T29: đã là kit, không đổi; header là kit `Toolbar` (T25) | S | Traffic lights (header chừa insets) |
| 32 | Dòng "Tương phản cao" | `shell/settings.rs` `contrast_row` (trước T29: `role("switch")` trên dòng, knob kit ẩn a11y) | Kit (T29): `Switch::new(..).label(..)` cả dòng, preset `kit::switch_row`; Return qua `press_on_return` | `Switch::new(..).label(..)` cả dòng (không `.description`: kit vẽ nó cạnh nút gạt, không dưới nhãn) | S | Phím Space/Enter bật tắt |

### 3.6 Banner, feedback (lát T30)

| # | Thành phần Emza | File | Hiện tại | Kit thay thế | Effort | Rủi ro |
|---|---|---|---|---|---|---|
| 33 | DS `ConnectionBanner` + nút Thử lại | `components/connection_banner.rs` (trước T30: `role button` tự vẽ), `apps/desktop/src/banner/mod.rs` | Kit (T30): `Card::accent` (rule màu trạng thái) + kit `Button`; chỗ đặt dính đầu panel vẫn của Emza (`GAP-04`) | Không có banner (`GAP-04`); khung dựng trên `Card::accent`, nút là kit `Button` | S | `live_source`: trạng thái kết nối lấy từ nguồn thật, không giả "Connected" |
| 34 | DS `StatusBar` | `components/status_bar.rs`, `shell/view.rs:240-261` | Lai (T30): chữ trạng thái là kit `Badge`; khung và chấm màu vẫn của Emza (`GAP-11`) | Không có status bar (`GAP-11`); dựng trên `Badge`/`Keybind`/`ProgressCircle` | S | Không bịa số |
| 35 | Phản hồi ngắn (đã sao chép, lỗi gửi) | `chat/view.rs` (mã, trả lời) và `inspector/view.rs` (JSON event): trước T30 `tx.copy` không có phản hồi; nay qua `shell/toast.rs` | Kit (T30): `Toast` + `ToastRegion` trong `layer` (`shell/toast.rs`); region đổi tên "Thông báo" (`GAP-07`) | `Toast` + `ToastRegion` (mount qua `kit::root`) | S | ToastRegion label cố định "Notifications" (`GAP-07`) |
| 36 | DS `Spinner`, `Icon`/`IconButton` | `components/spinner.rs`, `components/icon.rs` | Kit (bọc) | Giữ | – | Reduced motion |

### 3.7 Còn lại trong design-system (lát T31)

| # | Thành phần Emza | File | Hiện tại | Kit thay thế | Effort | Rủi ro |
|---|---|---|---|---|---|---|
| 37 | DS `AttachmentChip` (chưa app nào dùng) | `components/attachment_chip.rs` (nút ✕ trước T31: `role button` tự dựng) | Lai (T31): nút ✕ là `IconButton` của DS (kit); khung chip vẫn của Emza (`GAP-06`) | Pill trong `TextArea` khi làm đính kèm; chip đứng riêng là `GAP-06` | S | Không |
| 38 | Gallery design-system | `crates/design-system/src/gallery.rs` | Trang demo (không tính) | Thêm scene cho preset kit mới; bỏ scene component đã gỡ | S | Không |

Đếm (sau T31, từ cột "Hiện tại" của các bảng trên): Tự vẽ = #3, 4, 7, 11, 12, 18 → 6. Lai = #15, 34, 37 → 3. Kit = #1, 2, 5, 8, 9, 10, 13, 14, 16, 17, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 35, 36 → 26. Core giữ nguyên = #19; #6 giữ; #38 là trang demo, không tính. Các "Tự vẽ" còn lại không bị guard bắt (chỉ vẽ chữ và khung, không có role tương tác hay lớp phủ).

## 4. Gap: kit không có

ID dùng trong marker `// kit-gap: GAP-NN` (ADR-0017 mục "Ngoại lệ"). Một dòng code chỉ được miễn guard khi gap đã khai ở khối dưới.

```kit-gaps
GAP-01 message bubble / message row: kit chỉ có Markdown, Card
GAP-02 transcript ảo hoá bám đáy: kit chỉ có Table::stick_bottom, Sidebar::virtual_rows
GAP-03 avatar đứng riêng: kit chỉ có slot avatar(El) trên SidebarRow, TabItem
GAP-04 banner kết nối dính đầu panel: kit có Card accent, Toast
GAP-05 command palette: ghép Dialog + TextInput + PopupList::build_list
GAP-06 attachment chip đứng riêng: pill chỉ có trong TextInput/TextArea
GAP-07 nhãn a11y cố định tiếng Anh: ToastRegion "Notifications", SplitView "Sidebar"/"Inspector" (M3-T22: đã bọc qua khóa, `shell.toast.region` và `grip_labels(t(..), t(..))`; không còn nhãn kit tiếng Anh nào được biết)
GAP-08 hiển thị giá trị Unknown: kit không có khái niệm, dựng trên Badge + Tooltip
GAP-09 drawer sidebar bấm mở và inspector nổi dưới breakpoint: SplitView chỉ có sidebar_peek theo hover
GAP-10 breadcrumb, skeleton đang tải: kit không có
GAP-11 status bar dưới cửa sổ: kit không có
GAP-12 rail của sidebar thu gọn: SplitView chỉ mở/đóng sidebar (đóng = ẩn hẳn, peek theo hover)
GAP-13 vùng kéo cửa sổ ở lề quanh thẻ main: SplitView chỉ kéo ở dải toolbar, hàng titlebar sidebar và dải trên thẻ
GAP-14 hàng tiêu đề nhóm của Sidebar không nhận focus bàn phím: SidebarHeader là focusable(false), danh sách chỉ cho hàng hiện hành giữ focus (Lô 12, `m2/feed`: sidebar không còn hàng tiêu đề nhóm nên khoảng trống này không còn dùng tới trong app; khai báo giữ lại cho lịch sử. Danh sách group dùng đúng quy tắc "hàng hiện hành giữ focus" của kit với con trỏ riêng `Workspace.group_cursor`. `GAP-15`/`GAP-16` của `m2/threads` (Tree) không có ở nhánh này)
```

Gap nào thành thay đổi upstream (`GAP-07`, `GAP-09`, `GAP-12`, `GAP-13`, `GAP-14`) thì ghi đề xuất cho Rune, không sửa vendored source (ADR-0017). `GAP-12`, `GAP-13` và `GAP-14` khai ở T25, **chờ TL duyệt** (ADR-0017, mục "Ngoại lệ đã duyệt").

## 5. Baseline của guard

Mỗi dòng: `file rule số_lần lát`. Số lần chỉ được giảm. Lát nào gỡ pattern thì hạ số (hoặc xoá dòng khi về 0) trong cùng diff, nếu không `check-ui-kit` báo `STALE`. Thêm pattern mới mà không có marker gap hợp lệ thì báo `NEW`.

```kit-baseline
# file                                                   rule            count  slice
```
