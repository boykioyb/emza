# Design system audit (M2-T18, Design, 2026-12-02)

Nguồn yêu cầu: `docs/ui/workspace.md` mục "Workspace and design system" (dòng 19–20, 22, 24; trong bảng gọi là `W:20` v.v.) và nhận xét của owner: "Giao diện vẫn chưa đạt được theo yêu cầu UI design system".
Chủ: **Design** = `crates/design-system`, docs; **Dev-7/Dev-8** = `apps/desktop` (dùng lại API ở mục "API cho app").
Evidence ảnh: `docs/delivery/runs/M2/evidence/T18-design-system/gallery-{dark,light,hc-dark,dark-compact}.png`; app sau T19: `docs/delivery/runs/M2/evidence/T19-app-design-system/` (dark/light/HC × shell idle, chat đã trả lời, inspector mở, ⌘K mở).
Cập nhật T19 (TL thay Dev-7, 2026-12-02): dòng 5–9, 11–14 và mục 4, 5.
Cập nhật T24 (2026-12-02): từ ADR-0017, component nào kit Rune đã có thì dùng kit; component tự vẽ trong file này là nợ, gỡ theo lát T25–T31. Danh sách và trạng thái hiện hành ở `docs/ui/rune-kit-gap-audit.md`, tra kit ở `docs/ui/rune-kit-catalog.md`.

## 1. Bảng yêu cầu

| # | Yêu cầu (nguồn) | Trạng thái | Evidence | Chủ |
|---|---|---|---|---|
| 1 | Graphite/Emerald, dark + light (W:20) | **Có** (rev 2, xem quyết định mục 2) | `lib.rs` DARK/LIGHT; gallery-dark/light | Design |
| 2 | Màu status warning/danger/info/AI (W:20) | **Có**, đã chỉnh để đạt AA | test `all_text_tokens_meet_aa_on_all_layers` | Design |
| 3 | Typography Inter/JetBrains Mono, fallback Việt/Nhật (W:20) | **Một phần**: dùng font của Rune Kit (`Theme::fonts()`), mono + CJK hiển thị đúng trong gallery; chưa bundle Inter (Lô 19: nạp InterVariable và IBM Plex Mono của theme OpenCode qua `AppSpec`, ADR-0026) | gallery "Typography" | Design |
| 4 | Spacing 4 px, radius 4/6/8/12 (W:20) | **Có** (`space`, `radius`) | gallery "Spacing, radius" | Design |
| 5 | Density modes (W:20) | **Có** compact/comfortable (row 28/34, gap 4/8, pad 12/16) áp vào thread row, bubble, composer, inspector tab, chip, banner, status bar. **T19:** Settings có `settings-density` (Thoải mái/Gọn), lưu vào prefs thiết bị (`compact=`) | test `compact_density_makes_thread_rows_shorter`; T19 `t19_settings_switch_contrast_and_density_and_save_them` (`apps/desktop/src/shell/tests_t19.rs`); gallery-dark-compact | Design (crate); TL thay Dev-7 (app, xong) |
| 6 | Lucide icons (W:20) | **Có**: 37 icon Lucide v0.468.0 (ISC, kèm LICENSE), `Icon`, `IconButton` bắt buộc tên truy cập + tooltip. **T19:** titlebar (⌘K, Inspector, Cài đặt), rail, sidebar (Tạo group, Thread mới), composer (Đính kèm, Gửi, Dừng), inspector (Đóng, Sao chép), hover bot (Sao chép, Thử lại, Inspect) đều là `IconButton`; không còn nút chữ ASCII/emoji trong shell. **T20:** ⌘K/Inspector/Cài đặt chuyển vào header của content panel; Tạo group/Thread mới thành dòng icon+nhãn; Gửi (Primary) nền emerald | `icons.rs`, test `bundled_lucide_icons_*`; T19 `t19_titlebar_actions_are_named_icon_buttons`, `t19_sidebar_uses_kit_rows_and_icon_actions`, `t19_composer_toolbar_is_icon_buttons_with_names_and_focus_ring`, `t19_bot_hover_actions_copy_inspect_and_retry_only_when_failed`; ảnh `evidence/T19-app-design-system/` | Design; TL thay Dev-7 (app, xong) |
| 7 | Keyboard/a11y (W:20) | **Một phần**: focus ring token (2 pt, 3 pt ở HC), nút icon có tên + tooltip + vùng chạm ≥28 pt, tab stop. **T19:** thứ tự Tab sidebar → tab header → message list → composer → inspector kiểm headless; focus ring theo token ở composer, tab header, sidebar row, resize handle. Screen reader thật và IME thật **chưa kiểm** | tests `icon_button_has_accessible_name…`, `focus_ring_has_non_text_contrast…`; T19 `t19_tab_order_reaches_header_tabs_between_sidebar_and_messages` | Design (crate); TL thay Dev-7 (app); còn kiểm thủ công VoiceOver |
| 8 | Reduced motion (W:20) | **Có** ở crate: cờ `Appearance::reduce_motion`, `Spinner` tĩnh, `Theme::motion/animate`. **T19:** app dựng theme từ `cx.is_reduced_motion()`; Settings ghi rõ trạng thái. Chưa bật/tắt cài đặt macOS trên cửa sổ thật | test `spinner_loops_normally_and_is_static…`; T19 `t19_reduced_motion_follows_the_system` (headless `set_system_reduced_motion`) | Design; TL thay Dev-7 (app, xong headless) |
| 9 | High contrast (suy ra từ a11y) | **Có**: palette `HC_DARK`/`HC_LIGHT`, AAA ≥7:1 cho chữ và viền, focus ≥3:1. **T19:** công tắc `settings-contrast` trong Settings, lưu prefs (`high_contrast=`), đổi màu shell ngay | test `high_contrast_is_aaa_and_focus_ring_is_visible_everywhere`; T19 `t19_settings_switch_contrast_and_density_and_save_them`; ảnh `hc-*.png` trong `evidence/T19-app-design-system/` | Design; TL thay Dev-7 (app, xong) |
| 10 | Shared design-system gallery (W:20) | **Có**: `cargo run -p emza-design-system --example gallery [-- --snap f.png --theme dark\|light --size WxH]`, env `EMZA_GALLERY_CONTRAST/DENSITY/REDUCED`, công tắc trong trang | test `gallery_renders_in_all_16_appearances…` | Design |
| 11 | Sidebar/titlebar/toolbar/tab/split/menu/dialog/toast/text input dùng chung (W:22, W:24) | **Một phần**. **T19 dùng trong shell:** `kit::titlebar`, `SidebarRow`/`SidebarHeader` (Inbox/My Work/Calendar, Cài đặt, header nhóm, dòng palette), `SegmentedControl` dạng tab (header thread, Settings), `Switch`, kit `Button` cho nút chữ. **Không dùng:** `kit::sidebar` container (một Tab stop + `focus_follows` phá S2-3, trùng key `sidebar`) và `kit::split_pane` (theo tỉ lệ, chưa đo ở frame đầu; inspector cần px 320–480 lưu chính xác). Lý do ở mục 4. **T20:** bỏ `kit::titlebar` (không còn dải titlebar, đèn giao thông nằm trên sidebar); tab header thread dùng `TabBar` phẳng của design-system thay `SegmentedControl::as_tabs`; bỏ `SidebarHeader` nhóm và nhãn Cá nhân/Groups | `apps/desktop/src/shell/view.rs`, `shell/header.rs`, `sidebar/view.rs`; T19 tests ở `apps/desktop/src/shell/tests_t19.rs` | Design (crate); TL thay Dev-7 (app) |
| 12 | Sidebar rail, narrow single pane, breakpoints 1440/1100/800/560 (W:24) | **Có** từ T11: `shell/layout.rs` (`BP_INSPECTOR_DOCK` 1100, `BP_RAIL` 800, `BP_SINGLE` 560), rail 48 px, drawer, inspector nổi dưới 1100. T19 đổi nút rail sang `IconButton` | tests `inspector_overlays_below_1100`, … trong `shell/layout.rs`, `shell/tests.rs` | Dev-7 (T11); TL (T19) |
| 13 | Command palette ⌘K, ⌘P, ⌘N, ⌘, (W:22) | **Một phần**. **T19:** ⌘K mở palette (Thread mới, Cài đặt, chuyển tới ≤6 thread), ⌘N tạo thread, ⌘, mở Settings, ⌘⇧I bật/tắt inspector. **⌘P chưa làm**; palette chưa có ô tìm kiếm/lọc | T19 `t19_palette_switches_thread_and_cmd_n_creates`, `t19_inspector_toggle_button_and_shortcut_agree`; ảnh `*-palette-open.png` | TL thay Dev-7 |
| 14 | Tabs Chat/Tasks/Changes/Artifacts/Members, Personal Inbox/My Work/Calendar (W:22) | **Có ở mức khung**. **T19:** header thread = `Breadcrumb` + tab list 5 tab, chỉ Chat bật, 4 tab còn lại disabled với tooltip "Chưa có trong bản này"; sidebar có Inbox/My Work/Calendar dạng kit row disabled (không phải Tab stop). Nội dung các tab ngoài Chat là slice sau | T19 `t19_thread_header_has_breadcrumb_and_chat_tab_only`, `t19_sidebar_uses_kit_rows_and_icon_actions` | TL thay Dev-7 |
| 15 | Banner, trạng thái unknown, không bịa số (W:22 + CLAUDE.md) | **Có** | gallery "Banners, status, unknown" | Design |

