# Lô 18.1: tệp đính kèm thành thẻ hai dòng xếp ngang (M2-T48, làn UI)

Nhánh `m2/ui-attachment-cards`, cắt từ `m2/integration` `e0bab16` rồi gộp `m2/integration` `c93febb` (Lô 22) bằng merge `23120a6`; gate và ảnh "sau" chụp trên mã đã gộp (README của mẫu `docs/ui/mockups/owner-1x`, mục "Tệp đính kèm (Lô 18.1, màn 3)", là đặc tả; owner chọn "xếp ngang" ngày 2026-12-03). Chỉ đổi cách vẽ: cách nhận, tải và gửi tệp, thăm dò `attachment.limits` giữ nguyên ([ADR-0025](../../../../../adr/ADR-0025-attachments.md), mục 32 đến 35 là phần này).

## Việc đã làm
- **Thẻ:** 196 x 44, bo 8, nền trắng của panel ở sáng (`Theme::field`, như mẫu; lớp `surface` xám `#fafafa` làm thẻ xám trên composer trắng ở lần dựng đầu), một viền mỏng như nhau ở mọi trạng thái. Ô icon 28 (bo 6, nền `surface-inset-base`): icon tệp, hoặc cảnh báo đỏ khi tệp không gửi được. Dòng 1 tên 13/600 màu mạnh; dòng 2 12/16 màu `text-base`: cỡ tệp, "Đang tải 37%", "25 MB, quá 20 MB" và lý do lỗi không có "Lỗi:" (hai cái sau màu `danger`). Cắt bằng "…" và tooltip cho đủ chữ. ✕ 24 pt luôn hiện, Tab tới được, tên "Xoá <tên tệp>".
- **Xếp:** hàng ngang, xuống dòng, cách 8 mỗi chiều; composer 640 chứa 3 thẻ một hàng (feed 760 cũng 3: bốn thẻ cần 808).
- **Cảnh báo provider:** bỏ khỏi từng thẻ; một dòng dưới các thẻ ("Provider có thể không đọc được tệp đính kèm", icon 13, chữ 12 màu `warning`), chỉ khi có ít nhất một tệp đã lưu và provider chưa nói. Provider nói không: thẻ đỏ như Lô 18.
- **Dưới tin đã gửi:** cùng thẻ, không ✕, dòng 2 chỉ có cỡ tệp, cách chữ của tin 6.
- **Design system:** `AttachmentState::Warning` bị bỏ; `Theme::inset`, `Theme::card_edge`, `IconButton::compact`.

## Yêu cầu → test
| Yêu cầu của mẫu | Test |
|---|---|
| Thẻ 196 x 44, bo 8, nền trắng như mẫu (`Theme::field`, không phải `surface`); viền 1 như nhau ở mọi trạng thái | `a_card_is_196_by_44_with_the_same_neutral_edge_in_every_state`, `a_card_that_cannot_go_is_red_in_words_and_icon_and_keeps_the_same_neutral_edge` |
| Viền: sáng `border_weak` (mẫu), tối và tương phản cao `border` (xem dưới) | `the_cards_edge_is_weak_in_light_and_visible_in_dark_and_high_contrast` |
| Ô icon 28, bo 6, nền `surface-inset`; icon tệp hoặc cảnh báo đỏ | `the_icon_cell_is_sunk_and_shows_the_file_or_the_warning` |
| Dòng 1 13/600 màu mạnh, dòng 2 12/16 `text-base` hoặc `danger`; ≥ 4.5:1 trên nền thẻ và trên nền panel | `chip_status_words_are_readable_text_in_every_state` (viết lại cho thẻ, giữ tên của Lô 18) |
| Dòng 2 theo trạng thái; nhãn truy cập đủ; tooltip đủ chữ | `the_second_line_and_the_accessible_name_say_the_state`, `attach::tests::a_chip_names_what_it_is_and_how_far_it_has_gone`, `a_refusal_of_the_daemon_is_a_red_chip_with_its_reason_in_words`, `a_file_over_the_limit_or_past_the_most_per_message_is_red_before_a_byte_is_sent` |
| Cắt bằng "…" | `a_long_name_or_reason_is_cut_and_the_tooltip_says_it_whole` |
| ✕ 24, luôn hiện, Tab tới được, tên "Xoá <tên>" | `the_remove_button_is_24_points_always_shown_and_named`, `too_large_chip_states_reason_in_text` |
| Hàng ngang, xuống dòng, cách 8 mỗi chiều; 5 tệp thành 3 + 2 | `five_cards_make_two_rows_of_three_and_two_with_eight_points_between` (DS, cột 640), `five_files_in_the_thread_composer_make_two_rows_of_three_and_two` (thread, cửa sổ 1100 x 720 của harness), `at_the_owners_window_the_five_demo_cards_are_three_and_two_and_the_sent_cards_two` (cửa sổ **1108 x 716**, thread đầy đủ với composer demo năm thẻ và hai thẻ dưới tin), `the_feed_composer_wraps_its_cards_too_and_says_the_provider_line_once` (feed 760: bốn thẻ thành 3 + 1) |
| Cảnh báo provider: một dòng dưới thẻ, trên ô nhập; chỉ khi có tệp đã lưu và provider chưa nói; mất khi provider nói có; thẻ đỏ khi nói không | `the_provider_line_shows_once_under_the_cards_until_the_provider_says_it_can`, `the_provider_line_is_one_row_of_twelve_between_the_cards_and_the_field`, `a_provider_that_says_nothing_about_attachments_is_unknown_not_a_yes`, `a_provider_that_said_it_takes_no_attachments_blocks_them`, `attach::tests::*provider*` |
| Dưới tin đã gửi: cùng thẻ, không ✕, dòng 2 chỉ cỡ, cách chữ 6, cách nhau 8 | `the_cards_under_a_sent_message_are_the_same_with_the_size_alone_six_below_its_words`, `the_chips_under_a_sent_message_have_no_remove_button` |
| Giữ từ Lô 18: "Thả tệp để đính kèm", tối đa 32 thẻ | `a_drag_with_files_over_the_screen_lights_the_composer_and_says_so_until_it_leaves`, `attach::tests` (giới hạn 32) |
| Thật: tệp thả, ảnh dán, tệp chọn; dòng cảnh báo hiện một lần | `chat::tests_live_daemon::t18_real_daemon_takes_a_file_and_a_pasted_image` (qua `dev-desktop.sh --check`) |

