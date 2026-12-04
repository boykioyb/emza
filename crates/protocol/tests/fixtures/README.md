# Fixtures `emza.v1` (M2-T02)

Mỗi file là một JSON array các event (đúng thứ tự gửi), mỗi phần tử là một frame trên wire.
Dùng cho T04 (mock provider), T10a (nguồn event giả của desktop), T03/T09 (storage/client).
Fixture **ổn định**: chỉ thêm file mới, không sửa file cũ (đổi = đổi hợp đồng, báo owner T02).

| File | Ca | Điểm cần kiểm |
|---|---|---|
| `normal-run.json` | Chạy thường, có tool + usage từ provider | Chuỗi đầy đủ, `duration_ms` có |
| `missing-usage.json` | Usage không có số | `input`/`output` = `None`, hiển thị Unknown, không phải 0 |
| `failed-run.json` | Tool lỗi rồi `run.failed` | `ErrorBody{code,message,retryable}`; `tool.finished` thiếu `duration_ms` = `None` |
| `interrupted-run.json` | Dừng giữa stream | `run.interrupted` là terminal |
| `no-interrupt-support.json` | `interrupt:false` | UI ẩn Stop |
| `duplicate-events.json` | Trùng `(run_id, seq)` (at-least-once) | Consumer bỏ bản trùng; kết quả = seq 1..5 |
| `unknown-event.json` | Event lạ + field thừa | `Event::Unknown`, vẫn giữ `seq`, không crash |

Event chạy chậm = cùng chuỗi, chỉ khác `occurred_at`/timer phát lại (việc của mock, không cần file riêng).

## Hợp đồng 7: `thread.history` (T16c)
Các file dưới đây **không** là array event: mỗi file là một frame (hoặc array frame) của request/reply. Test: `crates/protocol/tests/fixtures.rs` (`thread_history_*`).

| File | Ca |
|---|---|
| `thread-history-request.json` | Trang đầu (không `before`/`limit`) và trang sau (`before`, `limit`) |
| `thread-history-ack.json` | Ba run mới nhất trước: có `duration_ms`; `lost` không `duration_ms`; run trước migration v2 không `user_text`; `next_before` |
| `thread-history-last-page.json` | Hết run: `runs` rỗng, không `next_before` |
| `thread-history-unknown-state.json` | `state` lạ → `RunStatus::Unknown`; trường thừa bị bỏ qua (client cũ gặp server mới) |
| `thread-history-old-server-error.json` | Client mới gặp server cũ: `error` `invalid_request`, không phải ack |

## Hợp đồng 8: thread 2 cấp (ADR-0022)
Cộng thêm, không đổi frame cũ: `parent_id` tùy chọn, vắng thì không được serialize (`skip_serializing_if`), nên mọi fixture và frame trước đó vẫn decode và re-encode y nguyên. Test: `fixtures.rs` (`two_level_threads::*`).

| File | Ca |
|---|---|
| `thread-create-child.json` | `thread.create` không `parent_id` (thread gốc) và có `parent_id` (thread con) |
| `thread-list-with-parent.json` | `thread.list` phẳng: thread gốc không `parent_id`, thread con có `parent_id` |
| `thread-create-ack-old-daemon.json` | Ack của daemon cũ cho `thread.create` có `parent_id`: **không** có `parent_id` trong thread trả về. Client phải coi là daemon chưa hỗ trợ |

## Hợp đồng 9: phân trang `thread.list`
Cộng thêm: `before?`/`limit?` ở request và `next_before?` ở `result` đều `skip_serializing_if = none`, nên frame và fixture trước đó vẫn decode và re-encode y nguyên. Test: `fixtures.rs` (`paged_thread_list::*`). Fixture cũ `thread-list-with-parent.json` là "daemon cũ trả cả danh sách, không `next_before`".

