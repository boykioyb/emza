# Evidence: chuỗi "nền" của run 2 (R2-01, R2-02, R2-03)

Nhánh `m2/r2-nen`, cắt từ `861a708` (ngọn `m2/integration`). Trạng thái theo ADR-0028 mục 4: **code xong, chưa có test acceptance** (không task nào lên quá SUBMITTED). Ghi bởi subagent; session cha cập nhật `STATUS.md`, `break-task.md`, `test-checklist.md`, `review.md` khi gộp.

## Đã làm

### R2-01: sổ bước `schema_step` và ADR-0018
- `docs/adr/ADR-0018-schema-migration-conventions-run2.md`: phương án A (giữ rusqlite + `user_version`, thêm sổ bước), mỗi bước một module, một kết nối ghi duy nhất, `SQLITE_FULL` retryable, chính sách `down` và bản sao DB. Dòng mới trong `docs/adr/decisions.md`.
- `crates/storage/src/migrations/v1_threads.rs` đến `v5_attachments.rs`: tách từ mảng cũ. Đã kiểm bằng script: các chuỗi SQL (`up`, `down`) của v1 đến v5 trùng bản trước khi tách (13 chuỗi).
- **v6** `schema_step(version, name, applied_ms)`. Runner ghi tên mỗi bước trong cùng giao dịch của bước (v1 đến v5 có `applied_ms` = 0). `SqliteStore::open` gọi `verify_steps` trước khi áp bước và sau bước cuối: thiếu bảng, thiếu dòng, thừa dòng hay tên khác thì `E_SCHEMA_MISMATCH`, không sửa file.
- `SQLITE_FULL` thành `E_STORAGE` với `retryable = true` ("disk is full").
- Test bắt buộc: `crates/storage/tests/migration_steps.rs` (cài mới, nâng từ bước liền trước, nâng từ v1, rút lại rồi lên lại, `schema_step_mismatch_is_refused` bốn kiểu lệch) và test đơn vị `a_real_step_cut_off_half_way_changes_nothing` trong `src/migrations.rs` (mỗi bước từ v6 bị ngắt sau khi SQL chạy xong: không còn gì, `user_version` và sổ giữ nguyên). Ca "DB mới hơn bị từ chối" là `store.rs::database_from_a_newer_build_is_refused_untouched` có sẵn.

### R2-02: `audit_event` append-only
- **v7** `audit_event` (cột đúng như dòng R2-02, thêm `result` có CHECK `allowed|denied|failed`), hai trigger `RAISE(ABORT)` chặn UPDATE và DELETE, chỉ mục `(scope, id DESC)`.
- Port `emza_application::audit::AuditLog` (`append`, `list_page(scope, before_id, limit)`), kiểu `NewAuditEvent`, `AuditEvent`, `AuditPage`, hằng `AUDIT_MAX_PAYLOAD_BYTES` 16 KiB, `AUDIT_MAX_FIELD_BYTES` 256, `AUDIT_MAX_PAGE` 200 (PROVISIONAL).
- Adapter `crates/storage/src/audit.rs` trên `SqliteStore` (một kết nối ghi). `insert_event(conn, ...)` là hàm crate-private nhận `&Connection` để settings (R2-21) ghi audit trong cùng giao dịch với thay đổi của nó.
- `append` từ chối: trường rỗng hoặc quá dài, payload quá 16 KiB, và chuỗi có hình dạng secret của `scripts/secret-scan.sh` (khóa riêng, `AKIA`, `ghp_`, `github_pat_`, `sk-ant-`, `sk-`, `AIza`, `xox?-`, `sk_live_`, JWT, `Authorization: Bearer`, gán `password`/`token`... với giá trị 16 ký tự trở lên). Đây là kiểm tối thiểu, không thay cho việc caller redact.
- Kiểm thủ công bằng test tạm (không giữ lại, theo ADR-0028): phân trang `before_id`, từ chối scope rỗng và `limit` 0 hoặc 201, sáu mẫu secret bị từ chối, một JSON bình thường có chữ `token_count` đi qua, trigger chặn UPDATE và DELETE qua kết nối thô. Test acceptance chính thức (`audit_rejects_update_and_delete`, `audit_list_requires_scope_and_caps_page`, `audit_payload_over_limit_refused`) để pha test.

