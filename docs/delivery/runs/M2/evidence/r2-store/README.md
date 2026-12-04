# Evidence: chuỗi lưu trữ đợt 2 (R2-21, R2-42, R2-32, mã lỗi mở DB)

Nhánh `m2/r2-store`, cắt từ `cfbdffa`. Trạng thái theo ADR-0028: **code xong, chưa có test acceptance** (chưa lên quá SUBMITTED).

## Commit
| Task | Commit | Migration |
|---|---|---|
| R2-21 settings | `6e48e4e` | v8 `settings` (`setting_value`) |
| R2-42 package registry | `0b8d970` | v9 `package_registry` |
| R2-32 vault + FTS5 | `85e794c` | v10 `vault` |
| mã lỗi mở DB (R2-01/R2-11) | `23a74f9` | không |

`SCHEMA_VERSION` = 10. Các test storage đã bỏ literal `7`, dùng `MIGRATIONS.len()` / `SCHEMA_VERSION`.

## Đã làm
- Port `SettingsRepository` (`application/settings.rs`), `PackageRegistry` và máy trạng thái thuần `transition` (`application/package.rs`); adapter ở `crates/storage/src/{settings,package,vault}.rs`.
- Mọi thay đổi settings và package ghi `audit_event` trong cùng giao dịch (`audit::insert_event`).
- `VaultRepository` và `VaultAudit` cho `SqliteStore`; thêm `impl ... for &T` ở `application/vault.rs` để gateway dùng chung một store qua hai tham số `repo` và `audit`.
- Gateway `crates/vault` chuẩn hóa NFC cho title, body, patch và truy vấn; thêm `vault` vào dòng `allow unicode-normalization` của `dependency-graph.md`; `Cargo.lock` thêm đúng một dòng.
- `SqliteStore::open`: `E_DB_CORRUPT`, `E_DB_ACCESS`, `E_MIGRATION` (xem dưới).
- Test của `persistence.md` cho mỗi bước: tổng quát trong `migration_steps.rs` (cài mới, từ bước liền trước, từ v1, sổ `schema_step`), bước bị ngắt giữa chừng ở unit test `a_real_step_cut_off_half_way_changes_nothing` (chạy mọi bước từ v6), DB mới hơn bị từ chối ở `store.rs`. Thêm `a_step_that_adds_tables_creates_them_and_its_way_back_drops_them` cho v8 đến v10.
- Một test FTS5 duy nhất: `crates/storage/tests/fts5_available.rs`.

## Lệnh sàn (mỗi commit, `--locked --offline`)
| Lệnh | Kết quả |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p emza-storage -p emza-application -p emza-vault --all-targets -- -D warnings` | exit 0 |
| `cargo test -p emza-storage -p emza-application -p emza-vault -p emza-server` | mọi bộ xanh |
| `cargo run -p xtask -- check-architecture` | OK, 19 crate, 30 cạnh nội bộ, 31 cạnh ngoài |
| `cargo deny check` (sau khi `Cargo.lock` đổi, commit R2-32) | advisories, bans, licenses, sources ok |
| `scripts/secret-scan.sh` | PASS, 0 finding |

## Kiểm tay (file tạm đã xóa, không commit)
- Smoke settings, registry, vault qua port: CAS, audit cùng giao dịch, quarantine, pin, cô lập vault, 11 truy vấn tấn công FTS5 (`"`, `a OR b`, `title:alpha`, `alpha*`, `NEAR(a b)`, `-alpha`, `(`, `---`, `^alpha`, `AND`) đều không lỗi cú pháp và không lộ vault khác.
- Mở DB: file rác, file `chmod 000`, file thiếu bảng ở v3 cho ra `E_DB_CORRUPT`, `E_DB_ACCESS`, `E_MIGRATION`.

## Kiểm FTS5
Bản SQLite bundled của `rusqlite` 0.43.0 **có FTS5** (`CREATE VIRTUAL TABLE ... USING fts5` chạy). Không đổi feature hay dependency.

