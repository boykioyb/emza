# ADR-0032: Solo leader và membership

- **Status:** proposed (chờ owner; mặc định Q6 và Q10 của `docs/delivery/runs/M3/plan.md` mục 10.2 áp dụng khi owner chưa trả lời: không gắn `project.vault_id` trong M3; cho đổi tên bot definition ở onboarding, tên mặc định lấy từ catalog). Chưa có dòng code nào theo ADR này.
- **Owner:** TL · người quyết: owner, qua session cha
- **Ngày:** 2026-12-03
- **Nguồn:** `docs/delivery/runs/M3/plan.md` mục 3 (M3-04), 5.4, 6.2, 8.1 (G3-8); `docs/architecture/domain.md`; task M3-T05, T06, T15, T26 trong `break-task.md`.
- **Thay một phần:** [ADR-0024](ADR-0024-project-minimal-in-m2.md): phần "Leader, membership, vault, quyền: vẫn M3" trở thành quyết định ở đây (Leader và membership; vault vẫn **không** ở M3, theo Q6). Các phần khác của ADR-0024 giữ nguyên.
- **Chấm dứt:** ngoại lệ tạm ở mục 8 của [ADR-0027](ADR-0027-no-child-threads-in-ui.md) (tên và avatar bot viết ở một chỗ trong `apps/desktop`, hết hạn khi M3 có Leader của project). Khi M3-T26 gộp, ngoại lệ đóng.
- **Liên quan:** [ADR-0029](ADR-0029-provider-session-pool.md), [ADR-0030](ADR-0030-sdk-additive-extension.md) (`native_session`), [ADR-0031](ADR-0031-account-profile-isolation.md), [ADR-0018](ADR-0018-schema-migration-conventions-run2.md) (quy ước migration).
- **Không đổi:** wire `project.*`, `group.*`, `thread.*` đang có; ý nghĩa của hàng "Leader nhận thread này" là quy ước hiển thị (ADR-0027 mục 7), chỉ nguồn dữ liệu đổi.

## Context
- `domain.md`: Primary Leader phải tham chiếu membership đang hoạt động của project; solo có một membership, không team; "Live definition references resolved to immutable run snapshot". M4 mới có team và nhiều membership.
- Hôm nay tên bot là hằng số `NAME = "Leader"` trong `apps/desktop/src/chat/bot.rs`, đọc ở `chat/view.rs`, `chat/head.rs` và câu trạng thái trống của shell. Luật dự án cấm hardcode role/provider/model.
- Project tối giản v4 (ADR-0024) chỉ có id, tên, giờ, hoạt động. Thread chưa có cột provider, account hay model. Daemon chọn một provider lúc khởi động (ADR-0029).
- Không Leader thì không biết chạy bằng provider nào, account nào, model nào.

## Phương án

| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | **`bot_definition` + `membership` + `project.primary_leader_membership_id`** ngay từ M3, chỉ dùng một membership | Đúng mô hình `domain.md`; M4 mở rộng mà không đổi nghĩa cột; run mang snapshot rõ ràng | Thêm hai bảng và dựng lại `project` ở M3 cho một bot |
| B | Cột `leader_provider`, `leader_account`, `leader_model` thẳng trên `project` | Một migration nhỏ | M4 phải đổi nghĩa hoặc bỏ cột; nhiều Leader hay handoff làm vỡ |
| C | Giữ hằng số trong code, chọn provider bằng env | Không migration | Không đạt G3-8 (không hằng số tên bot); không có chỗ gắn account |

## Quyết định
Chọn **A**.
1. **Bảng (đề xuất):**
   - `bot_definition(id, name, provider, default_model, avatar_key, version)`;
   - `membership(id, project_id, bot_definition_id, role, created_ms)`;
   - cột `project.primary_leader_membership_id`, nullable cho tới khi onboarding tạo.
   Một project solo có **một** membership role `leader`, **không** team. Ràng buộc: Primary Leader tham chiếu membership đang hoạt động của **chính project đó**; một project solo không có hai Leader.
