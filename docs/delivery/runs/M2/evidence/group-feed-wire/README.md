# Group feed (hợp đồng chốt 10): evidence

[ADR-0023](../../../../adr/ADR-0023-group-feed-layout-and-wire.md) · Hợp đồng chốt 10 trong [break-task.md](../../break-task.md) (nối tiếp hợp đồng 9, [thread-list-paging](../thread-list-paging/README.md)). Nhánh `claude/exciting-kowalevski-5531f9`, trên `6ccbfe9`. Chưa push, chưa merge. `apps/desktop`: chỉ test (xem dưới).

## Lệnh và kết quả
Năm cổng chạy tuần tự trên commit `d0a9b85`. Mã nguồn chỉ đổi một lần sau `855e627`: `d0a9b85` (tiêu đề thread cũng NFC ở daemon, đề nghị của session cha sau khi lô đã báo xong); các commit còn lại chỉ thêm tài liệu, log và script. Lần chạy trước trên `bf7b584` (621 pass) đã bị thay bằng lần này. Mỗi log ghi lệnh, commit và exit code.

| Lệnh | Exit | Log | Ghi chú |
|---|---|---|---|
| `scripts/ci-local.sh` | 0 | `ci-local.log` | 622 pass, 0 fail, 3 ignored (528 pass, 1 ignored ở `m2/integration`, 565 pass, 2 ignored sau hợp đồng 9; ignored mới là `measure_the_pages_over_20000_threads`, phép đo chạy tay). Các dòng `ERROR` là fixture âm của `arch-selftest`/`graph-selftest` |
| `scripts/dev-desktop.sh --check` | 0 | `dev-desktop-check.log` | UI headless với daemon thật + mock |
| `scripts/e2e-slice.sh --real` | 0 | `e2e-slice.log` | thêm mục `[feed]`: group.create (tiêu đề NFD về NFC), group.list từng trang (group mới hoạt động nhất trước, đếm gốc, tiêu đề xem trước), roots hai trang mới tạo trước, children; mục `[paging]` của hợp đồng 9 vẫn PASS |
| `cargo xtask check-architecture` | 0 | `check-architecture.log` | 16 crate, 24 cạnh trong, 20 cạnh ngoài (+1: `emza-server → unicode-normalization`) |
| `cargo deny check` | 0 | `cargo-deny.log` | advisories, bans, licenses, sources ok |
| `evidence/group-feed-wire/mutation.sh` và `evidence/thread-list-paging/mutation.sh` | 0 và 0 | `mutation.log` | hợp đồng 10: 38/38 đỏ ở `d0a9b85` (37/37 ở `770db23` trước khi thêm đột biến NFC thread); hợp đồng 9: 20/20 ở `770db23` (mã của nó không đổi sau đó). Chạy trong worktree tách rời, cây chính để trống |
| `cargo test -p emza-storage --test feed --release -- --ignored --nocapture` | 0 | `measure.log`, `measure-repeat.log` | ngưỡng 10 ms đặt trước khi đo: `group.list` 2,2 ms/trang (chậm nhất 4,3 đến 4,6), roots của một group 20 000 gốc 2,5 ms (chậm nhất 2,8 đến 2,9 ở bốn lần, **8,9 ở một lần**: một trang lạc trong 401, còn dưới ngưỡng nhưng biên mỏng hơn mức trung bình gợi ý), children của một cha 5 000 con 0,57 ms (0,60 đến 0,65). Không index, không migration |
| các test của hợp đồng | 0 | `test-feed.log` | 5 lệnh, từng crate |

