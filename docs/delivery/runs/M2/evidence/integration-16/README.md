# Tích hợp lần 16 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp hai lô của làn UI:
- **Lô 18 (M2-T45):** đính kèm thật trong composer của thread và của feed.
- **Lô 21.1 (M2-T46):** nút copy của khối code ở góc trên phải.

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `m2/composer-polish` (cắt từ Lô 21 `6905832`) | `8d16c68` | `366cabf` |
| `m2/ui-copy-corner` (cắt từ `m2/integration` `c17ff33`) | `0cd2356` | `e2f1b8b` |

- **Lô 18** (`c9c3299` đến `8d16c68`, 14 commit sau `fbd0991`):
  - "Đính kèm" mở hộp chọn nhiều tệp của hệ điều hành; thả tệp lên màn thread hay feed; dán ảnh hay tệp.
  - Mỗi tệp là một chip (tên, cỡ, ✕, "Đang tải N%", đỏ kèm lý do). Gửi chờ mọi chip lưu xong; id đi theo thứ tự chip.
  - Dò `attachment.limits` mỗi kết nối; daemon cũ thì nút tắt kèm "Runtime chưa hỗ trợ đính kèm".
  - Evidence riêng của làn: [attachments-ui](../attachments-ui/README.md).
- **Lô 21.1** (`0e42e90`, `9f7d21e`, `0cd2356`):
  - nút "Sao chép mã" ở góc trên phải, bên trong khối, cách mép 6;
  - hiện khi rê chuột lên khối hoặc khi Tab tới; có nền của khối che chữ code; đứng yên khi khối cuộn ngang;
  - bỏ dòng dưới khối.
  - Evidence riêng của làn: [code-copy-corner](../code-copy-corner/README.md).
- **Tác giả:** `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' c17ff33..e2f1b8b` trống).

## Xung đột (chỉ ở lần gộp thứ hai)
- `crates/design-system/src/components/tests.rs`: hai lô cùng thêm test ở cuối file. Giữ cả `chip_status_words_are_readable_text_in_every_state` và `the_copy_glyph_reads_on_the_code_blocks_fill`.
- `docs/delivery/runs/M2/break-task.md`: giữ cả hai dòng T45 và T46.
- `docs/delivery/runs/M2/evidence/shell-native/scripts/mutate.py`:
  - giữ cả hai danh sách mutant L18 và LCC;
  - `CARGO_TARGET_DIR` lấy từ env (bản của 21.1), dòng log `{only or 'L15'}` (bản của Lô 18);
  - `out_path` thêm `LCC → code-copy-corner`; bộ `not in` có cả `L18` và `LCC`.
- `STATUS.md`, `review.md`, `test-checklist.md` tự gộp.
- Trước khi commit merge: `cargo fmt --check` sạch; `cargo check -p emza-desktop -p emza-design-system --tests --locked --offline` sạch.

## Session cha duyệt trước khi gộp
- **Lô 21.1:** ảnh rê chuột ở 1x sáng: nút ở góc trên phải trong khối, không còn dòng dưới khối. Khớp đặc tả trong [mẫu](../../../../../ui/mockups/owner-1x/README.md).
- **Lô 18:**
  - ảnh (a) ở 1x sáng: chip đủ trạng thái trong composer và chip dưới tin đã gửi;
  - hook ảnh `EMZA_DEV_ATTACH` chỉ có ở build debug (`slice_playback` và `Attach::demo` đều `cfg(debug_assertions)`).
- **Cạnh phụ thuộc mới (duyệt):** `apps/desktop → rune[native-file-dialog] → rfd 0.17.2` (MIT).
  - Lockfile thêm gói `rfd` và hai cạnh `block2`, `libc` vào gói đã có.
  - Allowlist kiến trúc không đổi vì `rfd` không phải phụ thuộc trực tiếp.

## Gate (`target/` riêng của worktree này, trên `e2f1b8b`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 1015 pass, 0 fail, 5 ignored (thêm `t18_real_daemon_takes_a_file_and_a_pasted_image`, chạy ở `--check`); advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow, **attachments** PASS (tệp thả, ảnh dán, tệp chọn; provider đọc lại đủ byte) | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 53 PASS, có `[demo]` và `[attachments]`; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt); commit được kiểm ở [head.txt](head.txt).

## Giới hạn
- **Chưa xem trên cửa sổ thật ở màn owner.** Hộp chọn tệp thật của macOS, kéo thả từ Finder, dán ảnh chụp từ clipboard hệ điều hành và VoiceOver chưa kiểm; test dùng hộp thoại giả của Rune.
- **Chip đính kèm xếp mỗi chip một dòng, viền màu theo trạng thái.** Năm tệp chiếm khoảng 160 px của composer. Đã đề xuất với owner: xếp ngang có xuống dòng, viền trung tính. Chưa giao.
- **Lô 22 (ADR-0027) chưa gộp:** ảnh ở đây vẫn có nút "Thread con" và liên kết thread con.
- Thông lượng 20 MiB trong cửa sổ thật chưa đo; Linux chưa kiểm.
