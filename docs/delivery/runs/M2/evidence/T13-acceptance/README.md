# Acceptance UI chạy được headless: T13 (S4), T14 (S3), T15 (S5/S6) + T20-FIX-F01 (TL thay Dev-7/Dev-8, 2026-12-02, làn UI `m2/ui`)

Gate tất định PASS; chỉ headless và offscreen. **Không có việc nào ở đây nâng T13/T14/T15 lên DONE**: còn A-IME-1…4 trên máy thật, VoiceOver, hiệu năng native, và các việc phụ thuộc runtime hoặc ngoài phạm vi slice (bảng dưới).
- `scripts/ci-local.sh` exit 0, 446 pass / 0 fail / 1 ignored ([log](ci-local.log)). `scripts/dev-desktop.sh --check` exit 0, 3/3 ([log](dev-desktop-check.log)). `cargo check -p emza-desktop --release` exit 0 ([log](release-check.log)).
- Mutation: 11 lần, mỗi lần đưa lỗi trở lại và test chỉ định đỏ ([mutation.log](mutation.log)): bỏ NFC khi gửi, bỏ canh IME khi hỏi, không nhớ văn bản đã xác nhận, dừng chưa xác nhận vẫn gửi, Huỷ không đóng hộp, Esc xuyên hộp thoại, phím tắt xuyên hộp thoại, câu hỏi hết ý nghĩa không tự đóng, gửi bản nháp đã sửa, gửi khi đang gõ IME, câu hỏi sống sót khi đổi thread.

## Bảng trạng thái từng ca

