# Lô 13: chỉnh giao diện sau khi owner xem ở màn 1x (làn UI, nhánh `m2/polish`)

**Kết quả: SUBMITTED, chưa DONE.** Cả 8 việc ở 13.2 đã làm, có test và mutation; ảnh trước/sau ở `--scale 1` và `--scale 2`. Chưa xem trên cửa sổ macOS thật của owner (1920×1080 1x). Không đổi font, không đụng bộ vẽ chữ của Rune, không vá rune-kit, không thêm tính năng, không đụng daemon hay wire.

Nhánh `m2/polish` cắt từ `m2/integration` `846bb78`; không push, không merge, commit không trailer.

## 8 việc và kết quả

| # | Việc | Kết quả | Test / mutation |
|---|---|---|---|
| 1 | Scrim | `kit::overlay` đặt `c.scrim`: **12 %** sáng, **30 %** tối (như kit), **45 %** tương phản cao (`kit::scrim_alpha`). Áp cho dialog, palette ⌘K, "Dừng rồi gửi", toast (cùng `kit::overlay`). Dialog sáng nổi bằng bóng, viền mảnh 1 pt `border` (HC giữ vòng 2 pt) | `kit::tests::the_scrim_is_light_in_the_light_theme_and_firm_in_high_contrast`, `t23_high_contrast_overlays_keep_an_edge` · `L13/scrim-light` |
| 2 | Nút | Nút chính luôn accent; tắt thì accent nhạt (`PRIMARY_DISABLED_ALPHA` 0,38, chữ `accent_fg`), không sheen/bóng/hover. "Hủy" là `ButtonVariant::Neutral` (nền + viền). Áp cho mọi dialog và nút Gửi. **Đảo quyết định T21/T23**, lý do ghi ở `docs/ui/design-system-audit.md` (mục Lô 13) | `the_disabled_primary_is_the_accent_faded`, `lo13_send_is_the_faded_accent_…`, `t23_group_dialog_…_disabled_primary`, `t20_…` · `L13/disabled-primary-grey`, `L13/send-disabled-grey` |
| 3 | Bỏ mục giả | Inbox, My Work, Calendar bị xoá khỏi sidebar cùng `personal_row` và hằng `SOON`, `DISABLED_OPACITY` | `the_sidebar_has_no_fake_inbox_my_work_or_calendar` · `L13/fake-items-back` |
| 4 | Câu chữ | Bảng bên dưới. Tên dự án "Runtime cục bộ" → "Emza"; footer không lặp tên | `t30_the_status_bar_says_the_connection_as_a_dot_and_a_word_without_a_chip`, `the_chrome_names_the_project_once_…` · `L13/footer-project` |
| 5 | Bố cục | Dòng trống của sidebar thẳng hàng với các hàng, có khoảng thở; màn chính có trạng thái trống riêng (tiêu đề, mô tả, nút accent "Tạo group"); ✕ của ô tìm chỉ khi có chữ; "Đã kết nối" là chấm + chữ, không ô nền (`StatusBar`) | `the_empty_main_pane_explains_a_group_…`, `the_search_clear_button_shows_only_when_there_is_text`, `the_chrome_names_the_project_once_…` · `L13/empty-button-off`, `L13/search-clear-always` |
| 6 | Thẻ feed | Không còn vạch trái (`Card::accent` trong suốt); meta một dòng "20-11 · 2 reply · 1 thread con", số 0 ẩn (cả ở tên truy cập); vòng focus 2 pt của `Theme::focus_ring` chỉ khi bàn phím đặt focus lên danh sách (`focus_ring_for`), không lúc mở, không sau khi bấm | `a_card_says_its_meta_on_one_line_with_dots_and_leaves_out_zeros`, `the_feed_list_shows_focus_only_from_the_keyboard`, `the_feed_stacks_cards_…` · `L13/hide-zero-counts`, `L13/meta-separator`, `L13/ring-after-click` |
| 7 | Caption | `Fonts.caption`, `caption_medium` 12/16 (`theme::CAPTION_SIZE`); `docs/ui/workspace.md` dòng Typography đã sửa | `captions_are_twelve_over_sixteen`, `captions_are_twelve_points_on_screen` · `L13/caption-size`, `L13/caption-on-screen` |
| 8 | Xem bằng mắt | Xem ảnh 1x sáng/tối. Nền dialog sáng đo được **#F7F8FD** (xanh xám) → **#FFFFFF** (trắng cửa sổ). Khoảng cách trong dialog (đầu 16, thân 8, chân 16) giữ nguyên, ổn. Chữ phụ `#626773` trên trắng 5,66:1 (AA). Khung soạn ở feed (theme sáng) còn nền `layer_01` hơi xanh: **chưa chỉnh**, ngoài phạm vi "nền dialog" | `a_light_dialog_is_the_window_white_with_a_hairline_edge` · `L13/dialog-surface` |