## 2. Quyết định: giữ palette rev 2, không quay về giá trị gốc

Giá trị gốc trong `workspace.md:20` (light) đo trên nền trắng `#FFFFFF`: accent `#059669` **3.77:1**, danger `#EF4444` **3.76:1**, warning `#F59E0B` **2.15:1**, info `#60A5FA` **2.54:1**, AI `#A78BFA` **2.72:1**; trên elevated `#F0F1F3` còn thấp hơn (1.9–3.3). Đều dưới AA 4.5:1 khi dùng làm chữ. Dark: danger `#EF4444` 4.86 trên window nhưng 3.82 trên elevated (không đạt). Hai lớp nền gốc dark cách nhau 1.15:1, hầu như không phân biệt (nguyên nhân giao diện "phẳng").
Rev 2 giữ hướng Graphite/Emerald, đạt AA 4.5:1 cho mọi chữ trên cả 4 lớp, và tách lớp rõ hơn. Màu gốc vẫn dùng được cho **nền/chấm/icon lớn** (không phải chữ). Đây là chỉnh giá trị, không đổi hướng thiết kế; ghi ở đây thay vì ADR riêng. **Nếu owner muốn bám đúng hex gốc thì cần ADR chấp nhận ngoại lệ WCAG AA.**
Ghi chú: HC-light accent chỉnh `#005A3C` → `#004D33` vì `#005A3C` chỉ đạt 6.66:1 trên elevated (cần 7:1).

## 3. API cho app

Chỉ import từ `emza_design_system`. `apps/*` không thêm `rune-kit` vào Cargo.toml.

