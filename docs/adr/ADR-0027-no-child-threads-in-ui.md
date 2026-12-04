# ADR-0027: Giao diện M2 không tạo thread con; hàng Leader ở đầu thread

- **Status:** accepted (owner chốt 2026-12-03: "Đồng ý cả hai") · mục 8: xem [ADR-0032](ADR-0032-solo-leader-membership.md) (đề xuất chấm dứt ngoại lệ tạm)
- **Owner:** TL · người quyết: owner, qua session cha
- **Ngày:** 2026-12-03
- **Nguồn:**
  - Owner: "chính ra tôi thấy các tầng thread con là hơi thừa rồi đó vì đã có tầng group -> thread rồi, tôi có thể tạo group theo ngày được mà? với lại khi tôi tạo thread mới thì bản chất là có botlead nhận việc luôn mà thì sao không hiển thị ảnh avatar giống như này luôn?"
  - `quyet-dinh-session-cha.md`, "Lô 22".
- **Thay:** phần giao diện của [ADR-0022](ADR-0022-two-level-threads.md): dòng đầu mục "Hệ quả" và mục 7 của hợp đồng chốt 8 (`break-task.md`).
- **Không đổi:**
  - wire (`thread.create{parent_id?}`, `ThreadSummary.parent_id?`, `thread.list` theo `kind`);
  - storage v3 và trigger;
  - `Client::create_thread_in(group, Some(parent), title)`;
  - hợp đồng 10 (feed chỉ liệt kê thread gốc).

## Context
- ADR-0022 có là vì owner muốn một thread theo ngày (ví dụ "02-12-2026") chứa các việc trong ngày làm thread con. Requirements và các milestone không cần thread con. Việc Leader giao việc ở M3 là cơ chế khác.
- Từ ADR-0023 và ADR-0024 group đặt tên tự do, nên một group theo ngày làm được việc của thread ngày. Owner thấy tầng thread con là thừa.
- **Thread con đang có ở đâu:**
  - DB thật của owner (`~/.emza/emza.sqlite`) ở `user_version` 1, sửa lần cuối 01/12, trước v3: không có thread con.
  - `scripts/dev-desktop.sh` dùng thư mục `mktemp` cho mỗi lần chạy; kịch bản demo của mock không tạo thread con.
  - Thread con chỉ có trong DB tạm của các lần chạy đó, trong test và e2e, và khi một client gửi `parent_id` qua wire.
- **Tên bot:** tin của bot hiện ghi tên "Leader", viết cứng trong `apps/desktop/src/chat/view.rs`. M2 không có Leader thật: ADR-0024 để Leader, membership và vault ở M3. Luật dự án cấm hardcode role.

## Phương án

| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Ẩn chỗ tạo và chỗ đếm thread con trong giao diện; giữ DB, wire, client; thread gốc đã có thread con vẫn hiện liên kết của chúng | Không sửa daemon, không migration; bật lại bằng một revert; không thread nào mất đường vào | Còn giữ mã hiện liên kết thread con cho dữ liệu cũ |
| B | Đưa thread con vào feed như thread thường | Một kiểu thread duy nhất trên màn | Đổi SQL của feed (đang dùng partial index `thread_roots_by_created`), đổi hợp đồng 10 và đếm của `group.list`, thêm index không partial (một bước migration) cho dữ liệu owner không có |
| C | Xóa cột `parent_id` bằng migration | Mã gọn nhất | Một chiều; đụng wire, client, e2e; mất đường quay lại |

**Chọn A.** Session cha đã nói với owner rằng thread con có sẵn sẽ "hiện như thread thường trong feed" (B). Owner được báo lại rằng A cũng giữ đường vào cho thread con, nhưng ở thread cha chứ không ở feed, và lý do.

