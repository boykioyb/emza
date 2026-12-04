# Evidence: M3 storage (M3-T04, M3-T05, M3-T06)

Nhánh `m3/store`, cắt từ `fa8523f`. Trạng thái theo ADR-0028: **code xong, chưa có test acceptance**. Test migration từng bước đi cùng commit.

## Commit và migration
| Task | Migration | Nội dung |
|---|---|---|
| M3-T04 | v11 `account` | `account`, `account_model`; port `AccountRepository` (`application/account.rs`) |
| M3-T05 | v12 `leader` | `bot_definition`, `membership`, `project.primary_leader_membership_id`; port `LeaderRepository` (`application/leader.rs`) |
| M3-T06 | v13 `thread_session_and_run_snapshot` | `thread_session`, `run_snapshot`; port `SessionRepository` (`application/session.rs`) và `ThreadRepository::create_run_with_snapshot` |

Hash commit: xem `git log fa8523f..HEAD` (ghi trong báo cáo cuối). `SCHEMA_VERSION` = 13.

## Lệnh sàn (mỗi commit, `--locked --offline`)
| Lệnh | Kết quả |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p emza-storage -p emza-application -p emza-vault -p emza-runtime --all-targets -- -D warnings` | sạch |
| `cargo test -p emza-storage -p emza-application -p emza-vault -p emza-runtime -p emza-server` | 0 test lỗi |
| `cargo run -p xtask -- check-architecture` | OK, 19 crate, 32 cạnh nội bộ, 34 cạnh ngoài |
| `cargo deny check` | `Cargo.lock` không đổi ở chuỗi này |
| `scripts/secret-scan.sh` | xem báo cáo cuối |

Test migration của mỗi bước: tổng quát trong `migration_steps.rs` (cài mới, từ bước liền trước, từ v1, sổ `schema_step`, bước thêm bảng tạo được và lùi được), bước bị ngắt giữa chừng ở unit test của `migrations.rs` (mọi bước từ v6), DB mới hơn bị từ chối ở `store.rs`. Thêm: `account_schema.rs` (không cột nào giữ credential), `leader_migration.rs` (DB cũ có project, group, thread, run nâng lên, project cũ không có leader).

## Kiểm tay (file tạm, đã xóa)
- Account: trùng id và trùng `profile_ref` bị từ chối, bốn dạng `profile_ref` xấu bị từ chối, CAS status, audit không chứa nhãn.
- Leader: hai leader trong một project bị chặn (`E_LEADER_EXISTS`), gỡ account đang dùng `E_ACCOUNT_IN_USE`, leader của project khác `E_INVALID_LEADER`; các trigger chặn UPDATE/INSERT sai và DELETE membership đang là leader khi chạy SQL thô.
- Snapshot: run chèn kiểu cũ không có snapshot; `create_run_with_snapshot` ghi cùng transaction (snapshot hỏng thì không có run); UPDATE `run_snapshot` bị `ABORT`, DELETE được; `native_session` ghi, ghi đè, và FK sai cho `E_NOT_FOUND`.

## Quyết định tự chọn
1. **`project.primary_leader_membership_id`: `ALTER TABLE ADD COLUMN ... REFERENCES membership(id)` cộng trigger, không dựng lại `project`.** SQLite cho thêm cột có REFERENCES khi mặc định NULL, đúng trường hợp này, nên không cần `rebuilds_tables` (không tắt khóa ngoại trên bảng mà mọi thứ trỏ tới). Luật "membership của chính project và role leader" là hai trigger `BEFORE` trên `project` (insert, update cột) cộng một trigger trên `membership` (không đổi project hay role khi đang là primary). Luật "một Leader mỗi project solo" là unique index một phần `membership(project_id) WHERE role = 'leader'` (M4 thay). Dựng lại `project` với khóa ngoại kép cho cùng bảo đảm nhưng đắt hơn. Adapter kiểm trước để có mã lỗi rõ; trigger và index là chốt chặn, ánh xạ về cùng mã (`E_INVALID_LEADER`, `E_LEADER_EXISTS`).
2. `down` có ở cả ba bước (DROP COLUMN của v12 chạy được vì cột chỉ có REFERENCES cấp cột).
3. `account.status` là danh sách đóng `unknown|ready|auth_required|error`; thêm trạng thái cần migration mới. `profile_ref` có UNIQUE (hai account không chung profile dir) cùng CHECK tương đối. `account_model` cascade theo account (cache); `membership.account_id` không cascade. Gỡ account kiểm membership trước, FK là chốt chặn.
4. `role` của membership chỉ bắt buộc không rỗng, không CHECK `'leader'`, để M4 thêm vai không cần dựng lại bảng.
5. `thread_session` có FK tới `thread` và `membership`; khóa chính `(thread_id, membership_id)` đã là index theo thread (thread đứng đầu), không thêm index riêng.
6. `ThreadRepository::create_run_with_snapshot` là method mặc định trả `E_UNSUPPORTED` (không bỏ rơi snapshot im lặng), nên mock của runtime không phải sửa. Port snapshot và `native_session` đặt ở `application/session.rs` thay vì `ports.rs`.
7. Audit tạo/gỡ account chứa provider và mode, không chứa nhãn.

## Chưa làm
- Test acceptance và mutation (ADR-0028); `account_in_use` và `account_required` ở tầng service là việc của M3-T10, T11, T15.
- Luật "account null chỉ cho gói không cần account" là của service; ghi ở doc comment của `LeaderRepository`.
- Đường xóa thread (chưa có) phải xóa `thread_session` và `run_snapshot`; ghi ở migration v13 và `application/session.rs`.