```rust
use emza_design_system::{Appearance, Contrast, Density, Theme, icons, kit};
use emza_design_system::components::{Icon, IconButton, IconButtonStyle, Spinner};

// 1. Dựng theme từ cài đặt (dark do hệ điều hành/tùy chọn, các cờ còn lại từ Settings).
let theme = Theme::from_appearance(
    Appearance::new(dark)                  // dark = s.dark(cx.system_dark()) như shell hiện tại
        .contrast(Contrast::High)            // Standard | High
        .density(Density::Compact)           // Comfortable | Compact
        .reduce_motion(cx.is_reduced_motion()),
);
// Theme::new(dark) cũ vẫn dùng được (Standard, Comfortable, motion bật).

// 2. Nút icon: tên truy cập bắt buộc (tham số thứ 2), tự có tooltip "Tên  ⌘K".
IconButton::new(&icons::SETTINGS, "Cài đặt").shortcut("⌘,").view(&theme)
IconButton::new(&icons::PAPERCLIP, "Đính kèm").disabled("Chưa có trong bản này").view(&theme)
IconButton::new(&icons::PANEL_RIGHT, "Inspector").pressed(open).view(&theme)
IconButton::new(&icons::ARROW_UP, "Gửi").style(IconButtonStyle::Primary).view(&theme)
Icon::new(&icons::TRIANGLE_ALERT).label("Cảnh báo").view(&theme)   // có nghĩa => có label
Icon::new(&icons::SEARCH).view(&theme)                              // trang trí => bị ẩn khỏi a11y
Spinner::new().view(&theme)                                         // tĩnh khi reduced motion

// 3. rune-kit qua `kit` (build bằng theme.kit()):
kit::titlebar(&theme, cx.chrome_insets()).leading(..).trailing(..)   // chừa nút cửa sổ macOS
kit::sidebar(&theme)                                                 // SidebarRow/Section/Header
kit::split_pane(&theme, SplitAxis::Horizontal, 0.7, (main, inspector), "Inspector", (320.0, 280.0))
// Có sẵn: Toolbar, TabStrip/TabItem, SplitPane, Tooltip, Menu/MenuItem, Popover, Dialog,
//   Toast/ToastStack, TextInput/TextField/TextArea, Button, Badge, Switch, Select, SegmentedControl…
// Overlay (Tooltip/Menu/Popover/Dialog/Toast): trả trigger tại chỗ, nội dung đẩy vào layer ở root (xem doc rune-kit).

// 4. Token thay cho số cứng:
theme.metrics()       // row_height, gap, pad_x, msg_gap, header_height theo density
theme.focus_ring(el)  // viền focus 2 pt (3 pt ở HC), màu `Palette.focus` >= 3:1
theme.motion(ms)      // 0 khi reduced motion
```

Component cũ **giữ nguyên chữ ký**. Thêm: `Theme.{contrast,density,reduce_motion,focus}`, `Palette.focus`, `icons::*`, `kit::*`. Không có breaking change cho Dev-7/Dev-8.

## 4. Yêu cầu từ app (Dev-7)

Trạng thái sau T19 (TL làm thay Dev-7, 2026-12-02):

1. Thay icon/ký tự ASCII trong shell bằng `IconButton`/`Icon`; mọi nút chỉ có icon phải có `label`. **Xong** (dòng 6). Còn giữ chữ trạng thái "◐ Đang chạy" trong inspector: đó là nhãn trạng thái, không phải nút, và test hiện có assert nguyên văn.
2. Dựng `Theme` bằng `Appearance` và nối `cx.is_reduced_motion()`; thêm Settings cho density và high contrast (mặc định Comfortable/Standard). **Xong** (dòng 5, 8, 9). Từ T22, lựa chọn chủ đề (Tự động/Sáng/Tối) cũng lưu vào prefs thiết bị (`theme=` trong `shell-prefs.txt`) cùng density và contrast.
3. Dùng `kit::titlebar/sidebar/split_pane` thay layout tự dựng. **Một phần**: kit row/switch đã dùng; `kit::titlebar` dùng ở T19, bỏ ở T20 (không còn dải titlebar, xem bổ sung T20 bên dưới). Hai ngoại lệ có chủ ý (dòng 11):
   - `kit::sidebar` container: sidebar giữ container riêng vì đang có virtualization + điều hướng phím S2-3 nhiều Tab stop; container kit là một Tab stop với `focus_follows` và trùng key `sidebar`.
   - `kit::split_pane`: inspector giữ handle px riêng (mặc định 360, kẹp 320–480, lưu đúng px, nổi dưới 1100). `SplitPane` chia theo tỉ lệ và chưa có kích thước đo ở frame đầu, nên không giữ được độ rộng px đã lưu. Muốn dùng kit thì cần `SplitPane` hỗ trợ kích thước px cố định cho một pane (yêu cầu cho Design/kit).
4. Kiểm thứ tự Tab và focus ring trên màn thật, chụp `--snap` cho HC + compact. **Một phần**: thứ tự Tab kiểm headless (`t19_tab_order_…`); ảnh `--snap` dark/light/HC ở `evidence/T19-app-design-system/`. Chưa kiểm bằng bàn phím trên cửa sổ thật, chưa chụp compact trong app.

Sửa tối thiểu trong `crates/design-system` do T19 (bắt buộc để app làm đúng; không đổi chữ ký cũ):

- `src/kit.rs:12` thêm `pub use rune_kit::State as KitState;` để app đặt tab "disabled" cho `SegmentedControl::segment_state` mà không phụ thuộc `rune-kit` trực tiếp.
- `src/components/icon.rs:138` `IconButton::view` gọi `b.disabled(self.disabled.is_some())` trước khi build. Trước đó nút có lý do disabled vẫn vẽ như nút bật (chỉ khác tooltip); giờ kit làm mờ (opacity 0.5) và bỏ khỏi thứ tự Tab.

Bổ sung T20 (TL, 2026-12-02, làm mượt UI theo demo opencode; tối thiểu, không đổi chữ ký cũ):

- Token mới trong `src/lib.rs` mod `size`: `USER_BUBBLE` 560 (bề rộng tối đa bubble user), `TAB_INDICATOR` 2 (gạch dưới tab đang chọn), `CAPTION_ICON` 12 (icon trên dòng caption: chevron "Đã dùng N công cụ", dấu trạng thái thread), `PANEL_INSET` 8 (khoảng cách mép cửa sổ tới content panel). Cỡ chữ giữ nguyên `Fonts`: reading 14/22, ui 13/20, caption 11/16 (test `t20_type_scale_reading_ui_caption`).
- `components/tab_bar.rs` (mới) `TabBar`: tab chữ phẳng, gạch dưới accent cho tab chọn, tab disabled mờ 0.5 + tooltip lý do, role `tablist`/`tab`, key `segment{i}` giữ như T19. Thay `kit::SegmentedControl::as_tabs` ở header thread (Settings vẫn dùng `SegmentedControl`).
- `components/breadcrumb.rs`: thêm `crumb(&theme)` (chỉ avatar + project / tiêu đề, không note) để đặt vào header panel cùng tab và nút.
- `components/icon.rs`: `IconButtonStyle::Primary` tô nền `theme.accent` (emerald), chữ `accent_fg`; đóng câu hỏi màu Primary ở mục 5.
- `components/thread_row.rs`: meta (ghim, số trả lời, dấu xong, giờ) ẩn khi nghỉ, hiện khi hover hoặc dòng đang chọn (`hover_group` + `group_opacity`); bỏ `Badge` số đếm; giữ spinner, dấu lỗi, chấm chưa đọc.
- `components/message_bubble.rs`: bubble user `max_w(USER_BUBBLE)`. `components/composer_frame.rs`: padding MD/SM thay LG.
- App không còn dùng `kit::titlebar`: T20 bỏ dải titlebar, nút cửa sổ macOS nằm trên sidebar (`Titlebar::new(TITLEBAR_H).traffic_lights(..)`), header panel tự chừa `cx.chrome_insets()`.

