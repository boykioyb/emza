# M2-T23: dialog sidebar dùng preset kit Rune (TL, 2026-12-02)

**Kết quả:** đã làm xong yêu cầu 1–5 và kiểm bằng headless cùng `--snap` offscreen. Chưa kiểm trên cửa sổ macOS thật.
- `scripts/ci-local.sh` exit 0 (`CI-LOCAL: PASS`, 350 pass / 0 fail / 1 ignored).
- `scripts/dev-desktop.sh --check` exit 0 (3/3).
- 14 test mới: 13 trong `apps/desktop/src/shell/tests_t23.rs` và 1 unit test `clamp_title`.
- Đổi 1 assert cũ, có ghi lý do (s2_3).
- 15/15 snap @2x 1440x900 exit 0.
- 2 ảnh ghép cùng tỉ lệ [ảnh owner | app sau | kit demo].

Bối cảnh: chủ dự án viết "mấy cái như tạo group các thứ đang là modal hay là gì thế thôi thấy nó thô quá" ([ảnh](composites/owner-before.png)). Trước T23, "Tạo group", "Đổi tên", "Lưu trữ" và "Thao tác thread" đều là `dialog_panel` tự vẽ:
- hộp xám neo ở mép trên, không scrim;
- ô nhập viền accent dày;
- nút xếp dọc full-width, không có nút ✕.

## Bảng yêu cầu

| # | Yêu cầu PO | Trạng thái | File | Test / evidence |
|---|---|---|---|---|
| 1 | Thay mọi dialog tự vẽ (`dialog_panel`) bằng `rune_kit::Dialog`: có scrim, căn giữa theo layer của Rune, `.fit()`, nút ✕ có `close_label` tiếng Việt | **Xong** (headless + snap) | `apps/desktop/src/sidebar/view.rs` (`overlays`, `group_dialog`, `rename_dialog`, `archive_dialog`; xoá `dialog_panel`, `dialog`), `apps/desktop/src/shell/view.rs` (`kit::root`), `crates/design-system/src/kit.rs` (`dialog`, `overlay`, `root`) | `assert_kit_dialog` trong 5 test: role `dialog`, tên = tiêu đề, scrim phủ đúng 1440x900 với fill `scrim` của kit, tâm panel lệch <1 pt so với tâm cửa sổ, rộng ≤ `size::DIALOG`, ✕ tên "Đóng". "Thao tác thread" chuyển sang **kit `Menu`** ngữ cảnh (xem ADR) |
| 2 | Bố cục chuẩn: title + caption mô tả màu secondary; input kiểu kit viền mảnh; hàng nút phải: "Hủy" ghost, "Tạo group" primary emerald, disabled khi tên rỗng; xoá/lưu trữ dùng preset destructive; lỗi dưới input dạng caption màu danger | **Xong, có 2 điểm theo kit thay vì đúng chữ spec** (T23-F02, F03) | `sidebar/view.rs` (`title_field`, `field_error`, `title_body`), `kit.rs` (`dialog_body`, `dialog_actions`, `primary`, `primary_button`, `dialog_button`) | `t23_group_dialog_is_the_kit_dialog_with_a_disabled_primary` (mô tả = `text_secondary`; Hủy đứng trước primary; nút căn phải, cách mép 16 pt; primary rỗng thì không focus được, fill `muted_control`, bấm vô tác dụng; chỉ có dấu cách cũng tính là rỗng), `..._submits_with_enter...` (có tên thì fill = `accent`), `t23_archive_dialog_uses_the_destructive_preset` (ink = `danger.fg` của kit), `t23_title_field_limits_graphemes_and_shows_the_error_as_a_caption` (role `alert`, màu `danger`, cỡ caption, nằm dưới field) |
| 3 | Giữ hành vi: Enter submit; Esc / click ngoài / ✕ đóng; focus vào input khi mở và trả về nơi mở; sau khi tạo group thì `scroll_into_view` + focus group mới; IME (T13); đèn (T20-fix), Settings (T22), ⌘K/⌘N/⌘,/⌘⇧I | **Xong (headless)** | `sidebar/view.rs`, `sidebar/state.rs` (`clamp_title`, `has_title`) | `t23_every_way_out_closes_the_group_dialog_and_returns_focus` và `..._rename_dialog_and_returns_to_the_row`: mỗi đường Esc / ✕ / click ngoài / Hủy đều đóng, không tạo hay sửa gì, click ngoài không lọt xuống row bên dưới, focus về `new-group` hoặc row thread. `..._submits_with_enter_and_focuses_the_new_group`, `t23_rename_dialog_saves_with_enter_and_returns_to_the_row`, `t23_title_field_keeps_ime_composition`, `clamp_title_cuts_at_the_grapheme_limit...`. Các test cũ (T13 IME, T20-fix đèn, T22, phím tắt) vẫn xanh trong `ci-local` |
| 4 | Audit overlay và form tự vẽ khác (menu hover thread, ⌘K, inspector…), chuyển sang preset kit; liệt kê đã sửa gì | **Xong** | xem mục "Audit overlay" bên dưới | `t23_right_click_opens_the_kit_context_menu`, `t23_menu_pin_and_rename`, `t23_palette_geometry_is_tokens` |
| 5 | Không hex/px trong view; token thiếu thì thêm tối thiểu ở design-system và ghi audit §4; test cũ giữ nguyên, assert chỉ đổi khi cần và có lý do; test headless cho từng dialog | **Xong** | `crates/design-system/src/lib.rs` (`size::DIALOG`, `size::PALETTE`), `docs/ui/design-system-audit.md` §4 "Bổ sung T23" | `no_hex_color_literals_in_apps_desktop` xanh. View mới không có số px. Assert đổi duy nhất: `slice_tests.rs` s2_3, lý do trong comment (kit `TextInput` đặt focus vào editor con `input` bên trong `rename-title`) |
| + | T22-F01: thoát Cài đặt mở từ ⌘K thì focus về composer | **Đã sửa** | `shell/actions.rs` (`open_settings_tx`), `chat/mod.rs` (re-export `COMPOSER_INPUT`) | `t23_leaving_settings_opened_from_the_palette_returns_to_the_composer` |
| + | T21-F01: ⌘K còn số px | **Đã sửa** | `shell/view.rs` (`overlay_box`) | `t23_palette_geometry_is_tokens` (1440 và 420) |

