# Phân trang `thread.list`: evidence

Hợp đồng chốt 9 trong [break-task.md](../../break-task.md) (mẫu: hợp đồng chốt 7, `thread.history`). Nhánh `claude/exciting-kowalevski-5531f9`, cắt từ `m2/integration` `fd06738`. Chưa push, chưa merge. `apps/desktop`: 0 file đổi.

## Lệnh và kết quả
Năm cổng chạy tuần tự trên commit `4139580`. Đột biến, phép đo và `test-paging.log` chạy ở `0521d1c`: giữa hai commit đó chỉ đổi tài liệu (và một dòng `crates/client/README.md`), không có mã nguồn nào đổi. Các commit sau `4139580` chỉ thêm log và tài liệu. Mỗi log ghi lệnh, commit và exit code.

| Lệnh | Exit | Log | Ghi chú |
|---|---|---|---|
| `scripts/ci-local.sh` | 0 | `ci-local.log` | 565 pass, 0 fail, 2 ignored (trước đó 528 pass, 1 ignored: +37 test của làn này; ignored thứ hai là `measure_one_page_over_many_threads`, phép đo, chạy tay). Các dòng `ERROR` trong log là fixture âm của `arch-selftest`/`graph-selftest` (kỳ vọng exit 1) |
| `scripts/dev-desktop.sh --check` | 0 | `dev-desktop-check.log` | UI headless với daemon thật + mock, 3 kịch bản |
| `scripts/e2e-slice.sh --real` | 0 | `e2e-slice.log` | thêm mục `[paging]`: 300 thread ra 2 trang (limit mặc định), 3 trang (limit 100), 43 trang (theo group, limit 7); cùng thứ tự, không lặp |
| `cargo xtask check-architecture` | 0 | `check-architecture.log` | 16 crate, 24 cạnh trong, 19 cạnh ngoài; không thêm cạnh nào |
| `cargo deny check` | 0 | `cargo-deny.log` | advisories, bans, licenses, sources ok (cảnh báo `duplicate` có từ trước) |
| `docs/delivery/runs/M2/evidence/thread-list-paging/mutation.sh` | 0 | `mutation.log` | 20 đột biến (19 sửa một chỗ, 1 sửa hai chỗ: gỡ cả hai chốt ngân sách khung, vì gỡ riêng một chốt thì chốt kia vẫn cắt, đột biến tương đương), đều đỏ (killed=20 survived=0). Lần chạy đầu treo vì trang lặp mãi: đã thêm chặn số trang vào các vòng lặp trong test và giới hạn thời gian cho mỗi đột biến |
| `cargo test … thread_page --release -- --ignored --nocapture` | 0 | `measure.log` | 20 000 thread: 79 trang, ~1,2 ms một trang (release); kế hoạch `SCAN thread` + `USE TEMP B-TREE FOR ORDER BY`, có hay không lọc group. Không thêm index (xem hợp đồng 9, mục 10) |
| các test của hợp đồng | 0 | `test-paging.log` | 5 lệnh, từng crate |

## Mỗi yêu cầu "xong là khi" nằm ở test nào
| Yêu cầu | Test (crate) |
|---|---|
| Phân trang, bỏ trần 256 | `pages_concatenate_to_the_whole_order_for_every_limit` (storage); `more_than_256_threads_page_instead_of_failing` (emza-server, SQLite thật, 300 thread); `[paging]` trong `e2e-slice.sh --real` |
| Khung ≤ 64 KiB, tiêu đề dài | `server::thread_list::tests::*` (4 test, transport); `list_pages_follow_the_frame_budget_and_cover_every_thread_once` (transport, socket thật, 100 thread tiêu đề 512 ký tự điều khiển); `list_limit_defaults_to_the_old_ceiling_and_is_capped` |
| Thứ tự cha–con, hòa nhau | `ties_are_ordered_activity_then_root_before_child_then_id`, `a_parent_is_never_after_its_child_in_the_order_or_on_a_later_page` (storage); `pages_of_any_size_concatenate_to_the_same_order_with_parents_first` (emza-server) |
| Cursor ổn định | `a_new_thread_does_not_shift_the_pages_that_follow`, `a_thread_that_moves_while_paging_is_missed_at_worst_never_listed_twice`, `more_is_exact_at_the_page_boundary` (storage) |
| Tương thích hai chiều | `paged_thread_list::*` (7 test, protocol, fixture); `a_list_page_is_sent_with_before_and_limit_and_the_first_page_is_the_old_frame` (client); `a_list_without_a_cursor_is_one_page_as_an_old_daemon_answers`, `an_old_daemons_refusal_is_an_error_reply_and_nothing_is_retried` (client) |
| Lỗi cursor, một câu | `every_bad_cursor_is_byte_identical` (emza-server); `wiring::thread_cursor::tests::*` (3); `every_bad_cursor_is_the_same_error_with_the_same_message` (storage); `a_bad_cursor_is_an_invalid_request_and_the_connection_stays_up` (transport) |
| Client không lặp vô hạn | `crates/client/tests/thread_pager.rs` (7 test) |

## Chưa kiểm hoặc chưa làm
- Desktop chưa nạp nhiều trang (làm sau khi gộp `m2/threads`): sidebar live hiện chỉ thấy trang đầu của `list_threads`. Ghi chú bàn giao ở thư mục ghi chú chung của nhóm session.
- Không đo trên đĩa chậm hay nhiều kết nối đồng thời; số đo ở trên là một máy, release, 20 000 thread, một luồng.
- Mỗi lát được kiểm bằng `fmt`, `check`, test theo crate và clippy theo crate; clippy cả workspace và test cả workspace chạy ở giữa chừng và ở cuối. `ci-local` chạy trọn vẹn một lần, ở commit `4139580`. Lát 1 (protocol) được sửa lại ở nhánh cục bộ sau khi lát 2 đã có và trước lát 3, để gộp một sửa lỗi clippy trong test; hai commit đó đổi hash (`7fe4b36` thành `6b8b888`, `d800114` thành `53e82d1`). Chưa có gì được push.

Ghi chú (hợp đồng 10): script `mutation.sh` ở đây được chỉnh theo mã đã chuyển (`server/thread_list.rs` thành `server/paging.rs`, các dòng kề mẫu) ở `770db23`; chạy lại vẫn 20/20, log ở `../group-feed-wire/mutation.log`.
