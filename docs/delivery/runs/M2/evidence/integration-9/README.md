# Tích hợp lần 9 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp phần daemon của hợp đồng chốt 11 (project tối giản trong M2, Lô 14) cùng kiểu dữ liệu `project.rename` (Lô 14.3).

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `m2/project-wire` | `1ebda0f` (9 commit sau lát 1 `5b0e713`) | `a189d2a` |

- **Nội dung:**
  - storage schema v4: bảng `project`, `grp.project_id` NOT NULL có khoá ngoại, group cũ chuyển vào project mặc định, index một phần cho feed;
  - server: `project.list`, `project.create`, `project_id` trên `group.*`;
  - client và e2e: mục `[project]` chạy với daemon thật;
  - ADR-0024, `domain.md`, evidence `project-wire/` (đột biến 37/37, 37/37, 20/20 theo làn backend);
  - kiểu dữ liệu và client của `project.rename`.
- **Lời làn backend báo nhiều hơn phần gộp:** tin nhắn chỉ nói "lát 1 của `project.rename`", nhưng nhánh đã chứa cả phần daemon của `project.list` / `project.create`. Ở commit này, daemon chưa phục vụ `project.rename`: `Backend::project_rename` vẫn ở mặc định, trả "unknown command type", nên client thấy `unsupported`.
- **Gộp:** không có xung đột. Tác giả `boykioyb`, không có trailer.
- **Một chiều với binary cũ:** DB nâng lên `user_version` 4. ADR-0024 mục 12 đã ghi điều này. Test cho câu lỗi `E_SCHEMA_NEWER` thì làn backend sẽ báo riêng.

## Gate (`target/` riêng của worktree này, trên `a189d2a`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 752 pass, 0 fail, 4 ignored (thêm phép đo của hợp đồng 11); advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | PASS (daemon thật, schema v4) | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 39 PASS, gồm mục `[project]`; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt).

## Giới hạn
- **Daemon chưa phục vụ `project.rename`** (lát 2 của làn backend).
- **Chưa có giao diện bộ chuyển project:** Lô 14.2 thuộc làn UI, làm sau Lô 15.
- Tên project mặc định "Emza" vẫn chờ owner duyệt.