## Audit overlay (mục 4)

| Overlay | Trước | Sau | Lý do |
|---|---|---|---|
| Tạo group | `dialog_panel` tự vẽ, neo trên, nút dọc | kit `Dialog` (`group`), có mô tả | yêu cầu 1 |
| Đổi tên thread | `dialog_panel` | kit `Dialog` (`rename`) | yêu cầu 1 |
| Lưu trữ thread | `dialog_panel`, nút "Lưu trữ thread" kiểu thường | kit `Dialog` (`archive`) + `ButtonVariant::Danger`, focus đầu tiên ở "Hủy" | yêu cầu 1, 2 |
| Thao tác thread (chuột phải) | `dialog_panel` 3 nút full-width + Hủy | kit `Menu` ngữ cảnh tại con trỏ: Ghim/Bỏ ghim, Đổi tên… (F2), Lưu trữ… (danger) | đúng spec `slice-1-screens.md` §S2 ("chuột phải: Pin/Unpin, Đổi tên, Archive (xác nhận)"); thao tác chuột phải trên macOS mở menu, không mở dialog |
| ⌘K palette | `overlay_box` dùng 420 / 32 / 200 / 64 px | giữ là launcher không scrim, mọi kích thước theo token (`size::PALETTE`, `space::LG`, `TITLEBAR_H + space::MD`) | ADR bên dưới; đóng T21-F01 |
| Inspector nổi (cửa sổ hẹp) | `.modal(true)` trên panel có viền trái | giữ | đây là sheet bám cạnh phải, độ rộng lấy từ `layout::compute` (`InspectorMode::Overlay(w)`, kẹp trong `INSPECTOR_MIN..MAX`), không có số px rời trong view |
| Drawer sidebar (< 560) | `.modal(true)` trên chính sidebar | giữ | sheet bám cạnh trái, cùng component sidebar |
| Menu hover thread | không có | — | hiện không có (icon `ELLIPSIS` chưa dùng); hover chỉ hiện meta (T20) |
| Ô tìm thread | `text_input` core | giữ | không phải dialog. Đã có style `field()`; chuyển sang kit `TextInput` thì phải đổi kiểu test T12, ngoài phạm vi |

## ADR ngắn

**ADR-T23-1: "Thao tác thread" là kit `Menu`, không phải `Dialog`.**
- Bối cảnh: chuột phải trên row mở một dialog có 3 nút.
- Phương án:
  - (a) kit Dialog có 3 nút;
  - (b) kit `Menu` ngữ cảnh tại con trỏ.
- Chọn (b): khớp spec S2 và cách macOS làm; ít bước hơn; mục nguy hiểm có màu danger và vẫn đi qua dialog xác nhận.
- Hệ quả: menu không có scrim tối, chỉ có lớp trong suốt bắt click ngoài (test kiểm fill = TRANSPARENT). Đóng menu thì trả focus về row.
- Đảo ngược: đổi `actions_menu` thành `kit::dialog`, khoảng 30 dòng.

**ADR-T23-2: ⌘K giữ dạng launcher không scrim.**
- Palette là công cụ chuyển nhanh: neo trên, không làm tối cửa sổ, giống Spotlight và Raycast. Không phải dialog xác nhận.
- Đã dùng `kit::popover_surface` (T21). T23 chỉ đổi số px sang token.
- Hệ quả: test cũ trên `palette` (T19, T21) giữ nguyên.

