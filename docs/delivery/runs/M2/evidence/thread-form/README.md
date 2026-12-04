# Lô 21: khuôn màn thread theo mẫu owner đã duyệt (làn UI, nhánh `m2/composer-polish`)

**Kết quả: SUBMITTED, chưa DONE.** Mọi thread, trống hay dài, dùng một khuôn: tiêu đề lớn và dòng phụ, dòng sự kiện mở đầu, dòng thời gian (tin kiểu Slack, thread con là liên kết phẳng, mỗi cái một dòng), composer ghim đáy. Nội dung neo top, composer luôn ở đáy khung. Mẫu: `docs/ui/mockups/owner-1x/` trên `m2/integration` `cd495e2` (đặc tả ở README của thư mục đó). Mẫu gộp từ `m2/integration` ba lần (`cd495e2`, rồi `e3c85c8` kèm `c1d2a1d`: thread con thành liên kết phẳng, một dòng một thread). Commit: `68ad142` (code, test), `55b8fa2` (sửa `mut` thừa), `3a3aadf` (gộp mẫu mới), `0b7de0d` (thread con là liên kết phẳng); commit này là evidence và tài liệu. Lịch sử spike rồi revert (`9f28391`, `b97bcf5`, `b225635`) giữ nguyên.

## Việc đã làm

