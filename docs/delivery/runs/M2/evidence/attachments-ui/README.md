# Lô 18: đính kèm thật trong composer của thread và của feed (M2-T45, làn UI)

Nhánh `m2/composer-polish`, sau Lô 21 (`6905832`). Dựng trên hợp đồng 12 lát 1 và 2 ([ADR-0025](../../../../../adr/ADR-0025-attachments.md), mục 22 đến 31 là phần UI) và ghi chú của làn backend (`hop-dong-12-lat-1-cho-lan-ui.md`).

## Việc đã làm
- **Dò trước:** `attachment.limits` hỏi một lần mỗi kết nối (và hỏi lại sau mỗi lần nối lại). Trước câu trả lời "Đính kèm" tắt kèm lý do và **không id nào được gửi**. Daemon cũ (`unsupported`): "Runtime chưa hỗ trợ đính kèm".
- **Nhận file:** nút "Đính kèm" mở hộp thoại chọn nhiều tệp của hệ điều hành (`Tx::open_files`), thả tệp lên màn thread hay màn feed, dán ảnh hay tệp vào ô nhập. Mỗi tệp là một chip (tên, cỡ, ✕, "Đang tải N%", đỏ khi quá giới hạn / rỗng / không đọc được / quá số tệp / daemon từ chối, "Provider có thể không đọc được" khi provider chưa nói).
- **Tải lên:** đọc file ở luồng riêng, `AttachmentUpload` lái mỗi poll bởi `Live`, mọi reply của daemon đi qua `accept` của từng upload trước khi `Live` xử lý. Chip tải lại khi link rớt. ✕ hủy upload đang chạy (`attachment.cancel`).
- **Gửi:** chờ mọi chip lưu xong; tin chỉ có tệp không gửi được; id đi theo thứ tự chip qua `start_run_with`, ở cả composer của thread và của feed (`create_thread_in` rồi `start_run_with`). Chip hiện dưới tin đã gửi (không ✕) và dưới tin của lịch sử.
- **Sau khi run bắt đầu file thuộc tin đó:** "Thử lại" đưa chữ và tệp về ô soạn và tải lại; một lần `run.start` bị từ chối trả tệp về với id cũ (hoặc tải lại nếu id không dùng được).
- **Phụ thuộc:** `rfd 0.17.2` qua tính năng `native-file-dialog` của Rune, chỉ bật ở `apps/desktop`.