Bổ sung T21 (TL, 2026-12-02, control polish lần 3 theo ảnh owner và demo Rune `opencode/session-bottom.png`, `settings-light.png`; tối thiểu, không đổi chữ ký cũ):

- `theme.rs`: `Theme::field()` (fill ô nhập = `layer_01`, phẳng như panel), `Theme::hairline()` (viền 1 pt `border_base`; HC giữ viền `border` dày `border_width()`), `Theme::muted_control()` (fill neutral `layer_02` + ink `text_secondary` cho control chưa dùng được; **bỏ ở Lô 13**, xem cuối tệp).
- `kit.rs`:
  - re-export `rune_kit::popover`.
  - `popover_surface(theme, content)` = `popover::raised(.., radius::LG)`, có thêm viền HC. Dùng cho Cài đặt và ⌘K.
  - `segmented(theme)`: cao 28, padding_x 12, radius `MD`, inset 2. Track/pill tương phản theo theme.
  - `switch(theme)`: phẳng (không sheen, không knob depth). Track tắt có viền `border_strong`. Knob trắng ở cả 2 theme, vì palette kit để knob = màu chữ nên light ra knob đen.
- `lib.rs` mod `size`: `POPOVER` 320 (bề rộng popover kiểu Cài đặt, neo dưới nút).
- `components/composer_frame.rs`: fill `field()`, viền `hairline()` (focus đổi màu focus), radius `XXL` 16, không shadow.
- `components/unknown.rs`: `UnknownValue::caption_chip(theme, name)`. Chip 1 dòng cỡ caption màu secondary ("Context: Unknown"), lý do ở tooltip, bỏ glyph ⓘ lệch baseline. (**Lô 15:** dòng chữ mờ không nền "Ngữ cảnh: chưa rõ", xem cuối tệp.)
- `components/status_bar.rs`: glyph `FOLDER` (key `status-folder`) trước caption, cách mép bằng padding panel.
- `components/icon.rs`:
  - `IconButtonStyle::Primary` khi disabled dùng `muted_control()`: không sheen, không shadow, không dim. Emerald chỉ khi bật. (**Đảo ở Lô 13**: nay là accent nhạt.)
  - Glyph Ghost = `text_secondary` thay `icon_muted` của kit.
  - Ghost disabled không bị kit dim 50%, bỏ overlay hover/press. Vẫn `El::disabled`, không focus, tooltip lý do.
  - Đổi so với ghi chú T19 "kit dim control disabled 0.5": giờ chỉ còn áp cho Neutral.
- `icons.rs` sinh lại: stroke 1.5 (`scripts/gen-lucide-icons.py` `STROKE`), thêm `FOLDER` (`assets/lucide/folder.svg`).

Bổ sung T22 (TL, 2026-12-02, Cài đặt thành màn riêng theo demo Rune `examples/settings`, `settings-light.png`; tối thiểu, không đổi chữ ký cũ):

- `lib.rs` mod `size`: `SETTINGS_COLUMN` 640 (cột nội dung tối đa của màn Cài đặt, căn giữa), `SETTING_ROW` 44 / `SETTING_ROW_COMPACT` 36 (chiều cao một dòng setting theo density). `POPOVER` giữ lại cho popover neo khác, Cài đặt không dùng nữa.
- `theme.rs`: `Theme::grouped()` trả `(page, card)`. Light: trang `sidebar` (xám) + thẻ `window` (trắng), như demo. Dark và HC: trang `window` + thẻ `surface`. `Theme::setting_row_height()` theo density.
- `kit.rs`: `settings_card(theme, rows)` = thẻ radius `XL` 12, padding `XS`, fill thẻ của `grouped()`, viền `hairline()` (HC: viền `border` 2 pt). Light thêm bóng 1 pt rất nhẹ (`CARD_SHADOW_ALPHA` 0.06, alpha của `black` trong kit). Giữa các dòng có hairline thụt `MD` hai bên, key `sep{i}`, ẩn khỏi a11y.
- `icons.rs` sinh lại, thêm `CHEVRON_LEFT` (`assets/lucide/chevron-left.svg`, path `m15 18-6-6 6-6` của Lucide) cho nút Quay lại.
- App: không có hex/px mới trong view. `apps/desktop/src/shell/settings.rs` chỉ dùng `space`, `radius`, `size`, `Theme` và `kit`.

Bổ sung T23 (TL, 2026-12-02, dialog sidebar theo preset kit Rune `Dialog`/`Menu`; tối thiểu, không đổi chữ ký cũ):

- `lib.rs` mod `size`:
  - `DIALOG` 400: độ rộng tối đa của dialog form hoặc xác nhận, theo `dialog_fit` trong gallery kit.
  - `PALETTE` 420: độ rộng palette ⌘K, thay số px trong `overlay_box` (đóng T21-F01).
