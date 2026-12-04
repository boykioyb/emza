# ADR-0029: Mô hình session provider: pool session theo (gói, account)

- **Status:** proposed (chờ owner; mặc định Q11 của `docs/delivery/runs/M3/plan.md` mục 10.2 áp dụng khi owner chưa trả lời: trần 4 session đồng thời, PROVISIONAL). Chưa có dòng code nào theo ADR này.
- **Owner:** TL · người quyết: owner, qua session cha
- **Ngày:** 2026-12-03
- **Nguồn:** `docs/delivery/runs/M3/plan.md` mục 3.1, 5.1, 10.2 (Q11), 10.1 (R7, R8); task M3-T01 trong `break-task.md`.
- **Liên quan:** [ADR-0008](ADR-0008-plugin-isolation-wasm-vs-process.md) (plugin là process), [ADR-0013](ADR-0013-cloud-cost-account-terms.md) (pooling account tắt), [ADR-0019](ADR-0019-daemon-exit-codes-and-lifecycle.md) (health `provider`, mã thoát), [ADR-0021](ADR-0021-package-registry-and-manifest.md) (chọn gói qua registry), [ADR-0030](ADR-0030-sdk-additive-extension.md), [ADR-0031](ADR-0031-account-profile-isolation.md), [ADR-0032](ADR-0032-solo-leader-membership.md).
- **Không đổi:** một daemon, một socket, một writer SQLite; hợp đồng wire của run (`run.start`, `run.interrupt`, event); `SDK_PROTOCOL_VERSION`; kill nhóm tiến trình con (T05-F01).

## Context
- Hôm nay `RunService` giữ "one provider session with one active run and a bounded FIFO" (`crates/runtime/src/service.rs`). Provider chọn lúc khởi động bằng `EMZA_PROVIDER` và `EMZA_PROVIDER_PROGRAM` (`apps/server/src/wiring.rs`). Thread chưa có cột provider, account hay model.
- M3 cần: account độc lập với bot (`domain.md`, `providers-context.md`); Leader của project quyết định provider và account; hai account cùng provider không lẫn env và profile (G3-3). Một session cố định không diễn đạt được điều đó.
- Ràng buộc đã có: một writer SQLite (`persistence.md`); ADR-0013 mục 2 tắt pooling/routing tự động giữa các account (chỉ chọn thủ công); health `provider=up|down|unknown` của ADR-0019 hiện là một giá trị cho cả daemon.
- Chưa có số đo nào về tải của CLI thật: số session đồng thời an toàn trên một máy là **Unknown**.

## Phương án

| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | **Pool session theo (gói, account)** trong một daemon. `RunService` giữ một hàng đợi có trần cho mỗi session; Leader (qua membership) quyết định session | Một daemon, một DB, một socket; khớp "account độc lập với bot"; giữ nguyên supervisor và lifeline của R2-12 | Sửa `RunService` (vùng đã ổn định, rủi ro hồi quy R7); phải giữ một hạn mức đồng thời tổng; health phải báo theo session |
| B | Một daemon cho mỗi account | Không đổi runtime | Nhiều socket và DB lock; supervisor nhân đôi; trái "một writer SQLite" |
| C | Giữ một session, đổi provider bằng restart daemon | Không code | Mất run đang chạy; không đạt "disconnect UI preserves run" khi đổi account |

