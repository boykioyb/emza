# ADR-0022: Thread cha – thread con, tối đa 2 cấp

- **Status:** accepted (owner chọn "cách B", 2026-12-02, qua session cha thay TL). Phần giao diện bị [ADR-0027](ADR-0027-no-child-threads-in-ui.md) thay (2026-12-03): giao diện M2 không tạo thread con; wire, storage và client giữ nguyên.
- **Owner:** TL · người quyết: owner
- **Ngày:** 2026-12-02
- **Nguồn:** yêu cầu owner: tạo một thread (ví dụ "02-12-2026"), bên trong có nhiều thread con là các việc trong ngày; ở thread nào cũng chat được với bot. `quyet-dinh-session-cha.md` Lô 9.
- **Thay đổi:** `docs/architecture/domain.md` (dòng Group / Thread), `docs/delivery/runs/M2/break-task.md` (Hợp đồng chốt 8)
- **Số ADR:** 0018–0021 do kế hoạch run 2 giữ chỗ.

## Context
- Sidebar hiện là danh sách phẳng thread trong group. Owner muốn nhóm các việc theo ngày: một thread "cha" và nhiều thread "con" bên trong.
- Mỗi thread vốn đã có run, history và replay riêng (T16c). Chat nhiều thread không cần cơ chế mới ở runtime.
- Bot giả (mock) không dùng ngữ cảnh; ngữ cảnh chung giữa cha và con là việc của M3.

## Quyết định
1. **Hai cấp tối đa.** Thread con (`parent_id` khác null) phải có cha là thread gốc (`parent_id IS NULL`). Thread con không có con. Không cây sâu hơn.
2. **Cùng group.** Thread con cùng `group_id` với cha.
3. **Một lỗi, một câu.** Cha không tồn tại, cha là thread con, cha khác group, group không tồn tại, hoặc `parent_id` không phải id hợp lệ đều trả `invalid_request` với **cùng một** câu "invalid parent thread". Người gọi không biết quy tắc nào vi phạm (cùng tinh thần luật phạm vi của T16c: không có oracle).
4. **Chat độc lập.** Run, history, replay của mỗi thread như cũ. Không kế thừa ngữ cảnh.
5. **Hoạt động nổi lên.** Khi thread con có hoạt động (tạo, `run.start`, tin nhắn), `last_activity_ms` của cha = max(của cha, của con), trong cùng giao dịch. Thời gian không bao giờ lùi. TL nhau thì thread cha đứng trước con (rồi mới đến id) để ngày vừa làm việc nổi lên đầu cùng các việc của nó.
6. **DB tự giữ bất biến** bằng trigger (migration v3), không chỉ code: mọi người ghi vào DB đều bị chặn. Trigger `BEFORE INSERT` và `BEFORE UPDATE OF parent_id, group_id`:
   - cha phải tồn tại, là thread gốc và cùng group;
   - thread đang có con không thể trở thành con (tránh 3 cấp);
   - không tự làm cha của chính mình;
   - không đổi group của một thread nếu làm lệch group với cha hoặc con.
7. **Wire cộng thêm:** `thread.create{…, parent_id?}` và `ThreadSummary.parent_id?`, cả hai `skip_serializing_if = none`, nên mọi frame và fixture cũ giữ nguyên. `thread.list` trả phẳng cả gốc lẫn con kèm `parent_id`; client tự dựng cây; giới hạn và cách xếp cũ giữ.
8. **Daemon cũ.** Daemon chưa biết `parent_id` sẽ âm thầm tạo thread gốc và trả ack bình thường. Client so `thread.parent_id` trong ack với giá trị đã gửi; lệch thì trả lỗi `unsupported` ("the daemon does not support child threads"), không bao giờ coi là thành công.

## Schema (migration v3, trên v2 của T16c)
```sql
ALTER TABLE thread ADD COLUMN parent_id TEXT REFERENCES thread(id);
CREATE INDEX thread_by_parent ON thread(parent_id, last_activity_ms DESC, id);
CREATE TRIGGER thread_parent_insert BEFORE INSERT ON thread WHEN NEW.parent_id IS NOT NULL …;
CREATE TRIGGER thread_parent_update BEFORE UPDATE OF parent_id, group_id ON thread …;
-- down (v3 → v2)
DROP TRIGGER thread_parent_update; DROP TRIGGER thread_parent_insert;
DROP INDEX thread_by_parent; ALTER TABLE thread DROP COLUMN parent_id;
```
- **`DROP COLUMN` đã kiểm** với SQLite đi kèm rusqlite `=0.43.0` (bundled, **3.54.1**, hỗ trợ từ 3.35): chạy được cả khi cột có `REFERENCES` miễn là đã bỏ index và trigger dùng cột đó trước. Test: `rolling_back_v3_to_v2_…` (`crates/storage/tests/threads.rs`).
- **Rollback v3 → v2:** mọi thread con thành thread gốc (mất quan hệ cha–con, không mất thread); message và run giữ nguyên. Chỉ dùng khẩn cấp, sau khi sao lưu (`persistence.md`: không hứa down khi mất dữ liệu).
- **Đánh số.** Kế hoạch run 2 cũng đánh số migration từ v3; số cuối cùng chốt lúc merge theo quy tắc `schema_step` của run 2.

## Hệ quả
- (Bị ADR-0027 thay.) Sidebar (pha 2) dựng cây từ danh sách phẳng; chọn thread nào thì chat của thread đó; "Thread con mới" gọi `thread.create` với `parent_id`.
- Xóa thread chưa có (non-goal): chưa có luật "xóa cha thì con thế nào".
- Di chuyển thread giữa cha (re-parent) chưa có lệnh trên wire; DB cho phép hợp lệ (trigger) nhưng chưa có API.
- Rủi ro: client cũ (không biết `parent_id`) thấy thread con như thread gốc trong danh sách phẳng: chấp nhận, vì UI cũ không tạo được thread con.

## Evidence
`crates/storage/tests/threads.rs` (10 test: trigger, một lỗi một câu, hoạt động của cha, nguyên tử, v3 cài mới, v2 → v3, rollback, bước lỗi giữ v2, hòa nhau); `crates/protocol/tests/fixtures.rs` (`two_level_threads`); `crates/client/tests/client.rs` (daemon cũ → `unsupported`); `crates/transport/tests/uds.rs`; `apps/server` (`wiring::tests::t16c`).