- `kit.rs`:
  - Re-export `root`: mount layer overlay ở gốc cửa sổ.
  - `overlay(theme)`: kit cho dialog và menu. `text_muted` = `text_secondary` của Emza. Ở HC, thêm vòng `border` 2 pt inset vào `elevation.overlay` và `elevation.floating`, vì kit chỉ vẽ bóng nên panel mất mép trên nền đã làm tối.
  - `dialog(key, title)`: `Dialog::new(..).width(size::DIALOG).fit()`.
  - `dialog_body(children)`: key `fields`, `px(LG)`, `gap(SM)`.
  - `dialog_actions(children)`: key `actions`, `padding(LG)`, `gap(SM)`, `justify_end`.
  - `primary(theme, enabled)`: kit Submit màu accent khi bật; khi tắt là nền `muted_control` phẳng, không sheen, bóng, hover hay press (**Lô 13**: accent nhạt `PRIMARY_DISABLED_ALPHA`, `muted_control` đã xoá).
  - `primary_button(theme, label, enabled)`: `Button` Submit `Large` + focus ring. Khi bật có `press_on_return`; khi tắt là `disabled(true)`, ra khỏi thứ tự Tab.
  - `dialog_button(theme, label, variant)`: Ghost cho Hủy, Danger cho xác nhận xoá, cùng cỡ.
- `components/icon.rs`: `IconButton` Primary dùng `kit::primary`, chung nguồn với nút primary của dialog. Nút Gửi trông như cũ, test T20/T21 xanh.
- App: không có hex/px mới trong view. `apps/desktop/src/sidebar/view.rs` chỉ dùng `space`, `size`, `Theme` và các preset trên.
  - Điểm (120, 444) chỉ có trong hook debug `EMZA_DEV_DIALOG=menu` (`slice_playback.rs`).
- Lệch có chủ đích so với spec T23 (review T23-F02, F03):
  - Mô tả dialog dùng style mô tả của kit (UI 13/20), không phải caption, vì kit không cho đổi font mô tả.
  - Title theo mặc định của kit.

Yêu cầu mở cho Design (chưa chặn slice 1): icon `AT_SIGN` nếu cần nút mention `@` trong composer; `SplitPane` kích thước px (ý 3); quyết định màu Primary của `IconButton` (mục 5).

## 5. Chưa làm / chưa kiểm chứng

- Chưa bundle Inter/JetBrains Mono (dòng 3).
- ~~`IconButtonStyle::Primary` không emerald~~: T20 đổi Primary sang nền `accent` (emerald) theo yêu cầu PO.
- ⌘P chưa làm; palette ⌘K chưa có ô tìm/lọc, chỉ liệt kê tối đa 6 thread.
- ~~Chưa vẽ project switcher~~: **Lô 14.2** đã vẽ khi daemon có project (hợp đồng 11), xem cuối tệp; daemon cũ vẫn hiện project dạng heading, không có dropdown giả.
- Chưa có nút `@` mention trong composer (thiếu icon, ngoài phạm vi slice 1). Nút Đính kèm có nhưng disabled.
- Inspector chưa dùng `kit::split_pane`, sidebar chưa dùng `kit::sidebar` container (mục 4 ý 3).
- Reduced motion: kiểm headless qua `set_system_reduced_motion`; chưa bật/tắt cài đặt macOS trên cửa sổ thật.
- Chưa kiểm bằng screen reader (VoiceOver) và IME thật; chỉ kiểm cây a11y headless (role, label, focusable, thứ tự Tab).
- Ảnh app và gallery chụp qua `--snap` (render offscreen của Rune), không phải capture cửa sổ thật (máy dev chưa cấp Screen Recording).
- Màn fixture (không live, không có chat) vẫn hiện placeholder "Soạn tin sẽ có ở bước tiếp theo" ở khe composer; chế độ chat/live hiện composer thật.
- Vùng titlebar native (`TITLEBAR_H` = `PANEL_INSET` + `HEADER`) giữ cố định ở cả hai density vì titlebar native đặt lúc khởi động.
- T20: vị trí đèn giao thông trên cửa sổ thật chưa kiểm (headless inset = 0); ở chế độ rail (< 800) đèn đè lên góc trên trái viền panel.
- T21: popover dark (`surface_raised`) chỉ sáng hơn nền cửa sổ một chút, tách nền chủ yếu nhờ viền mảnh + shadow; chưa xem trên compositor thật.
- T21: `overlay_box` (palette ⌘K) còn số px có từ trước (`420`, `32`, `200`, `64` ở `apps/desktop/src/shell/view.rs`), chưa thành token.
- T22: màn Cài đặt (route, focus, lưu theme, layout) chỉ kiểm headless và ảnh `--snap` offscreen. Chưa mở trên cửa sổ macOS thật, chưa dùng bàn phím thật và VoiceOver.
- T22: chữ "Theo hệ thống" của lựa chọn chủ đề rút thành "Tự động" (tooltip "Theo giao diện của hệ thống") để control vừa ở bề rộng tối thiểu 420.
- T21: Ghost disabled nhìn giống Ghost đang bật (chỉ khác: không hover, không focus, tooltip lý do); cần Design xác nhận.

## Bổ sung T25 (TL, 2026-12-02): shell, sidebar, header trên kit
- `kit::frame(&Theme) -> Kit`: preset dùng để dựng `SplitView`. `bg_deep` = nền sidebar của Emza, `bg_base` = nền cửa sổ, `border_muted` = màu viền Emza, `radius.lg` = `radius::XL`. Viền thẻ vẫn 1 pt (kit vẽ cứng); HC giữ màu, mất độ dày 2 pt (T25-F04).
- Xoá `components::TabBar` và `size::TAB_INDICATOR`: tab header thread là `SegmentedControl::as_tabs` (khoá `segment{i}` giữ). Dòng 11 ở trên (T19/T20) phản ánh trạng thái trước T25; app nay dùng cả `kit::Sidebar` lẫn `SplitView` (ADR-0017 đảo quyết định "không dùng `kit::sidebar`" của T19: mô hình phím một Tab stop được chấp nhận, xem `review.md` mục T25).
- Dải toolbar của kit 48 pt (T20 là 44, `workspace.md` ghi "Header 44"): đã chốt 48 ở cuối T25 (quyết tạm 2026-12-02, chờ Design duyệt hình); `workspace.md` và `size::HEADER` đã sửa.

