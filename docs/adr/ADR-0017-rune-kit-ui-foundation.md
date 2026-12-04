# ADR-0017: Rune kit là nền UI của Emza

- **Status:** accepted cho quy định kit-first (owner chốt 2026-12-02); ranh giới A và danh sách feature do TL chọn, PO/owner xem lại được · không cần POC cho quy định; feature `math` cần review bảo mật trước khi bật
- **Owner:** TL · người quyết: owner, qua PO (assignment T24)
- **Ngày:** 2026-12-02
- **Nguồn:** yêu cầu owner "lấy hết toàn bộ bộ kit Rune về … sửa lại toàn bộ emza và cả sau này dùng toàn bộ bộ kit Rune"; nhận xét owner về UI tự vẽ ở T20–T23 ("nhìn quá thô"); `docs/ui/rune-kit-catalog.md`; `docs/ui/rune-kit-gap-audit.md`; ADR-0001 (Rune là UI stack); ADR-0015 #6 (pin rev Rune)
- **Thay đổi chuẩn:** `docs/engineering/ui-conventions.md`, `docs/engineering/review-checklist.md`, `docs/engineering/testing-ci.md`, `docs/engineering/architecture-rules.md` (mục "Rune kit")

## Context
- Rune (`anomalyco/rune`, pin rev `71add23e500d76f4fc62802b5b8203ed111c6c03`) có sẵn crate `rune-kit` 0.0.1 (MIT): 147 type/trait, 10 fn, 16 module ở root crate, chia 89 mục catalog (Controls 16, Overlays 11, Containers 7, Feedback 4, Shell 14, Tree/List 5, Text/Content 9, Canvas 3, Tokens 12, Helpers 8).
- Emza đang dùng kit một phần. Gap audit đếm được:
  - 23 thành phần tự vẽ toàn phần (design-system 12, app 11);
  - 8 thành phần lai;
  - 26 dòng code dựng control/overlay bằng tay ở 12 file.
- Các bản tự vẽ (dialog, popover, composer, tab) bị owner chê thô ở T20–T23. T23 chuyển dialog sidebar sang kit `Dialog` thì đạt.
- Trước T24, `emza_design_system::kit` chỉ re-export 43 tên. Muốn dùng component kit nào khác thì phải sửa design-system trước, nên dev có xu hướng tự dựng.

## Phương án ranh giới

| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| **A** | **design-system là lớp mỏng: map theme → `Kit`, preset Emza, nhãn a11y tiếng Việt, wrapper `Icon`/`IconButton`/`Spinner`; re-export toàn bộ kit (`pub use rune_kit::*`). App không phụ thuộc `rune-kit` trực tiếp** | Một chỗ map token, high contrast, density, reduced motion. `check-architecture` giữ nguyên rule "chỉ design-system được dùng rune-kit". App dùng được mọi component kit mà không phải sửa crate khác. Guard kiểm được một đường import | Thêm một lớp gián tiếp. API kit lộ nguyên qua `kit::*`: lên rev kit thì lỗi biên dịch xuất hiện ở app |
| B | App phụ thuộc `rune-kit` trực tiếp, design-system chỉ giữ token | Ít lớp nhất, đọc doc kit là dùng được | Map theme và override a11y (nhãn tiếng Việt, HC ring) bị chép ra nhiều view. Phải đổi `dependency-graph.md` (allow rune-kit cho desktop). Không còn một chỗ chặn pattern |

## Quyết định: A

1. **Kit trước.** Từ T24, control, dialog, popover, menu, input, button, list, tab, toast, tooltip và shell layout (split, sidebar, toolbar, titlebar) đều dùng component kit qua `emza_design_system::kit`. Tra trong `docs/ui/rune-kit-catalog.md`.
2. **Lớp mỏng.** `crates/design-system` chỉ chứa:
   - token/theme và hàm map sang `Kit` (`Theme::kit()`, các preset trong `kit.rs`);
   - wrapper có thêm quy tắc Emza (`Icon`, `IconButton`, `Spinner`);
   - component Emza mà kit **không có**, mỗi cái gắn một `GAP-NN`.

   Không thêm component trùng chức năng với kit.