| File | Ca |
|---|---|
| `thread-list-request.json` | Trang đầu (không `before`/`limit`, đúng frame client cũ gửi) và trang sau (`group_id`, `before`, `limit`) |
| `thread-list-page-ack.json` | Một trang còn tiếp: `threads` phẳng (cha trước con) + `result.next_before` |
| `thread-list-last-page-ack.json` | Trang cuối: không `next_before` |
| `thread-list-old-daemon-too-many.json` | Daemon cũ khi quá 256 thread: `invalid_request` "select a group with fewer threads" (client mới không được lặp lại) |
| `thread-list-invalid-cursor.json` | Daemon mới khi `before` lạ hoặc sai định dạng: `invalid_request` "invalid cursor", cùng một câu cho mọi trường hợp |

## Hợp đồng 10: group feed (`group.list`, `group.create`, `thread.list` theo `kind`)
Cộng thêm: `kind?`/`parent_id?` ở `thread.list`, các trường thẻ tùy chọn ở `ThreadSummary`, `groups`/`group`/`list_kind` ở `result` đều `skip_serializing_if = none`; frame và fixture trước đó vẫn decode và re-encode y nguyên. Test: `fixtures.rs` (`group_feed::*`).

| File | Ca |
|---|---|
| `group-list-request.json` | `group.list` trang đầu, trang sau (`before`, `limit`), và `group.create` |
| `group-list-ack.json` | Hai group: có `latest_thread_title`, và group chưa có thread (không có trường đó); `next_before` |
| `group-create-ack.json` | `group.create` trả `result.group` |
| `group-old-daemon-unknown-type.json` | Daemon cũ trả lời `group.*`: `invalid_request` "unknown command type" (client biến thành `unsupported`) |
| `group-create-invalid-title.json` | Daemon mới từ chối tiêu đề: `invalid_request` "invalid group title" (client **không** biến thành `unsupported`) |
| `thread-list-feed-request.json` | `thread.list` `kind` `roots` (có `group_id`, `limit`) và `children` (có `parent_id`, `before`) |
| `thread-list-roots-ack.json` | Thẻ có `created_at`, `last_activity_at`, `run_count`, `child_count`, `last_run_state`; `list_kind` `roots`; `next_before` |
| `thread-list-roots-old-daemon-ack.json` | Daemon cũ bỏ qua `kind` và trả danh sách phẳng cũ, **không có** `list_kind`: client phải coi là chưa hỗ trợ, không coi là danh sách thread gốc |
| `thread-create-ack-card.json` | Ack `thread.create` có các trường thẻ (0 run, 0 con) |

## Hợp đồng 11: project (`project.list`, `project.create`, `project.rename`, `project_id` ở `group.*`)
Cộng thêm: `project_id?` ở `group.list`/`group.create`, `projects`/`project`/`project_id` ở `result`, và ba lệnh mới; vắng thì không được serialize, nên frame và fixture trước đó vẫn decode và re-encode y nguyên. Test: `fixtures.rs` (`project_wire::*`). Fixture cũ `group-list-ack.json` (không có `project_id`) là "daemon hợp đồng 10 trả lời `group.list` có `project_id`": client phải coi là chưa hỗ trợ project.

| File | Ca |
|---|---|
| `project-list-request.json` | `project.list` trang đầu, trang sau (`before`, `limit`) và `project.create` |
| `project-list-ack.json` | Hai project (một có group, một chưa) và `next_before` |
| `project-create-ack.json` | `project.create` trả `result.project` |
| `project-rename-request.json` | `project.rename` (`project_id`, `title`) |
| `project-rename-ack.json` | `project.rename` trả `result.project` như đã lưu; `last_activity_at` không đổi vì đổi tên không phải hoạt động |
| `project-rename-invalid-project.json` / `project-rename-invalid-title.json` | `project.rename` bị từ chối: đúng hai câu của `project.create`/`group.create`, không có câu thứ ba |
| `project-old-daemon-unknown-type.json` | Daemon cũ trả lời `project.*`: `invalid_request` "unknown command type" (client biến thành `unsupported`) |
| `project-create-invalid-title.json` | Daemon mới từ chối tiêu đề: `invalid_request` "invalid project title" (client **không** biến thành `unsupported`) |
| `group-project-request.json` | `group.list` và `group.create` có `project_id` |
| `group-list-project-ack.json` | `group.list` có echo `result.project_id` |
| `group-create-project-ack.json` | `group.create` có echo `result.project_id` |
| `group-create-invalid-project.json` | `group.create` với project lạ: `invalid_request` "invalid project" (không phải câu của tiêu đề) |

