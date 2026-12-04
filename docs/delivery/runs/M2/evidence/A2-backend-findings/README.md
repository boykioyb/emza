# M2-A2: finding backend của run 1 (TL thay Dev-2, Dev-4, Dev-3, 2026-12-02)

**Kết quả: SUBMITTED** (T02-F01, T02-F02 phần client, T03-F02, T09-F01…F04, T16b). T05-F01 **BLOCKED-PARENT** (cần thêm dependency). Chưa có review độc lập (đề xuất Dev-5).

Một lần chạy cổng này phủ A2 và T25: `scripts/ci-local.sh` exit 0 (389 pass) và `scripts/dev-desktop.sh --check` exit 0 (3/3). A2 không có lần chạy riêng; log là bản sao của [T25](../T25-shell-sidebar/).

| File | Nội dung |
|---|---|
| [ci-local.log](ci-local.log), [dev-desktop-check.log](dev-desktop-check.log) | cổng, exit 0 |
| [e2e-real.log](e2e-real.log) | `scripts/e2e-slice.sh --real` exit 0, 36 PASS, `leftover=0`, daemon thật |
| [e2e-self-check.log](e2e-self-check.log) | `--self-check` exit 0, 4 phần cần daemon thật ghi SKIPPED |
| [mutation.log](mutation.log), [scripts/mutate.py](scripts/mutate.py) | 21 mutation, mỗi cái làm đúng test hồi quy đỏ; `python3 scripts/mutate.py [id…]` từ gốc repo |

Bảng finding, quyết định và test hồi quy: `review.md` mục "M2-A2". Tóm tắt:
- **T02-F01** (`crates/protocol`): `type` của `Event`/`Command`/`ThreadCommand`/`Reply` phải là chuỗi (`strict_tag!`); JSON hợp lệ không đổi.
- **T02-F02**: `is_rfc3339_utc` kiểm lịch thật, `EventEnvelope::validate()`; chỉ gọi ở client (PARTIAL).
- **T03-F02**: log event của run liền mạch từ 1 và đóng sau trạng thái cuối (`E_SEQ_GAP`).
- **T09-F01…F04**: cursor chỉ cho run đã subscribe/started; `RunLost` là trạng thái cuối; lỗi `replay_unavailable` → mất run (kết nối vẫn thử vô hạn theo spec); cursor không lùi, `checked_add`.
- **T16b**: interrupt giữa run, `no_interrupt`, kill -9 và khởi động lại daemon, DB bền qua SIGTERM.

TL làm thay: Dev-2 (`crates/protocol`), Dev-4 (`crates/client/**`, `crates/storage`, `scripts/e2e-slice.sh`), Dev-3 (comment doc `crates/application/src/ports.rs`).