## Mỗi yêu cầu của lô nằm ở test nào
| Yêu cầu | Test (crate) |
|---|---|
| `group.list`: thứ tự theo hoạt động rồi id, đếm thread gốc, tiêu đề xem trước, vừa khung | `groups_are_listed_by_activity_then_id_with_counts_and_the_preview_title`, `a_childs_activity_lifts_its_parents_title_into_the_preview`, `group_pages_concatenate_to_the_whole_order_for_every_limit` (storage); `groups_are_listed_by_activity_with_root_counts_and_pages_cover_each_once` (emza-server); `group_list_pages_follow_the_frame_budget_and_cover_every_group_once`, `group_list_limit_defaults_to_100_and_is_capped_at_256` (transport, socket thật) |
| Cursor theo vị trí | `a_group_that_moves_while_paging_is_missed_at_worst_never_listed_twice`, `group_more_is_exact_and_a_new_group_does_not_shift_later_pages`, `a_new_thread_does_not_shift_the_pages_that_follow_and_activity_does_not_reorder` (storage) |
| `group.create`: id hợp lệ, NFC, một câu lỗi | `a_group_is_made_with_a_valid_id_and_its_title_in_nfc`, `every_refused_title_is_one_sentence_and_the_limit_is_measured_after_nfc` (emza-server); `group_create_returns_the_group_and_every_refusal_is_one_sentence` (transport) |
| `thread.list` theo `kind`: gốc của group, con của cha, mới tạo trước, trường thẻ | `roots_are_newest_created_first_with_id_descending_on_a_tie`, `children_are_of_their_parent_only_newest_created_first`, `cards_carry_run_count_child_count_and_the_state_of_the_newest_run`, `feed_pages_concatenate_to_the_whole_order_for_every_limit` (storage); `feeds_list_roots_and_children_newest_first_with_the_card_fields` (emza-server); `feeds_list_roots_and_children_newest_first_and_echo_their_kind`, `feed_pages_follow_the_frame_budget_and_the_limit_rules` (transport) |
| Tổ hợp sai là một câu; cursor sai là một câu | `every_wrong_scope_is_the_same_error_with_the_same_message`, `every_bad_feed_cursor_is_the_same_error_with_the_same_message`, `a_bad_group_cursor_is_one_error` (storage); `every_wrong_scope_is_the_same_sentence_and_every_bad_feed_cursor_another`, `every_bad_group_cursor_is_the_same_sentence` (emza-server); `every_wrong_thread_list_combination_is_the_same_error_with_the_same_bytes` (transport) |
| `ThreadSummary` trường thẻ, fixture cũ không sửa | `group_feed::*` (10 test, protocol, fixture mới); fixture của hợp đồng 8 và 9 vẫn chạy nguyên |
| Daemon cũ: client báo rõ, không bịa | `crates/client/tests/groups.rs` (12 test); `a_backend_that_does_not_serve_groups_answers_as_a_daemon_that_predates_them` (transport); fixture `group-old-daemon-unknown-type.json`, `thread-list-roots-old-daemon-ack.json` |
| Hiệu năng 20 000 thread | `measure_the_pages_over_20000_threads` (storage, `--ignored`): `measure.log`; quy tắc ngưỡng 10 ms đặt trước khi đo |
| Thật, qua UDS | `scripts/e2e-slice.sh --real` mục `[feed]` (`e2e_client feed-check`) |

## Việc đã chạm ngoài phạm vi chính (tối thiểu để biên dịch hoặc theo đúng hợp đồng)
- `apps/desktop` (chỉ test): `chat/tests_composer.rs` thêm một nhánh `Some(other) => panic!` vào `match` đang đầy đủ trên `ThreadCommand` (thêm hai biến thể), và literal `ThreadSummary` dùng `..ThreadSummary::default()` ở `tests_composer.rs`, `tests_t16c.rs`, `tests_t25_requests.rs`.
- `Cargo.toml` không đổi; `Cargo.lock` thêm đúng một dòng (`unicode-normalization` vào `emza-server`); `apps/server/Cargo.toml` thêm dependency; `docs/architecture/dependency-graph.md` thêm cạnh `emza-server → unicode-normalization` (`check-architecture` exit 0, 20 cạnh ngoài, trước đó 19).
- `thread.create` chuẩn hóa NFC tiêu đề thread ở daemon (đề nghị của session cha, `d0a9b85`): đo giới hạn 512 byte sau NFC, vẫn một câu "invalid thread title".
- Test `worker_drives_runs_without_a_subscriber…` của hợp đồng trước: ack `thread.create` giờ là thẻ (có `created_at`, `run_count`…), danh sách phẳng thì không; test so sánh danh sách phẳng với ack đã bỏ các trường thẻ.
- Script đột biến của hợp đồng 9 chỉnh theo mã đã chuyển (`server/paging.rs`, các dòng kề mẫu); vẫn 20/20.

## Chưa kiểm hoặc chưa làm
- UI (làn m2-impl, `m2/feed`) chưa dùng các lệnh này; không có ảnh chụp.
- Không đo trên đĩa chậm hay nhiều kết nối; số đo là một máy, release, một luồng.
- Mỗi lát được kiểm bằng `fmt`, `check`, test theo crate và clippy (cả workspace ở các lát cuối). `ci-local` chạy trọn một lần ở `d0a9b85`.