## Hợp đồng 12: đính kèm (`attachment.*`, `attachment_ids` ở `run.start`)
Cộng thêm: năm lệnh `attachment.limits|begin|chunk|finish|cancel`, `attachment_ids?` ở `run.start`, `attachment_limits`/`upload`/`received`/`attachment`/`attachments` ở `result`, `attachments` ở `RunSummary` (rỗng thì không có khóa), `attachments?` ở `provider.capabilities` (vắng là "chưa rõ", không phải "không"); frame và fixture trước đó vẫn decode và re-encode y nguyên. Test: `fixtures.rs` (`attachments_wire::*`) và `src/attachment.rs` (codec, sha256). ADR-0025.

| File | Ca |
|---|---|
| `attachment-requests.json` | Sáu khung: `limits`, hai `begin` (có và không `media_type`), `chunk` ("hello" base64 ở offset 0), `finish` (sha256 của "hello"), `cancel` |
| `attachment-limits-ack.json` | `attachment_limits` mặc định: 20 MiB, 10 file, khúc 32 KiB |
| `attachment-begin-ack.json` | `upload {upload_id, chunk_bytes}` |
| `attachment-chunk-ack.json` | `received` |
| `attachment-finish-ack.json` | `attachment` đã lưu (tên đã sạch, hash khớp "hello") |
| `attachment-cancel-ack.json` | ack rỗng |
| `run-start-attachments-request.json` | `run.start` có hai `attachment_ids`, và một không có (khung y như trước hợp đồng 12) |
| `run-start-attachments-ack.json` | ack có `run_id` và `attachments` (echo, đúng thứ tự); thiếu echo là dấu hiệu daemon cũ |
| `thread-history-attachments-ack.json` | Trang lịch sử: một run có đính kèm, một run không có khóa `attachments` |
| `provider-capabilities-attachments.json` | Ba sự kiện: `attachments` true, false, và vắng (chưa rõ) |
| `attachment-old-daemon-unknown-type.json` | Daemon cũ trả lời `attachment.*`: "unknown command type" (client biến thành `unsupported`) |
| `attachment-errors.json` | Mười ba câu lỗi cố định, theo thứ tự trong ADR-0025 mục 6 |

## Hợp đồng 13: `system.health` (R2-10, ADR-0019)
Cộng thêm: lệnh `system.health` và trường tùy chọn `health` ở `result`; frame và fixture trước đó vẫn decode và re-encode y nguyên. Trường chưa biết thì **vắng** (không bao giờ là `0`); `provider` có giá trị `unknown` tường minh. Reply ≤ 1 KiB (`HEALTH_MAX_BYTES`), không đường dẫn, env, tên provider hay text run. Test: `system_health.rs`.

| File | Ca |
|---|---|
| `system-health-request.json` | Lệnh `system.health` (chỉ có `request_id`) |
| `system-health-ack.json` | Daemon sẵn sàng: `phase` `ready`, `provider` `up`, đủ số |
| `system-health-starting-ack.json` | Đang khởi động: `phase` `starting`, `provider` `unknown`, **không có** `schema_version`, `queue_*`, `last_tick_age_ms` |
| `system-health-draining-ack.json` | Đang dừng, `provider` `down`, `admitting` false |
| `system-health-future-ack.json` | Daemon mới hơn: `phase`/`provider` lạ decode thành `Unknown`, trường thừa bị bỏ qua |
| `system-health-old-daemon-unknown-type.json` | Daemon cũ: `invalid_request` "unknown command type" (client biến thành `Unsupported`) |


