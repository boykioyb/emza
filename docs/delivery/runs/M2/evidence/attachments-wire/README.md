# Đính kèm thật (hợp đồng chốt 12) và kịch bản mock `demo` (Lô 17.2): evidence

[ADR-0025](../../../../adr/ADR-0025-attachments.md) · Hợp đồng chốt 12 trong [break-task.md](../../break-task.md). Nhánh `m2/attachments-wire` cắt `--no-track` từ `m2/integration` `96b091e`. Chưa push, chưa merge. `apps/desktop`: chỉ test.

## Lệnh và kết quả
Sáu cổng chạy tuần tự trên commit `6016f55` (mã nguồn không đổi từ đó; các commit sau chỉ thêm log, tài liệu). Mỗi log ghi lệnh, commit và exit code.

| Lệnh | Exit | Log | Ghi chú |
|---|---|---|---|
| `scripts/ci-local.sh` | 0 | `ci-local.log` | 923 pass, 0 fail, 4 ignored (3 phép đo chạy tay của hợp đồng 9, 10, 11; 1 có từ trước). Gồm `cargo deny` thật |
| `scripts/dev-desktop.sh --check` | 0 | `dev-desktop-check.log` | UI headless với daemon thật (schema v5) và mock |
| `scripts/e2e-slice.sh --real` | 0 | `e2e-slice.log` | 53 PASS. Mục `[demo]` (bốn lượt, hai điều kiện nội dung) và mục `[attachments]` (sáu dòng: giới hạn, từ chối trước khi gửi byte, hai file tải lên, log daemon không có nội dung file, phiên bỏ dở còn file `.part`, khởi động lại xóa nó, file đã lưu còn và mock đọc lại đúng tên/size/sha, log daemon vẫn không có nội dung file) |
| `cargo xtask check-architecture` | 0 | `check-architecture.log` | 16 crate, 25 cạnh trong, 26 cạnh ngoài (mới: `providers-mock → protocol`; `sha2` ở `storage` và `protocol`; `base64` ở `protocol` và `sdk`; `nix` ở `client`) |
| `cargo deny check` | 0 | `cargo-deny.log` | advisories, bans, licenses, sources ok |
| `cargo check --release --workspace --locked` | 0 | `release-check.log` | |
| `evidence/attachments-wire/mutation.sh`, rồi `project-wire`, `group-feed-wire`, `thread-list-paging` | 0, 0, 0, 0 | `mutation.log` | **65/65** (đính kèm và `demo`), 55/55, 37/37 và 20/20 đều đỏ, chạy ở `6016f55` trong worktree tách rời. Mỗi dòng `KILLED` nêu một test thật sự hỏng; script đếm đột biến không biên dịch là *không bị bắt* và không có dòng nào như thế, cũng không có lần nào hết giờ |
| các test của lô | 0 | `test-attachments.log` | 10 lệnh, từng crate: protocol, sdk, storage, runtime, plugin-host, mock, transport, client, server, tests-harness |
| phép đo | 0 | `measure.log` | ba lần, ghi `uptime` mỗi lần (máy dùng chung, load average 7,8 đến 9,5), bản debug; cuối file có ca buffer mặc định 8 KiB |
| log daemon ở mức debug | 0 | `log-check.log` | hai pha `attachment-check` với `EMZA_LOG_DEBUG=1`, rồi tìm nội dung và tên file trong log: 0 khớp |

## Số đo (`measure.log`)
- File 20 MiB qua socket thật, client poll 60 Hz: **103 đến 111 khung hình** (khoảng 1,8 giây). Trước khi client đặt `SO_SNDBUF` 1 MiB: 1299 khung (21 giây), ghi ở ADR-0025 mục 10, đo từng nửa riêng (chỉ daemon mở rộng: 1299; chỉ client: 103).
- Mười file 3 MiB kéo vào cùng lúc, daemon xử lý chậm từng khúc (6 ms): 375 đến 377 khung hình, **đỉnh 630 036 byte chưa ack** (ngân sách 655 360), link không rớt. Không có ngân sách, cùng test làm link rớt sau 0,3 giây.
- File 20 MiB qua host với nhịp thăm 10 ms của daemon: 0,89 đến 0,92 giây; qua backend của daemon thật và mock: tải lên 0,26 đến 0,29 giây, provider đọc lại 0,92 đến 0,98 giây. Phục vụ mỗi lần thăm một lần đọc sẽ là 6,4 giây (đột biến "host: one read is served per poll" đỏ ở test này).
- Ca xấu nhất với 16 file (tên 255 byte toàn dấu `"`, kiểu 127 byte, tin 48 KiB): ack `run.start` 13 195, trang lịch sử 62 598, dòng khởi động provider 62 233 byte, trên 65 536 (ADR-0025 mục 10a).
- Chỉ macOS, bản debug; Linux chưa đo (kernel cắt buffer theo `wmem_max`). **Hành vi của daemon không đổi** so với trước lô này về buffer: chỉ socket của client xin buffer gửi lớn hơn. Trường hợp kernel cấp ít hơn **đã đo**, không chỉ lập luận: bỏ tạm dòng `SO_SNDBUF` của client (buffer mặc định 8 KiB của macOS), cùng test mười file: 1968 khung hình (33 giây ở 60 Hz), đỉnh 630 036 byte chưa ack, `link_drops == 0`, tất cả `Done` (cuối `measure.log`). Chậm, nhưng link không rớt: đúng việc của ngân sách chung.