## Yêu cầu → test
| Yêu cầu | Test |
|---|---|
| Dò `attachment.limits` trước; tắt kèm lý do tới khi có câu trả lời; một lần mỗi kết nối | `the_paperclip_is_off_with_its_reason_until_the_daemon_has_answered_and_then_it_works` |
| Daemon cũ: không file, không id; chặn cả ở `dispatch` | `a_daemon_that_predates_attachments_gets_no_file_and_no_id` |
| Hộp thoại nhiều tệp, chip theo thứ tự, Gửi chờ tới khi lưu xong | `files_chosen_in_the_dialog_become_chips_that_go_up_and_gửi_waits_for_them` |
| Byte daemon lưu = byte của tệp; id theo thứ tự chip; chip dưới tin | `a_message_goes_with_its_files_in_chip_order_and_shows_them_as_chips` |
| Thả tệp, dán ảnh (PNG nguyên vẹn, sha256 khớp), dán chữ vẫn là chữ | `files_dropped_on_the_thread_and_an_image_pasted_become_chips` |
| Dán tệp (không dán tên tệp thành chữ), chữ kèm ảnh là chữ | `files_pasted_are_chips_and_text_with_an_image_is_pasted_as_text` |
| Chip đỏ trước khi gửi byte nào (quá lớn, quá số tệp), ✕ trả chỗ | `a_file_over_the_limit_or_past_the_most_per_message_is_red_before_a_byte_is_sent`, `attach::tests::a_file_over_the_limit_is_red_at_once_and_is_never_read`, `attach::tests::files_past_the_most_per_message_are_red_and_go_on_when_a_chip_leaves` |
| Daemon từ chối: chip đỏ bằng tiếng Việt | `a_refusal_of_the_daemon_is_a_red_chip_with_its_reason_in_words` |
| ✕ hủy upload đang chạy | `x_on_a_chip_that_is_going_up_cancels_the_upload_and_leaves_nothing_stored` |
| Chỉ có tệp: bị từ chối | `files_alone_are_not_a_message` |
| `run.start` bị từ chối: chữ và tệp về, cùng id; id hết hạn: tải lại | `a_refused_start_gives_the_words_and_the_files_back_with_the_same_ids`, `an_id_the_daemon_calls_invalid_is_uploaded_again_not_resent` |
| "Thử lại" tin có tệp: tải lại, không tự gửi | `retrying_a_message_with_files_puts_it_in_the_composer_and_uploads_the_files_again` |
| Link rớt giữa chừng: tải lại khi daemon về | `a_link_cut_during_an_upload_sends_the_file_again_when_the_daemon_is_back` |
| Reply của upload ở thread đã rời vẫn được nhận | `uploads_of_a_thread_the_user_left_still_finish_and_their_replies_are_taken` |
| Poll không nghỉ khi tệp đang đọc hay tải | `the_poll_keeps_coming_while_a_file_is_going_up_and_may_rest_when_it_is_stored` |
| Chip "Provider có thể không đọc được" khi `capabilities.attachments` vắng; `Some(false)` chặn | `a_stored_chip_says_the_provider_may_not_read_it_until_the_provider_says_it_can`, `a_provider_that_said_it_takes_no_attachments_blocks_them` |
| Tệp của run trong lịch sử là chip, không thử lại được | `the_files_of_a_run_from_history_are_chips_under_its_message_and_cannot_be_retried` |
| Feed: tệp đợi tới khi thread có, rồi đi cùng tin đầu; feed không bắt đầu khi tệp chưa xong | `the_new_thread_made_by_the_feed_sends_its_first_message_with_the_files`, `the_feed_does_not_start_a_thread_while_a_file_is_still_going_up` |
| Chip trong tin đã gửi không có ✕ | `the_chips_under_a_sent_message_have_no_remove_button` |
| Kéo tệp qua màn: khung sáng và "Thả tệp để đính kèm" | `a_drag_with_files_over_the_screen_lights_the_composer_and_says_so_until_it_leaves` |
| Sau Dừng focus về ô nhập, không rơi vào kẹp giấy | `after_dừng_the_focus_is_in_the_field_and_not_on_the_paperclip` |
| Poll mỗi khung khi tệp đang tải (33 ms làm 20 MiB chậm gấp đôi), poll báo "đã đổi" để % chạy | `the_poll_comes_every_frame_while_a_file_goes_up_and_slows_down_after`, `the_poll_says_something_changed_for_as_long_as_an_upload_goes_so_the_percent_is_redrawn`, `the_chip_shows_the_progress_of_the_upload_as_it_goes` |
| Hồi cửa sổ (nhiều MiB, ba composer cùng lúc: thread đang hiện, thread đã rời, feed) đến đủ byte | `files_of_several_megabytes_in_three_composers_at_once_all_arrive_whole` |
| Focus không rơi vào kẹp giấy kể cả khi run tự kết thúc lúc Dừng đang giữ focus | `when_a_run_ends_by_itself_while_dừng_has_the_focus_it_does_not_fall_to_the_paperclip` |
| Thật: tệp 3 MiB thả, ảnh dán và tệp chọn, provider đọc lại đủ byte (tên, cỡ, sha256) | `chat::tests_live_daemon::t18_real_daemon_takes_a_file_and_a_pasted_image` (qua `dev-desktop.sh --check`) |

## Lệnh và kết quả
Tất cả trên `663e812` (commit code cuối của lô; chỉ còn commit tài liệu sau đó).

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS`: fmt, check, clippy `-D warnings`, test (**1010 pass, 0 fail**; 963 ở Lô 21), doctest, architecture + self-test, kit-guard + self-test, `cargo deny check` ("advisories ok, bans ok, licenses ok, sources ok") | [ci-local.log](ci-local.log) |
| `cargo xtask check-ui-kit` | 0 | "61 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | [check-ui-kit.log](check-ui-kit.log) |
| `cargo xtask check-architecture` | 0 | "16 crates, 25 internal edges, 27 external edges" (`rfd` không phải phụ thuộc trực tiếp nên allowlist không đổi) | [check-architecture.log](check-architecture.log) |
| `scripts/dev-desktop.sh --check` | 0 | `DEV-DESKTOP CHECK: PASS`: 4/4 trên daemon thật + mock provider: `usage`, `no_usage`, `slow` và **`attachments`** (tệp 3 MiB thả, ảnh dán và tệp chọn bằng hộp thoại; provider đọc lại đủ byte, so tên, cỡ, 8 số đầu sha256; chip trong lịch sử sau khi mở lại UI) | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)`, `CLEANUP: leftover=0` (có mục `[attachments]` của làn backend) | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | build release (đã bắt một lỗi `cfg` mà build debug không thấy, sửa ở `cb59ac8`) | [release-check.log](release-check.log) |
| `mutate.py L18` | 0 | **36/36 đỏ**: chạy đủ 36 trên `5643c90` được 35/36; mutant sống sót duy nhất (`progress-not-redrawn`: runtime headless vẽ lại mọi khung nên test phần trăm không thấy) có test riêng gọi thẳng `attach_step`, chạy lại trên `663e812` thì đỏ | [mutation.log](mutation.log) |
| `mutate.py L18` (các lần chạy trước, `9754438` và `dd8c7c5`) | 0 | 29/33 lần đầu; 4 sống sót: ba cần test mạnh hơn (tệp của lịch sử chỉ chặn "Thử lại" khi run có thể thử lại; Gửi tắt khi có tệp mà provider nói không; provider không nhắc tới đính kèm là "chưa rõ", không phải "có"), một là mã chết (hai chỗ đặt lại "đã hỏi `attachment.limits`", bỏ chỗ thừa); cả 4 đỏ khi chạy lại | [mutation-first-runs.log](mutation-first-runs.log) |
| `scripts/secret-scan.sh` (trước mỗi commit) | 0 | `SECRET-SCAN: PASS (0 findings)` | |
| `git log --format='%(trailers:key=Co-Authored-By)' 6905832..HEAD` | | rỗng; mọi commit của lô là `boykioyb` | |

