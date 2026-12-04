# ADR-0023: Bố cục group feed và wire `group.list`

- **Status:** accepted; **mục 1 bị [ADR-0024](ADR-0024-project-minimal-in-m2.md) thay** (có project thật từ M2), các mục còn lại giữ nguyên; (owner chốt bố cục kiểu MausBot 2026-12-02, qua session cha thay TL); wire và daemon đã làm (làn backend), UI chưa
- **Owner:** TL · người quyết: owner
- **Ngày:** 2026-12-02
- **Nguồn:** `quyet-dinh-session-cha.md` Lô 12 (thay Lô 10.3 và 11.2). Hợp đồng chốt 10 trong `docs/delivery/runs/M2/break-task.md`.
- **Thay đổi:** `docs/architecture/domain.md` (dòng Group / Thread), `docs/architecture/dependency-graph.md` (cạnh ngoài `emza-server → unicode-normalization`).
- **Liên quan:** ADR-0022 (thread 2 cấp, dữ liệu giữ nguyên); hợp đồng chốt 9 (phân trang `thread.list`).

## Context
- Owner chốt bố cục: sidebar liệt kê **project**; màn hình chính là **feed các thread gốc dạng thẻ**; mở thread thì thay màn hình chính, thẻ thread con xen trong dòng chat của thread cha. Sidebar dạng cây (Lô 10.3) bị hủy.
- M2 chưa có thực thể Project. Dữ liệu hiện có: `grp(id, title, created_ms)`, `thread(…, parent_id)`.
- Muốn dựng sidebar và feed cần: danh sách group kèm hoạt động và số thread; thread gốc của một group; thread con của một thread gốc; mỗi thẻ có số run, số con, trạng thái run cuối.

## Quyết định
1. **Mỗi group đứng thay một project cho tới M3.** Khi M3 có Project, mỗi project có một group mặc định và các group hiện có được gán vào đó; wire `group.*` giữ nguyên nghĩa "đơn vị ở sidebar". Không thêm bảng hay cột Project ở M2.
2. **Ba lệnh wire, cộng thêm, `skip_serializing_if = none`:**
   - `group.list{before?, limit?}` → `groups: [GroupSummary]` + `next_before`;
   - `group.create{title}` → `group: GroupSummary`;
   - `thread.list` thêm `kind` (`all` mặc định, `roots`, `children`) và `parent_id`; ack của `roots`/`children` có `list_kind`.
3. **Vì sao `kind` + echo, không phải hai lệnh mới (`thread.roots`, `thread.children`).** Spec của làn yêu cầu thêm chế độ cho `thread.list`; chung một chỗ cho `before`/`limit`, ngân sách khung và lỗi. Rủi ro của cách này: daemon cũ **bỏ qua** `kind` và trả danh sách phẳng cũ, một ack hoàn toàn hợp lệ. Cách chặn: daemon mới luôn echo `list_kind` cho hai chế độ mới; client coi ack của yêu cầu `roots`/`children` mà **không** echo đúng loại là `unsupported` (kể cả danh sách rỗng). `group.*` thì khác: daemon cũ trả `invalid_request` "unknown command type" (có sẵn), client đổi đúng câu đó thành `unsupported`; từ chối nội dung của daemon mới ("invalid group title", "invalid cursor") giữ nguyên.
4. **Tổ hợp sai là một câu.** Thiếu `group_id` ở `roots`, thiếu `parent_id` ở `children`, `parent_id` ở `all`/`roots`, `kind` lạ, group hoặc cha không tồn tại, cha là thread con, `group_id` khác group của cha: cùng `invalid_request` "invalid list request". Group không tồn tại ở `roots` cũng là lỗi (không phải danh sách rỗng): đối xứng với cha lạ ở `children`, và cho UI biết danh sách group của nó đã cũ. Chế độ `all` giữ nguyên (group lạ vẫn ra danh sách rỗng).
5. **Thứ tự và cursor.**
   - Group: `last_activity` giảm dần (hoạt động mới nhất của thread trong group; `created_ms` nếu chưa có thread), rồi `id` tăng. Cursor `<activity_ms>:<group_id>` là **vị trí** (khóa sắp xếp đầy đủ), như hợp đồng 9: group nhảy lên trong lúc lấy trang có thể bị bỏ sót, không bao giờ lặp.
   - Feed (`roots`, `children`): `created_ms` giảm dần, rồi `id` **giảm dần** (đúng nghịch đảo thứ tự feed hiển thị, cũ ở trên, như `thread.history` của T16c). Cursor `<created_ms>:<thread_id>`. Giờ tạo không đổi nên không có thread nào nhảy qua cursor; cursor được kiểm cả giờ tạo, nên thread thật mà giờ tạo sai cũng là cursor lạ.
   - Cursor sai (không đọc được, không chỉ thread/group nào của danh sách này, thread của group khác, sai loại gốc/con, hoặc là cursor của danh sách khác): cùng "invalid cursor". Cursor của danh sách phẳng (ba phần) không đọc được thành cursor feed/group (hai phần) và ngược lại.