| Yêu cầu của mẫu | Kết quả | Test |
|---|---|---|
| **Neo top, composer ghim đáy** | Vùng cuộn của màn thread không đổi (`grow(1.0)`, `stick_bottom`): nội dung ngắn nằm trên cùng, chỗ trống giữa hàng cuối và composer; nội dung dài cuộn phía trên composer | `lo21_short_content_starts_at_the_top_of_the_list_with_stick_bottom_on` |
| **Đầu thread:** tiêu đề 22/28 đậm 650, dòng phụ 13 px | `chat/head.rs`: tiêu đề (role heading) và dòng "Trong <group> · chưa có tin · 2 thread con" / "… · 3 tin · 1 thread con · cập nhật 09:04". Số liệu từ `run_count`, `child_count`, `last_activity_at`: **trường vắng thì bỏ phần đó, không ghi 0** (thread con 0 cũng không ghi "0 thread con"); "cập nhật" chỉ khi đã có tin | `the_line_says_only_what_the_summary_told`, `the_line_says_when_a_thread_with_messages_last_had_news`, `lo21_an_empty_thread_has_the_form_of_a_full_one`, `lo21_the_head_leaves_out_what_the_daemon_did_not_tell` |
| **Dòng sự kiện mở đầu** "Bạn tạo thread này hôm nay lúc 14:02" | Loại hàng mới `Row::Opening` bên cạnh `Run` và `Cards`: đứng đầu dòng thời gian **chỉ khi không còn run cũ có thể tới** (`!runs_may_come_before`), để không nói thread bắt đầu ở một run chỉ là run cũ nhất đã nạp; icon + trong cột avatar, chữ 13/20 màu `text-base` của theme; `created_at` vắng thì chỉ "Bạn tạo thread này" (không đoán giờ); giờ theo múi giờ máy ("hôm nay/hôm qua lúc HH:MM", else "ngày dd-mm-yyyy lúc HH:MM") | `the_opening_event_is_first_and_only_once_nothing_older_can_come`, `the_opening_line_says_when_and_stops_at_this_without_a_time`, `made_says_the_day_and_the_clock_of_the_reader` |
| **Thread trống:** bỏ khung "Thread con" riêng và khối trống; chip nằm trong dòng thời gian | Không còn hàng "Thread con" trên danh sách và khối giữa màn; chip là `Row::Cards` trong dòng thời gian | `lo21_an_empty_thread_has_the_form_of_a_full_one` |
| **Thread con là liên kết phẳng kiểu "N replies" của Slack, mỗi thread con một dòng** (owner: "bỏ border đi cho đẹp, làm giống như slack ý", rồi "xuống dòng dạng danh sách thì đẹp hơn") | Không viền, không nền; cao 26, chữ 13; icon ↳ 14 và tên đậm 600 cùng màu liên kết (token `text-interactive-base` của theme qua `Theme::link`: 6,3:1 trên trắng, 9,1:1 ở tối, test ≥ 4.5:1 trên bốn lớp); phụ "chưa có tin" hoặc "N trả lời · cuối HH:MM" (số từ `run_count`, giờ từ `last_activity_at` của thread con, **trường vắng thì bỏ phần đó**); không mũi tên ›; rê chuột hoặc focus bàn phím: nền hover nhạt bo 6 và hiện "Xem thread ›" (chỗ của nó giữ sẵn nên dòng không đổi cỡ, `opacity` 0 lúc nghỉ); icon thẳng hàng với chữ của tin (thụt 40, dòng lùi ra 6 mỗi bên cho nền hover); nhiều thread con liền nhau là một hàng ảo `Row::Cards` bên trong là một cột: dòng 26, cách 2, bước 28, dòng đầu cách dòng trên (dòng mở đầu hoặc dòng số đo của run) 2. **Mỗi dòng vẫn là một nút riêng** (role button, Tab theo thứ tự thời gian, tên đọc được "13123, chưa có tin"); **key hàng theo hàng đứng trước** (`row-cards-after-opening`, `row-cards-after-<run>`): thêm thẻ ở đầu hay cuối, hoặc nạp trang thẻ con, không đổi key nên danh sách ảo không nhảy; thread con sau một tin nằm đúng chỗ đó. **Chưa có avatar người trả lời như Slack:** thẻ thread con không có dữ liệu ai đã trả lời, không bịa | `cards_that_follow_one_another_are_one_row_keyed_by_what_they_follow`, `lo21_child_threads_are_a_list_of_flat_links_each_a_button_in_time_order`, `lo21_tab_walks_the_chips_in_time_order_and_enter_opens_one`, `a_child_thread_in_a_chat_is_a_flat_link_with_a_hook_and_no_chevron`, `a_child_thread_link_is_as_wide_as_its_content_and_lined_up_with_the_text`, `a_child_threads_line_says_what_it_holds_and_leaves_out_what_is_not_known`, `s1_2_narrow_window_does_not_clip_…` |
| **Composer:** 640, gợi ý theo thread | `size::THREAD_COLUMN` = 640 cho tiêu đề, tin, composer; "Gửi tin đầu tiên vào <tên thread>…" khi chưa có tin, "Trả lời trong thread…" khi có | `lo21_the_composer_says_what_the_thread_needs_and_is_640_wide_at_the_bottom`, `t20_messages_and_composer_share_a_centred_reading_column` |
| **Dòng số đo của run** theo mẫu | "0,9 s · 165 token (đo được) · N bước"; ước lượng "~N token (ước lượng)"; không đo được: **"token: Unknown"** (từ "Unknown" nguyên văn theo S3 §8, không phải một con số); số bước từ dữ liệu run | `RunFooter` test, `all_seven_protocol_fixtures_project_into_headless_chat`, `s5_2_and_s5_3_…` |
| **Thanh trên:** breadcrumb có huy hiệu group, bỏ nút quay lại, tiêu đề thread không nằm trong path, "Thread con" trên thanh | Path "[E] Emza / [1] 123123"; mỗi bước là nút focus được tên "Đi tới …"; **bước cuối là đường quay lại**, cùng ⌘[ và Esc; "↳ Thread con" cạnh nút Inspector (chỉ ở thread gốc) | `t19_thread_header_is_one_breadcrumb_…`, `lo21_the_last_step_of_the_path_and_cmd_bracket_are_the_way_back`, các test T19, T20, T22 chuyển từ `nav-back` sang bước path hoặc ⌘[ |
| **Esc chỉ quay lại khi composer trống hoặc không có focus** | Đã đúng sẵn: ô nhập của kit nhận Esc khi có focus nên Esc không rời thread, bản nháp còn nguyên; focus ở chỗ khác thì Esc quay lại, nháp ở lại với chat của thread (live park nháp khi rời thread). Tôi đã thử thêm một guard riêng rồi bỏ vì mutant cho thấy không có tác dụng | `lo21_esc_does_not_leave_a_thread_while_a_draft_is_being_typed`, `esc_during_an_ime_composition_does_not_leave_the_thread` |
| **Khung ngoài:** sidebar 248 + nhãn "GROUP", panel lùi 8, thanh trạng thái | Sidebar mặc định 256 (panel bắt đầu ở 256 như mẫu: 248 + lùi 8; trước 260), "GROUP" là hàng `SidebarHeader` của kit đầu danh sách, "Dữ liệu mô phỏng" ở trái thanh trạng thái, "● Đã kết nối" ở phải | `lo21_the_frame_has_the_mockups_sidebar_label_and_status_line` |
| **Token chỉ qua `emza-design-system`** | Chữ phụ lấy `theme.kit().c.std_text`; không có hex mới | `no_hex_color_literals_in_apps_desktop` |

## Ảnh mẫu | sau | trước

[scripts/snap.sh](scripts/snap.sh) (offscreen, cửa sổ **1108×716**, sáng và tối, @1x và @2x): (a) thread trống của owner (hook debug `EMZA_DEV_FIXTURE=owner-empty`: nhóm "123123", thread "03-12-2026", hai thread con "13123" và "123123"), (b) thread có nội dung (reply có danh sách và khối code, `scripts/b-reply.md`), (c) thread dài hơn khung (`scripts/c-long-reply.md`, composer ở đáy, nội dung cuộn phía trên). 12 snap exit 0 trên 12 cho sau; 12 trên 12 cho trước ([before/](before/) chụp từ binary của `a1a49be`). Mẫu chụp bằng Playwright ở 1x từ `emza-mau-1x.html` ([mockup/](mockup/)).

Ảnh ghép [compare/](compare/) (trái = mẫu, giữa = sau, phải = trước; (c) và các ảnh tối, @2x không có mẫu):
[a-empty-light-1x](compare/a-empty-light-1x.png), [b-content-light-1x](compare/b-content-light-1x.png), [c-long-light-1x](compare/c-long-light-1x.png), và các biến thể `-dark-` và `-2x`.

## Chỗ khác mẫu, có chủ ý (ghi cả ở review.md)

| Chỗ | Mẫu | Làm | Lý do |
|---|---|---|---|
| Cao thanh trên | 44 | 48 | Hằng số của kit (`rune_kit::shell::TOOLBAR_HEIGHT`); không vá kit |
| Bo góc panel | 10 | 12 | Kit tự đặt bo của thẻ `SplitView`; không vá kit |
| Màu chữ phụ | `text-weak` `#8f8f8f` ở phần phụ của thread con, nhãn "GROUP", thanh trạng thái | `std_text` `#6f6f6f` (dòng phụ, dòng mở đầu, phần phụ của thread con, "Xem thread") và `text_secondary` `#5c5c5c` ("GROUP") | `text-weak` trên trắng chỉ 3,3:1, dưới 4.5:1 của test chữ; `std_text` đạt 4,9:1 |
| Bề rộng cột | thread 640 | thread 640, **feed vẫn 760** | Mẫu không vẽ feed; chờ owner xem feed |
| Dòng chứa "Unknown" | (không vẽ) | "token: Unknown" | S3 §8: không đo được là chữ "Unknown" nguyên văn |

## Lệnh và kết quả

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS` ở `0b7de0d`: fmt, check, clippy `-D warnings`, test (**963 pass, 0 fail**, gồm các test của lát đính kèm đã gộp từ `m2/integration`), doctest, architecture + self-test, kit-guard + self-test, `cargo deny check` ("advisories ok, bans ok, licenses ok, sources ok") | [ci-local.log](ci-local.log) |
| `cargo xtask check-ui-kit` | 0 | "59 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | trong ci-local |
| `scripts/dev-desktop.sh --check` | 0 | `DEV-DESKTOP CHECK: PASS`: 3/3 kịch bản `usage`, `no_usage`, `slow` với daemon thật + mock provider | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)`, `CLEANUP: leftover=0` | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | | [release-check.log](release-check.log) |
| `mutate.py L21` | 0 | **21/21 đỏ**: 20 ở lần chạy đầu (dòng mở đầu, bỏ phần vắng ở dòng phụ, gom thẻ, key hàng, composer theo nội dung = neo top, "Thread con" ở thread con, ghi chú trái, nhãn GROUP, chữ số đo, path giữ tiêu đề thread, liên kết có viền, tên không đậm, mất giờ cuối, dòng cách xa, cao 30), 1 (`chip-says-zero-replies`) chạy lại sau khi sửa neo vì lần đầu "không áp dụng" | [mutation.log](mutation.log) (dòng đầu do `mutate.py` ghi nhầm "L15") |
| `scripts/snap.sh`, `scripts/compare.py` | 0 | 12 snap sau và 12 snap trước exit 0; 12 ảnh ghép; ảnh mẫu chụp bằng Playwright ở 1x | `after/` và `before/snap-commands.log` |
| `scripts/secret-scan.sh` (trước mỗi commit) | 0 | `SECRET-SCAN: PASS (0 findings)` | |
| `git log --format='%(trailers:key=Co-Authored-By)' 96b091e..HEAD` | | rỗng | |

## Rủi ro và việc để lại

- **Giờ trong dòng mở đầu theo múi giờ hệ thống:** test chuỗi đầy đủ chạy bằng hàm thuần với múi giờ chỉ định; test giao diện chỉ kiểm phần đầu câu.
- **Thread con trong dòng thời gian:** các thread con của thread chưa có run nằm ngay sau dòng mở đầu; khi thread có run, chúng xen theo thời gian tạo (quy tắc của Lô 12). **Feed không dùng component này** (`card::view`, "N reply") nên không đổi.
- **"Xem thread ›" giữ chỗ lúc nghỉ:** hàng chiếm bề rộng của nó cả khi chưa rê chuột (để không đổi cỡ), nên nền hover bao cả phần đó.
- **Sidebar mặc định 256:** người đã lưu độ rộng giữ độ rộng của họ.
- **Chưa xem trên cửa sổ macOS thật:** VoiceOver đọc chip, bước path, hàng mở đầu; hover và focus ring bằng mắt.
- **Hook debug mới** `EMZA_DEV_FIXTURE=owner-empty` (chỉ bản debug) cho ảnh.
- **Lô 18** (đính kèm thật) chưa bắt đầu.