## `SQLITE_FULL`
- Ánh xạ hiện có: `SQLITE_FULL` là `E_STORAGE` retryable (không đổi).
- Lúc mở DB (pragma, migration) lỗi này đi qua `open_err`/`migrate_err` và vẫn là `E_STORAGE` retryable. `apps/server` `startup_exit_code`: mã lạ rơi vào `_ => 70`. Supervisor (`apps/supervisor/src/policy.rs`) restart có backoff với 70 cho tới khi breaker mở (`crash_loop`, thoát 70). Vậy **không restart mãi**, nhưng nó restart trong cửa sổ breaker dù đĩa còn đầy. Không sửa daemon theo yêu cầu; đề xuất cho R2-11: ánh xạ `E_STORAGE` retryable lúc mở sang mã riêng (ví dụ 73 hay 75) hoặc backoff dài hơn.
- Lúc chạy (sau khi mở): lỗi `E_STORAGE` retryable không làm daemon thoát (`worker.rs:272` chỉ thoát khi không retryable hoặc quá `MAX_ADVANCE_ERRORS` liên tiếp). Chưa chạy thử.

## Quyết định tự chọn
1. **Scope của settings** là enum `ScopeKind` ở `application` với chuỗi ổn định như ADR-0011, cộng `scope_id` (1 đến 128 byte). `Default` không lưu. `set` dùng `expected_version: u64`, 0 = chưa có. Sau `clear` rồi `set` lại version về 1 (giới hạn đã ghi trong doc). Audit scope `settings:<kind>:<id>`.
2. **Registry**: `uninstalled` không là trạng thái (xóa dòng, cascade). `PendingApproval(Resume)` thay cho cờ; cột `resume_state` kèm CHECK. Cập nhật tăng quyền giữ bản mới ở `package_version.status = pending`, bản cũ vẫn `current`. `Installed` và `Quarantined` + `Update` bị từ chối (không có trong bảng ADR-0021). `Enable` với `grant` rỗng nghĩa là giữ grant hiện có. Chỉ lần quarantine được audit, bộ đếm lỗi thì không (tần suất cao, không phải thay đổi quyền). Danh sách capability của version lưu quan hệ (`package_version_capability`), không JSON. Audit JSON dựng tay từ giá trị đã kiểm ký tự (digest hex, semver, tên capability), không có văn bản tự do của gói.
3. **Vault, liên kết project và thread:** project và thread chưa thuộc vault trong cây chính, nên thêm `vault_project(vault, project)` và `vault_thread(vault, project, thread)`; khóa ngoại kép của `vault_doc` chạy qua hai bảng này nên tài liệu vault A không trỏ được project hay thread chỉ gắn vault B. API ngoài trait: `SqliteStore::{create_vault, attach_project, attach_thread}` (composition root gọi; không audit).
4. **Xếp hạng tìm kiếm theo độ mới, không theo `bm25`.** `bm25` dùng thống kê của cả chỉ mục (kể cả vault khác và scope bị loại) nên làm văn bản ngoài filter ảnh hưởng thứ tự. Xếp hạng theo độ liên quan cần chỉ mục riêng mỗi vault: để sau. Trade-off này cần Security duyệt (ADR-0020).
5. **Tokenizer** `unicode61 remove_diacritics 0`: không gộp dấu tiếng Việt. Hành vi với tiếng Việt có dấu ngoài ca "hòa" khớp "hòa" là **Unknown**, chưa đo.
6. **Cursor tài liệu** `(created_ms, id)` thực tế sắp theo `(created_ms, n)` số (id = `vd<n>`), để không lệch thứ tự 'vd10' < 'vd9'.
7. **Mã lỗi mở DB:** `E_DB_ACCESS` cho `private_path::prepare` lỗi (đường dẫn là symlink hay thư mục, không tạo được thư mục) và cho `CANTOPEN/PERM/READONLY`; test cũ `a_symlink_or_directory_at_the_path_is_refused...` đổi mong đợi từ `E_STORAGE` sang `E_DB_ACCESS`. `E_MIGRATION` cho `MissingStep`, `ForeignKeys` và lỗi SQL của bước (trừ corrupt, access, busy, full giữ mã riêng). `E_SCHEMA_MISMATCH` giữ nguyên. `migrate_down_to` cũng dùng bảng này.
8. Hai trait `AuditLog` và `SettingsRepository` cùng có `list_page` trên `SqliteStore`: gọi cả hai trait trong một scope phải dùng cú pháp đầy đủ.

## Chưa làm
- Test acceptance và mutation (`fts_scope_no_cross_vault_leak`, ...) để pha test (ADR-0028).
- Không audit `create_vault`, `attach_project`, `attach_thread` và việc đổi grant ở tầng storage (gateway đã audit quyết định).
- Không chạy `scripts/ci-local.sh`, `emza-desktop`, `emza-design-system`.