## Số đo trên snap 1108 x 716 (sáng, 1x), từ `after/a-thread-chips-light-1x.tree.txt`
Năm thẻ ở composer thread: x = 366, 570, 774 (cách 8) ở y = 442 và x = 366, 570 ở y = 494 (hàng cách 8); mỗi thẻ 196 x 44. Dòng cảnh báo ở y = 544 (cách hàng thẻ cuối 6). Hai thẻ dưới tin đã gửi: x = 398 và 602 (cách 8), 196 x 44. Test của harness chạy ở 1100 x 720 như mọi test chat, và có thêm một test ở đúng 1108 x 716 với đúng dữ liệu của snap.

## Chỗ khác mẫu (có chủ ý)
- **Viền ở chế độ tối** là `border` của Emza chứ không phải `border_weak`: mẫu chỉ có giao diện sáng; ở tối `border_weak` là `#282828` trên nền composer `#242424` và thẻ mất ranh giới ([ADR-0025](../../../../../adr/ADR-0025-attachments.md) mục 34; ảnh `after/a-thread-chips-dark-*`). Sáng đúng mẫu.
- **✕** là `IconButton` 24 của kit (glyph 16; mẫu vẽ glyph 14).
- **Chỉ so thẻ và dòng cảnh báo với mẫu:** ảnh "sau" là mã đã gộp Lô 22 nên có hàng Leader; kịch bản `normal` của hook dài hơn khung nên đầu thread cuộn lên, group và các dòng khác khác mẫu (đó không phải việc của lô này). "Trước" là `e0bab16`, chưa có Lô 22.
- Màu `warning` và `danger` là màu của theme sau khi đổi để đạt AA (mẫu ghi chú điều này).

## Ảnh
`mockup/mau-3-1x.png` (mẫu, Playwright 1x) | `after/` | `before/` (binary của `e0bab16`) | `compare/` ("mẫu | sau | trước", 1x/2x, sáng/tối; cảnh (a) thread và (c) feed). Dựng: `scripts/snap.sh <before|after>` rồi `scripts/compare.py`; hook debug `EMZA_DEV_ATTACH=chips,sent` và `feed` của Lô 18.

## Cổng
Tất cả trên commit merge `23120a6` (mã cuối của lô; chỉ còn commit tài liệu sau đó).

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS`: fmt, check, clippy `-D warnings`, test (**1032 pass, 0 fail**; 1018 ở Lô 22), doctest, architecture + self-test, kit-guard + self-test, `cargo deny check` ("advisories ok, bans ok, licenses ok, sources ok") | [ci-local.log](ci-local.log) |
| `cargo xtask check-ui-kit` | 0 | "63 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | [check-ui-kit.log](check-ui-kit.log) |
| `cargo xtask check-architecture` | 0 | "16 crates, 25 internal edges, 27 external edges" | [check-architecture.log](check-architecture.log) |
| `scripts/dev-desktop.sh --check` | 0 | `DEV-DESKTOP CHECK: PASS`: 4/4 trên daemon thật + mock provider (`usage`, `no_usage`, `slow`, `attachments`; kịch bản `attachments` gửi tệp 3 MiB thả, ảnh dán và tệp chọn, provider đọc lại đủ byte; dòng cảnh báo provider hiện đúng một lần ở feed) | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)`, `CLEANUP: leftover=0` | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | build release | [release-check.log](release-check.log) |
| `mutate.py LAC` | 0 | **33/33 đỏ** (cả 33 trên `23120a6`; một lần chạy trước trên mã có nền thẻ `surface` xám bị bỏ khi ảnh và phép đo pixel cho thấy lỗi nền, rồi chạy lại từ đầu sau khi sửa và sau khi gộp Lô 22) | [mutation.log](mutation.log) |
| `mutate.py L18` | 0 | **36/36 đỏ** (mutant của Lô 18 trên mã mới, bảo đảm thẻ không làm yếu test nào của luồng đính kèm: 35 trong lần chạy đủ, mutant `uploading-counts-as-stored` chạy riêng sau khi neo được làm duy nhất) | [mutation-l18.log](mutation-l18.log) |
| `scripts/secret-scan.sh` (trước mỗi commit) | 0 | `SECRET-SCAN: PASS (0 findings)` | |
| `git log --format='%(trailers:key=Co-Authored-By)' e0bab16..HEAD` | | rỗng; mọi commit của lô là `boykioyb` | |

Hai lỗi tôi tự gây mà kiểm tra bắt được trong lúc làm: nền thẻ xám `#fafafa` thay vì trắng như mẫu (phép đo pixel; test cũ chỉ phản chiếu mã) và hàng thẻ đổi cha khi dòng cảnh báo hiện (test đếm hai bản `chip-remove` mỗi thẻ). Và một cạm bẫy của máy: hai worktree dùng chung `CARGO_TARGET_DIR` cho ra binary lẫn design-system cũ với desktop mới.
