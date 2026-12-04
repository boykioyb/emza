# Lô 20: màn thread hiển thị kiểu thread Slack / MausBot (làn UI, nhánh `m2/composer-polish`)

**Kết quả: SUBMITTED, chưa DONE.** Owner nói trực tiếp: "cái thread hiển thị style giống thread slack hoặc mausbot đi". Mỗi tin trong thread (của người dùng và của bot) là một hàng phẳng, căn trái trong cùng một cột: avatar chữ ở bên trái, dòng "tên + giờ" rồi nội dung bên dưới; không còn bong bóng căn phải. Thread con xen trong dòng chat là một chip gọn theo nội dung, thẳng hàng với chữ của tin. Commit `77355da` (code, test, script); commit này là evidence và tài liệu. Dựa trên spike Lô 19 (`4e4b618`): ảnh "trước" là ảnh `thread-*` của Lô 19.

## Việc đã làm

| Yêu cầu (diễn giải) | Kết quả | Test |
|---|---|---|
| Tin của người dùng và của bot cùng một kiểu hàng, căn trái, không bong bóng | `MessageBubble::view` (design-system) dựng một hàng: avatar `28 pt` (tint từ token `avatar-*` của theme), cột chữ gồm dòng "tên · giờ" (tên đậm, giờ mờ) và nội dung, rồi footer. Người dùng tên "Bạn". Không nền, không viền | `lo20_both_senders_are_flat_left_aligned_rows_with_an_avatar_a_name_and_a_time`, `t20_messages_and_composer_share_a_centred_reading_column`, `lo15_bot_reply_has_a_one_line_dim_header_aligned_meta_and_dim_tools` (cập nhật), test của `MessageBubble` trong design-system |
| Nội dung của hai bên bắt đầu cùng một chỗ | cột chữ bắt đầu sau avatar (`MessageBubble::INDENT` = 28 + 12 pt); dòng meta của run, dòng công cụ vẫn thẳng với chữ | cùng các test trên |
| Không để khoảng trống giữa tên và nội dung của bot | dòng trạng thái kích thước 0 của run đã xong bị kéo lên bằng khoảng cách của cột (`mb(-SM)`) | `lo15_bot_reply_…` (khoảng cách tên → nội dung ≤ XS + 2) |
| Thread con trong dòng chat là chip gọn | `card::view_in_thread`: rộng bằng nội dung, tối đa bằng cột trừ phần thụt, cao 32 pt, "↳ tiêu đề đậm, đếm mờ, ›", vẫn là một Tab stop mở bằng Enter/Space/bấm; thẳng hàng với chữ của tin | `a_child_thread_chip_is_as_wide_as_its_content_and_lined_up_with_the_text`, `a_child_thread_in_a_chat_is_a_link_row_with_a_hook_and_a_chevron` |
| Giữ a11y | nhóm của tin vẫn tên "Bạn, 09:00" / "Leader, 09:00"; avatar và dòng tên + giờ ẩn khỏi trợ năng (đã có tên nhóm đọc một lần) | `lo20_…` kiểm nhãn nhóm |

## Ảnh trước | sau | demo

Lệnh ở [scripts/snap.sh](scripts/snap.sh) (offscreen, mock `normal` 10 s, cửa sổ 1280×820), log [after/snap-commands.log](after/snap-commands.log): 4 snap exit 0 trên 4 (thread × sáng/tối × 1x/2x). `before/` không chụp lại: là `opencode-theme/after/thread-*` (cùng bản của `4e4b618`).

| Ảnh | So với |
|---|---|
| [compare/thread-dark-vs-session-top.png](compare/thread-dark-vs-session-top.png) | `session-top.png` |
| [compare/thread-light-vs-session-light.png](compare/thread-light-vs-session-light.png) | `session-light.png` |