2. **Account không nằm trong `bot_definition`** (account độc lập với bot, ADR-0031). Membership chọn account: cột `membership.account_id` (chốt ở lần tích hợp 20, mục 10). **Không** đặt token hay tham chiếu credential vào `bot_definition`.
3. **`thread_session(thread_id, membership_id, native_session, bound_ms)`**, index theo thread: giữ id native của phiên provider để resume (`SessionBound` của ADR-0030). Chưa cho phép hai dòng cùng (thread, membership).
4. **Snapshot bất biến của run:** mỗi run mang provider, account, model và tên bot **tại lúc chạy**. Đổi Leader hay đổi tên bot không viết lại lịch sử. Dạng lưu chốt ở lần tích hợp 20, mục 11.
5. **Không Leader thì thread không chạy;** UI dẫn tới onboarding. Gửi tin trong project không có Leader trả lỗi có kiểu, không đoán provider.
6. **Kênh `dev`/`test` seed một Leader dùng `mock`** để `scripts/dev-desktop.sh` và e2e vẫn chạy, ghi rõ trong dữ liệu và UI là seed. Kênh `stable` không seed Leader nào.
7. **UI đọc từ dữ liệu:** tên và avatar của tin bot và của hàng "Leader nhận thread này" lấy từ primary leader membership của project. Sau M3-T26, `rg` không thấy chữ "Leader" cứng trong `apps/desktop/src/chat/bot.rs` (G3-8). Chữ "Leader" như **vai** (role) và nhãn giao diện đi qua khóa localization ([ADR-0033](ADR-0033-localization.md)); tên mặc định của bot definition lấy từ catalog, không từ hằng số.
8. **Dữ liệu cũ:** project có sẵn nâng lên với `primary_leader_membership_id` null; không tự tạo Leader. Onboarding tạo bot definition, membership và gắn.
9. **M4 mở rộng** (team, nhiều membership, handoff) **không đổi nghĩa** các cột trên.

### Chốt ở lần tích hợp 20 (session cha, 2026-12-04)
Hai điểm mục 2 và 4 để mở, chốt trước khi code M3-T05/T06 để migration không phải viết lại.

10. **Liên kết membership → account.**
    - **Cột:** `membership.account_id TEXT NULL REFERENCES account(id)`, không cascade. `account` có từ M3-T04, trước M3-T05, nên khóa ngoại khai báo được ngay khi tạo bảng.
    - **Khi nào được null:** chỉ khi manifest của gói khai báo gói không cần account (mock, kênh `dev`/`test`). Gói cần account (`emza/claude-code`, `emza/codex`) mà `account_id` null thì:
      - `leader.set` từ chối bằng lỗi có kiểu `account_required`;
      - `run.start` cũng từ chối bằng `account_required` và không spawn. Lý do: spawn không có `CLAUDE_CONFIG_DIR`/`CODEX_HOME` thì CLI rơi về profile mặc định của chủ máy, tức credential thật và chi phí thật, trái ADR-0031 và cổng chi phí của owner. Cổng này nằm trong acceptance của M3-T05 và M3-T15, **phải có trước** khi gói provider thật được gộp.
    - **Gỡ account đang được membership dùng:** bị từ chối bằng lỗi có kiểu `account_in_use`. Gỡ account không ai dùng thì xóa bản ghi như ADR-0031 mục 8. Lịch sử run không mất vì snapshot (mục 11) lưu giá trị chứ không tham chiếu. Lỗi này xuất hiện trên wire ở M3-T11.
    - **Model:** M3 lấy `bot_definition.default_model`; membership chưa có cột ghi đè model (M4 nếu cần).