Hai lỗi mà gate bắt được trong lúc làm: kịch bản `slow` của `--check` (Enter mở hộp thoại vì kẹp giấy giữ focus sau Dừng) và build release (thuộc tính `cfg` trượt sang dòng `use` của tôi).

## Ảnh
1108×716, sáng và tối, 1x và @2x; "trước" là app ở `6905832` (kẹp giấy tắt, không chip), "sau" là app hiện tại với hook debug `EMZA_DEV_ATTACH` (chip dựng sẵn, không có daemon): 16 snap trước và 16 snap sau, exit 0, chụp ở `20f5deb` (các commit sau không đổi hình). Lệnh ở [scripts/snap.sh](scripts/snap.sh), [scripts/compare.py](scripts/compare.py); log ở `before/snap-commands.log`, `after/snap-commands.log`.

| Cảnh | Ghép trước \| sau |
|---|---|
| (a) thread: chip đủ loại trong composer (đã lưu có cảnh báo provider, đang tải, quá giới hạn, lỗi) và tệp của tin đầu dưới tin | [sáng 1x](compare/a-thread-chips-light-1x.png) · [tối 1x](compare/a-thread-chips-dark-1x.png) · [sáng 2x](compare/a-thread-chips-light-2x.png) · [tối 2x](compare/a-thread-chips-dark-2x.png) |
| (b) thread: kéo tệp qua màn, khung sáng và "Thả tệp để đính kèm" | [sáng 1x](compare/b-thread-drop-light-1x.png) · [tối 1x](compare/b-thread-drop-dark-1x.png) · [sáng 2x](compare/b-thread-drop-light-2x.png) · [tối 2x](compare/b-thread-drop-dark-2x.png) |
| (c) feed: chip và chữ trong composer của feed | [sáng 1x](compare/c-feed-chips-light-1x.png) · [tối 1x](compare/c-feed-chips-dark-1x.png) · [sáng 2x](compare/c-feed-chips-light-2x.png) · [tối 2x](compare/c-feed-chips-dark-2x.png) |
| (d) feed: kéo tệp qua màn | [sáng 1x](compare/d-feed-drop-light-1x.png) · [tối 1x](compare/d-feed-drop-dark-1x.png) · [sáng 2x](compare/d-feed-drop-light-2x.png) · [tối 2x](compare/d-feed-drop-dark-2x.png) |

Ảnh chụp bắt được một lỗi: chữ trạng thái của chip ("Đang tải 0%") vẽ bằng màu viền nên gần như tàng hình; sửa ở `20f5deb` (chữ phụ, 4,5:1 sáng và tối, có test). Chip dưới tin đã gửi và chip trong composer ở cùng ảnh (a). "Đang tải 0%" luôn là 0% trong ảnh vì không có daemon trong snap; tiến độ thật chỉ thử qua test.

## Chỗ khác ghi chú hợp đồng, có chủ ý
- **Nút "Đính kèm" tắt kèm lý do, không giấu** khi daemon cũ (ghi chú hợp đồng nói "giấu hẳn"; session cha yêu cầu tắt kèm "Runtime chưa hỗ trợ đính kèm").
- **"Thử lại" một tin có tệp không gửi ngay:** chữ và tệp về ô soạn, người dùng bấm Gửi sau khi tải xong (một đường gửi, Gửi chờ mọi chip).
- **Chip trong tin đã gửi không cảnh báo provider** (chỉ chip trong composer): cảnh báo là để quyết định trước khi gửi.
- **Tiến độ là chữ "Đang tải N%" trên chip,** không có thanh.
- **Mỗi composer tối đa 32 chip** (kể cả chip đỏ); thả nhiều hơn thì cả lần thả bị từ chối kèm câu, không cắt ngầm.

## Không làm (non-goals của Lô 18, ADR-0025)
Xem trước hay mở tệp từ lịch sử; lưu nháp đính kèm qua lần khởi động lại; `#file` của workspace; xóa tệp trên daemon.

## Chưa kiểm
Hộp thoại chọn tệp thật của macOS (chỉ có hộp thoại giả của Rune trong test; native cần cửa sổ thật); kéo thả thật từ Finder; dán ảnh chụp thật từ clipboard hệ điều hành; VoiceOver đọc chip và nút; thông lượng 20 MiB trong cửa sổ thật (đã đo ở lát 1 qua socket thật ở 60 Hz; ở UI poll được xin mỗi khung bằng `wake_after(ZERO)` nhưng chưa đo trên cửa sổ thật; `--check` thử 3 MiB qua socket thật với nhịp 10 ms của harness); Linux.
