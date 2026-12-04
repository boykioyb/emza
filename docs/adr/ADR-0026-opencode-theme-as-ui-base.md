# ADR-0026: Theme OpenCode của Rune làm nền cho design system

- **Status:** proposed (spike, Lô 19; session cha duyệt ảnh trước khi làm tiếp, owner xem bản chạy) · revert được bằng một commit
- **Owner:** TL (làn UI) · người quyết: owner, qua session cha
- **Ngày:** 2026-12-03
- **Nguồn:** owner xem màn thread của `96b091e` và hỏi "nhìn nó thô thật mà? đã sử dụng rune chưa?"; chẩn đoán của session cha ở `quyet-dinh-session-cha.md`, "Lô 19"
- **Bổ sung:** ADR-0017 (Rune kit là nền UI). Không thay quyết định nào của ADR-0017: kit trước, design-system là lớp mỏng, pin rev `71add23`.
- **Thay đổi chuẩn:** `docs/engineering/architecture-rules.md` (mục "Rune kit"), `docs/architecture/dependency-graph.md` (khối `deps external`). Không đổi ADR-0025 (dành cho hợp đồng 12 của làn backend).

## Context
- Emza dựng bằng Rune và `rune-kit`, nhưng chỉ dùng **kit trung tính**: `Theme::kit()` gọi `Kit::from_palette_focus` với ba màu hạt giống (nền, chữ, accent emerald). Mọi token còn lại (viền, lớp nền, bóng, màu trạng thái, bo góc, thang chữ) do kit tự suy ra, nên trông chung chung.
- Rune ghi rõ điều đó ở `rune-kit/src/tokens/neutral.rs`: bản trung tính chỉ để dựng thử, "real apps use a theme crate (e.g. `rune-theme-opencode`)".
- Demo mà owner so sánh (`demo/opencode/*.png`) dùng đúng crate đó: `themes/opencode` trong repo Rune ở rev `71add23` (MIT), khoảng 1 200 token mỗi chế độ sáng/tối (palette, lớp nền, độ nổi, bóng, màu trạng thái, avatar) tinh chỉnh từ `@opencode/ui`, cộng InterVariable và IBM Plex Mono. API: `rune_theme_opencode::kit(dark)`, `theme(dark)`, `FONTS`, `FAMILIES`.
- Lô 13 và Lô 15 chỉnh chi tiết trên nền trung tính (viền, nền composer, kích thước hàng, huy hiệu) nên không đuổi kịp: gốc là token.
- Đã kiểm: crate chỉ phụ thuộc `rune`, `rune-kit` và `serde_json = "1"` (Emza đã ghim `serde_json`, nên `Cargo.lock` chỉ thêm đúng một gói); theme không có biến thể high contrast.

## Phương án

| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | **Dùng crate `rune-theme-opencode` (cùng repo, cùng rev), qua `emza-design-system`** | Token, bóng, trạng thái, avatar đúng như demo; không chép tay; lên rev Rune thì theme đi cùng; một nguồn cho cả kit và palette | Thêm một dependency (cùng repo và license với `rune-kit`); nhận nhận diện màu của theme (accent xanh thay emerald); thêm ~1,2 MB font vào binary |
| B | Giữ kit trung tính, tiếp tục chỉnh tay từng chi tiết | Không thêm dependency; giữ emerald | Đã thử ở Lô 13, 15 và 16 mà owner vẫn thấy "thô"; chỉnh theo từng ảnh, không có điểm dừng |
| C | Chép `theme.json` và font vào repo Emza (vendoring) | Không phụ thuộc crate | Trùng lặp 93 KB token + 1,2 MB font, mất đồng bộ khi lên rev; vẫn phải viết lại bộ nạp token |

## Quyết định: A

1. **Chỉ `emza-design-system` được phụ thuộc `rune-theme-opencode`**, như `rune-kit` (`allow` trong `dependency-graph.md`). Ứng dụng nhận font qua `emza_design_system::{FONTS, FAMILIES}` (re-export), không import crate theme. Pin: cùng repo và rev `71add23` với `rune`.
2. **Kit:** `Theme::kit()` ở chế độ tiêu chuẩn là `rune_theme_opencode::kit(dark)`, thêm màu vòng focus của Emza (`border_focus`). Các preset trong `kit.rs` (overlay, nút chính, switch…) vẫn xây trên kit đó.
3. **Palette của Emza cũng lấy từ theme** (`opencode.rs`), vì phần Emza tự vẽ ngoài kit đọc palette; chỉ đổi kit sẽ ra giao diện lai:

   | Token Emza | Lấy từ theme |
   |---|---|
   | `window` | `bg_base` |
   | `sidebar` | `bg_deep` (kit shell vẽ dải sidebar bằng màu này) |
   | `surface` | `layer_01` |
   | `elevated` | `layer_02` |
   | `border` | `v2-border-border-base` (trong suốt) trộn trên `window` |
   | `text`, `text_secondary` | `text_base`, `text_muted` |
   | `accent`, `accent_text`, `accent_fg` | `bg_accent`, `text_accent`, trắng |
   | `success`, `warning`, `danger`, `info` | `state-fg-*` |
   | `ai` | thang `lilac` bậc 11 |
   | `focus` | sáng: `accent`; tối: `text_accent` (như trước khi có theme) |

   Màu chữ nào của theme **không đạt 4.5:1 trên một trong bốn lớp** thì dùng màu Emza cũ cho token đó (`SEED_DARK`, `SEED_LIGHT`), có test: AA không bị bỏ vì kiểu dáng. Hiện có hai chỗ thế: cảnh báo ở nền sáng (theme `#cb9f34`, 2,2:1 trên trắng) và thành công ở nền sáng (theme `#198b43`, 3,9:1). Vòng focus tối dùng `text_accent` chứ không dùng `bg_accent` (2,6:1 trên lớp tối), cùng quy tắc với trước khi có theme.
