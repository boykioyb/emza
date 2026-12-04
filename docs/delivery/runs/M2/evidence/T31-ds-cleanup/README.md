# M2-T31: dọn design-system, khối `kit-baseline` rỗng (TL thay Dev-7, 2026-12-02, làn UI `m2/ui`)

**Kết quả: SUBMITTED.** Gate tất định PASS; chỉ kiểm headless và offscreen. **Chờ Design/owner xem các ảnh ghép và chấp nhận** (tiêu chí của `break-task.md`), chưa có review độc lập của người.
- `scripts/ci-local.sh` exit 0, `CI-LOCAL: PASS`, 432 pass / 0 fail / 1 ignored ([log](ci-local.log)). `kit-guard`: `OK check-ui-kit: 47 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared`.
- `scripts/dev-desktop.sh --check` exit 0, 3/3 ([log](dev-desktop-check.log)).
- `cargo check -p emza-desktop --release --locked --offline` exit 0 ([log](release-check.log)). **Chạy thêm vì review độc lập bắt được lỗi bản release:** gộp `use super::row::{RunStatus, ThreadRow}` dưới `#[cfg(debug_assertions)]` làm bản release không biên dịch được (`ThreadRow` dùng không điều kiện); `ci-local` chỉ dựng bản debug nên không bắt. Đã bỏ cfg trên import đó.

## Baseline `kit-baseline`: **rỗng**

| File | Rule | Trước (sau T30) | Sau |
|---|---|---|---|
| `crates/design-system/src/components/attachment_chip.rs` | hand-role | 1 | 0 |
| `crates/design-system/src/components/thread_row.rs` | hand-role | 1 | 0 (file xoá) |

26 (T24) → 13 → 10 → 8 → 4 → 3 → 2 → **0** dòng. Mọi dòng tự vẽ còn lại hoặc không bị guard bắt (chỉ vẽ chữ/khung) hoặc mang `// kit-gap: GAP-NN` (2 miễn trừ: `GAP-09`, `GAP-13`; `GAP-14` ghi ở hàng nhóm không có hit).

## Đã đổi
- **Xoá** `components/thread_row.rs` và `components/stream_text.rs`. Dữ liệu của hàng sidebar (`ThreadRow`, `RunStatus`, `aria_label`) chuyển sang `apps/desktop/src/sidebar/row.rs` (app vẽ hàng bằng kit `SidebarRow` từ T25); `RunStatus::glyph()` bỏ (chỉ view cũ dùng). `StreamText` không còn ai dùng (trả lời là kit `Markdown`).
- **`AttachmentChip`**: nút ✕ là `IconButton` của design-system (kit), bỏ `role("button")` tự dựng; khung chip vẫn của Emza (`GAP-06`, chưa app nào dùng).
- **Giữ** các component có `GAP-NN` hoặc là khung của Emza: `MessageBubble` (01), `ConnectionBanner` (04, nay trên `Card`), `AttachmentChip` (06), `UnknownValue` (08), `Breadcrumb` (10), `StatusBar` (11), `Avatar` (03), `ComposerFrame`, `RunFooter`, `Icon`/`IconButton`/`Spinner`.
- **Gallery** (`crates/design-system/src/gallery.rs`): bỏ hàng ThreadRow và `StreamText`, thêm mục "Presets (switch row, toast)" (`kit::switch_row`, `Toast`); các preset mới T25–T30 (`kit::palette`, `switch_row`) có scene hoặc test.
- **Guard** (`xtask/src/ui_kit.rs`): khối `kit-baseline` rỗng giờ hợp lệ (trước: rỗng bị đọc là thiếu khối); thiếu hẳn khối vẫn là lỗi; khối `kit-gaps` rỗng cũng được nhận (vẫn fail closed: mọi marker `// kit-gap:` thành `UNKNOWN-GAP`); baseline rỗng không cho phép gì, một hit thật vẫn là `NEW`; test `an_empty_baseline_block_is_valid_and_a_missing_one_is_not`.
- Docs: `docs/ui/rune-kit-gap-audit.md` (hàng 10, 17, 37, đếm lại bảng tổng quan), `crates/design-system/README.md`.

## Test đổi (lý do ở tại chỗ)
| Test | Đổi gì, vì sao |
|---|---|
| design-system `thread_row_has_a11y_label_and_long_title_does_not_overflow` | bỏ cùng `ThreadRow::view`; tên truy cập nay kiểm ở `sidebar/row.rs::aria_label_names_title_status_unread` và trong app ở `slice_tests` s2_1/s2_3 (ví dụ "日本語のテスト, lỗi, 1 trả lời"), tiêu đề dài ở `slice_tests::s2_4_truncates_long_unicode_titles_inside_sidebar` |
| design-system `stream_text_shows_cursor_and_is_live_region` và `stream_text::cursor_only_while_streaming` | bỏ cùng `StreamText`; caret khi đang stream và không còn caret khi xong kiểm ở `t26_streaming_markdown_draws_an_open_fence_and_a_caret`. **Vùng live của trả lời chưa từng được assert** (hai test cũ chỉ kiểm chữ caret), nên chưa có test nào ghi ở đây phủ nó |
| design-system `dark_and_light_paint_differently_and_stay_readable` | giữ ý định, đo trên vạch banner (trước: hàng thread) |
| design-system `compact_density_makes_thread_rows_shorter` → `compact_density_makes_rows_shorter` | hàng gallery không còn; đo trực tiếp `metrics().row_height` và `header_height`; hàng thật trong app do `tests_t19` kiểm |

## Ảnh (offscreen, @2x; 4 snap gallery exit 0, [snap-commands.log](snap-commands.log))
`snaps/gallery-{dark,light,hc,compact}.png` (gallery sau dọn). **Các ảnh ghép [hiện tại | sau | mẫu kit] của T25–T30 để owner xem và chấp nhận:** T25 `../T25-shell-sidebar/composites/`, T26 `../T26-chat-composer/composites/`, T27 `../T27-inspector/composites/`, T28 `../T28-palette/composites/`, T29 `../T29-settings/composites/`, T30 `../T30-banner-status-toast/composites/`. T31 không có ảnh "hiện tại" của gallery (T24 chưa chụp gallery). **Mọi ảnh là offscreen.**

## Chưa làm / chờ
- Chờ Design/owner: xem các ảnh ghép T25–T30 và chấp nhận (tiêu chí T31); duyệt GAP-12, GAP-13, GAP-14 và các lệch UX đã ghi trong `review.md` (T25-F01, T27-F01, T28-F01/F02, T30-F01/F03).
- `AttachmentChip` chưa app nào dùng: giữ cho slice đính kèm (GAP-06), có thể xoá nếu owner không cần.
