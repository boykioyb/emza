# ADR-0018: Quy ước schema và migration cho run 2 (giữ rusqlite + `user_version`, thêm sổ bước `schema_step`)

- **Status:** accepted (cài ở R2-01, nhánh `m2/r2-nen`; chờ session cha gộp)
- **Owner:** TL (session cha) · người viết: subagent chuỗi "nền"
- **Ngày:** 2026-12-03
- **Nguồn:** `docs/delivery/runs/M2/run2/plan.md` mục 5.0, 6.2, R13, R14; `break-task.md` dòng R2-01; ADR-0028 mục 7 (sổ cấp số).
- **Lệch so với:** `docs/engineering/persistence.md` (tên bảng số nhiều, `created_at`/`updated_at`, migration đặt tên theo timestamp). Ngoại lệ ghi ở mục "Quyết định" 1, không đổi chuẩn MUST khác.
- **Liên quan:** ADR-0005 (SQLite, một writer), ADR-0024 (v4 một chiều), ADR-0025 (v5), ADR-0028 (số migration phát lại).

## Context
- Storage hiện dùng `rusqlite`, `PRAGMA user_version` làm số bước, một mảng `MIGRATIONS` trong một file, bảng số ít (`grp`, `thread`, `message`...), cột thời gian `*_ms`. v1 đến v5 đã phát hành (thread, `message.run_id`, thread con, project, đính kèm).
- Run 2 thêm ít nhất bốn bước nữa (audit, settings, package, vault) từ bốn chuỗi việc chạy song song, mỗi chuỗi một nhánh. Hai rủi ro:
  1. **Số bị đánh lại.** ADR-0028 đã phải phát lại sổ số vì v3 đến v5 chen vào. Một DB dev hay e2e đã chạy bước "7 = settings" rồi đổi thành "7 = audit" thì `user_version` vẫn là 7 và storage chỉ so số nguyên: các bước sau áp lên nền sai mà không báo (R14).
  2. **Xung đột khi gộp.** Mọi bước cùng nằm trong một mảng ở một file nên bốn nhánh cùng sửa các dòng sát nhau.
- Chưa có chỗ ghi quyết định về: bước bị ngắt, đĩa đầy, `down`, bản sao trước migration, và việc mọi port mới có dùng chung một kết nối ghi hay không.

## Phương án
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Giữ rusqlite + `user_version` + bảng số ít + `*_ms`; thêm bảng sổ bước `schema_step`; mỗi bước một module; ADR ghi ngoại lệ so với `persistence.md` | Khớp code đã phát hành và T16c; không viết lại storage; bắt được số bị đánh lại; ít xung đột khi gộp | Lệch chuẩn đã ghi; adapter PostgreSQL (ADR-0005 `.remote`) phải ánh xạ lại tên |
| B | Bảng mới theo `persistence.md` (số nhiều, `created_at`) | Đúng chuẩn | Hai kiểu tên trong một DB, truy vấn lẫn lộn |
| C | Chuyển v1 đến v5 sang chuẩn trước | Đồng nhất | Phá migration đã phát hành, đụng làn backend; một chiều trên DB người dùng đã có |
| D | Đổi sang SQLx (migration theo timestamp) | Đúng chuẩn, có công cụ | Viết lại toàn bộ storage, thêm phụ thuộc lớn, ngoài phạm vi run 2 |

## Quyết định
1. **Phương án A.** Giữ rusqlite và `user_version`. Bảng mới đặt tên số ít, thời gian `*_ms` (UTC epoch ms), id văn bản; aggregate có thể sửa có cột `version` (compare-and-swap). Ngoại lệ này là của schema SQLite hiện có; adapter PostgreSQL tương lai ánh xạ tên (ADR-0005).
2. **Mỗi bước một module** `crates/storage/src/migrations/v<N>_<tên>.rs`, mỗi file xuất đúng một hằng `STEP: Migration`; `MIGRATIONS` chỉ liệt kê chúng theo thứ tự. v1 đến v5 giữ nguyên từng byte SQL (đã kiểm: chuỗi `up` và `down` trùng bản trước khi tách), chỉ thêm tên. Một chuỗi việc thêm bước thì thêm một file, một dòng `mod`, một dòng trong mảng.
3. **Tên bước cố định:** `Migration.name`, không bao giờ đổi sau khi phát hành.

   | Số | Tên |
   |---|---|
   | 1 | `threads_and_messages` |
   | 2 | `message_run_id` |
   | 3 | `child_threads` |
   | 4 | `projects` |
   | 5 | `attachments` |
   | 6 | `schema_step` |
   | 7 | `audit_event` |

   v8 (settings), v9 (package registry), v10 (vault, FTS5) theo sổ của ADR-0028 mục 7; **số cấp lúc gộp**, không đánh lại sau khi đã có DB dev hay e2e chạy bước đó.
