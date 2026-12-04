# Tích hợp lần 8 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp sớm lát 1 của hợp đồng chốt 11, gồm kiểu dữ liệu và API client cho project. Owner chốt project thật trong M2 (Lô 14), với bộ chuyển project ở đầu sidebar. Gộp sớm để làn UI dựng bộ chuyển trên kiểu dữ liệu mới.

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `m2/project-wire` (cắt từ `m2/integration` `b228848`) | `5b0e713` | `69fd6b0` |

- **Nội dung của `5b0e713`:**
  - lệnh `project.list` và `project.create`;
  - `project_id` tuỳ chọn trên `group.list` và `group.create`; vắng thì là project mặc định;
  - kiểu `ProjectSummary`;
  - client: `list_projects`, `create_project`, `list_groups_in`, `create_group_in`, `ProjectPager`.
- **Gộp:** không có xung đột. Tác giả `boykioyb`, không có trailer.
- **`apps/desktop`:** chỉ đổi test, thêm hai nhánh `match` trên `ThreadCommand`.
- **Daemon chưa phục vụ hợp đồng 11:** `project.*` trả `unsupported` cho tới lát daemon.
  - Với daemon của hợp đồng 10, `create_group_in` vẫn tạo group (ở project mặc định) rồi mới báo `unsupported`, và không hoàn tác được.
  - Vì vậy UI phải gọi `list_projects` trước, và chỉ hiện bộ chuyển project khi lệnh này thành công.

## Gate (`target/` riêng của worktree này, trên `69fd6b0`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 723 pass, 0 fail, 3 ignored; advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 38 PASS; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt).

## Quyết định kèm theo (Lô 14.3)
- **Migration v4 nâng DB lên `user_version` 4:** build cũ sẽ báo `E_SCHEMA_NEWER`. Chấp nhận, vì migration chỉ đi tiến. `dev-desktop.sh` và e2e dùng thư mục tạm. ADR-0024 phải ghi điều này, kèm test chứng minh câu lỗi rõ ràng.
- **Thêm `project.rename` vào hợp đồng 11:** tên project mặc định ("Emza", chờ owner duyệt) đổi được mà không cần migration v5.

## Giới hạn
- Chưa có daemon, storage hay migration v4 của hợp đồng 11. Chưa có giao diện bộ chuyển project (làn UI, Lô 14.2).