## Lô 13: chỉnh giao diện sau khi owner xem ở màn hình 1x (2026-12-03, TL, nhánh `m2/polish`)

Owner mở app ở theme sáng, màn 1920×1080 1x, thấy chữ và style "nhựa, thô". Chẩn đoán và việc ở file quyết định Lô 13; ảnh trước/sau ở `docs/delivery/runs/M2/evidence/ui-polish/`.

**Đảo quyết định cũ (owner duyệt):**
- **Nút chính khi tắt là accent nhạt, không còn là ô xám.** T21 (Send) và T23 (nút chính của dialog) đặt "muted, not a dimmed accent": ô xám `Theme::muted_control()` với chữ secondary. Cạnh "Hủy" chữ đen đậm, nút chính tắt trông yếu hơn nút phụ. Nay `kit::primary(theme, false)` dùng accent ở `kit::PRIMARY_DISABLED_ALPHA` (0,38), cùng chữ `accent_fg`, vẫn không sheen/bóng/hover/press, vẫn bị `disabled`. `Theme::muted_control()` bị xoá (không còn ai dùng). Áp cho mọi dialog và nút Gửi của composer (cùng `kit::primary`).
- **"Hủy" là nút phụ của kit (`ButtonVariant::Neutral`: nền và viền), không còn `Ghost` (chữ trơn).** `kit::dialog_button`.
- **Caption 11 → 12 pt, dòng 16** (`Fonts.caption`, `caption_medium`, `theme::CAPTION_SIZE`). Chỉ chữ của Emza; chữ nhỏ bên trong control kit vẫn theo kit.

**Mới:**
- **Scrim nhẹ:** kit đặt 30 % đen cho mọi theme, cả cửa sổ thành một tấm xám. `kit::overlay` đặt `c.scrim`: 12 % ở sáng, 30 % ở tối, 45 % ở tương phản cao (`kit::scrim_alpha`). Áp cho dialog, palette ⌘K, câu hỏi "Dừng rồi gửi", toast (cùng `kit::overlay`).
- **Dialog sáng là màu trắng của cửa sổ** (`layer_01` của kit là xám xanh) và có viền mảnh 1 pt `border` (HC giữ vòng 2 pt); dialog tối giữ lớp của kit.
- **Footer (`StatusBar`):** `left` rỗng thì không vẽ thư mục và tên; trạng thái kết nối là chấm + chữ, không còn `Badge` nền xám.
- **Bỏ Inbox, My Work, Calendar** khỏi sidebar (mục giả bằng tiếng Anh, không có tính năng sau chúng).

**Chưa làm / ghi nhận:** chữ 1x vẫn mềm hơn 2x vì Rune vẽ như CoreText (không đổi font, không vá bộ vẽ chữ). Nền khung soạn thảo ở theme sáng (`layer_01` của kit) còn hơi xanh; chỉ nền dialog được chỉnh.
- **Viền của dialog thật sự được vẽ:** `Kit::ring` (kit) tô lại mọi bóng không mờ bằng `border_base` ở 10 %, nên vòng 2 pt của HC (T23) và viền 1 pt mới đều ra `#0000001a`. `kit::overlay` đặt `ring = None` (kit vẫn có bóng mờ riêng); cây phần tử `dialog-*` trong `ui-polish/after/` cho thấy màu thật. Alpha của scrim và nút chính tắt đi qua `Kit::alpha` (cửa sổ pha trộn trong ánh sáng tuyến tính giải lại màu trên nền).


## Lô 15: giao diện "native" như demo opencode của Rune (2026-12-03, TL, nhánh `m2/shell-native`)

Owner so app với `demo/opencode` của Rune (`home.png`, `session-top.png`, `session-light.png`, `sidebar-status.png`) và thấy chưa "native". Việc và lý do ở file quyết định Lô 15; ảnh trước | sau | demo ở `docs/delivery/runs/M2/evidence/shell-native/compare/`.

**Sidebar**
- Không còn ô tìm có viền (`Workspace::search`, `visible_indices`, `focus_search`, lệnh palette "Tìm group…" bị xoá). Hai hàng điều hướng kit có icon: **Tìm** (`sidebar-find`, ⌘K, mở palette ⌘K, vốn đã liệt kê và lọc group, đóng drawer ở cửa sổ hẹp) và **Group mới**.
- Một group là **một dòng**: huy hiệu chữ cái (`Avatar::keyed(id)`), tên, chấm chưa đọc bên phải. Bỏ icon thư mục, bỏ dòng thứ hai (thread mới nhất), bỏ giờ. Thread mới nhất, số thread và hoạt động nằm ở tooltip (`help`) và tên truy cập của hàng.
- **Màu huy hiệu:** `Avatar` có `key` (id của group, đổi tên không đổi màu) và 5 màu: `accent_text`, `info`, `ai`, `warning` và một màu trung tính (`text_secondary`); **không dùng `danger`** (huy hiệu đỏ giống lỗi) và **không dùng `success`** (trong theme này nó chính là accent, nên lặp màu đầu). Ô nền là màu đó ở `TILE_ALPHA` (30 %), **chữ cái là màu chữ của theme** (`theme.text`), không phải màu của ô: chữ cùng sắc với ô (bản đầu) chỉ đạt 4,1–4,4:1. Test: mỗi màu ≥ 4,5:1 trên window/sidebar/surface/elevated; chữ ≥ 4,5:1 trên ô của từng màu trên cả bốn nền, sáng, tối và tương phản cao (độ chói WCAG, pha màu sRGB như kit); năm màu khác nhau thật; màu theo key chứ không theo tên.

