# Evidence M2-T13 · Composer S4

TL, 2026-12-01 (làm thay Dev-7 theo brief PO). **Trạng thái: SUBMITTED (chờ A-IME).** Chưa DONE, chưa phát hành tới khi A-IME-1…4 PASS trên máy thật (luật PO, ADR-0001).

Composer là ô nhập Rune native (`rune::TextEdit` + `auto_grow`), không web view. Code ở `apps/desktop/src/chat/composer.rs` (view + hành động) và `apps/desktop/src/chat/state.rs` (`can_send`, `submit`, `stop`, `fail`). Break-task ghi `apps/desktop/src/composer/`; đặt trong `chat/` vì composer dùng chung `Chat` state với S3 (brief PO cũng chỉ `apps/desktop/src/chat/`).

## Kết quả

| Ca | Headless | Test (`apps/desktop/src/chat/tests_composer.rs`) |
|---|---|---|
| S4-1 Enter gửi, Shift+Enter xuống dòng, rỗng không gửi | PASS | `s4_1_enter_sends_shift_enter_adds_a_line_and_blank_never_sends` |
| S4-2 Cao 1–8 dòng rồi cuộn trong ô, không đẩy message list | PASS | `s4_2_composer_grows_to_eight_lines_then_scrolls_inside` |
| S4-3 Đính kèm / dán ảnh | NOT BUILT (non-goal M2-T13) | |
| S4-4 Draft theo thread, qua khởi động lại | NOT BUILT. Chỉ có một thread live; draft giữ qua mất kết nối và resize | |
| S4-5 Mất kết nối: gõ được, Gửi khóa, nối lại không tự gửi | PASS | `s6_disconnected_keeps_typing_and_locks_send` |
| S4-6 Context hiện `Unknown` khi provider không trả số | PASS (fake + daemon thật `no_usage`) | `t16c_bootstrap_lists_then_creates_a_thread_and_shows_unknown_context`, `tests_live_daemon` |
| S4-7 Nhãn a11y, Tab tới Gửi, vùng chạm | PASS một phần: ô nhập → Gửi (chưa có 📎 và @); Gửi 44,9×32, Dừng ≥ 28×28 | `s4_7_controls_are_labelled_tab_reaches_send_and_targets_are_large_enough` |
| S4-8 Resize giữ draft + preedit, không gửi | PASS | `s4_8_resize_keeps_draft_and_preedit_and_sends_nothing` |
| Khóa gửi khi run đang chạy, gõ vẫn được | PASS | `s4_send_is_locked_while_a_run_is_busy_and_typing_is_kept` |
| Dừng → `run.interrupt`, chỉ `run.interrupted` mở khóa | PASS | `s4_stop_sends_interrupt_and_only_the_interrupted_event_unlocks` |
| Dừng chưa xác nhận: có Thử dừng lại, không khóa Gửi mãi | PASS | `s4_unconfirmed_stop_offers_retry_and_does_not_lock_send_forever` |
| `run.failed` hiện lỗi, mở khóa composer | PASS | `s3_run_failed_is_shown_and_unlocks_the_composer` |
| Runtime từ chối start: trả lại draft | PASS | `s4_refused_start_restores_the_draft` |
| Tin quá 64 KiB: báo lỗi, không cắt | PASS | `s4_oversized_message_warns_and_is_never_cut` |
| Focus giữ ở ô nhập sau Enter và sau start bị từ chối | PASS | `s4_focus_stays_in_the_composer_after_send_and_after_a_refused_start` |
| IME: Enter/Gửi khi đang preedit (Nhật, Telex) không gửi | PASS (mô phỏng `Ime::Preedit/Commit`) | `a_ime_enter_during_composition_never_sends` |
| A-IME-5 Preedit + focus giữ khi bot stream và khi run kết thúc | PASS (mô phỏng) | `a_ime_5_preedit_and_focus_survive_streaming_and_the_run_ending` |
| A-IME-1…4 trên bộ gõ thật | **BLOCKED-USER**: cần người gõ trên máy thật | |
| T14-F01: message và mã lạ từ wire không lên màn hình hay nhãn a11y | PASS | `t14_f01_error_text_from_the_wire_is_never_shown` |
| T16c-F01: chuỗi dài không có chỗ ngắt xuống dòng trong transcript | PASS | `t16c_long_unbroken_token_wraps_inside_the_transcript` |
| Ô nhập có focus ngay khi nối daemon xong: gõ không cần click (T16c rework) | PASS headless + ảnh native | `t16c_composer_has_focus_after_bootstrap_without_a_click` |

Cùng luồng gửi, khóa khi bận và Dừng cũng chạy với daemon thật + mock provider qua UDS thật: xem [T16c](../T16c/README.md).

## Mutation check

Chạy trong bản sao tạm của repo (không đụng cây làm việc), mỗi lần sửa một chỗ trong `chat/state.rs` rồi chạy `cargo test --offline --locked -p emza-desktop chat::`. Baseline 23 pass.

| Mutation | Exit | Test bắt được |
|---|---|---|
| Bỏ `!self.busy()` trong `can_send` | 101 | `s4_send_is_locked_while_a_run_is_busy_and_typing_is_kept` |
| Bỏ `!self.draft.is_composing()` trong `can_send` | 101 | `a_ime_enter_during_composition_never_sends` (nhánh gọi `submit` trực tiếp) |
| `draft.clear()` → `TextEdit::new("")` khi gửi | 101 | `s4_focus_stays_in_the_composer_after_send_and_after_a_refused_start` |
| `draft.replace_text(prompt)` → `TextEdit::new(prompt)` khi start bị từ chối | 101 | `s4_focus_stays_in_the_composer_after_send_and_after_a_refused_start` |