4. **`success` thành token riêng.** Trước đây "thành công" là màu chữ của accent (emerald); accent của theme là xanh dương, nên chấm "Đã kết nối" phải có màu xanh lá riêng.
5. **Font:** `AppSpec` nạp `FONTS` và `FAMILIES` (InterVariable, IBM Plex Mono, đều SIL OFL 1.1). Sửa non-goal "không đổi font" của Lô 15: font mặc định của Rune (Inter tĩnh) đổi sang InterVariable và Plex Mono của theme; không đổi thang chữ của Emza (`Theme::fonts()` vẫn lấy từ kit, caption 12). Ghi chú bản quyền ở `docs/legal/third-party-fonts.md`.
6. **Huy hiệu chữ** theo đúng cách demo vẽ (sửa ở Lô 17.1: spike đầu dùng `avatar-background-*` và `avatar-text-*`, cho nền nhạt với chữ màu, không giống demo): nền đặc bão hoà `v2-avatar-bg-*`, viền 1 pt `v2-avatar-border-*`, chữ trắng `v2-avatar-fg`; 7 hue (hồng, đỏ, cyan, xanh dương, cam, tím, xanh lá; bỏ gray và yellow). Ở nền sáng, màu `avatar-bg` của theme chỉ cho chữ trắng 2,8 đến 3,8:1 ở cyan, xanh lá, cam, hồng; tile nào dưới 4,5:1 thì dùng bậc 900 của cùng thang (`v2-<hue>-900`, 4,9 đến 6,0:1). Nền tối đã sâu (7 đến 13:1). Không còn bảng màu tự đặt; màu vẫn suy ra ổn định từ id. High contrast giữ tint dẫn xuất.
7. **Giữ của Emza trên nền theme:** high contrast (theme không có; kit dựng từ hạt giống như trước, palette HC của Emza), scrim của `kit::overlay`, vòng focus (độ dày, offset 2 pt, màu), "Unknown" luôn hiện chữ.
8. **Chỉ lấy token và font, không lấy nhận diện thương hiệu:** không dùng `brand()`/ember, `app_icons`, `provider_icons`. (Các icon đó nằm cùng crate nhưng không được gọi; chưa đo xem linker có bỏ chúng khỏi binary không.)

## Hệ quả và rủi ro
- **Accent đổi từ emerald sang xanh dương** ở nút chính, huy hiệu của nút nhấn, "đang trả lời", vòng focus. Owner muốn emerald thì đổi một chỗ (`opencode.rs`: `accent`, `accent_text`, `focus`) mà không bỏ phần còn lại của theme.
- **Sáng: `sidebar` (`bg_deep`) và `surface` (`layer_01`) cùng `#fafafa`**: lựa chọn của theme; test "các lớp khác nhau" nới cho palette tiêu chuẩn (window khác mọi lớp; sidebar, surface, elevated đôi một khác nhau trừ cặp đó).
- **Chữ huy hiệu không đạt 4.5:1 ở vài cặp của theme** (thấp nhất 3,04:1: cam sáng); huy hiệu là trang trí (ẩn khỏi trợ năng, tên luôn đứng cạnh) nên test ghim 3,0:1, không phải 4,5:1. High contrast giữ bảng tint dẫn xuất và vẫn ≥ 4,5:1.
- **`Theme::kit()` chế độ tiêu chuẩn không còn cache theo thread** (kit của theme đã cache trong crate; mỗi lần gọi là một clone cộng một gán). Cách tính cũ cũng clone mỗi lần. Chưa đo thời gian khung; nếu thấy chậm thì cache bản đã thêm focus.
- **Binary thêm ~1,2 MB** (InterVariable 875 KB, Plex Mono 2 file 313 KB).
- **Khung 1x của owner vẫn mềm hơn ảnh demo 2x**: không phải lỗi của lô này.
- **Lên rev Rune** cần ADR riêng như ADR-0017 #4; theme đi cùng rev.

## Cách hoàn tác
Revert commit spike (`Cargo.toml`, `Cargo.lock`, `crates/design-system/src/{opencode,theme,lib,components/avatar,components/status_bar,gallery}.rs`, `apps/desktop/src/shell/mod.rs` và các test tương ứng). Không có migration hay dữ liệu.

## Evidence
`docs/delivery/runs/M2/evidence/opencode-theme/` (ảnh trước | sau | demo ở 1280×820, 1x và 2x, sáng và tối).