| Ca | Trạng thái | Bằng chứng / lý do |
|---|---|---|
| T13 hộp thoại "Dừng rồi gửi" (S4 "Running": Enter khi đang chạy hỏi Dừng rồi gửi / Huỷ) | **XONG, headless** | Làm mới: kit `Dialog` modal thật (Esc và ⌘K/⌘N/⌘,/⌘⇧I không xuyên xuống shell), tiêu điểm đầu ở "Huỷ", Esc/✕/bấm ngoài huỷ; "Dừng rồi gửi" dừng trước rồi **gửi đúng văn bản đã xác nhận sau khi run kết thúc bình thường** (Interrupted/Completed). **Không gửi** (nháp ở lại, composer nói lý do) khi: dừng chưa xác nhận, run lỗi hoặc mất, nháp đã bị sửa sau khi xác nhận, mất kết nối; **chờ** khi đang gõ IME; **huỷ** khi chuyển thread hoặc đã có run mới; câu hỏi tự đóng nếu run hết trước khi bấm. Không hàng đợi, không steer (slice 1, Q1). `t13_enter_while_running_…`, `t13_stop_then_send_…`, `t13_nothing_is_asked_…`, `t13_only_a_safe_end_and_every_refusal_says_why`, `t13_a_question_that_went_moot_…`, `t13_after_confirming_an_edit_…`, `t13_the_dialog_is_a_real_modal`, `t13_the_question_does_not_outlive_the_thread` và, trên mock daemon, `t13_stop_then_send_over_the_daemon_interrupts_first_and_starts_once`; ảnh `snaps/stop-send-*.png` (chụp khi run còn đang chạy) |
| T13 chuẩn hoá NFC khi gửi (A-IME-4) | **XONG, headless** | Chuỗi gửi là NFC (ô nhập giữ nguyên chữ đã gõ tới khi xoá): `t13_the_sent_message_is_nfc` (đầu vào NFD "Tiếng Việt, 日本語"). IME thật vẫn **BLOCKED-USER** |
| T13 S4-4 nửa đầu: chuyển thread rồi quay lại, nháp còn | **PASS, headless** | `t13_the_draft_survives_leaving_the_thread_and_coming_back` |
| T13 S4-4 nửa sau: khởi động lại app, nháp text còn | **CHƯA LÀM** | Nháp không được lưu ra đĩa (`composer.rs` ghi rõ: "draft persistence" là slice sau). Cần quyết định nơi lưu (nội dung người dùng gõ, riêng tư) và migration; không tự làm |
| T13 S4-3: kéo thả 3 file, dán 1 ảnh, chip, giới hạn | **CHƯA LÀM (ngoài slice 1)** | Đính kèm là non-goal (nút 📎 tắt kèm lý do ở T19). `AttachmentChip` có nhưng chưa nối |
| T14 S3-7 phần UI: mất kết nối giữa lúc soạn: banner ngay, nháp không mất, Gửi khoá có lý do, nối lại thì nháp còn và Gửi bật | **PASS, headless** | `t14_s3_7_a_dropped_link_keeps_the_draft_and_locks_send_with_a_reason`. Phần daemon (trạng thái khớp runtime sau reconnect, không trùng text) ở `tests_composer.rs` (mock daemon) và `e2e-slice.sh` |
| T14 S3-8: đóng cửa sổ rồi mở lại khi run đang chạy | **BLOCKED (làn backend, T16c)** | Cần lịch sử/replay từ daemon; UI chưa có gì để kiểm |
| T14 S3-10: thread rỗng, đang loading, 2.000 message | **PASS, headless** | `t14_s3_10_an_empty_thread_…` (mới: composer và không có gì bịa), `s1_1_loading_…`/`s1_6_…` (loading), `s3_10_two_thousand_messages_mount_only_a_window_of_rows` (đã có) |
| T14 S3-11: vùng stream `aria-live`, đọc theo khối | **PASS test hiện có; VoiceOver BLOCKED-USER** | `s3_11_and_s3_12_stream_and_status_have_accessible_text_…` (đã có) |
| T14 S3-2: 5.000 ký tự không giật, ≤ 16 ms/frame | **CHƯA ĐO** | Cần đo native (bản release, GPU, máy chuẩn); headless debug không phản ánh. Test hiện có chỉ in số mẫu |
| T15 mốc "queued" | **CHƯA LÀM** | Hợp đồng chưa có event `queued` (Overview ghi "Unknown" đúng như vậy); thêm event là đổi wire (làn backend) |
| T15 "full output" | **CHƯA LÀM, theo thiết kế** | Inspector giữ 64 KiB và redact (T15-F04, T15-F03); xem toàn bộ cần quyết định riêng về dữ liệu nhạy cảm |
| T15 S6 với VoiceOver | **BLOCKED-USER** | |
| T20-FIX-F01 (luật dock inspector dùng bề rộng rail thật) | **FIXED** | `compute_with` nhận `leading`; `t20_fix_f01_the_dock_rule_uses_the_real_rail_width` |
| T20-FIX-F02 (rail 76 hay 48, header ở drawer), T21-F02 (Ghost disabled nhìn như bật) | **ĐỀ XUẤT, chưa sửa (cần UX)** | Xem `review.md` mục "Làn UI — acceptance T13/T14/T15 và finding T20/T21" |

## Ảnh (offscreen, @2x; 3 snap exit 0, [snap-commands.log](snap-commands.log))
`snaps/stop-send-{dark,light,hc}.png`: hộp thoại "Dừng rồi gửi?" khi run fixture còn đang chạy (hook dev `EMZA_DEV_STOP_SEND`; lần chụp đầu quá muộn, run đã dừng, review độc lập bắt được nên đã chụp lại). **Mọi ảnh là offscreen.**

## Chưa kiểm
IME thật (Telex, VNI, Hiragana) trong ô soạn và khi hộp thoại mở/đóng, VoiceOver đọc hộp thoại, hành vi với daemon thật khi dừng xong (luồng gửi-sau-dừng chạy trên fixture và trên mock daemon, `tests_composer::t13_stop_then_send_over_the_daemon_…`: `run.interrupt` đi trước, `run.start` chỉ sau `run.interrupted`; chưa chạy với daemon thật trong test).