### R2-03: trần cho truy vấn và `subs`
- `ThreadRepository` đổi chữ ký (báo làn backend): `list_threads(group, limit)`, `list_messages(thread, after, limit)` (con trỏ là id tin cuối của trang trước), `replay_run_events(thread, run, since_seq, limit)`. Trần: `MAX_LIST_THREADS` 10 000, `MAX_LIST_MESSAGES` 100, `MAX_REPLAY_EVENTS` 256; `limit` 0 hay vượt trần là `E_INVALID_INPUT`. Không còn `LIMIT -1` trong `crates/storage/src` (`rg "LIMIT -1"` rỗng).
- `list_local_threads(None, limit)` và `replay_run_event_page` cũng kiểm `limit` 1 đến trần: đường "mọi group" có trần.
- `expire_attachments` xử lý tối đa `EXPIRE_BATCH` = 500 dòng cũ nhất mỗi lần gọi (trước đó không trần); phần còn lại ở lần quét sau (mỗi phút).
- `crates/transport/src/server.rs`: `MAX_SUBSCRIPTIONS_PER_CONNECTION` = 32. `run.start` (cả bản có đính kèm) và `run.subscribe` mới vượt trần thì nhận `queue_full` retryable "too many runs followed on this connection"; `run.start` bị từ chối **trước khi** backend được hỏi, nên không có run nào chạy mà không được theo dõi. Không đổi wire: mã `queue_full` có sẵn.
- Cập nhật người gọi: mock của `crates/runtime/src/service/tests.rs`, `apps/server/src/wiring.rs` (hàm `replay` chỉ có ở test) và test của storage (thêm tham số `limit`).

## Phát hiện: hai mục của plan đã đúng sẵn trong code, không đổi
- "Sub của run đã kết thúc không bao giờ bị gỡ, poll 10 ms mãi": `pump` đã gỡ sub khi `RunEnd::Ended` (`server.rs`, nhánh `RunEnd::Ended => done.push`), và `worker.rs:578-582` trả `Ended` cho mọi trạng thái cuối. Không tái hiện được ở baseline.
- "`queue_full` lúc `pump` hủy sub": nhánh `Err(e) if e.retryable => {}` giữ nguyên sub; chỉ lỗi không retry mới gỡ và báo bằng error frame. Không đổi.
- `record_run_state` / `append_run_event` "kiểm thread khi gọi từ đường client": hiện **không có đường client nào** đưa run id vào hai hàm này (chỉ `RunService` gọi với run do chính nó tạo). Chưa đổi; khi có lệnh wire nhận run id để ghi (không có ở M2), cần biến thể có `thread`.

## Lệnh sàn và exit code
Chạy ở `crates/storage`, `crates/application`; vì R2-03 đụng `crates/runtime` (mock), `crates/transport`, `apps/server` nên các crate đó cũng nằm trong clippy và test. Cờ `--locked --offline`.

| Lệnh | Exit |
|---|---|
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy -p emza-storage -p emza-application -p emza-runtime -p emza-transport -p emza-server --all-targets --locked --offline -- -D warnings` | 0 |
| `cargo test -p emza-storage -p emza-application -p emza-runtime -p emza-transport -p emza-server --locked --offline` | 0, không test lỗi |
| `cargo run --quiet --locked -p xtask -- check-architecture` | 0 (`16 crates, 25 internal edges, 27 external edges`) |
| `scripts/secret-scan.sh` | 0 (`PASS (0 findings)`) |
| `cargo deny check` | không chạy: `Cargo.lock` không đổi |

Không build hay test `emza-desktop` và `emza-design-system`; không chạy `scripts/ci-local.sh`.

## Việc chưa làm
- Test acceptance và mutation (pha test, ADR-0028).
- `E_SCHEMA_MISMATCH` ở daemon: hiện đi qua `wire_error` chung; mã thoát và câu cho người ở terminal thuộc R2-10 (đề xuất 78, không restart).
- Bản sao DB tự động trước migration (ADR-0018 mục 8: ghi nhận, chưa cài).
- Trần đã chạm hợp đồng wire: không có.

## Quyết định tự chọn
- Sổ bước do runner ghi (không viết tên trong SQL của v6), để tên chỉ nằm một chỗ (`Migration.name`).
- `applied_ms` của v1 đến v5 là 0 (không biết giờ); bước mới lấy giờ của SQLite (`strftime`), runner không cần đồng hồ.
- `list_page` của audit sắp theo `id` giảm dần thay vì `(at_ms, id)`: `id` tăng đơn điệu theo thứ tự append nên là thứ tự toàn phần và con trỏ `before_id` đơn giản; `at_ms` có thể không đơn điệu nếu đồng hồ lùi.
- `limit` ngoài khoảng bị từ chối (`E_INVALID_INPUT`), không bị cắt im lặng, theo "từ chối vượt trần" của kiểm kê mục 10.
- Trần 32 subscription mỗi kết nối, 500 cho một lần dọn đính kèm, 10 000 / 100 / 256 cho các trang: PROVISIONAL.
- Tên bước: `threads_and_messages`, `message_run_id`, `child_threads`, `projects`, `attachments`, `schema_step`, `audit_event`.

## Số migration đã dùng
v6 (`schema_step`) và v7 (`audit_event`). `SCHEMA_VERSION` = 7. v8 (settings, R2-21), v9 (registry, R2-42), v10 (vault, R2-32) còn trống theo sổ của ADR-0028 mục 7. Test cũ đổi có chủ ý: `SCHEMA_VERSION` 5 thành 7 ở bốn file test của storage; danh sách bước `[1..5]` thành `[1..7]`.
