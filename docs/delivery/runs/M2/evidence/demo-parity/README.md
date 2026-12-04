# Lô 17.1: giống demo Rune hơn (huy hiệu, header, feed) — làn UI, nhánh `m2/composer-polish`

**Kết quả: SUBMITTED, chưa DONE.** Ba phần, mỗi phần một commit trên nền spike Lô 19 và thread Lô 20 (đã gộp vào `m2/integration`): huy hiệu như demo vẽ (`5bc7c22`, T40), header chỉ còn nút Inspector (`95c894e`) kèm số token đo được (`f10add5`, T41), feed như danh sách session của demo (`5a4d47d`, T42), cùng test và hook ảnh (`b3f22b7`, `f7b595c`). Sau đó `m2/integration` `a2dcf63` (lát 1 hợp đồng 12, kịch bản mock `demo`, round 13 xanh) được gộp vào nhánh (`12bab06`). Commit này là evidence và tài liệu. Lô 18 (đính kèm thật) chưa làm.

## Việc đã làm

### Huy hiệu (sửa chỉ đạo "lấy từ token `avatar-*`")
Demo vẽ huy hiệu là **nền đặc bão hoà, viền 1 pt, chữ trắng** ở cả hai theme. Theme có đúng bộ token đó (`v2-avatar-bg-*`, `v2-avatar-border-*`, `v2-avatar-fg`): các giá trị `#8c2d61` (hồng), `#7a1f23` (đỏ), `#005a6e` (cyan), `#263fa9` (xanh), `#723d22` (cam) trong ảnh demo khớp từng điểm ảnh với token tối của theme (đã lấy mẫu ảnh `session-top.png` và `home.png` rồi tra `theme.json`). Spike Lô 19 đã lấy nhầm bộ `avatar-background-*` / `avatar-text-*` (nền nhạt, chữ màu).

| Yêu cầu | Kết quả | Test |
|---|---|---|
| Nền đặc bão hoà, chữ trắng, cả hai theme, mọi chỗ (sidebar, breadcrumb, bộ chuyển dự án, avatar trong thread) | `Avatar::view` dùng `Tint {tile, edge, letter}` của theme cho mọi chỗ gọi `Avatar`; 7 hue: hồng, đỏ, cyan, xanh dương, cam, tím, xanh lá (bỏ gray và yellow: yellow không chịu chữ trắng ở bậc nào) | `the_standard_tints_are_the_themes_avatar_tokens`, `a_keyed_tint_follows_the_key_not_the_name`, `a_group_badge_keeps_its_tint_when_the_group_is_renamed` (tile, chữ, viền) |
| Tương phản 4.5:1 | **Đạt cả 14 màu** (không cần ngoại lệ 3:1): tối 7,5 đến 12,5:1 bằng token `avatar-bg` của theme; sáng: đỏ 4,77, xanh 6,27 và tím 6,48 dùng `avatar-bg`, còn cyan (3,47), xanh lá (2,84), cam (2,95), hồng (3,77) của theme không đủ nên dùng bậc 900 cùng thang `v2-<hue>-900`: cyan 6,03, xanh lá 5,52, cam 4,91, hồng 6,03 | `badge_letters_are_white_and_read_at_four_and_a_half_to_one_on_their_tile` |
| High contrast | giữ tint dẫn xuất (theme không có biến thể HC), ≥ 4.5:1 | `in_high_contrast_every_tint_reads_on_the_layers_and_the_letter_on_its_tile` |

