# Lô 19: theme OpenCode của Rune làm nền (spike, làn UI, nhánh `m2/composer-polish`)

**Kết quả: SUBMITTED (spike, chờ session cha duyệt ảnh), chưa DONE.** `Kit` và `Palette` của Emza lấy từ `rune-theme-opencode` (cùng repo, cùng rev `71add23` với `rune` và `rune-kit`), font InterVariable và IBM Plex Mono nạp qua `AppSpec`, huy hiệu chữ lấy từ token `avatar-*` của theme. Một commit riêng, revert được: `4e4b618` (code, test, ADR-0026, script); commit này là phần evidence và tài liệu.

Owner hỏi "nhìn nó thô thật mà? đã sử dụng rune chưa?": Emza dựng `Kit::from_palette_focus` từ ba màu hạt giống, mọi token khác tự suy ra. Chi tiết chẩn đoán, phương án và quyết định ở [ADR-0026](../../../../../adr/ADR-0026-opencode-theme-as-ui-base.md).

## Việc đã làm

| Yêu cầu | Kết quả | Test |
|---|---|---|
| `emza-design-system` lấy `Kit` từ `rune_theme_opencode::kit(dark)` | `Theme::kit()` chế độ tiêu chuẩn là kit của theme, thêm màu vòng focus của Emza lên `border_focus`; high contrast vẫn dựng từ hạt giống | `kit_cache_is_per_scheme_and_contrast`, `the_kit_carries_emzas_focus_ring_colour`, `the_type_scale_is_the_opencode_themes` |
| `Palette` ánh xạ từ `theme(dark)` để phần vẽ ngoài kit cũng theo theme | `opencode.rs`: `window`=`bg_base`, `sidebar`=`bg_deep`, `surface`=`layer_01`, `elevated`=`layer_02`, chữ, accent, trạng thái (bảng trong ADR). Màu chữ không đạt 4.5:1 trên một trong bốn lớp thì dùng màu Emza cũ cho token đó | `the_standard_palettes_come_from_the_opencode_theme_with_aa_fallbacks`, `all_text_tokens_meet_aa_on_all_layers` (thêm `success`), `the_fallback_palettes_meet_aa_on_all_layers` |
| `AppSpec` nạp `FONTS` / `FAMILIES` | `app_spec()` nạp 3 file font và `("Inter", "IBM Plex Mono")`, qua re-export của design-system | `lo19_the_app_loads_the_themes_fonts` |
| Huy hiệu chữ từ `avatar-background-*` / `avatar-text-*` | 6 tint (cyan, lime, mint, orange, pink, purple); màu vẫn theo id; high contrast giữ bảng dẫn xuất (5 màu khác nhau) | `the_standard_tints_are_the_themes_avatar_tokens`, `a_keyed_tint_follows_the_key_not_the_name`, `in_high_contrast_every_tint_…`, `a_group_badge_keeps_its_tint_when_the_group_is_renamed` |
| Accent theo theme | xanh `#3b5cf6` (sáng), chữ accent `#a2bcff` ở tối; chấm "Đã kết nối" dùng token `success` riêng (xanh lá), vì accent không còn là xanh lá | `lo19_the_connected_dot_is_the_success_colour` |
| Giữ phần riêng của Emza | high contrast (palette và kit từ hạt giống), scrim của `kit::overlay`, vòng focus, "Unknown" hiện chữ: không đổi, các test cũ vẫn đỏ-xanh như trước | toàn bộ test cũ còn xanh |
| Không lấy nhận diện OpenCode | không gọi `brand()`/ember, `app_icons`, `provider_icons` | |
| Bỏ các mục 17.1 chỉ đổi token | không làm: fill composer, màu nút Gửi, fill bong bóng, bóng composer (theme quyết) | |

## Ảnh trước | sau | demo

Lệnh ở [scripts/snap.sh](scripts/snap.sh) (offscreen, mock `normal` 10 s, cửa sổ **1280×820**; `--scale 2` là 2560×1640), log ở [before/snap-commands.log](before/snap-commands.log) và [after/snap-commands.log](after/snap-commands.log): 14 snap exit 0 trên 14 mỗi bên (group trống, feed, thread × sáng/tối × 1x/2x, và ⌘K ở 1x). `before/` chụp từ binary của `a03a85e` (Lô 16.1, chưa có theme), `after/` từ binary của `4e4b618`.

Ảnh ghép [scripts/compare.py](scripts/compare.py) (trái = trước, giữa = sau, phải = demo Rune):

| Ảnh | So với |
|---|---|
| [compare/feed-dark-vs-home.png](compare/feed-dark-vs-home.png) | `home.png` |
| [compare/thread-dark-vs-session-top.png](compare/thread-dark-vs-session-top.png) | `session-top.png` |
| [compare/thread-light-vs-session-light.png](compare/thread-light-vs-session-light.png) | `session-light.png` |
| [compare/feed-light-vs-session-light.png](compare/feed-light-vs-session-light.png) | `session-light.png` |
| [compare/empty-dark-vs-home.png](compare/empty-dark-vs-home.png), [compare/empty-light-vs-session-light.png](compare/empty-light-vs-session-light.png) | `home.png`, `session-light.png` |

Đổi từ nền theme (nhìn thấy ở ảnh): sidebar `#080808` và panel `#161616` ở tối, panel trắng và sidebar `#fafafa` ở sáng; composer và bong bóng là lớp `layer_01`; viền mảnh theo `border_base`; nút chính xanh dương; chữ là Inter biến thiên (13 pt, độ đậm 440, tracking của theme). Chưa đổi (thuộc phần bố cục của 17.1, làm sau spike khi được duyệt): nhãn ngày và giờ của feed, hàng 32 pt, chip thread con, bong bóng tin còn viền, icon ⌘ và bánh răng trên header.