**Header**
- Một breadcrumb: `[huy hiệu] Dự án / Group / Thread [/ Thread con]`, dấu "/" mờ, bước cuối đậm (`ui_medium`), các bước trước là nút ghost muted. Tên truy cập vẫn đọc cả đường đi, dự án đầu tiên ("Emza › Group › Thread"). Mọi bước co được và bị cắt bằng "…" (nhãn nút dùng `label_with`), không đẩy ⌘K / Inspector / Cài đặt ra khỏi header ở cửa sổ 420 pt.
- **Bỏ thanh tab** Chat / Tasks / Changes / Artifacts / Members và hàng riêng của nó ở panel hẹp (`header::TABS`, `tabs()`, `TABS_INLINE_MIN`, `on_thread`). Chat là tab duy nhất chạy; bốn tab kia là mục giả. Chúng quay lại cùng màn của chúng. Quay lại vẫn là Esc, ⌘[ và nút icon `nav-back`.

**Feed và thread**
- Thread trong feed là một dòng không viền: tiêu đề đậm vừa, số liệu mờ ngay sau ("2 reply · 1 thread con", ẩn số 0), "đang trả lời" khi có, giờ tương đối bên phải ("3 giờ trước", "hôm qua"; `workspace::time::ago`). Nhãn ngày ("Hôm nay", "Hôm qua", `dd-mm-yyyy`; `day_label`) là **một hàng ảo riêng** (`row-day-{id}`, padding cố định) trên thread đầu tiên của mỗi ngày tạo, để hàng thread không đổi cao khi một trang cũ chèn lên đầu; thứ tự giữ nguyên (cũ ở trên, dính đáy). Giờ ở bên phải là hoạt động cuối (không có thì giờ tạo). `shell::tick_times` dựng lại view khi phút của đồng hồ đổi (chỉ khi một màn có giờ đang hiện), và xin poll thức dậy ngay sau phút kế (không timer thread), để giờ tương đối không đứng yên.
- Thread con xen trong chat là dòng liên kết: nền `surface` + viền mảnh, "↳" (Lucide `corner-down-right`, mới), tiêu đề, số liệu mờ, chevron "›" bên phải; vẫn là một điểm Tab, Enter/Space/bấm mở.
- Tin của bot: một dòng mờ "Leader · 09:00" (caption, secondary), không còn khối avatar; tên truy cập của nhóm vẫn "Leader, 09:00". "Đã dùng N công cụ" mờ, có chevron luôn hiện (kit chỉ hiện mũi tên khi rê chuột). Dòng meta của run thẳng lề với chữ (`FOOTER_OUTDENT`, bù padding của nút kit) và mờ.
- **Câu chữ:** "(observed)" → "(đo được)" (`UnknownValue::display`, cả inspector); chip "Context: Unknown" → dòng mờ "Ngữ cảnh: chưa rõ" (`UnknownValue::caption_chip` / `display_vi`, lý do ở tooltip, không nền, không số). **Luật Unknown vẫn giữ:** giá trị chưa có là chữ, không bao giờ 0, "—" hay phần trăm. Ngoài chip composer, footer và inspector vẫn viết "Unknown" (từ `UNKNOWN_TEXT`, xem rủi ro trong review).

**Không làm:** màn Home, bộ chọn model/mode, đổi font, vá rune-kit, đổi luật theme. (Non-goal "không đổi font" được sửa ở Lô 19: theme OpenCode của Rune mang InterVariable và IBM Plex Mono, ADR-0026.)

## Lô 14.2: bộ chuyển dự án (2026-12-03, TL, nhánh `m2/shell-native`)

Hợp đồng 11 (ADR-0024): cây dự án → group → thread → thread con. Hàng đầu của sidebar thành **bộ chuyển dự án**; ảnh trước | sau | demo ở `docs/delivery/runs/M2/evidence/project-ui/compare/` (demo opencode không có bộ chuyển dự án: so với hàng sidebar xung quanh).

- **Nút + menu** (`workspace/projects.rs`): `[huy hiệu] Dự án ▾` là một `Button` ghost (`label_with`: huy hiệu theo id, tên cắt "…", chevron), mở `kit::Menu` ở lớp phủ gốc của cửa sổ: mỗi dự án một hàng (huy hiệu, tên, "N group", ✓ ở dự án đang mở), vạch ngăn, "Dự án mới" (icon +). Menu mở bằng Enter trên nút và dừng focus ở dự án đang mở; ↓/↑ đi, Enter chọn, Esc đóng và trả focus về nút (kit lo). Khoá: `sidebar-project`, `project-menu`, `project-{id}`, `project-new`.
- **"Dự án mới"** là `kit::Dialog` một ô tên bắt buộc (cùng khung với Group mới/Thread mới: `Dialog::NewProject`, `Request::Project`, vé `ticket`); tạo xong tự chuyển sang dự án mới, trống ("Chưa có group"); từ chối tên là một câu riêng ("Tên dự án không hợp lệ…") và giữ chữ đã gõ.
- **Sidebar chỉ liệt kê group của dự án đang mở** (`list_groups_in`); "Group mới" tạo trong đó (`create_group_in`); breadcrumb bắt đầu bằng dự án. Group của dự án vừa rời được giữ (`group_cache`) và hiện ngay khi quay lại trong lúc daemon liệt kê lại; câu trả lời cho dự án đã rời bị bỏ.
- **Nhớ dự án:** `Prefs::last_project` (một dòng `last_project=<id>` chỉ khi id là ASCII in được, không dấu cách, ≤ 128 byte), kiểm với danh sách khi khởi động (id không còn: dự án hoạt động gần nhất).
- **Daemon cũ** (không biết `project.*`): `project.list` bị từ chối, **không có bộ chuyển**, sidebar liệt kê và tạo group như trước, không gọi `*_in` (ADR mục 11: `create_group_in` trên daemon cũ thật sự tạo group không dự án).
- **Con trỏ cũ** ("invalid cursor") ở trang sau của dự án hay group: liệt kê lại từ trang đầu, một lần.
- Cửa sổ hẹp: bộ chuyển nằm trong drawer, menu mở trên drawer, chọn dự án giữ drawer mở (việc tiếp theo là chọn group), Esc đóng menu trước drawer. Sidebar thu về rail không có bộ chuyển (mở rộng sidebar để đổi dự án).
- Không thêm phím tắt toàn cục cho menu: kit không có mẫu phím tắt cho trigger của `Menu` (chỉ Enter/Space trên nút).
- Dev (`EMZA_DEV_PROJECT_MENU`, `EMZA_DEV_PROJECT=second`, `EMZA_DEV_DIALOG=project`): chỉ để chụp ảnh.

**Lô 14.3 (UI): "Đổi tên dự án"** (T36, cùng ngày, theo yêu cầu của session cha khi `project.rename` có kiểu). Mục cuối của menu dự án (icon `square-pen`, khoá `project-rename`) mở cùng `kit::Dialog` với tên dự án đang mở được chọn sẵn (gõ để thay); Enter gọi `Client::rename_project`; câu trả lời đổi tên ở nút, menu và breadcrumb (`last_activity_at` giữ nguyên: đổi tên không phải hoạt động). Tên trống không gửi; tên giữ nguyên thì đóng dialog, không gửi. Từ chối có câu riêng: tên không hợp lệ, dự án không còn nữa ("Dự án này không còn nữa", danh sách dự án được liệt kê lại), daemon chưa đổi tên được ("Runtime chưa hỗ trợ đổi tên dự án. Hãy cập nhật runtime."); dialog giữ chữ đã gõ. Hết hạn như các lần tạo khác. Chế độ fixture đổi tên tại chỗ. Hook chụp ảnh: `EMZA_DEV_DIALOG=rename-project`.

## Lô 16: nút "Thread mới" và composer (2026-12-03, TL, nhánh `m2/composer-polish`)

Owner mở app (bản tích hợp `96b091e`, feed của một group trống, nền sáng, màn 1x): "nút thread mới hơi thô, composer khá là trống thiếu các attachment". Ảnh trước | sau | demo (`home.png`, `session-bottom.png`, `session-light.png`) ở `docs/delivery/runs/M2/evidence/composer-polish/compare/`.

- **"Thread mới" là hành động nhẹ** như "New session" của demo (`slice_ui::action_button`, kit `Button` `GhostMuted` cỡ Large): icon `SQUARE_PEN` + nhãn, mực muted, không nền, không viền, không bóng; nền chỉ hiện khi hover/nhấn; cao 28 pt như `IconButton`; tên truy cập "Thread mới", tooltip "Thread mới  ⌘N", vòng focus của Emza; vẫn ở chỗ cũ trên thanh feed. "Thread con" của thanh thread dùng cùng kiểu (icon +). Trước đây là kit `Button` `Neutral` mặc định (nền và viền), nên nặng.
- **Một toolbar cho hai composer** (`components/composer_toolbar.rs`, `ComposerToolbar`): "Đính kèm" (disabled, "Chưa có trong bản này", ra khỏi thứ tự Tab), dòng ngữ cảnh **chỉ ở nơi có run** (composer của thread), khoảng trống, hành động (Gửi, hoặc Dừng khi có run chạy). Khoá cố định: `composer-toolbar`, `composer-attach`, `composer-send`. Composer của feed trước đây chỉ có nút gửi (khoá `feed-composer-toolbar`/`feed-composer-send`, đã bỏ). **Không** có bộ chọn mode, model hay mức suy nghĩ (M3, không hardcode provider/model); test kiểm không có chữ nào như thế.
- **Fill composer ở nền sáng là trắng của panel** (`Theme::field`: sáng thường → `window`; tối và tương phản cao giữ `layer_01`): `layer_01` ở theme sáng là xám xanh. Viền mảnh `hairline` giữ nguyên.
- **Nút Gửi (icon) lúc disabled là một ô trung tính mờ với mũi tên mờ** như `session-bottom.png` (`kit::quiet_primary`: ô 8 % và mũi tên 60 % của mực secondary, không sheen/bóng/hover/press), không còn là accent nhạt. **Đảo một phần quyết định Lô 13** ("nút chính luôn accent, nhạt khi tắt"): chỉ cho nút Gửi dạng icon; nút chính dạng chữ của dialog vẫn là accent nhạt (`kit::primary_button`) vì nó đứng cạnh "Hủy". Bật lên vẫn là accent.
- Padding và khoảng cách: đo lại theo demo (placeholder cách mép trên ~22 pt, toolbar cách mép dưới ~17 pt tính tâm), đã khớp, không đổi.

## Lô 19: theme OpenCode của Rune làm nền (spike, 2026-12-03, TL, nhánh `m2/composer-polish`)

Owner: "nhìn nó thô thật mà? đã sử dụng rune chưa?". Gốc không nằm ở chi tiết mà ở token: kit của Emza dựng từ ba màu hạt giống, còn demo dùng crate theme `rune-theme-opencode`. [ADR-0026](../adr/ADR-0026-opencode-theme-as-ui-base.md), ảnh trước | sau | demo ở `docs/delivery/runs/M2/evidence/opencode-theme/compare/`.

- `Theme::kit()` chuẩn là `rune_theme_opencode::kit(dark)` (kèm màu vòng focus của Emza); high contrast vẫn dựng từ hạt giống.
- `Palette` chuẩn tính từ theme (`opencode.rs`): `window`=`bg_base`, `sidebar`=`bg_deep`, `surface`=`layer_01`, `elevated`=`layer_02`, chữ và trạng thái từ token; chữ không đạt 4.5:1 trên một lớp thì dùng màu Emza cũ (`SEED_DARK`, `SEED_LIGHT`): cảnh báo và thành công ở nền sáng.
- `success` là token riêng (chấm "Đã kết nối" xanh lá), vì accent của theme là xanh dương.
- Font: InterVariable và IBM Plex Mono qua `AppSpec` (`emza_design_system::{FONTS, FAMILIES}`).
- Huy hiệu chữ từ token `avatar-*` của theme (6 tint). High contrast giữ bảng dẫn xuất.
- Các mục 17.1 chỉ đổi token (fill composer, màu nút Gửi, fill bong bóng, bóng composer) bỏ: theme quyết. Phần bố cục của 17.1 làm sau khi spike được duyệt.
- Cập nhật ghi chú Lô 16: nền composer sáng là trắng của panel (`Theme::field`) vẫn đúng, nhưng `layer_01` của theme sáng là `#fafafa` chứ không còn xanh xám.