**Giới hạn đã biết (vòng focus):** Rune không cho `ElementInfo` biết vòng `focus_ring_for` có được vẽ hay không, nên test kiểm điều kiện đi trước (danh sách feed có `focus_visible` hay không sau khi bấm, sau ⌘[, sau Tab) và hình là ảnh `after/feed-keyboard-*-1x.png`. Mutation `L13/ring-after-click` bắt phần logic của app (nơi trả focus về danh sách); thay `focus_ring_for` bằng `outline` thì không có test nào đỏ. Vòng viền của dialog thì đọc được ở cây phần tử đã chụp (`after/dialog-*.tree.txt`, mục `shadows` của `create-dialog`).

## Bảng chuỗi: trước → sau (owner duyệt)

| Chỗ | Trước | Sau |
|---|---|---|
| Dialog "Group mới", mô tả | Group gom các thread cùng chủ đề; đứng thay một project cho tới khi có project. | Gom các thread cùng chủ đề vào một nơi. |
| Dialog "Thread mới", mô tả | Một ngày làm việc, hoặc một việc riêng. Sửa tên nếu muốn. | Mỗi thread là một việc hoặc một ngày làm việc. Bạn có thể đổi tên. |
| Dialog "Thread con mới", mô tả | Việc con của “{tên thread}”. | Tách một việc nhỏ ra khỏi “{tên thread}”. |
| Tên dự án (đầu sidebar, daemon thật) | Runtime cục bộ | Emza |
| Tên dự án khi chưa có (dự phòng) | Project | Emza |
| Tên truy cập của đầu sidebar | Project {tên} | Dự án {tên} |
| Footer, bên trái | thư mục + {tên dự án} | (bỏ) |
| Footer, tên truy cập | {tên dự án}, Đã kết nối | Đã kết nối |
| Footer, trạng thái kết nối | chip xám "Đã kết nối" | chấm + chữ "Đã kết nối" (cùng với "Đang kết nối lại", "Mất kết nối", "Chưa rõ") |
| Sidebar trống | Chưa có group. Bấm Group mới để bắt đầu. | Chưa có group nào. |
| Màn chính trống | Chưa có group nào. Tạo group để bắt đầu. + nút "Group mới" | Tiêu đề "Chưa có group"; "Group gom các thread cùng chủ đề. Tạo group đầu tiên để bắt đầu."; nút accent "Tạo group" |
| Mục sidebar | Inbox, My Work, Calendar (tooltip "Chưa có trong bản này") | (bỏ) |
| Meta thẻ feed | "20-11  2 reply  0 thread con" rồi dòng "Reply cuối 20-11" | "20-11 · 2 reply" ("Reply cuối …" chỉ khi khác giờ tạo; số 0 ẩn) |
| Tên truy cập của thẻ | Tiêu đề, 4 reply, 0 thread con, reply cuối 16:00, đang trả lời | Tiêu đề, 4 reply, reply cuối 16:00, đang trả lời |

Không đổi: các câu lỗi có chữ "runtime" (banner, "Runtime chưa hỗ trợ group…", "Chưa làm mới được: …"), nhãn nút ("Hủy", "Tạo group", "Tạo thread", "Dừng rồi gửi"), "Thread mới", "Group mới", "Tìm group". Tên dự án "Emza" là đề xuất của tôi (tên sản phẩm, đã có ở tiêu đề cửa sổ); chưa có khái niệm project thật tới M3.

## Ảnh trước/sau

Lệnh (mỗi ảnh một lần, offscreen, mock `normal` 10 s, cửa sổ 1280×800; ảnh `--scale 2` là 2560×1600) ở [scripts/snap.sh](scripts/snap.sh), log ở `before/snap-commands.log` và `after/snap-commands.log`:

```
env EMZA_PREFS_DIR=… EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 <ENV> target/debug/emza-desktop --theme <light|dark> --size 1280x800 --scale <1|2> --at 2.0 --snap <png> --tree <txt>
```

`<ENV>`: `EMZA_DEV_EMPTY=1` (trống, hook mới), `EMZA_DEV_DIALOG=group`, (không có) cho feed, `EMZA_DEV_ROUTE=thread`. Chỉ ở `after/`: `EMZA_DEV_FEED_KEYBOARD=1` (hook mới: focus danh sách feed bằng phím một lần), `EMZA_DEV_PALETTE=1`, và dialog ở tương phản cao.

| Màn | Trước (sáng 1x) | Sau (sáng 1x) | 2x, tối |
|---|---|---|---|
| Trống | [before/empty-light-1x.png](before/empty-light-1x.png) | [after/empty-light-1x.png](after/empty-light-1x.png) | `…-2x.png`, `…-dark-…` cùng thư mục |
| Dialog Group mới | [before/dialog-light-1x.png](before/dialog-light-1x.png) | [after/dialog-light-1x.png](after/dialog-light-1x.png) | |
| Feed | [before/feed-light-1x.png](before/feed-light-1x.png) | [after/feed-light-1x.png](after/feed-light-1x.png) | |
| Thread | [before/thread-light-1x.png](before/thread-light-1x.png) | [after/thread-light-1x.png](after/thread-light-1x.png) | |

Đủ 16 ảnh mỗi bộ: `{empty,dialog,feed,thread}-{light,dark}-{1x,2x}.png` (kèm `.tree.txt`). Thêm ở `after/`: `feed-keyboard-{light,dark}-1x.png` (vòng focus của thẻ), `palette-{light,dark}-1x.png`, `dialog-hc-{light,dark}-1x.png`. Bộ "trước" chụp từ mã `846bb78` cộng hook `EMZA_DEV_EMPTY` (chưa đổi giao diện), cửa sổ 1280×800; ảnh dialog của session cha ở 1100×760 cùng mã nên giống về nội dung.


## Review độc lập (opus, chỉ đọc) và cách xử lý

8 mục, 6 lỗi thật (đã sửa ở `374dd27`), phần còn lại là dọn:

| # | Mức | Lỗi | Sửa / test / mutation |
|---|---|---|---|
| 1 | Cao (HC) | Màu viền overlay bị `Kit::ring` tô lại thành 10 % đen: vòng HC 2 pt (từ T23) và viền 1 pt mới đều ra `#0000001a`; test chỉ đọc `elevation` đã lưu, không đọc cái được vẽ | `overlay` đặt `ring = None`; đọc lại cây phần tử đã chụp: HC `#000000` 2 pt, sáng `#DADDE3` 1 pt, tối `#2F3137` 1 pt · `a_light_dialog_is_the_window_white_with_a_hairline_edge` (có `k.ring.is_none()`) · `L13/overlay-ring-recolor` |
| 2 | Trung bình | ✕ của ô tìm kiếm không làm gì khi bấm (kit chỉ chạy qua `on_action`; lỗi có từ trước, nhưng nay ✕ hiện đúng lúc có chữ) | `.on_action` xoá ô và giữ focus · `pressing_the_search_clear_button_empties_the_field_and_keeps_focus` · `L13/search-clear-action` |
| 3 | Thấp | Meta thẻ không xuống dòng ở cửa sổ hẹp | `.wrap()` |
| 4 | Trung bình | Focus bàn phím có thể vô hình: vòng chỉ ở thẻ con trỏ, thẻ này bị ảo hoá mất khi cuộn đi | Focus bàn phím vào danh sách thì cuộn thẻ con trỏ vào khung · `tab_onto_the_feed_list_shows_the_cursor_card` · `L13/focus-brings-card`. **Lỗi ẩn đi kèm:** `scroll_into_view_in` dùng khoá thẻ, mà khoá hàng ảo là `row-card-*` từ review Lô 12, nên ↑/↓/Home/End không tới được thẻ chưa dựng; nay dùng `card::row_key` · `home_scrolls_an_unmounted_card_into_view` · `L13/scroll-by-card-key` |
| 5 | Thấp | Alpha thẳng bỏ qua `Kit::alpha` (cửa sổ pha trộn tuyến tính) | Scrim và nút chính tắt qua `k.alpha(..)`; test so với `kit().alpha(..)` |
| 6 | Thấp | Trạng thái trống mất `role("status")` | `empty-hint` là status |
| 7 | Thấp | Chú thích cũ (`icon.rs`, `design-system-audit.md`, `rune-kit-catalog.md`, comment "Group mới"), "Huỷ" ở hộp "Dừng rồi gửi", dự phòng tên dự án lặp `live::PROJECT` | Sửa; "Huỷ" → "Hủy" (khớp bảng chuỗi) |
| 8 | Thấp | Assert yếu (`!weekly.contains('0') || …`, `"0 "` bắt nhầm "10 reply", dung sai 12 điểm) | Siết lại |

Reviewer xác nhận ổn: `StatusBar` rỗng bên trái (spacer thay chữ, `middle` đứng chỗ cũ), người dùng `kit::overlay`/`primary` (chỉ dialog, "Dừng rồi gửi", palette, toast), khoá `empty-new-group`, thẻ con trong thread, `CARD_HEIGHT` 68 khớp đo, `last_reply` so chuỗi.

## Lệnh và kết quả

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `EMZA_CI_DENY=0 scripts/ci-local.sh` (HEAD, sau review) | 0 | **703 pass, 0 fail, 3 ignored**; fmt, check, clippy `-D warnings`, test, doctest, architecture + self-test, kit-guard + self-test, graph + self-test PASS. **cargo-deny SKIPPED** (cần tải cơ sở dữ liệu advisory từ mạng, `EMZA_CI_DENY=0`; không chạy `cargo fetch`, không ghi PASS) | [ci-local.log](ci-local.log) |
| `cargo test --workspace` | 0 | 703 pass | |
| `scripts/dev-desktop.sh --check` (HEAD) | 0 | 3/3 kịch bản với daemon thật. Lần chạy đầu đỏ 3/3 vì test daemon thật còn đòi nhãn "Runtime cục bộ" (tên dự án cũ); sửa test, chạy lại xanh | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | PASS (real daemon) | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | | [release-check.log](release-check.log) |
| `cargo xtask check-ui-kit` | 0 | "55 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | |
| `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, `check-architecture` | 0 | sạch | |
| `mutate.py` (17 mutation `L13/*`) | 0 | **17/17 đỏ** (13 + 4 của review) (chạy trong worktree riêng, chung `CARGO_TARGET_DIR`, sau đó `touch` nguồn) | [mutation.log](mutation.log) |
| `scripts/snap.sh before` / `after` | 0 | 16 / 22 snap exit 0 | `before/snap-commands.log`, `after/snap-commands.log` |

## Rủi ro và việc để lại

- Chữ ở 1x vẫn mềm hơn ở 2x: Rune vẽ như CoreText (chẩn đoán 13.1). Caption 12 giúp phần nhỏ nhất, chưa phải thuốc chữa; chưa xem trên màn 1920×1080 thật.
- Khung soạn của feed ở theme sáng còn nền hơi xanh (`layer_01` của kit), chỉ nền dialog được chỉnh.
- Nút chính tắt (accent 38 %) có chữ trắng tương phản thấp theo thiết kế (control tắt không phải đáp ứng AA); đã đo, không đổi.
- Hàng cao ước lượng của feed (`CARD_HEIGHT`) 92 → 68 theo thẻ mới; thẻ có meta xuống dòng (cửa sổ hẹp) cao hơn, cuộn vẫn đúng (virtual list đo lại).
- Chữ nhỏ bên trong control của kit (ví dụ chú thích trong menu) vẫn theo kit (11), vì ngoài `Fonts` của Emza.