## Hợp đồng 14: `settings.*` (R2-22, ADR-0011)
Cộng thêm: nhóm lệnh `settings.get_effective`, `settings.set`, `settings.reset` (một enum riêng `SettingsCommand`, không đụng `Command` / `ThreadCommand`) và trường tùy chọn `setting` ở `result`; frame và fixture trước đó vẫn decode và re-encode y nguyên. **Actor không nằm trên wire**: daemon lấy từ peer uid của kết nối, trường `actor` trong request bị bỏ qua. Key `secret` không trả giá trị (`redacted: true`, không có `value`). `apply` = `not_applied` khi apply mode chưa được thực thi. `chain` tối đa 16 scope, giá trị tối đa 16 KiB JSON. Test: `settings.rs`.

| File | Ca |
|---|---|
| `settings-get-effective-request.json` | `settings.get_effective` với `chain` một scope |
| `settings-set-request.json` | `settings.set`, có thêm trường `actor` lạ: decode bỏ qua, không bao giờ được re-encode |
| `settings-reset-request.json` | `settings.reset` không có `chain` (mặc định rỗng) |
| `settings-get-effective-ack.json` | Chưa scope nào đặt: `source` `default`, `reason` `default` |
| `settings-set-ack.json` | Sau `set`: `version`, `changed`, `apply` `applied`, một layer `used` |
| `settings-reset-ack.json` | Sau `reset`: quay về mặc định, không có `version` |
| `settings-secret-ack.json` | Key `secret`: `redacted` true, không có `value`; `apply` `not_applied` |
| `settings-future-ack.json` | Daemon mới hơn: `source.kind`, `reason`, `outcome`, `apply` lạ decode thành `Unknown`, trường thừa bị bỏ qua |
| `settings-errors.json` | Tám câu lỗi cố định, theo thứ tự `setting_error::*` |
| `settings-old-daemon-unknown-type.json` | Daemon cũ: `invalid_request` "unknown command type" (client biến thành `unsupported`) |

## Hợp đồng 15: `package.*` (R2-44, ADR-0021)
Cộng thêm: nhóm lệnh `package.list`, `package.install`, `package.enable`, `package.disable`, `package.uninstall` (một enum riêng `PackageCommand`, không đụng `Command` / `ThreadCommand`) và ba trường tùy chọn ở `result`: `packages` (một trang), `package` (một gói), `package_removed` (id đã gỡ). Frame và fixture trước đó vẫn decode và re-encode y nguyên. **Actor không nằm trên wire**: daemon lấy từ peer uid, trường `actor` trong request bị bỏ qua. `package.install` chỉ nhận ở kênh `dev`/`test` (Q6), chỉ từ một thư mục local (`path` tuyệt đối, tối đa 1024 byte), và không bao giờ cho publisher `emza`. Không reply nào chứa đường dẫn; mỗi mã lỗi một câu cố định. `list` tối đa 50 gói (`PACKAGE_LIST_MAX_LIMIT`, mặc định 20) và bị cắt cho vừa một frame 64 KiB, `next_after` là id của gói cuối còn giữ. `state` là tập mở: giá trị lạ decode thành `Unknown`. Test: `package.rs`.

| File | Ca |
|---|---|
| `package-list-request.json` | `package.list` với `after` và `limit` |
| `package-install-request.json` | `package.install`, có thêm trường `actor` lạ: decode bỏ qua, không bao giờ được re-encode |
| `package-enable-request.json` | `package.enable` với `grant` |
| `package-disable-request.json` | `package.disable` |
| `package-uninstall-request.json` | `package.uninstall` |
| `package-list-ack.json` | Trang có `next_after`; một gói `enabled`, một gói `pending_approval` có `pending_version` |
| `package-list-last-ack.json` | Trang cuối: không có `next_after` |
| `package-install-ack.json` | Sau `install`: `installed`, `granted` rỗng |
| `package-enable-ack.json` | Sau `enable`: `enabled`, `granted` đủ |
| `package-uninstall-ack.json` | `package_removed`, không có `package` |
| `package-future-ack.json` | Daemon mới hơn: `state` lạ decode thành `Unknown`, trường thừa bị bỏ qua |
| `package-errors.json` | Mười bốn câu lỗi cố định, theo thứ tự `package_error::*` |
| `package-old-daemon-unknown-type.json` | Daemon cũ: `invalid_request` "unknown command type" (client biến thành `Unsupported`) |