## Mỗi yêu cầu của lô nằm ở test nào
| Yêu cầu | Test (crate) |
|---|---|
| 17.2: `demo` nhiều lượt, Markdown, công cụ; sáu kịch bản cũ không đổi | `demo::tests::*` (5) và `demo_plays_three_different_turns_then_starts_over`, `the_other_scenarios_play_the_same_script_every_time`, `demo_is_like_usage_for_capabilities_and_interrupts`, `binary_demo_streams_over_stdio_and_the_name_is_listed` (mock); e2e `[demo]` |
| Wire: năm lệnh, `attachment_ids`, echo, lịch sử, năng lực, mười ba câu lỗi, khung | `attachments_wire::*` (12 test) và `attachment::tests::*` (protocol); `a_backend_that_does_not_serve_attachments…`, `an_upload_goes_from_begin…`, `every_way_an_upload_can_be_wrong…`, `an_attachment_command_with_a_bad_body…`, `the_transport_alone_keeps_empty_and_oversized_chunks_from_the_backend` (transport, socket thật) |
| Trần 16 file vì khung | `the_worst_case_frames_with_the_most_files_a_daemon_may_take_all_fit` (protocol), `a_page_with_the_biggest_possible_message_is_served_with_that_message_alone` (transport), `the_start_line_with_the_biggest_message_and_the_most_files_still_fits_a_line` (plugin-host), `the_environment_sets_the_limits…` (server) |
| Client: `AttachmentUpload` (cửa sổ 8, hash dần, link rớt, daemon nói dối, hủy), `start_run_with` và echo, daemon cũ → `unsupported` | `crates/client/tests/attachments.rs` (18 test) |
| Ngân sách gửi chung, link không rớt khi nhiều upload | `uploads_share_one_budget…`, `the_budget_is_given_back…` (client); `ten_files_dragged_in_at_once…` (harness, daemon chậm, socket thật) |
| Thông lượng: 20 MiB lên, qua host, qua daemon | `a_file_of_the_largest_size_goes_up…` (harness), `the_largest_file_is_read_without_waiting_a_poll_for_every_chunk` (plugin-host), `the_largest_file_goes_through_the_daemon_and_is_read_by_the_provider_in_seconds` (server) |
| Schema v5, bảng `attachment`, `CHECK`, lùi v5 → v4 | `schema_v5_adds_the_attachment_table…`, `an_attachment_row_is_checked_by_the_database_itself` (storage `attachments.rs`) |
| Gắn cùng giao dịch với run, thứ tự, tuổi, hết hạn, nội dung dùng chung | `a_run_takes_its_attachments_in_order…`, `a_run_that_cannot_take_all_its_attachments_is_not_made_at_all`, `an_attachment_older_than_the_age_limit…`, `only_old_unattached_attachments_expire…` (storage) |
| Kho file: offset, kích thước, hash, rename, quyền, dedupe, dọn, đọc theo khúc, tên không là đường dẫn | `crates/storage/tests/blobs.rs` (10 test) |
| Runtime: gắn, từ chối khi provider nói không, nguồn byte | `crates/runtime/src/service/tests.rs` (5 test mới) |
| Host chỉ phục vụ file của tin, đọc có trần, provider nói không bị từ chối | `attachments::*` (plugin-host, 9 test, gồm 5 test với provider shell) |
| Mock đọc và báo đúng tên, size, sha; báo lệch và không đọc được | `a_run_with_files_reads_them_in_chunks…`, `a_file_that_is_not_what_the_message_said…`, `binary_reads_the_files_of_a_message_over_stdio` (mock) |
| Daemon: giới hạn, tên sạch, kiểu, giới hạn từ env, khởi động lại, hết hạn, thư mục riêng cho mỗi DB, lịch sử | `wiring::attachments::tests::*` (6) và `wiring::tests::attachments::*` (10) (server); `an_attachment_limit_that_is_not_a_number_in_range…` (binary thật, thoát 78) |
| Không log nội dung file | e2e `[attachments]` hai dòng "the daemon log holds no file content and no file name": log daemon có 1 và 2 dòng (mức info, debug tắt), nên riêng nó chỉ chứng minh mức info không mang chữ hay tên file. Đã chạy thêm một lần hai pha với `EMZA_LOG_DEBUG=1` (`log-check.log`): 32 dòng, mỗi lệnh chỉ có `kind` và `request_id`, và 0 khớp cho một dòng của file văn bản, ba tên file và chữ ký PNG. Không phải bằng chứng rằng **không** đường log nào trong mã có thể mang chúng; là bằng chứng cho hai mức log đã chạy |
| Thật, qua UDS, có khởi động lại | `scripts/e2e-slice.sh --real` mục `[attachments]` (`e2e_client attachment-check`, hai pha) |