Khác demo, có chủ ý: demo Rune hiện tin người dùng là bong bóng xám căn phải; ở đây theo yêu cầu của owner là kiểu thread Slack/MausBot (cả hai bên căn trái, có avatar và tên). Phần nội dung giàu (markdown, khối code, "Đã dùng N công cụ" nhiều dòng) chưa có trong kịch bản `normal`; kịch bản `demo` của làn backend (`d160047` ở `m2/integration`) chưa gộp vào nhánh này.

## Test cũ bị đổi, và vì sao

| Test | Đổi gì | Lý do |
|---|---|---|
| `lo15_bot_reply_has_a_one_line_dim_header_aligned_meta_and_dim_tools` | dòng "Leader · 09:00" mờ và "không có avatar" thành: avatar "L", tên đậm màu chữ, giờ mờ, nội dung thẳng với tên, không khoảng trống | Lô 15 bỏ avatar của bot theo demo; Lô 20 đưa lại theo yêu cầu của owner |
| `t20_messages_and_composer_share_a_centred_reading_column` | tin người dùng căn trái ở mép cột (cũ: tối đa 560 pt, căn phải) | không còn bong bóng |
| `a_child_thread_in_a_chat_is_a_link_row_…` | chỉ đổi lời mô tả (cuối chip kết thúc ở lề phải của chip, không còn ở lề phải của cột) | chip theo nội dung |

Token `size::USER_BUBBLE` (560 pt) bỏ vì không còn dùng.

## Lệnh và kết quả

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS` ở `77355da`: fmt, check, clippy `-D warnings`, test (**829 pass, 0 fail**), doctest, architecture + self-test, kit-guard + self-test, `cargo deny check` ("advisories ok, bans ok, licenses ok, sources ok") | [ci-local.log](ci-local.log) |
| `cargo xtask check-ui-kit` | 0 | "58 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | trong ci-local |
| `scripts/dev-desktop.sh --check` | 0 | `DEV-DESKTOP CHECK: PASS`: 3/3 kịch bản `usage`, `no_usage`, `slow` với daemon thật + mock provider | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)`, `CLEANUP: leftover=0` | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | | [release-check.log](release-check.log) |
| `mutate.py L20` | 0 | **6/6 đỏ**: mất giờ, tên bị mờ, người dùng bị đặt tên khác, chip rộng bằng cột, chip không thụt, khoảng trống dưới tên | [mutation.log](mutation.log) (dòng đầu do `mutate.py` ghi nhầm "L15", đã sửa tay thành "L20") |
| `scripts/snap.sh`, `scripts/compare.py` | 0 | 4 snap exit 0 trên 4; 2 ảnh ghép | `after/snap-commands.log` |
| `scripts/secret-scan.sh` (trước commit code) | 0 | `SECRET-SCAN: PASS (0 findings)` | |
| `git log --format='%(trailers:key=Co-Authored-By)' 96b091e..HEAD` | | rỗng | |

## Rủi ro và việc để lại

- **Đảo quyết định Lô 15** ("bỏ avatar của bot"): owner yêu cầu kiểu Slack/MausBot nên avatar trở lại, cho cả người dùng.
- **Người dùng chỉ có tên "Bạn"** (chưa có tên người dùng thật trong app); avatar của "Bạn" có màu cố định theo tên.
- **Chưa có** phần Slack khác: hàng hover có thanh thao tác, nhóm các tin liên tiếp của cùng người gửi, đường kẻ "N reply" dưới tin gốc. Mỗi lượt chat của Emza là một cặp "người dùng, bot" nên chưa có tin liên tiếp.
- **Feed các thread** (màn trước khi mở thread) chưa đổi; "cái thread hiển thị" được hiểu là màn thread. Nếu owner muốn feed cũng như danh sách thread của Slack (avatar, tên người, đoạn đầu, "N reply") thì là một việc khác.
- Chưa xem trên cửa sổ macOS thật; kịch bản mock giàu nội dung (`demo`) chưa dùng.