3. **Ngoại lệ (tự vẽ).** Chỉ được tự vẽ khi kit không có. Điều kiện:
   - có dòng `GAP-NN` trong khối `kit-gaps` của `docs/ui/rune-kit-gap-audit.md` (kit thiếu gì, tra ở file source nào);
   - dòng code dựng pattern mang marker `// kit-gap: GAP-NN`;
   - gap mới ngoài 11 gap đã ghi ở T24 cần một ADR ngoại lệ ngắn hoặc một dòng trong mục "Ngoại lệ đã duyệt" bên dưới, do TL duyệt.

   Gap đáng sửa upstream (vd. nhãn a11y cố định tiếng Anh, `GAP-07`) thì ghi đề xuất cho Rune. Không vá source vendored.
4. **Pin rev.** Giữ rev `71add23`. Lên rev mới cần ADR riêng: diff API kit, chạy lại catalog, `cargo deny` theo từng feature và toàn bộ gate.
5. **Feature kit:**

   | Feature | Kéo thêm (so với không bật) | License | Quyết định |
   |---|---|---|---|
   | (không bật, hiện tại) | đã có: diff, search, tree, zoom_pan, table, list | MIT | giữ |
   | `syntax` | `rune-highlights` 0.0.1 (MIT AND Apache-2.0; blob `highlights.wasm` sha256 `cf5fc4d8…1e2e` khớp README upstream, dịch sang Rust lúc build), `wasmparser` 0.245.1 | `cargo deny` ok | bật cùng `markdown` |
   | `markdown` | + `pulldown-cmark` 0.13.6 (MIT), `unicase` 2.10.0 | `cargo deny` ok | **đã bật ở T26 (2026-12-02)** cùng diff có code dùng `Markdown`; thay `chat/format.rs`. Sau khi bật: `cargo deny check` exit 0 (`evidence/T26-chat-composer/cargo-deny.log`); `Cargo.lock` thêm 4 crate (`pulldown-cmark`, `rune-highlights`, `unicase`, `wasmparser`); build `-p emza-desktop` sau `cargo clean -p rune-kit -p emza-design-system -p emza-desktop`: 6,0 s → 23,5 s, debug, `real` (`build-time-{before,after}.log`). `link` trong trả lời là chữ, không có `on_link` (không Tab stop, không tự mở) cho tới khi có chính sách mở ngoài |
   | `mermaid` | + `rune-mermaid` 0.0.1 (MIT) | `cargo deny` ok | hoãn tới khi có tính năng sơ đồ |
   | `math` | + `wasmi` 1.1.0 (chạy `ratex-math.wasm` trong sandbox; blob sha256 `8167e464…6eea4d`), `spin`, `wasmparser` 0.239.0; font KaTeX (SIL OFL 1.1) | `cargo deny` ok cho crate; OFL nằm ngoài allow list và cargo-deny không quét asset | **không bật** cho tới khi Security review (sandbox wasmi, blob, font) |
   | `frame-profile` | công cụ đo frame | – | không bật ở build thường |

   Log: `docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/features/` (`deny-*.log` exit 0 cả 5 cấu hình, `added-*.txt`, `licenses.txt`, `blobs-sha256.txt`).
6. **Guard.** `cargo xtask check-ui-kit` (gate `kit-guard` và `kit-guard-selftest` trong `scripts/ci-local.sh`) quét file không phải test trong `apps/desktop/src` và `crates/design-system/src`, bắt 5 pattern:
   - `raw-text-input`: gọi thẳng `text_input(`;
   - `hand-modal`: `.modal(`;
   - `hand-scrim`: `scrim(` / `scrim_tx(`;
   - `abs-overlay`: `.absolute(`;
   - `hand-role`: `.role("button" | "dialog" | "menu" | "tab" | "tablist" | "switch" | …)`.

   Số lần mỗi pattern trong từng file so với baseline ratchet (khối `kit-baseline`). Tăng thì fail `NEW`. Giảm mà không hạ baseline thì fail `STALE`. Marker gap chưa khai thì fail `UNKNOWN-GAP`.

## Ngoại lệ đã duyệt
Ở T24: `GAP-01` … `GAP-11` trong gap audit mục 4. Chưa dòng code nào dùng marker; 26 dòng hiện có nằm trong baseline và được gỡ theo lát T25–T31.

Ở T25 (POC `docs/delivery/runs/M2/evidence/T25-shell-sidebar/POC.md`): hai dòng `.modal(` mang marker `// kit-gap: GAP-09` (drawer sidebar bấm mở, inspector nổi dưới 1100 pt) và dòng vùng kéo cửa sổ mang `// kit-gap: GAP-13`. Hai gap mới, **chờ TL duyệt**:

| Gap | Kit thiếu gì | Code tự vẽ | Đề xuất upstream cho Rune |
|---|---|---|---|
| `GAP-12` | Rail của sidebar thu gọn: `SplitView` chỉ mở/đóng sidebar (đóng thì ẩn hẳn, peek theo hover). Không có chế độ icon-only | `shell/view.rs` `rail()`, 48 pt (rộng bằng vùng đèn khi có đèn), bên cạnh `SplitView` không sidebar | `SplitView::rail(width)` hoặc `PaneState` có trạng thái "thu gọn" thứ ba |
| `GAP-13` | Vùng kéo cửa sổ ở lề 8 pt quanh thẻ main: `SplitView` chỉ kéo ở dải toolbar, hàng titlebar của sidebar và dải phía trên thẻ | phần tử trong suốt `titlebar-drag` (`pin`, `window_drag`) dưới mọi thứ, cao `TITLEBAR_H` | `SplitView` phủ `window_drag` lên cả dải titlebar |

Ở T25 (hoàn tất, 2026-12-02): một gap nữa, **chờ TL duyệt**:

| Gap | Kit thiếu gì | Code tự vẽ | Đề xuất upstream cho Rune |
|---|---|---|---|
| `GAP-14` | Hàng tiêu đề nhóm của `Sidebar` không nhận focus bàn phím: `SidebarHeader` đặt `focusable(false)`, và danh sách (`focus_follows`) chỉ cho hàng hiện hành giữ focus | `sidebar/view.rs` `Entry::Group`: `SidebarRow` làm `listitem` bấm được (`on_select` chỉ dời con trỏ khi `tx.by_keys()`, bấm chuột mới mở/đóng), `on_key` cho Enter/Space, `cursor_group` trong state. Không đặt `.role("button")` bằng tay; trạng thái mở/đóng đọc qua `.expanded(..)` | `SidebarHeader` có chế độ nhận focus và nằm trong focus group của danh sách; hoặc `Sidebar::group(..)` dựng sẵn hàng nhóm bấm được |

Quyết định tạm (2026-12-02, chờ TL duyệt): được dùng cách lách này, không thêm →/←; VoiceOver phải đọc được trạng thái mở/đóng (đã có `.expanded`; kiểm trên máy thật là BLOCKED-USER).

Không tự bỏ rail (quyết định 2026-12-02): nếu TL duyệt bỏ rail thì xoá `rail()`, `layout::SidebarMode::Rail` và test rail của `tests_lights.rs` cùng một diff.

## Hệ quả
- **Được:**
  - UI mới mặc định đạt mức kit: trạng thái, focus ring, a11y role, phím, motion.
  - Dev không còn phải sửa design-system mới dùng được component.
  - Guard chặn tái phát, baseline cho thấy nợ còn lại theo lát.
- **Mất:**
  - API kit lộ qua `kit::*`, nên lên rev có thể gãy app. Bù lại: rev pin, mỗi lần lên rev phải có ADR.
  - Guard dựa trên grep theo dòng. Nó bỏ sót component chỉ vẽ chữ/khung và không hiểu ngữ nghĩa, nên review vẫn phải đối chiếu gap audit.
- **Rủi ro:**
  - Composer chuyển sang `TextArea::plain` (T26). Kit bọc đúng `rune::text_input`, nhưng chưa có test preedit/candidate, nên IME T13 phải kiểm lại bằng test hiện có và kiểm tay.
  - Shell chuyển sang `SplitView` (T25) có thể làm lệch traffic lights T20-fix. `SplitView` không có drawer bấm mở hay inspector nổi (`GAP-09`), nên T25 cần POC nhỏ trước.
  - Mô hình phím của kit `Sidebar` (một Tab stop) khác S2-3, cần chốt lại với UX/BA.

## Đảo ngược
- Bỏ `pub use rune_kit::*` thì quay về danh sách re-export cũ. App lỗi biên dịch ở đúng chỗ dùng tên mới, sửa từng chỗ.
- Gỡ hai gate `kit-guard*` khỏi `ci-local.sh` thì tắt guard. Baseline và gap audit vẫn còn làm tài liệu.
- Không có dữ liệu hay migration nào liên quan.

## Evidence
- `docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/` (README, `ci-local.log`, `dev-desktop-check.log`, `features/`).
- Unit test guard: `cargo test -p xtask` (`ui_kit::tests::*`).