## Quyết định
Chọn **A**.
1. **Khóa session** là cặp `(package_id, account_id)`. `account_id` vắng với provider không cần account (mock ở kênh `dev`/`test`); khi đó khóa là `(package_id, none)`.
2. **Session sinh theo nhu cầu** khi run đầu tiên của cặp đó tới, và đóng khi rảnh quá hạn (hạn: PROVISIONAL, đo ở pha test). Spawn dùng env theo account của [ADR-0031](ADR-0031-account-profile-isolation.md).
3. **Một session chạy tối đa một run tại một thời điểm** (giữ hành vi hiện có của từng session). Run thứ hai cùng session xếp vào **hàng đợi FIFO có trần theo session**; đầy thì từ chối bằng lỗi retryable, không chặn cả daemon.
4. **Trần session đồng thời toàn daemon: 4 (PROVISIONAL).** Vượt trần thì run xếp hàng chờ có trần, không spawn thêm. Số 4 là mặc định của Q11, không có căn cứ đo; pha test đo lại và có thể đổi mà không cần ADR mới (chỉ cập nhật số ở đây).
5. **Health `provider` theo từng session.** `system.health` (ADR-0019) giữ trường `provider` tổng hợp (`up` nếu mọi session sống `up`, `down` nếu có session đã chết hoặc vi phạm giao thức quá hạn, `unknown` nếu chưa có session nào), và thêm số session đang sống và tổng độ sâu hàng đợi. Chi tiết theo session chỉ có mã trạng thái và id rút gọn, **không** tên account, đường dẫn hay env (giữ trần 1 KiB `HEALTH_MAX_BYTES`). Thay đổi này là additive trên hợp đồng 13; nếu vượt trần 1 KiB thì phần chi tiết đi qua lệnh riêng, ghi lại ở ADR-0019. **Chốt ở lần tích hợp 20:** danh sách chi tiết nằm ngay trong `system.health`, không thêm lệnh riêng. Danh sách có trần số dòng, và có trường `omitted` đếm số session bị cắt (trần PROVISIONAL bằng trần session đồng thời; đổi trần session thì đổi trần này). Mỗi dòng chỉ có id rút gọn và mã trạng thái. Test kích thước dựng health ở số dòng tối đa, id dài nhất, mọi trường có mặt, và khẳng định bản mã hóa ≤ `HEALTH_MAX_BYTES`.
6. **Lỗi một session không hạ daemon**: crash, timeout hay event sai giao thức làm fail run của session đó và đánh dấu session `down`; session khác chạy tiếp. Quy tắc "provider down kéo dài quá hạn thì supervisor restart" của ADR-0019 áp cho trường hợp **mọi** session dùng được đều down, không phải một session.
7. **Không routing tự động giữa account** (ADR-0013 mục 2): Leader gắn một account cụ thể; hết quota thì báo lỗi có kiểu, không tự chuyển sang account khác.
8. **Tiến trình mồ côi khi daemon chết** (SIGKILL cùng provider có tiến trình cháu) và **respawn provider trong tiến trình** chưa có; thuộc M3-T08 dựa lifeline của R2-12. ADR này không tuyên bố đã giải.

## Hệ quả
- **Code:** M3-T07 (pool trong `crates/runtime`, `apps/server/src/wiring.rs`), M3-T08 (vòng đời), M3-T15 (Leader quyết session). Task phải giữ mọi test cũ của `RunService` xanh (sàn gate ADR-0028 mục 2) và chạy mutation `crates/runtime` ở pha test.
- **Migration:** không có bước riêng cho ADR này. Cột `native_session` theo thread đi cùng `thread_session` của [ADR-0032](ADR-0032-solo-leader-membership.md) (v11 trở đi, số cấp lúc gộp; mỗi bước kèm test `persistence.md` cùng commit).
- **Wire:** thêm trường health additive (hợp đồng 13), kèm fixture round-trip cùng commit.
- **Rủi ro:** R7 (hồi quy `RunService`), R8 (tiến trình rác, tốn tiền nếu CLI thật chạy tiếp). Giảm thiểu như plan mục 10.1.
- **Non-goals:** pool nhiều worker song song trong cùng một session (M4); routing hay cân tải account; quota hard cap.

## Rollback
Trần session đồng thời đặt về 1 và khóa session cố định `(gói cấu hình, none)` đưa hành vi về như run 1 mà không đổi dữ liệu. Revert các commit M3-T07 và M3-T08 là bước cuối; DB không phụ thuộc pool.

## Chưa biết
- Số session đồng thời an toàn của máy owner: 4 chỉ là mặc định, **chưa đo**.
- Hạn rảnh để đóng session, và chi phí khởi động CLI mỗi lần spawn: chưa đo.
- Tiến trình cháu của CLI thật khi daemon bị SIGKILL, và respawn trong tiến trình: chưa kiểm với CLI thật (đã ghi ở `run2/plan.md`).
- Chi tiết health theo session có vừa 1 KiB hay không: chưa thử. Ước lượng: 4 dòng, mỗi dòng dưới 60 byte. Test kích thước ở M3-T07 là bằng chứng (mục 5).
- CLI thật (Claude Code, Codex app-server) có chạy được nhiều tiến trình đồng thời trên cùng máy mà không đụng khóa file nội bộ hay không: Unknown.
- Kênh `stable` chọn gói qua registry (R2-44) hay `EMZA_PROVIDER`: đang chờ Q4 và R2-44.
