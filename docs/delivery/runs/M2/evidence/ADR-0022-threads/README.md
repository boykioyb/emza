# ADR-0022: thread 2 cấp, pha 1 (dữ liệu và wire): evidence

[ADR-0022](../../../../adr/ADR-0022-two-level-threads.md) · Hợp đồng chốt 8 trong `break-task.md`.

| File | Nội dung |
|---|---|
| `ci-local.log` | `scripts/ci-local.sh` exit 0, 473 pass |
| `dev-desktop-check.log` | UI headless với daemon thật, exit 0 |
| `e2e-slice.log` | `scripts/e2e-slice.sh --real` exit 0 |
| `check-architecture.log`, `cargo-deny.log` | exit 0 |
| `test-storage-threads.log` | 10 test: trigger, một lỗi một câu, hoạt động của cha, nguyên tử, v3 cài mới, v2→v3, rollback v3→v2, bước lỗi giữ v2, hòa nhau |

**Kiểm `DROP COLUMN`:** SQLite đi kèm rusqlite `=0.43.0` là **3.54.1** (≥ 3.35). `ALTER TABLE thread DROP COLUMN parent_id` chạy được cả khi cột có `REFERENCES thread(id)`, miễn là bỏ index và trigger dùng cột trước.

**Lưu ý môi trường:** `.worktrees/m2-integration/target` trỏ vào `target/` của worktree này; một lần chạy desktop test cho kết quả sai (banner của nhánh khác) cho tới khi `cargo clean -p emza-desktop -p emza-design-system`. Nếu thấy test UI đỏ lạ sau khi nhánh tích hợp build, làm vậy rồi chạy lại.