## Việc đã chạm ngoài phạm vi chính
- `apps/desktop` (chỉ test): hai `match` đầy đủ trên `ThreadCommand` ở `chat/tests_composer.rs` và `chat/tests_t16c.rs` thêm năm biến thể `Attachment*`; `tests_t16c.rs::summary` thêm `attachments: Vec::new()` vào literal `RunSummary`. Làn UI sẽ gộp `m2/integration` khi bắt đầu Lô 18.
- `apps/server/src/wiring/tests/projects.rs`: test của hợp đồng 11 `groups_are_per_project_and_a_projects_activity_follows_its_threads` hỏng 2 trong 6 lần chạy vì hai group tạo cùng một mili giây (thứ tự rồi theo id ngẫu nhiên): thêm một lần ngủ 3 ms giữa hai lần tạo; 8/8 xanh sau đó.
- `scripts/dev-desktop.sh`: không `--check` dùng mock `demo`; `scripts/e2e-slice.sh`: hai mục mới (`[demo]`, `[attachments]`).
- `Cargo.lock` +56 dòng (sha2 và các crate kéo theo, đã duyệt); allowlist `dependency-graph.md` thêm `base64: protocol sdk`, `sha2: protocol storage`, `nix: … client` và cạnh `providers-mock → protocol`.
- `docs/architecture/domain.md` (dòng Attachment), README của sdk, mock, storage, plugin-host, server.

## Chưa kiểm hoặc chưa làm
- UI (nút Đính kèm, kéo thả, dán ảnh, chip, "Gửi" chờ tải xong) chưa dùng các API này; không có ảnh chụp. Làn UI làm ở Lô 18 sau khi gộp.
- Số đo: một máy, macOS, bản debug, máy dùng chung với session khác. Linux chưa đo (buffer socket); đường dẫn đọc của daemon chưa đo qua socket cùng lúc với tải nặng khác.
- Không có hạn mức tổng cho file chưa gắn (mỗi file ≤ 20 MiB, tối đa 16 phiên mở, hết hạn 24 giờ): một client cùng người dùng có thể chốt nhiều file trong 24 giờ. Rủi ro đã biết (ADR-0025).
- **DB v5 một chiều với binary cũ.** Chạy daemon này trên `~/.emza/emza.sqlite` thật nâng DB lên v5. Build từ `7bdcda2` gặp DB mới hơn in một câu rõ và thoát 78; build cũ hơn chỉ in `internal error` và thoát 70 (ADR-0024 mục 12). Chủ máy chép `emza.sqlite` cùng `emza.sqlite.attachments/` (nếu có) trước lần chạy đầu. `scripts/dev-desktop.sh` và `scripts/e2e-slice.sh` dùng thư mục tạm.
- `SDK_PROTOCOL_VERSION` vẫn 1: provider cũ bỏ qua `attachments` ở `Start` (đúng nghĩa "chưa rõ") và không bao giờ gửi `read_attachment`.
- "Đọc là hoạt động của run" (host không coi provider đang đọc là im lặng) chưa có test riêng.
- R2-11/HLT-11 (`schema_newer_exits_78`) vẫn NOT RUN: lô này không đổi phần đó.