### Header
| Yêu cầu | Kết quả | Test |
|---|---|---|
| Bỏ icon ⌘ và bánh răng trùng, giữ nút Inspector | `header_actions` chỉ còn Inspector. ⌘K và Cài đặt vẫn có: hàng "Tìm ⌘K" và "Cài đặt ⌘," ở sidebar, phím tắt ⌘K và ⌘, , palette và Esc/⌘[ để thoát Settings; **rail thu gọn** có thêm nút tìm (`rail-find`) cạnh `rail-settings` để palette không mất lối vào | `t19_titlebar_actions_are_named_icon_buttons` (một nút trong header, hai khoá cũ vắng, hai hàng sidebar có tên và Tab stop), `t28_a_sidebar_folded_to_the_rail_has_no_find_row` (mở palette bằng `rail-find`) |
| Chỉ hiện token khi đã đo; không "$" | Header hiện "N token" (số gọn: "165", "12.3K") bên trái nút Inspector, màu secondary, tên truy cập "Tổng N token của thread, đo được". Chỉ hiện khi **mọi run của thread đều `Observed`** và không còn run cũ chưa tải (`Chat::measured_tokens`); một run ước lượng, Unknown, đang chạy, hay lịch sử chưa tải đủ thì **không có số**. Không có "$": chưa có trường chi phí. Ẩn trên màn Settings | `lo17_measured_tokens_is_the_sum_only_when_every_run_observed` (tổng, ước lượng, Unknown, số hỏng, lịch sử chưa tải, không run, định dạng gọn), `lo17_the_header_says_the_threads_tokens_only_when_they_were_measured` (có số, không "$", đứng trước nút Inspector, MissingUsage không số, Settings không số) |

Tôi đã dò `settings-open` và `palette-open` trong test, script và evidence: nhiều test cũ bấm hai nút này; đã chuyển sang `sidebar-settings`/`sidebar-find` hoặc phím tắt, test `--check` trên daemon thật không dùng chúng. Settings vẫn thoát được bằng nút Quay lại, Esc, ⌘, và nút Inspector.

### Feed
| Yêu cầu | Kết quả | Test |
|---|---|---|
| Nhãn ngày gom "Cũ hơn", "Hôm qua", "Hôm nay", cũ ở trên | `time::Bucket`, `card::bucket_heading`; nhãn theo ngày địa phương của người đọc; tên truy cập của hàng vẫn nói ngày thật ("tạo 20-11-2026") | `buckets_are_today_yesterday_then_older_by_the_readers_day`, `a_heading_is_for_the_first_row_of_a_group_only` (card), `a_heading_stands_over_the_first_row_of_each_group_only` |
| Tránh nhãn đứng yên sau nửa đêm | `virtual_rows_version` của feed thêm băm của các tiêu đề (nhãn + thread nó đứng trên), nên khi nhóm đổi (qua nửa đêm, nhãn xuất hiện hoặc mất) hàng được gắn khoá lại; thêm thread cuối nhóm không đổi gì | `lo17_the_groups_move_on_when_the_day_changes` |
| Giờ tương đối một kiểu | "vừa xong", "N phút", "N giờ", "N ngày" (1 đến 6), từ 7 ngày: `dd-mm` (`dd-mm-yyyy` khác năm). Tính từ thời điểm, không từ lịch ("1 ngày" là 24 giờ); tên truy cập của hàng nói "3 giờ trước" và chứa giờ hiển thị | `ago_reads_minutes_hours_days_then_the_date_in_one_short_style`, `the_name_says_what_the_row_shows_and_when_it_was_made`, `the_times_on_screen_move_on_each_minute_…` |
| Hàng 32 pt | thẻ cao 32 pt (cũ 34), cách nhau 40 pt (cũ 42). **Đo ảnh demo:** các hàng của `home.png` cách nhau ~41 pt (82 px ở 2x), 32 pt là chiều cao hàng của sidebar demo; chọn 32 + 4 + 4 = 40 | `lo17_feed_rows_are_32_tall_and_the_new_thread_action_is_at_the_columns_right_edge` |
| Bỏ "N thread" | không còn dòng đếm; số thread nằm trong tên của danh sách ("Các thread của Thiết kế shell, 4 thread") | `feed_secondary_text_uses_the_secondary_ink_and_there_is_no_thread_count_line` |
| "Thread mới" cùng hàng với nhãn ngày trên cùng | **Làm khác, đã được chấp nhận:** thanh cố định, mỏng (cao ≤ 36), đặt ở mép phải của cột đọc, nên trên feed ngắn nó đứng ngay trên nhãn đầu tiên; không nhét vào hàng nhãn của danh sách vì feed cuộn dính đáy, hàng nhãn đầu ("Cũ hơn") cuộn mất cùng nút ⌘N duy nhất đang hiện | cùng test |
| Trạng thái trống: một dòng mờ | "Chưa có thread…" và "Đang tải…": một dòng mờ, căn trái dưới thanh; **lỗi tải vẫn nhìn ra là lỗi** (màu danger) | `lo17_an_empty_feed_is_one_dim_line_and_a_failed_one_reads_as_a_failure` |

## Ảnh trước | sau | demo

[scripts/snap.sh](scripts/snap.sh) (offscreen, mock `normal` 10 s, cửa sổ **1280×820**), log [after/snap-commands.log](after/snap-commands.log): 16 snap exit 0 trên 16 (group trống, feed, thread, thread với reply giàu × sáng/tối × 1x/2x). `before/` là các ảnh của Lô 19 (feed, trống) và Lô 20 (thread): cùng mã với `c3d4adb`. Reply giàu (markdown, danh sách, `code`, khối code tô màu) đọc từ [scripts/demo-reply.md](scripts/demo-reply.md) bằng hook debug `EMZA_DEV_REPLY_MD_FILE` (kịch bản `demo` của daemon cần gửi tin qua daemon thật, mà `--snap` không gõ được).

| Ảnh | So với |
|---|---|
| [compare/feed-dark-vs-home.png](compare/feed-dark-vs-home.png), [compare/feed-light-vs-session-light.png](compare/feed-light-vs-session-light.png) | `home.png`, `session-light.png` |
| [compare/empty-dark-vs-home.png](compare/empty-dark-vs-home.png) | `home.png` |
| [compare/thread-dark-vs-session-top.png](compare/thread-dark-vs-session-top.png) | `session-top.png` |
| [compare/thread-rich-dark-vs-session-top.png](compare/thread-rich-dark-vs-session-top.png), [compare/thread-rich-light-vs-session-light.png](compare/thread-rich-light-vs-session-light.png) | `session-top.png`, `session-light.png` |

Khác demo, có chủ ý: bộ chuyển dự án, avatar và tên ở tin (Lô 20), "Thread mới" trên thanh cố định, không số đo ở header, không bộ chọn mode/model.

## Lệnh và kết quả

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS` ở `f10add5` (đã gộp `m2/integration` `a2dcf63`): fmt, check, clippy `-D warnings`, test (**885 pass, 0 fail**), doctest, architecture + self-test, kit-guard + self-test, `cargo deny check` ("advisories ok, bans ok, licenses ok, sources ok"). Commit `f456fe4` sau đó chỉ sửa test (xem dưới) và được kiểm bằng fmt, clippy `-D warnings`, `cargo test` hai crate (71 và 393 pass), `check-ui-kit` | [ci-local.log](ci-local.log) |
| `cargo xtask check-ui-kit` | 0 | "58 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | trong ci-local |
| `scripts/dev-desktop.sh --check` | 0 | `DEV-DESKTOP CHECK: PASS`: 3/3 kịch bản `usage`, `no_usage`, `slow` với daemon thật + mock provider | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)`, `CLEANUP: leftover=0` | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | | [release-check.log](release-check.log) |
| `mutate.py L17` | 0 | **13/14 đỏ, 1 sống sót có giải trình.** Lần chạy đầu 11/14: 1 mutant không biên dịch (đã sửa mutant, đỏ ở lần chạy lại) và 2 sống sót: `header-tokens-on-settings` (test chưa cho run chạy xong nên số vốn ẩn: đã sửa test, đỏ ở lần chạy lại) và `headings-not-reread` (xem dưới) | [mutation.log](mutation.log) |
| `scripts/snap.sh`, `scripts/compare.py` | 0 | 16 snap exit 0 trên 16; 6 ảnh ghép | `after/snap-commands.log` |
| `scripts/secret-scan.sh` (trước mỗi commit) | 0 | `SECRET-SCAN: PASS (0 findings)` | |
| `git log --format='%(trailers:key=Co-Authored-By)' 96b091e..HEAD` | | rỗng | |

**Mutant sống sót `L17/headings-not-reread`** (bỏ phần băm tiêu đề khỏi phiên bản của danh sách ảo): sống sót cả sau khi thêm test "cùng số hàng, nhãn khác sau nửa đêm". Rune dựng lại nội dung của mọi hàng đang hiện ở mỗi khung nên nhãn luôn đọc lại, với hay không có phiên bản. Phiên bản chỉ cần để neo cuộn khi hàng ở giữa danh sách xuất hiện hoặc biến mất (danh sách ảo giả định chỉ thêm ở cuối); đó là thứ runtime headless không đo được, nên **không có test chứng minh nó cần**. Giữ làm phòng thủ (chi phí là một băm O(số tiêu đề) mỗi khung, và danh sách không bị đổi khoá khi chỉ thêm thread cuối nhóm); nếu sau này đo được là thừa thì bỏ.

## Rủi ro và việc để lại

- **Huy hiệu sáng dùng bậc 900** cho bốn hue (cyan, xanh lá, cam, hồng) để chữ trắng đạt 4.5:1; sâu hơn `avatar-bg` của theme (và của demo) ở nền sáng.
- **Rail thu gọn có nút tìm mới** (`rail-find`, không có trước đây): cần để ⌘K không mất lối vào khi header bỏ nút; nút này là phần ngoài yêu cầu.
- **Hàng feed cách nhau 40 pt, không phải 32 pt** như ghi trong yêu cầu: 32 pt là chiều cao hàng; khoảng cách demo đo được ~41 pt.
- **Ngày của "Hôm qua", "Hôm nay"** theo múi giờ hệ thống của máy; giờ ngắn tính từ thời điểm: một thread tạo 23:50 hôm qua, nhìn lúc 00:10, nằm dưới "Hôm qua" và ghi "20 phút".
- **Chưa xem trên cửa sổ macOS thật**, VoiceOver đọc hàng feed (tên truy cập vẫn chứa giờ hiển thị) và nút rail mới.
- **Số token ở header chỉ là tổng của các run đã tải và đo được**; thread có lịch sử dài chưa tải hết thì không có số (không bao giờ ghi một phần như tổng).
- **Lô 18** chưa bắt đầu.