## Lỗi tìm thấy và đã sửa

Test với daemon thật cho thấy sau Enter ô nhập mất focus, người dùng phải bấm lại mới gõ tiếp. Nguyên nhân: code thay draft bằng `TextEdit::new("")`, làm mất cờ `focused` mà focus sync của Rune dựa vào. Sửa bằng `TextEdit::clear()` và `replace_text()`; Rune ghi rõ hai hàm này giữ focus. Bọc composer trong phần tử có key `composer` để đường dẫn ô nhập không đổi khi hàng phía trên (nút về cuối, cảnh báo) xuất hiện hay biến mất.

## T14-F01

Finding Major của Dev-5 (`review.md`): view chat in nguyên `error.code` và `error.message` từ wire lên màn hình và nhãn accessibility. Message là chữ tự do của runtime hoặc provider, không có ranh giới credential.

- **Sửa** (`apps/desktop/src/chat/view.rs`, `safe_error`): mã đã biết trong `emza_protocol::error_code` và 2 mã do desktop tự tạo (`disconnected`, `protocol`) được hiện kèm thông điệp cố định. Mã lạ thành `unknown_error · Run gặp lỗi.`. `error.message` chỉ nằm trong state. Hàm trả `&'static str`, nên muốn đưa chuỗi từ wire ra thì phải đổi chữ ký hàm.
- **Test** `t14_f01_error_text_from_the_wire_is_never_shown` có 3 ca: `run.failed` với message chứa `Bearer FAKE_tok_123` và đường dẫn `.ssh`; mã lạ `sk-FAKE-in-code`; start bị từ chối (`Reply::Error`) với message bí mật. Test duyệt mọi text và nhãn đang hiện, không được chứa `Bearer`, `FAKE_tok_123`, `.ssh`, `/Users/`, `sk-FAKE`.
- **Mutation** (sửa dòng `safe_error(&error.code)` trong `view.rs`, chạy `cargo test -p emza-desktop chat::`, rồi khôi phục): (1) hiện `error.code` và `error.message` nguyên bản → exit 101; (2) giữ thông điệp cố định nhưng hiện nguyên mã lạ → exit 101. Cả hai lần đều do test này bắt (25 pass, 1 fail).
- Ảnh native với daemon thật, kịch bản `error`: [native-error-masked.png](../T16c/native-error-masked.png).

## T16c-F01 (tìm thấy trên ảnh native)

Ảnh stream đầu tiên ([trước khi sửa](../T16c/native-streaming-overflow-before-fix.png)) cho thấy chuỗi không có chỗ ngắt (mock gửi `x` liên tục; ngoài đời là hash, URL, base64) chạy ra ngoài cửa sổ. Lý do là `.wrap()` chỉ ngắt ở khoảng trắng.

- **Sửa**: thêm `.wrap_anywhere()` (Rune rev `71add23e`, `overflow-wrap: anywhere`). Có 2 chỗ: thân run trong `chat/view.rs`, và đoạn văn của rich view trong `chat/format.rs`. Không sửa `crates/design-system` (vùng của Dev-8).
- **Test** `t16c_long_unbroken_token_wraps_inside_the_transcript`: 600 glyph, kiểm 3 pha (đang stream, đã xong, rich view có code block). Mỗi pha phải nằm trong transcript và cao hơn 150 px.
- **Mutation**: bỏ fix ở `view.rs` → pha stream chỉ cao 22 px, test fail. Bỏ fix ở `format.rs` → pha rich 91 px, test fail. Có fix thì 176 px và 188 px.
- Ảnh sau khi sửa: [native-streaming.png](../T16c/native-streaming.png).

## Lệnh

```sh
cargo test --offline --locked -p emza-desktop chat::tests_composer   # 19 pass
cargo test --offline --locked -p emza-desktop                        # 85 pass, 1 ignored (test daemon thật)
scripts/dev-desktop.sh --check                                       # exit 0, daemon thật: usage, no_usage, slow
scripts/ci-local.sh                                                  # exit 0, 257 pass: ../T16c/ci-local-20261201-rework.txt
```

## Chưa làm (non-goals của lượt này)

- S4-3 đính kèm và @mention; S4-4 draft theo thread và qua khởi động lại.
- Chuẩn hóa NFC khi gửi (nằm trong A-IME-4): chưa làm, gửi nguyên văn bản người dùng gõ.
- Hộp thoại "Dừng rồi gửi / Xếp hàng / Huỷ" khi Enter lúc đang chạy: hiện chỉ khóa gửi và giữ draft.
- Giới hạn tin 64 KiB JSON theo frame UDS, thấp hơn mức 100k ký tự trong spec.

## Cho người kiểm tay (A-IME, Dev-6/QA-1)

Mở app bằng `scripts/dev-desktop.sh`, rồi gõ theo [slice-1-screens.md §5](../../../../../ui/slice-1-screens.md): A-IME-1 Telex `Tieesng Vieetj`, A-IME-2 VNI `Tie6ng Vie6t5`, A-IME-3 Nhật (Enter xác nhận không gửi, ô ứng viên bám con trỏ), A-IME-4 Backspace/undo/dán. Ghi kết quả vào bảng A-IME trong `test-checklist.md`. Fail thì ghi ADR theo ADR-0001, không đổi stack.
