# M2-T28: palette ⌘K sang kit Rune (TL thay Dev-8, 2026-12-02, làn UI `m2/ui`)

**Kết quả: SUBMITTED.** Gate tất định PASS; chỉ kiểm headless và offscreen. **IME thật trong ô lọc vẫn chưa kiểm** (cùng nhóm A-IME, BLOCKED-USER); chưa có Design xem hình, cửa sổ macOS thật, VoiceOver, review độc lập của người.
- `scripts/ci-local.sh` exit 0, `CI-LOCAL: PASS`, 417 pass / 0 fail / 1 ignored ([log](ci-local.log)). `kit-guard`: `OK check-ui-kit: 47 files, 4 baseline hits in 4 entries, 2 kit-gap exemptions, 14 gaps declared`.
- `scripts/dev-desktop.sh --check` exit 0, 3/3 ([log](dev-desktop-check.log)).
- Mutation: 8 lần, mỗi lần đưa lỗi trở lại và test chỉ định đỏ ([mutation.log](mutation.log)): bỏ canh IME, bỏ NFC khi lọc, hàng không chạy được vẫn sáng, không đặt lại bộ lọc khi mở, không focus ô lọc, nhận diện hàng palette khi mở Cài đặt, lọc chỉ thấy thread sidebar đang liệt kê, "Tìm thread…" không mở lại sidebar đã thu gọn. Lần đầu "bỏ qua hàng disabled" ở `walk` **không bị bắt**: mutation tương đương (hàng đều chạy được, hoặc chỉ "Mở cài đặt" chạy được, và `settle` đã dời hàng sáng sang hàng chạy được), nên đổi sang mutation ở nhánh dự phòng của `settle`, rồi đỏ.

## Baseline `kit-baseline` (guard: `OK … 4 baseline hits in 4 entries`)

| File | Rule | Trước (sau T27) | Sau |
|---|---|---|---|
| `apps/desktop/src/shell/view.rs` | abs-overlay | 1 | 0 |
| `apps/desktop/src/shell/view.rs` | hand-modal | 1 | 0 |
| `apps/desktop/src/shell/view.rs` | hand-role | 2 | 0 |

8 → 4 dòng, 7 → 4 mục (T24: 26). Còn lại: `settings.rs` (T29), `connection_banner.rs` (T30), `attachment_chip.rs`, `thread_row.rs` (T31). Khớp bảng đích của `break-task.md` (phần palette của `shell/view.rs` về 0).

## Đã đổi
- **Palette** = kit `Dialog` mount qua `kit::root` (cùng `layer` với dialog của sidebar), thân là `TextInput` lọc + `PopupList::build_list` nhúng. Mã nằm ở `shell/palette.rs` (mới); `shell/view.rs` chỉ còn một dòng gọi `palette::overlays`. Preset mới `kit::palette` và token `size::PALETTE_H` (chiều cao thân cố định, để panel không nhảy khi lọc) trong `crates/design-system`.
- **Lệnh** (phím hiển thị bằng kit `Keybind`): "Thread mới" ⌘N, "Mở cài đặt" ⌘,, "Tìm thread…" (đưa focus vào ô tìm của sidebar; mở lại sidebar nếu người dùng đã thu gọn nó thành rail), rồi các thread của sidebar (6 khi chưa lọc, tối đa 20 khi lọc). Thread đang mở ghi "Đang mở". Khi chưa có dự án (chưa Ready), "Thread mới" và "Tìm thread…" bị khoá (mũi tên bỏ qua chúng) và các thread không được liệt kê.
- **Lọc** phía client trên **mọi** thread (kể cả nhóm đang thu gọn và thread ô tìm của sidebar đang ẩn; `Sidebar::threads_in_order`), theo tên lệnh và tiêu đề thread: NFC, không phân biệt hoa thường, mọi từ phải có mặt (không tìm toàn văn). Danh sách rỗng ghi "Không có lệnh hay thread khớp".
- **Bàn phím**: popup kit không nhận focus nên ↑/↓ (vòng), Home/End (chỉ khi ô lọc rỗng và không Shift), Enter đọc từ ô lọc; hàng sáng giữ theo id. Lệch `NavPolicy` của kit: không PageUp/PageDown, Ctrl+N/P. **Không phím nào chạm danh sách khi IME đang preedit** (Enter chốt chữ, ↑/↓ chọn ứng viên). Esc, ✕, bấm ra ngoài đóng và trả focus về nơi mở (kit). Mở bằng ⌘K hoặc nút header thì focus vào ô lọc (`actions::open_palette_tx`; kit mở dialog ở nút ✕).
- **Mở Cài đặt từ palette** nhận ra "đang ở palette" bằng `s.palette_open` (trước: khoá `cmd-*` của hàng), nên rời Cài đặt vẫn về composer (T22-F01/T23).
- Xoá khỏi `shell/view.rs`: `overlay_box`, `overlay_title`, `command`, `section_title`, `palette`, `PALETTE_THREADS`.
- Hook dev (debug) `EMZA_DEV_PALETTE_QUERY` đặt sẵn bộ lọc cho ảnh.

## Ảnh (offscreen, @2x, kịch bản `normal` 10 s; 5 snap exit 0, [snap-commands.log](snap-commands.log))
`snaps/palette-{dark,light,hc}.png`, `palette-filter-light.png` (lọc "thiết"), `palette-narrow-dark.png` (420x800). Ảnh ghép [T24 | T28 | mẫu kit]: [composites/T28-now-after-kit.png](composites/T28-now-after-kit.png); "hiện tại" là snap `palette.png` của T24 (palette cũ, khung shell cũ nên chỉ so palette). **Mọi ảnh là offscreen.**

## Chưa làm / chờ
- Chờ Design xem hình: vị trí dọc căn giữa (kit; palette cũ nằm sát trên), bỏ tiêu đề nhóm "Chuyển thread" (kit `PopupList` không có tiêu đề nhóm; thread phân biệt bằng icon và ghi chú), chiều cao thân cố định, ô lọc mới.
- BLOCKED-USER: IME thật (Telex, VNI, Hiragana, ô ứng viên) trong ô lọc, cửa sổ macOS thật, VoiceOver đọc `option`.
- Chưa làm: tô sáng ký tự khớp (`PopupItem::label_with` làm được), tìm toàn văn (non-goal).