6. **Trường thẻ của `ThreadSummary`** (`created_at`, `last_activity_at`, `run_count`, `child_count`, `last_run_state`, đều tùy chọn): chỉ có ở `roots`/`children` và ở ack `thread.create`. **Chế độ `all` không điền** để khung của nó giữ cỡ mà client cũ được viết cho: thêm ~120 byte một thread (tính ra, chưa đo) sẽ làm một danh sách ~200 thread, từng vừa một khung, bị cắt thành hai trang, và client cũ bỏ qua `next_before` nên mất thread im lặng. `None` là "chưa nói", không phải 0.
7. **`GroupSummary`:** `group_id, title, created_at, last_activity_at, thread_count` (chỉ thread gốc), `latest_thread_title?` (tiêu đề thread gốc có hoạt động mới nhất; hoạt động của con kéo cha lên nên đó luôn là thread gốc).
8. **`group.create`.** Daemon sinh `group_id` = `g-<32 hex>` (cùng cách với thread). Tiêu đề được chuẩn hóa **NFC ở daemon** rồi mới kiểm: không rỗng sau `trim`, không quá `MAX_TITLE_BYTES` (512) **tính theo dạng NFC** (NFC có thể dài hơn hoặc ngắn hơn bản gốc). Mọi lý do từ chối là cùng "invalid group title". Chuẩn hóa thay vì từ chối: bàn phím và IME khác nhau gửi NFD, từ chối sẽ chỉ đẩy lỗi về người dùng; ack trả đúng thứ đã lưu. Tiêu đề không duy nhất. **Tiêu đề thread của `thread.create` cũng được chuẩn hóa NFC ở daemon theo cùng quy tắc** (đề nghị của session cha để đồng bộ với group; trước đó chỉ desktop NFC khi gửi): lưu, đo giới hạn 512 byte và echo đều ở dạng NFC, một câu lỗi "invalid thread title" như cũ. Cái giá: **cạnh ngoài mới `emza-server → unicode-normalization`** (đã là dependency workspace, desktop đang dùng; không thêm package, `Cargo.lock` thêm một dòng), ghi vào allowlist `dependency-graph.md`, `check-architecture` exit 0.
9. **`thread.create` với group chưa có vẫn tạo group** (đặt tiêu đề bằng chính id), vì bootstrap "general" của desktop dựa vào đó. Khác với thread con: không bao giờ tạo group (ADR-0022).
10. **Giới hạn trang:** `group.list` mặc định 100, tối đa 256; feed mặc định 50, tối đa 256; `thread.list` `all` vẫn 256/256 (hợp đồng 9). Khung 64 KiB cắt theo byte như `thread.history`, một bộ chung cho cả ba (`server/paging.rs`).
11. **Hiệu năng, không index.** Quy tắc đặt **trước khi đo**: trang nào của bốn hình dạng dưới đây quá 10 ms (release, 20 000 thread) thì thêm index và migration v4. Đo: `group.list` (201 group, 45 000 thread): 2,2 ms một trang, chậm nhất 4,6 ms; roots của một group có 20 000 thread gốc: 2,5 ms, chậm nhất 8,9 ms trong lần ghi ở `measure.log` (một trang lạc trong 401, trung bình vẫn 2,5 ms) và 2,8 đến 2,9 ms trong ba lần chạy lại ở `measure-repeat.log`; children của một cha có 5 000 con: 0,57 ms, chậm nhất 0,65 ms (số của hai log đó, ở `d0a9b85`). Có lần một trang vọt gần ngưỡng, nên biên an toàn mỏng hơn mức 2,5 ms trung bình gợi ý; thống kê theo dòng (đếm run, đếm con, trạng thái run cuối) dùng index `run_by_thread`, `thread_by_parent`, `run_by_thread_created` có sẵn. Cả bốn dưới ngưỡng nên **không có migration v4**; kế hoạch truy vấn của roots vẫn là `SEARCH thread USING INDEX thread_by_group` rồi `TEMP B-TREE`: thời gian tăng tuyến tính theo số thread gốc của **một** group (20 000 gốc là kịch bản xấu), nên index `(group_id, created_ms DESC, id DESC) WHERE parent_id IS NULL` là việc đầu tiên nếu một group vượt xa mức đó.

## Phương án đã bỏ
- **Hai lệnh `thread.roots` / `thread.children`:** an toàn hơn với daemon cũ (lỗi tự nhiên), nhưng lệch yêu cầu "thêm chế độ cho `thread.list`" và nhân đôi mã phân trang. Echo `list_kind` cho cùng độ an toàn.
- **Cursor chỉ là id:** tra lại khóa sắp xếp hiện tại làm cursor nhảy theo hoạt động (xem hợp đồng 9). Không dùng.
- **Điền trường thẻ ở cả `all`:** xem mục 6.
- **Từ chối tiêu đề không NFC:** xem mục 8.
- **Đưa `group.*` sang enum lệnh riêng:** mock transport của desktop đã bắt mọi lệnh `thread.*` qua `send_thread`; để chung enum thì test UI thấy luôn lệnh nhóm. Cái giá: thêm biến thể làm vỡ một `match` đầy đủ trong test desktop (đã thêm một nhánh).

## Hệ quả
- Làn UI dựng sidebar bằng `group.list`, feed bằng `kind: roots`, thẻ con trong chat bằng `kind: children`; thẻ mới lấy từ ack `thread.create`.
- Xóa group, đổi tên group, di chuyển thread giữa group: chưa có (non-goal).
- Con có thể đến mà cha không có trong tập đã nạp chỉ còn ở danh sách phẳng (hợp đồng 9); feed `roots` không có con, `children` có cha chỉ định rõ.
- Khi M3 thêm Project: `group.list` có thể lọc theo project mà không đổi nghĩa các trường; `GroupSummary` chỉ thêm trường tùy chọn.

## Evidence
`docs/delivery/runs/M2/evidence/group-feed-wire/` (README ánh xạ yêu cầu → test, log các cổng, đột biến, số đo).