4. **Sổ bước `schema_step(version, name, applied_ms)`** từ v6:
   - bước v6 tạo bảng; runner (không phải SQL của bước) ghi một dòng cho mỗi bước tới v6, `applied_ms` = 0 cho v1 đến v5 (chạy trước khi có sổ, không biết giờ) và giờ của SQLite cho v6;
   - mỗi bước sau ghi dòng của mình **trong cùng giao dịch** với SQL của bước, nên bước bị ngắt không để lại dòng nào; `down` xóa dòng của bước bị rút lại (`down` của v6 xóa cả bảng);
   - `SqliteStore::open` gọi `verify_steps` **trước khi áp bước nào** (một sổ lệch thì không áp thêm gì lên nền sai) và **sau bước cuối**. Sổ phải có đúng một dòng cho mỗi bước từ v1 đến `user_version`, trùng số và tên với mảng của bản build. Thiếu bảng, thiếu dòng, thừa dòng, tên khác: `E_SCHEMA_MISMATCH` (không retry, file **không bị sửa**, không tự xóa).
   - DB có `user_version` dưới 6 chưa có sổ: được nâng bình thường, sổ được dựng lúc lên v6.
5. **Thứ tự kiểm khi mở:** `E_SCHEMA_NEWER` (`user_version` lớn hơn bản build) trước, rồi `E_SCHEMA_MISMATCH`, rồi áp bước. Cả hai là lỗi không-restart ở mức daemon (nối mã thoát thuộc R2-10); R2-01 chỉ đưa ra mã lỗi của storage.
6. **Một kết nối ghi duy nhất.** `SettingsRepository`, `VaultRepository`, `PackageRegistry`, `AuditLog` đều là port do `SqliteStore` cài, dùng chung kết nối ghi của worker (single authoritative writer, `persistence.md`). Không adapter nào mở kết nối riêng. Giao dịch "đổi settings + ghi audit" nằm trong một `SqliteStore`, một giao dịch.
7. **`SQLITE_FULL` (đĩa đầy)** ánh xạ thành `E_STORAGE` có `retryable = true`, thông điệp "disk is full" (trước đây là `E_STORAGE` không retry, nên một đĩa đầy trông như hỏng vĩnh viễn). Mã giữ nguyên nên không đổi wire; chỉ cờ `retryable` đổi.
8. **Chính sách `down` và bản sao DB** (ghi nhận, chưa cài):
   - `down` chỉ dùng cho dev và test. `down` của bước có dữ liệu thì mất dữ liệu (v3, v4, v5, v6, v7 đều mất), nên không hứa nó là đường khôi phục (`persistence.md`: không hứa down khi mất dữ liệu);
   - khôi phục thật là chép lại bản sao DB lấy **trước** migration. Việc tự chép bản sao trước khi áp bước (đóng băng WAL, chép file, kiểm) chưa cài ở R2-01; vào danh sách việc của R2-11/R2-12 hoặc M7-05 (backup). Câu hỏi Q10 của plan vẫn mở cho tới lúc đó.
9. **Mỗi bước mới có đủ ca của `persistence.md`** trong cùng commit (ADR-0028 mục 3): cài mới, nâng từ bước liền trước, nâng từ v1, DB mới hơn bị từ chối, bước bị ngắt giữa chừng (giao dịch rollback, `user_version` và sổ không đổi). Test không hardcode số bước, đọc `SCHEMA_VERSION` và `MIGRATIONS`. Helper `emza_storage::migrate_connection_to` (ẩn khỏi tài liệu) dựng DB ở bước N cho test mà không qua `SqliteStore`.

## Hệ quả
- **Được:** số bị đánh lại giữa các nhánh không áp sai im lặng; xung đột khi gộp giảm xuống một dòng `mod` và một dòng mảng; mọi capability mới dùng chung một writer và một bảng audit.
- **Mất:** DB dev hay e2e đã chạy một bước bị đánh lại số phải xóa (sổ báo `E_SCHEMA_MISMATCH`, không tự sửa). Bản build mới hơn v6 không mở được DB v5 sau khi nâng; nâng v6 là một chiều với binary cũ (`E_SCHEMA_NEWER`), như v4 và v5.
- **Rủi ro còn lại:** sổ chỉ bắt được tên bước lệch, không bắt được ai đó sửa SQL của một bước đã phát hành (quy tắc "không sửa bước đã phát hành" vẫn là quy ước, kiểm lúc review). Bản sao trước migration chưa tự động.
- **Unknown:** hành vi `E_SCHEMA_MISMATCH` ở daemon (mã thoát, thông điệp cho người ở terminal) chưa nối; hiện đi qua `wire_error` chung cho tới R2-10.

## Evidence
- `crates/storage/tests/migration_steps.rs` (cài mới ghi đủ tên; nâng từ bước liền trước và từ v1; rút lại rồi lên lại; `schema_step_mismatch_is_refused` bốn kiểu lệch, file không bị đụng).
- `crates/storage/src/migrations.rs` test `a_real_step_cut_off_half_way_changes_nothing` (mỗi bước từ v6 bị ngắt sau khi SQL chạy xong: không còn gì, `user_version` và sổ giữ nguyên).
- Test cũ đổi: `SCHEMA_VERSION` 5 thành 6 trong bốn file test của storage, danh sách bước `[1..6]` trong `attachments.rs` (đổi có chủ ý vì có bước mới).

## Rollback
Gỡ nhánh trước khi bất kỳ DB nào lên v6. Sau đó: không rút lại v6 trên DB người dùng (mất sổ, schema giữ nguyên); phương án thay thế là bản sao DB trước migration.