**ADR-T23-3: `kit::root` luôn bọc `shell-root`, kể cả khi layer rỗng.**
- Mục đích: element path không đổi khi dialog mở hay đóng, nên focus và test theo path ổn định.
- `cx.window_layout("shell-root")` tìm theo key nên vẫn chạy.

## Lệnh

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `cargo test -p emza-desktop --bin emza-desktop -- t23 s2_ clamp_title --nocapture` | 0 | 23/23 pass | [t23-tests.log](t23-tests.log) |
| `scripts/ci-local.sh` | 0 | `CI-LOCAL: PASS`, mọi gate 0/0. 350 pass / 0 fail / 1 ignored; `emza-desktop` 153 + 1 ignored, `emza-design-system` 56 | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | 3/3 (daemon thật + mock provider, không mở cửa sổ) | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/snap.sh` | 15× exit 0 | light / dark / HC dark × group, group-text, rename, archive, menu | [snap-commands.log](snap-commands.log) |
| `scripts/compose.sh` | 0 | 2 ảnh ghép | `composites/` |

Lần chạy `ci-local` đầu tiên trả exit 1 vì chỉ lỗi `fmt` (file test mới). Sau `cargo fmt --all` chạy lại thì exit 0; log trên là lần chạy lại.

## Ảnh

Tất cả là `--snap` offscreen @2x, 1440x900, dùng hook dev `EMZA_DEV_DIALOG` (chỉ có ở debug):
- `snaps/{light,dark,hc-dark}-group.png`: Tạo group, ô trống, primary bị tắt.
- `snaps/{light,dark,hc-dark}-group-text.png`: Tạo group có tên, primary màu emerald.
- `snaps/{light,dark,hc-dark}-rename.png`: Đổi tên thread.
- `snaps/{light,dark,hc-dark}-archive.png`: Lưu trữ thread? với nút Danger.
- `snaps/{light,dark,hc-dark}-menu.png`: menu ngữ cảnh (thêm, ngoài phần PO yêu cầu).
- `composites/tao-group-owner-after-kit-group.png` và `...-group-text.png`: [ảnh owner | app sau, cắt 1817x990 quanh dialog | kit `text-input` + `button` (panel tham chiếu)]. Cả ba đều @2x, không resize, nên cùng tỉ lệ.

Ảnh snap không có caret hay focus trong ô nhập vì hook dev mở dialog trước frame đầu tiên, không có `Tx` để đặt focus. Việc focus đã có test headless kiểm.

## Finding

- **T23-F01 (Minor, mở).** Menu ngữ cảnh chỉ mở được bằng chuột phải, chưa có phím (⇧F10 hoặc phím Menu). Hành vi cũ cũng vậy. Rename có F2, nhưng Ghim và Lưu trữ chưa làm được bằng bàn phím. Đề xuất: thêm ⇧F10 trên row ở task sau.
- **T23-F02 (Info, lệch chữ spec).**
  - Spec: mô tả là "caption". Bản này dùng style mô tả của kit Dialog (UI 13/20), vì kit không có tham số đổi font mô tả. Màu đã đổi sang `text_secondary` của Emza qua `kit::overlay`.
  - Nếu cần đúng caption 11 pt: chuyển mô tả vào body. Nhưng khi đó mất `description` a11y của panel, nên không làm.
- **T23-F03 (Info, lệch chữ spec).** Spec: title "UI medium". Bản này giữ style mặc định của kit:
  - Có mô tả (group, archive): 15/20 medium, giống gallery Rune.
  - Không mô tả (rename): `ui_medium` 13/16.
  - Đổi được bằng `DialogMetrics.title` nếu PO muốn.
- **T23-F04 (Info, nội dung).** "Lưu trữ" ở slice 1 gỡ thread khỏi danh sách và chưa có chỗ khôi phục. Mô tả dialog nói thật điều này ("Bản này chưa khôi phục lại được."). Tên "Lưu trữ" có thể gây hiểu lầm; PO quyết.
- **T23-F05 (Info).** Hook dev `EMZA_DEV_DIALOG=menu` dùng điểm cố định (120, 444) trong `slice_playback.rs`. Code này chỉ có ở debug, không phải view.
- **Đã đóng:** T22-F01 (focus về composer), T21-F01 (px của ⌘K).

## Chưa kiểm chứng

- Cửa sổ macOS thật: scrim, bóng, animation mở/đóng, click ngoài bằng trackpad, chuột phải bằng ctrl-click hoặc hai ngón.
- VoiceOver đọc tên, mô tả và role dialog, và đọc lỗi `alert`.
- IME thật (Telex, Kotoeri) với cửa sổ chọn ký tự. Headless chỉ giả lập `Ime::Preedit` / `Commit`.
- Phím Enter thật trên nút primary (`press_on_return`) qua đường `on_key_capture`.
- Chưa có review độc lập (đề xuất Dev-6).
