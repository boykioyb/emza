# M2-T26: chat và composer sang kit Rune (TL thay Dev-7, 2026-12-02)

**Kết quả: SUBMITTED.** Gate tất định PASS; chỉ kiểm headless và offscreen. **A-IME-1…4 trên máy thật vẫn BLOCKED-USER**: composer nay là kit `TextArea::plain`, chỉ có IME mô phỏng (`Ime::Preedit/Commit`).
- `scripts/ci-local.sh` exit 0, `CI-LOCAL: PASS`, 395 pass / 0 fail / 1 ignored; desktop 180 pass + 1 ignored ([log](ci-local.log)). `kit-guard` 0/0.
- `scripts/dev-desktop.sh --check` exit 0, 3/3 ([log](dev-desktop-check.log)). **Lần chạy đầu exit 1 (2/3)**: `tests_live_daemon` (bị `#[ignore]`, chỉ `--check` chạy) còn tìm chữ "Unknown" riêng, mà chip context nay là một chữ "Context: Unknown" của `Badge`. Đã sửa assert, chạy lại exit 0. Unit test thường không bắt được lỗi này.
- `cargo deny check` sau khi bật feature `markdown`: exit 0 ([log](cargo-deny.log)), `check-architecture` OK. `Cargo.lock` thêm 4 crate: `pulldown-cmark`, `rune-highlights`, `unicase`, `wasmparser`.
- **Thời gian build** (debug, `cargo build -p emza-desktop --offline` sau `cargo clean -p rune-kit -p emza-design-system -p emza-desktop`; các dependency khác đã cache): **6,0 s → 23,5 s** ([trước](build-time-before.log), [sau](build-time-after.log)). Chưa đo bản release và chưa đo build sạch toàn bộ.
- Mutation: 5 lần (3 finding T14 + caret + link), mỗi lần đưa lỗi trở lại và test chỉ định đỏ: [mutation.log](mutation.log).

## Baseline `kit-baseline` (guard: `OK … 10 baseline hits in 9 entries`)

| File | Rule | Trước (sau T25) | Sau |
|---|---|---|---|
| `apps/desktop/src/chat/composer.rs` | raw-text-input | 1 | 0 |
| `apps/desktop/src/chat/view.rs` | hand-role | 1 | 0 |
| `crates/design-system/src/components/run_footer.rs` | hand-role | 1 | 0 |

13 → 10 dòng (T24: 26). Khớp bảng đích của `break-task.md` (`chat/*`, `run_footer.rs` về 0).

## Đã đổi
- **Trả lời** = `Markdown` của kit, cả lúc stream lẫn khi xong: `streaming(true)` (fence chưa đóng là một code block đang lớn dần), `selectable`, `wrap_anywhere`, `scroll_wide` (bảng rộng cuộn ngang trong khối, đúng S3-9), `code_frame` thêm nút sao chép dưới mỗi code block (`copy-code-{run}-{n}`), con trỏ ▍ ở cuối dòng cuối (`trailing_on_last_line`). **Link là chữ**: không `on_link`, không Tab stop, không tự mở (chính sách mở ngoài là việc sau, Security review). `chat/format.rs` xoá; DS `StreamText` không còn được app dùng (T31 xoá).
- **Composer** = `TextArea::plain().auto_grow(2, 8)` trong khung `ComposerFrame` (giữ tới T31). Khoá `composer-input` nằm ở phần tử ngoài; focus, IME và nhãn ở editor `input` bên trong.
- Dòng "Đã dùng N công cụ" = `Collapsible::ghost`; lỗi run = `Card::accent(danger)` (chỉ mã và câu đã map, `safe_error`); `RunFooter` = `Button` (GhostMuted, Small); chip "Context: Unknown" = `Badge` (Subtle) + tooltip lý do.
- **T14-F02** (Run.text không giới hạn) FIXED: cắt ở 512 KiB trên ranh giới ký tự, bubble ghi "đã được cắt". **T14-F03** FIXED: run đã gắn `wire_id` bỏ event của run khác. **T14-F04** FIXED: chữ đến sau công cụ thì thoát "đang chạy công cụ"; dòng công cụ không còn ghi "đang chạy" mãi, mà "không rõ kết quả".
- Hook dev `EMZA_DEV_REPLY_MD` (debug) gieo một trả lời Markdown cho ảnh; không có trong release.

## Ảnh (offscreen, @2x, kịch bản `normal` 10 s; 5 snap exit 0, [snap-commands.log](snap-commands.log))
`snaps/chat-{dark,light,hc}.png` (Markdown seed: tiêu đề, danh sách, code, bảng, link), `stream-light.png` (giữa stream), `shell-chat.png`. Ảnh ghép [sau T25 | sau T26 | mẫu kit]: [composites/T26-now-after-kit.png](composites/T26-now-after-kit.png). "Hiện tại" là snap `shell-chat` của T25 (trả lời chữ thường, không có Markdown để so cùng nội dung); mẫu kit đọc từ Rune. **Mọi ảnh là offscreen.**

## Chưa làm / chờ
- BLOCKED-USER: A-IME-1…4 và kiểm tay IME trong `TextArea`, cửa sổ macOS thật, VoiceOver đọc khối Markdown.
- Chưa có review độc lập (Dev-6 UI; Security cho chính sách link khi có hành động mở).
- Không đổi: phím tắt, `live_source`, `safe_error`, Unknown, hover actions.