## Quyết định
1. **Giao diện không tạo thread con nữa.** Bỏ:
   - nút "Thread con" trên thanh trên;
   - hộp thoại "+ Thread con" (`Dialog::NewChild`, `begin_child`, `dialogs::open_child`);
   - chế độ `child` của `slice_playback`.
2. **Không đếm thread con trên màn.** Bỏ "N thread con" ở hàng feed, ở nhãn truy cập của hàng feed, và ở dòng phụ của đầu thread.
3. **Thread con có sẵn vẫn mở được.** Thread gốc đã có thread con thì dòng thời gian vẫn có liên kết thread con như Lô 21 (liên kết phẳng, mỗi thread con một dòng), chỉ đọc. Feed vẫn chỉ liệt kê thread gốc.
4. **Phần dưới giao diện giữ nguyên:** wire, storage v3, trigger, client, e2e. Daemon vẫn nhận `parent_id` từ client khác. Bật lại tạo thread con là revert các commit giao diện của Lô 22.
5. **Ngày nằm ở group.** "Group mới" điền sẵn ngày hôm nay `dd-mm-yyyy` (`workspace/today.rs`), chọn sẵn để gõ là thay. "Thread mới" để trống.
6. **Hàng Leader ở đầu mọi thread,** ngay sau dòng sự kiện "Bạn tạo thread này…":
   - avatar của bot (cỡ 28, cùng huy hiệu và màu với tin của bot) trong cột avatar;
   - chữ "**Leader** nhận thread này": tên 14/600 màu `text-strong`, phần sau 14 màu `text-base`;
   - không có giờ riêng: giờ đã ở dòng sự kiện ngay trên;
   - có ở thread trống lẫn thread đã có tin; không nhận focus; nhãn truy cập "Leader nhận thread này".
7. **Hàng Leader là quy ước hiển thị, không phải dữ liệu.**
   - M2 có đúng một bot trả lời mọi thread. Hàng này nói bot đó là ai.
   - DB không lưu sự kiện "nhận việc" và hàng này không được viết như thể có.
   - Ở M3, tên và avatar lấy từ primary leader membership của project (`domain.md`).
8. **Tên và avatar bot ở một chỗ** trong `apps/desktop`. Tin của bot và hàng Leader cùng đọc chỗ đó; không chỗ nào khác viết chữ "Leader".
   - Đây là **ngoại lệ tạm** của luật "không hardcode role": M2 chưa có nguồn dữ liệu nào cho tên bot.
   - Ngoại lệ hết hạn khi M3 có Leader của project.

## Hệ quả
- **Test:**
  - `t14_s3_10_an_empty_thread_shows_the_composer_and_nothing_invented` đang cấm chữ "Leader" trong thread trống. Viết lại theo quyết định 6, không xóa:
    - thread trống có đúng một hàng Leader;
    - vẫn không có số đo run, token hay nút copy bịa ra.
  - Test và mutant của liên kết thread con (Lô 21) giữ cho trường hợp dữ liệu cũ ở quyết định 3. Test của nút và hộp thoại "Thread con" đổi thành test khẳng định chúng không còn.
- **Mẫu:** `docs/ui/mockups/owner-1x/` vẽ lại màn 1 (group theo ngày, thread trống có hàng Leader) và màn 2 (không thread con).
- **Rủi ro:**
  - Một client khác vẫn tạo được thread con qua wire. Giao diện vẫn mở được chúng qua thread cha, nhưng không đếm.
  - Nếu sau này cần thread con trong feed thì làm theo phương án B, kèm index.

## Rollback
Revert các commit giao diện của Lô 22. Không có bước dữ liệu.

## Evidence
Lô 22 (làn UI, T47, nhánh `m2/ui-no-child-threads`): [evidence/no-child-threads](../delivery/runs/M2/evidence/no-child-threads/README.md): snap ở 1x sáng 1108×716 theo mẫu, test viết lại của `t14_s3_10`, test cho thread cha có thread con từ dữ liệu cũ, mutation L22 17/17 và L21 19/19.