11. **Snapshot của run: bảng riêng, lưu giá trị.**
    - **Bảng:** `run_snapshot(run_id TEXT PRIMARY KEY REFERENCES run(id), package_id TEXT NOT NULL, package_version TEXT, account_id TEXT, model_id TEXT, bot_name TEXT NOT NULL, membership_id TEXT, created_ms INTEGER NOT NULL) STRICT`.
    - **Không khóa ngoại tới `account`, `membership`, `bot_definition`:** snapshot giữ giá trị lúc chạy, nên đổi hay gỡ các hàng đó không chạm lịch sử. `account_id` và `membership_id` chỉ là giá trị để tra cứu; tra không ra thì UI hiện "đã gỡ".
    - **Không lưu nhãn account.** Nhãn là chữ người dùng gõ, có thể chứa email. UI cần nhãn thì tra theo `account_id`, gỡ rồi thì hiện "đã gỡ". Nhờ vậy bảng này không có gì phải qua bộ redact (M3-T09).
    - **Bất biến:** trigger `BEFORE UPDATE ON run_snapshot` dừng bằng `RAISE(ABORT)`. Không có trigger chặn DELETE, để đường xóa thread sau này vẫn dọn được.
    - **Tùy chọn ở tầng storage:** run không có hàng snapshot là run cũ (trước migration) hay run do test chèn thẳng, và UI hiện **Unknown**. Runtime **bắt buộc** ghi snapshot trong cùng transaction tạo run từ M3-T15. Nhờ vậy test cũ của `RunService` và storage vẫn xanh (sàn gate ADR-0028 mục 2).
    - **Xóa thread:** hiện chưa có lệnh xóa thread (kiểm lúc chốt: không có `DELETE FROM run` trong `crates/storage`), và `run.thread_id` của v1 không cascade. Khi có đường xóa thread, nó phải xóa `thread_session` và `run_snapshot` cùng transaction, kèm test. M3-T06 không thêm lệnh xóa.
12. **Số migration:** dự kiến v11 account (M3-T04), v12 leader (M3-T05), v13 `thread_session` cùng `run_snapshot` (M3-T06). Các số này **chưa chính thức** cho tới khi v10 của run 2 gộp và R2-44 xác nhận không cần bước schema. Số thật cấp lúc gộp, theo luật một người ghi storage.

## Hệ quả
- **Migration** (v11 trở đi, **số cấp lúc gộp**, tuần tự; mỗi bước kèm test `persistence.md` trong cùng commit, ADR-0028 mục 3):
  - M3-T05: `bot_definition`, `membership`, `project.primary_leader_membership_id`. SQLite không thêm FK vào bảng có sẵn nên có thể dựng lại `project` như v4, dùng bộ chạy `rebuilds_tables` (ADR-0024 mục 4). Task này chỉ gộp sau M3-T04 (account) giữ số liền trước.
  - M3-T06: `thread_session` và `run_snapshot` (mục 11).
  - Một chiều với binary cũ như v4 (ADR-0024 mục 12): chủ máy chép `~/.emza/emza.sqlite` trước lần đầu chạy build có migration mới.
- **Wire:** lệnh đọc, tạo Leader và bot definition ở M3-T11, kèm fixture round-trip cùng commit.
- **Code:** `crates/application/src/leader.rs` (mới), `crates/storage`, runtime chọn session theo Leader (M3-T15), UI (M3-T26).
- **ADR cũ:** thêm dòng "xem ADR-0032" vào status của ADR-0024 và ADR-0027.
- **Test:** nâng từ DB có dữ liệu; khóa ngoại đúng; project cũ có `primary_leader` null; một project solo không hai Leader; test cũ cấm chữ "Leader" ở thread trống (`t14_s3_10`) đã viết lại ở ADR-0027, nay đọc tên từ dữ liệu.
- **Non-goals:** team, bot definition dùng lại giữa project, nhiều Leader, handoff (M4); gắn vault vào project (Q6); quyền theo membership.

## Rollback
Trước khi có dữ liệu thật: revert M3-T05/T06/T15/T26 và đặt lại hằng số tên bot; các bảng mới không có ai đọc. Migration là một chiều với binary cũ (như ADR-0024 mục 12), nên rollback dữ liệu dựa vào bản chép DB của chủ máy chứ không vào bước `down`. Có `down` hay không do M3-T05 quyết.

## Chưa biết
- ~~Nơi lưu liên kết membership → account và dạng bảng snapshot của run~~: chốt ở mục 10 và 11 (lần tích hợp 20).
- Có cần dựng lại `project` hay chỉ `ALTER TABLE ADD COLUMN` (SQLite không thêm FK vào bảng sẵn có): chốt ở M3-T05 sau khi đọc bộ chạy `rebuilds_tables`.
- Q10: có cho đổi tên hiển thị của Leader ở M3 hay để M4: mặc định cho đổi; owner chưa trả lời.
- Q9: bảng câu chữ Lô 13 (tên project mặc định "Emza", nhãn) chưa được duyệt (ADR-0024 mục 5).
- Số migration thật: phụ thuộc run 2 (R2-21 v8, R2-42 v9, R2-32 v10) có gộp hết không.
