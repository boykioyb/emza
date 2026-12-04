# Lô 21.1: nút copy của khối code lên góc trên phải (M2-T46, làn UI)

Nhánh `m2/ui-copy-corner`, tách từ `m2/integration` (`c17ff33`), để gộp riêng. Owner hỏi (2026-12-03, kèm ảnh khối code của kịch bản `demo`): "sao cái nút copy lại nằm ở dưới kia chỉ tôi tưởng nó phải ở góc trên phải chứ?". Đặc tả: [mẫu owner-1x](../../../../../ui/mockups/owner-1x/README.md), mục 3.

## Việc đã làm
- Nút "Sao chép mã" nằm ở **góc trên phải, bên trong khối**, cách mép trên và mép phải 6 (`COPY_INSET`). Hàng dưới khối **bỏ hẳn**: khung bọc cao đúng bằng thẻ code.
- **Cách làm** (`chat/view.rs`, `copy_corner`): khung bọc `col().hover_group()` quanh thẻ của kit; nút ghim bằng `El::pin(None, Some(6), Some(6), None)` vào khung đó (khung không cuộn: khối rộng cuộn code ngang bên trong thẻ, nút đứng yên ở góc nhìn thấy).
- **Hiện khi rê chuột lên khối hoặc khi Tab tới nút:** `group_opacity(0.0, 1.0)` trên một lớp nền bọc nút. Nhóm rê là chính khung của khối, nên rê lên chữ khác của tin không làm nút hiện.
- **Nền che chữ code:** lớp nền bọc nút có đúng màu nền của thẻ code (`layer_01` của kit), bo 6 như thẻ; nút ghost giữ nền hover và nền nhấn của kit đè lên trên. Test khẳng định nền lớp này bằng nền thẻ ở sáng và tối; biểu tượng là mực phụ (`text_secondary`), 3:1 trên nền đó ở cả hai chế độ (test ở design-system).
- **Giữ nguyên:** tên "Sao chép mã", key `copy-code-<run>-<index>`, toast "Đã sao chép", thứ tự Tab (nút đứng sau thẻ của nó, trong cùng khung), chép đúng nguồn như viết.
- **Khi đang stream:** không đổi. Khối có fence còn mở cũng có nút ở góc, và chép phần đã tới (như trước, khi nút ở dưới). Có test.
- **Khoảng trống còn lại dưới khối** (khoảng 23) là khoảng cách giữa hai khối của kit, như giữa các khối khác; không phải hàng cũ (khung cao đúng bằng thẻ).

## Yêu cầu → test
| Yêu cầu | Test |
|---|---|
| Rect của nút trong rect của khối, sát góc trên phải; không còn dòng dưới khối (khung = thẻ) | `lo211_the_copy_button_is_in_the_blocks_top_right_corner_and_there_is_no_row_under_it` |
| Hiện khi rê lên khối, không hiện khi rê lên chữ khác của tin, hiện khi nút có focus, ẩn khi nghỉ; nền = nền thẻ; bấm chép đúng nguồn và có toast (sáng và tối) | `lo211_the_copy_button_shows_on_hover_or_focus_covers_the_code_and_copies_the_source` |
| Khối rộng cuộn ngang: nút đứng yên; Tab: nút sau thẻ | `lo211_the_button_stays_in_the_corner_when_a_wide_block_scrolls_sideways` |
| Khi đang stream: nút ở góc, chép phần đã tới | `lo211_a_block_that_is_still_arriving_has_the_button_in_the_corner_too` |
| Biểu tượng ≥ 3:1 trên nền khối, sáng và tối | `the_copy_glyph_reads_on_the_code_blocks_fill` (design-system) |
| Giữ tên, key, toast, chép nguồn như cũ | `s3_9_code_copies_and_wide_table_scrolls_inside_reply` (không đổi) |

## Lệnh và kết quả
Trên `9f7d21e` (commit code cuối của lô).

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS`: 968 test, 0 fail; `cargo deny check`: "advisories ok, bans ok, licenses ok, sources ok" (có `pin-project-lite` 0.2.19 từ `m2/integration`) | [ci-local.log](ci-local.log) |
| `cargo xtask check-ui-kit` | 0 | "59 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | [check-ui-kit.log](check-ui-kit.log) |
| `scripts/dev-desktop.sh --check` | 0 | `DEV-DESKTOP CHECK: PASS` 3/3 trên daemon thật (`usage`, `no_usage`, `slow`) | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)`, `CLEANUP: leftover=0` | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | build release | [release-check.log](release-check.log) |
| `mutate.py LCC` | 0 | **7/7 đỏ** trên 7 mutant: vị trí (đáy phải, trái, lại thành hàng dưới khối), luôn hiện, không có nền của khối, đổi tên nút, chép rỗng. Mutant thứ tám (`hover_group_pointer`: chỉ chuột làm hiện) **tương đương**, nên bỏ khỏi danh sách: nhóm rê chỉ quyết nhóm nào sáng, còn lớp nền mang `group_opacity` luôn hiện khi có focus bên trong nó, nên Tab tới nút vẫn hiện nút | [mutation.log](mutation.log) |
| `scripts/secret-scan.sh` (trước mỗi commit) | 0 | `SECRET-SCAN: PASS (0 findings)` | |

Ghi chú cho người chạy lại: `e2e-slice.sh` đòi `target/` ở gốc checkout; worktree dùng chung thư mục target của checkout chính qua một liên kết mềm `target` (không commit).

## Ảnh
1108×716, 1x, kịch bản `demo` (bước code của `demo.rs`, qua `EMZA_DEV_REPLY_MD_FILE`), "trước" là app ở `c17ff33`, "sau" là app ở nhánh này. "hover" dùng `--script scripts/hover.json` đưa chuột lên khối trước khi chụp. Lệnh ở [scripts/snap.sh](scripts/snap.sh), log ở `before/` và `after/` (`snap-commands.log`, 4 snap mỗi bên, exit 0).

| Cảnh | Ghép trước \| sau |
|---|---|
| nghỉ, sáng | [rest-light-1x](compare/rest-light-1x.png) |
| rê chuột lên khối, sáng | [hover-light-1x](compare/hover-light-1x.png) |
| nghỉ, tối | [rest-dark-1x](compare/rest-dark-1x.png) |
| rê chuột lên khối, tối | [hover-dark-1x](compare/hover-dark-1x.png) |

## Chưa kiểm
Màn thật (chuột và Tab thật); VoiceOver đọc nút ở vị trí mới (tên và thứ tự Tab không đổi); độ tương phản bằng mắt.