## Test cũ bị đổi, và vì sao

| Test | Đổi gì | Lý do |
|---|---|---|
| `avatar::…every_tint_reads_on_the_layers_and_the_letter_reads_on_its_tile` | thành `in_high_contrast_every_tint_…` (chỉ high contrast) + hai test mới cho tint của theme | tint chuẩn không còn do Emza đặt; chữ huy hiệu của theme thấp hơn 4.5:1 ở vài cặp (bảng dưới), nên test ghim 3,0:1 |
| `avatar::a_keyed_tint_follows_the_key_not_the_name` | 5 màu → 6 màu (5 ở high contrast) | theme có 6 hue; high contrast: `success` bằng `accent_text` |
| `lib::layers_are_distinct` | palette tiêu chuẩn: `window` khác mọi lớp, các lớp còn lại đôi một khác nhau, trừ sidebar và surface ở nền sáng | `bg_deep` và `layer_01` của theme sáng cùng `#fafafa` |
| `lib::*` dùng `DARK`/`LIGHT` | dùng `palette(true/false)`; hằng cũ đổi tên `SEED_DARK`/`SEED_LIGHT` (màu Emza cũ làm fallback) | palette tiêu chuẩn giờ tính từ theme lúc chạy |
| `shell::tests` (`DARK`/`LIGHT`), `system_tests` | cùng cách | như trên |
| `a_group_badge_keeps_its_tint_when_the_group_is_renamed` | so tile và chữ với `Avatar::tint` | tile không còn là ink 30% |

Mọi test khác (kể cả test Lô 13, 15, 16.1 ghim kích thước, khoá, cấu trúc) vẫn xanh không đổi.

## Độ tương phản

Màu chữ của theme bị thay bằng màu Emza cũ: **cảnh báo ở nền sáng** (`#cb9f34`, 2,2:1 trên trắng) và **thành công ở nền sáng** (`#198b43`, 3,9:1). Mọi màu chữ khác của theme đạt ≥ 4.5:1 trên cả bốn lớp (thấp nhất: `accent_text` sáng 4,63:1, `danger` tối 4,83:1).

Chữ huy hiệu trên tile của theme (WCAG): sáng cyan 3,28, lime 4,71, mint 4,60, cam 3,04, hồng 4,52, tím 5,35; tối cyan 4,73, lime 9,59, mint 9,71, cam 4,60, hồng 3,72, tím 3,06. Bốn cặp dưới 4,5 (cyan sáng, cam sáng, hồng tối, tím tối) là lựa chọn của theme; huy hiệu là trang trí (ẩn khỏi trợ năng, tên luôn đứng cạnh).

## Lệnh và kết quả

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS` ở `4e4b618`: fmt, check, clippy `-D warnings`, test (**827 pass, 0 fail**), doctest, architecture + self-test, kit-guard + self-test, `cargo deny check` ("advisories ok, bans ok, licenses ok, sources ok") | [ci-local.log](ci-local.log) |
| `cargo xtask check-ui-kit` | 0 | "58 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | trong ci-local |
| `scripts/dev-desktop.sh --check` | 0 | `DEV-DESKTOP CHECK: PASS`: 3/3 kịch bản `usage`, `no_usage`, `slow` với daemon thật + mock provider, không mở cửa sổ | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)`, `CLEANUP: leftover=0` | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | | [release-check.log](release-check.log) |
| `mutate.py L19` | 0 | **9/9 đỏ**: kit quay về hạt giống (2: kiểu chữ và kit chuẩn, HC lấy kit của theme), palette quay về màu cũ, bỏ fallback AA (2: chữ và `success`), mất màu vòng focus trên kit, huy hiệu quay về bảng riêng, `AppSpec` không nạp font, chấm "Đã kết nối" quay về accent | [mutation.log](mutation.log) (dòng đầu do `mutate.py` ghi nhầm "L15", đã sửa tay thành "L19") |
| `scripts/snap.sh`, `scripts/compare.py` | 0 | 14 snap exit 0 trên 14 mỗi bên (trước và sau); 6 ảnh ghép | `before/` và `after/snap-commands.log` |
| `scripts/secret-scan.sh` (trước commit code) | 0 | `SECRET-SCAN: PASS (0 findings)` | |
| `git log --format='%(trailers:key=Co-Authored-By)' 96b091e..HEAD` | | rỗng | |

## Rủi ro và việc để lại

- **Accent đổi từ emerald sang xanh dương** (nút chính, "đang trả lời", vòng focus, dot chưa đọc). Owner muốn emerald thì đổi ba token trong `opencode.rs` (`accent`, `accent_text`, `focus`) mà giữ phần còn lại.
- **Chữ huy hiệu dưới 4.5:1 ở 4 trong 12 cặp** (xem trên): ghi nhận, không sửa.
- **`Theme::kit()` chuẩn không cache theo thread** nữa (kit của theme đã cache trong crate; mỗi lần gọi một clone và một gán, như cách cũ clone mỗi lần). **Chưa đo thời gian khung.**
- **Binary thêm ~1,2 MB font; chưa đo.** Các icon app/provider của crate theme không được gọi, chưa kiểm linker có bỏ chúng.
- **Bản quyền font:** [docs/legal/third-party-fonts.md](../../../../../legal/third-party-fonts.md); bản phát hành phải kèm file license (việc của M5).
- **Chưa xem trên cửa sổ macOS thật** (độ mềm của chữ ở 1x, VoiceOver); mọi nhận xét thị giác dựa trên snap offscreen.
- **Ảnh sáng: "sidebar" và thẻ cùng `#fafafa`:** panel là trắng, sidebar xám rất nhạt; viền mảnh là thứ tách panel khỏi sidebar.
