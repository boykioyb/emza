# Mẫu màn thread ở đúng màn của owner (2026-12-03)

Owner chê bản hiện tại "xấu tệ… không modern" và thread trống "nhìn cứ trống trống". Mẫu này vẽ lại màn thread ở đúng điều kiện owner dùng rồi mới làm trên Rune.

Owner đã duyệt:
- **Một khuôn chung cho mọi thread** ("sử dụng chung 1 form dạng này").
- **Neo top** ("tôi muốn neo top cơ").
- **Composer ghim đáy** ("composer mặc định phải ở dưới bottom").
- **Bỏ thread con khỏi giao diện, group theo ngày thay thread theo ngày** (2026-12-03: "các tầng thread con là hơi thừa rồi đó vì đã có tầng group -> thread rồi, tôi có thể tạo group theo ngày được mà?"; chốt "Đồng ý cả hai"). [ADR-0027](../../../adr/ADR-0027-no-child-threads-in-ui.md).
- **Hàng Leader ở đầu thread** (cùng tin nhắn đó: "khi tôi tạo thread mới thì bản chất là có botlead nhận việc luôn mà thì sao không hiển thị ảnh avatar"). ADR-0027.
- **Tệp đính kèm xếp ngang, viền xám nhạt** (2026-12-03: owner xem ảnh chip Lô 18 mỗi chip một dòng, viền màu theo trạng thái, chọn "Đổi sang xếp ngang"). Màn 3, mục "Tệp đính kèm" bên dưới.

Hai điều duyệt trước đó nay chỉ còn áp cho thread con có sẵn từ dữ liệu cũ (mục 3 bên dưới):
- thread con như chỉ báo trả lời của Slack, không viền ("bỏ border đi cho đẹp, làm giống như slack ý");
- thread con xếp dọc dạng danh sách ("thread con xuống dòng dạng danh sách thì đẹp hơn").

## File
| File | Là gì |
|---|---|
| [emza-mau-1x.html](emza-mau-1x.html) | Dev-7 mẫu đã dựng, mở thẳng bằng trình duyệt. Font và ảnh nhúng sẵn. Bấm "Kích thước thật (1x)" để xem đúng cỡ. |
| [src.html](src.html) | Nguồn của trang. Chỗ font và ảnh để trống (`__INTER__`, `__PLEX__`, `__BEFORE__`). |
| [build.py](build.py) | `python3 -I build.py [FONT_DIR]` dựng lại trang từ nguồn. Mặc định lấy font từ checkout Rune rev `71add23`. |
| [hien-tai.png](hien-tai.png) | Ảnh màn hiện tại owner gửi, đặt cạnh mẫu để so. |

## Điều kiện
- Cửa sổ 1108×716, giao diện sáng, màn 1x.
- Chỉ dùng thứ Rune có:
  - token sáng của `rune-theme-opencode` (`themes/opencode/assets/theme.json`, MIT);
  - font InterVariable và IBM Plex Mono (OFL) của theme đó.
- **Màu huy hiệu trong mẫu chỉ để minh hoạ;** màu trong code (`5bc7c22`, token `v2-avatar-*`) là chuẩn.
- **Chữ mẫu** (tên group, nội dung tin) là dữ liệu giả, trừ màn 1, chép đúng dữ liệu trong ảnh owner.

## Khuôn chung của màn thread
Từ trên xuống, giống nhau cho thread trống và thread dài:

1. **Thanh trên, cao 44:**
   - bên trái là breadcrumb, gồm huy hiệu và tên dự án, rồi huy hiệu và tên group;
   - bên phải chỉ có nút icon Inspector. Nút "↳ Thread con" đã bỏ (ADR-0027).
2. **Đầu thread:**
   - tiêu đề 22/28, đậm 650;
   - dòng phụ 13 px màu `text-base`:
     - thread trống: "Trong 03-12-2026 · chưa có tin";
     - thread có tin: "Trong Thiết kế shell · 3 tin · cập nhật 09:04";
     - không đếm thread con (ADR-0027).
3. **Dòng thời gian, theo thứ tự thời gian:**
   - **Dòng sự kiện mở đầu** "Bạn tạo thread này hôm nay lúc 14:02":
     - chữ 13/20 màu `text-base`, không phải avatar;
     - icon 14 nằm trong cột 28 của avatar.
   - **Hàng Leader** ngay sau dòng sự kiện, ở mọi thread, trống hay có tin (ADR-0027):
     - avatar của bot cỡ 28 (cùng huy hiệu, màu và chữ cái với tin của bot) trong cột avatar;
     - "**Leader** nhận thread này": tên 14/600 `text-strong`, phần sau 14 `text-base`, dòng 20; cách dòng sự kiện 8;
     - không có giờ riêng (giờ ở dòng sự kiện ngay trên); không nhận focus; nhãn truy cập "Leader nhận thread này";
     - là quy ước hiển thị: M2 có một bot trả lời mọi thread; DB không lưu sự kiện nhận việc. Tên và avatar lấy từ một chỗ chung với tin của bot.
   - **Các tin kiểu Slack** (Lô 20):
     - avatar 28;
     - tên 14/600 và giờ 12;
     - nội dung 14/22;
     - markdown, khối code Plex Mono 12.5;
     - nút copy của khối code nằm ở góc trên phải, bên trong khối, không thành một dòng riêng dưới khối. Nút hiện khi rê chuột lên khối hoặc khi Tab tới nút; có nền để che chữ code bên dưới; vẫn ở góc nhìn thấy khi khối cuộn ngang (owner hỏi 2026-12-03: "tôi tưởng nó phải ở góc trên phải chứ?");
     - "Đã dùng N công cụ ›" và dòng số đo của run.
   - **Thread con có sẵn (dữ liệu cũ)** là liên kết phẳng kiểu chỉ báo trả lời của Slack, ở đúng chỗ của nó trong dòng thời gian, như `Row::Card` hiện có. Giao diện không tạo thread con nữa (ADR-0027); phần này chỉ để thread cha đã có thread con vẫn mở được chúng. Mẫu không vẽ trường hợp này:
     - không viền, không nền; cao 26, chữ 13;
     - icon ↳ 14 và tên thread đậm 600, cùng màu liên kết (`--interactive`, 6:1 trên nền trắng);
     - phụ màu `text-weak`: "chưa có tin", hoặc "2 trả lời · cuối 09:03" (giờ lấy từ `last_activity_at` của thread con);
     - không có mũi tên ›;
     - rê chuột hay focus: nền `hover` nhạt bo 6, hiện thêm "Xem thread ›" màu `text-base`;
     - icon thẳng hàng với chữ của tin (thụt 40); vùng bấm lùi ra 6 mỗi bên cho nền lúc rê chuột;
     - mỗi thread con một dòng; nhiều thread con liền nhau xếp dọc sát nhau thành danh sách, bước 28 (dòng 26, cách 2), không phải 56 như các hàng tin.
     - **Chưa có avatar người trả lời** như Slack: thẻ thread con (hợp đồng 10) không có danh sách ai đã trả lời.
   - Bỏ khung "Thread con" riêng và khối "Chưa có tin nhắn" ở giữa màn.
4. **Composer, luôn ở đáy khung:**
   - viền `border-weak`, bo 12, `shadow-xs`;
   - thanh công cụ gồm đính kèm, "Ngữ cảnh: chưa rõ" và nút Gửi.
   - Chữ gợi ý:
     - thread trống: "Gửi tin đầu tiên vào <tên thread>…";
     - thread có tin: "Trả lời trong thread…".
5. **Thanh trạng thái, cao 28:** "Dữ liệu mô phỏng" bên trái, "● Đã kết nối" bên phải.

**Neo top, composer ghim đáy:**
- Đầu thread và dòng thời gian bắt đầu từ trên.
- Composer luôn ở đáy khung, như bố cục hiện có (composer ngoài vùng cuộn).
- Thread ngắn hay trống thì khoảng trống nằm giữa hàng cuối và composer.
- Nội dung dài hơn khung thì cuộn phía trên composer.

Khung ngoài giữ như mẫu:
- sidebar rộng 248, gồm:
  - hàng dự án;
  - "Tìm ⌘K" và "Group mới";
  - nhãn mục "GROUP";
  - các hàng group có huy hiệu;
  - "Cài đặt ⌘," ở đáy;
- panel nội dung lùi 8 và bo 10, có viền và `shadow-xs`, trên nền `bg-base`;
- cột đọc rộng 640.

## Tệp đính kèm (Lô 18.1, màn 3)
Thay cách vẽ chip của Lô 18; cách nhận, tải và gửi tệp giữ nguyên.
- **Thẻ:**
  - rộng cố định 196, cao 44, bo 8; nền `surface`;
  - viền 1 `border-weak`, như nhau ở mọi trạng thái. Riêng chế độ tối dùng `border`: ở tối `border-weak` (`#282828`) gần như trùng nền composer (`#242424`) nên thẻ mất ranh giới. Session cha duyệt ở lần tích hợp 19 (ADR-0025 mục 34, `Theme::card_edge`);
  - đệm trái 8, phải 4, các phần cách nhau 8.
- **Ô icon** 28, bo 6, nền `surface-inset`:
  - icon tệp (`FILE_TEXT`) 14 màu `icon`;
  - tệp không gửi được (quá lớn, lỗi): icon cảnh báo (`TRIANGLE_ALERT`) màu `danger`.
- **Dòng 1:** tên tệp 13/600 `text-strong`; dài thì cắt bằng "…".
- **Dòng 2,** 12/16, màu `text-base` (`#6f6f6f`, đạt AA); dài thì cắt bằng "…":
  - đã lưu: cỡ tệp, "1,2 MB";
  - đang tải: "Đang tải 37%";
  - quá lớn: "25 MB, quá 20 MB", màu `danger`;
  - lỗi: lý do, không có chữ "Lỗi:" đứng trước ("Không tìm thấy tệp"), màu `danger`.
- **Rê chuột lên thẻ:** tooltip (`El::help` của Rune) gồm tên đầy đủ và trạng thái đầy đủ. Nhãn truy cập giữ như Lô 18: tên, cỡ, trạng thái đầy đủ.
- **Nút ✕:** `IconButton` 24, luôn hiện, Tab tới được, tên "Xoá <tên tệp>".
- **Xếp:** hàng ngang, hết chỗ thì xuống dòng, cách 8 cả hai chiều. Composer 640 chứa 3 thẻ một hàng.
- **Cảnh báo provider:**
  - một dòng dưới các thẻ, không còn trên từng thẻ;
  - icon cảnh báo 13 và "Provider có thể không đọc được tệp đính kèm", 12 px màu `warning`;
  - chỉ hiện khi có ít nhất một tệp đã lưu và provider chưa nói có nhận tệp.
  - Provider nói không nhận tệp: giữ như Lô 18.
- **Dưới tin đã gửi:** cùng thẻ, không có ✕; dòng 2 chỉ có cỡ tệp; cách nội dung tin 6.
- **Giữ như Lô 18:** kéo tệp qua màn ("Thả tệp để đính kèm"), tối đa 32 thẻ mỗi composer.
- **Không làm:** ảnh thu nhỏ cho tệp ảnh, thanh tiến độ, mở tệp từ lịch sử.
- **Màu** `--warning` và `--danger` trong mẫu lấy từ ảnh Lô 18 của app (màu chữ của theme sau khi đổi để đạt AA); màu trong code là chuẩn.

## Hộp thoại tạo
- "Group mới" điền sẵn ngày hôm nay `dd-mm-yyyy`, chọn sẵn để gõ là thay (ADR-0027).
- "Thread mới" để trống.

## Dữ liệu
- **Giờ tạo** lấy từ `ThreadSummary.created_at` (hợp đồng 10). Trường này là `Option`: không có thì dòng sự kiện chỉ ghi "Bạn tạo thread này", không đoán giờ.
- **Số tin** lấy từ `run_count`. Cũng là `Option`: không có thì bỏ phần đó khỏi dòng phụ, không ghi 0. `child_count` không hiện ở đâu nữa (ADR-0027).
- **Hàng Leader** không đọc dữ liệu nào của thread; tên và avatar bot ở một chỗ trong `apps/desktop` tới khi M3 có Leader của project.
- **Dòng sự kiện là loại hàng mới;** `Row` hiện chỉ có `Run` và `Card`.

## Còn chờ
- Lô 22 (ADR-0027): bỏ thread con và thêm hàng Leader trên Rune, rồi so cạnh nhau với mẫu ở 1x sáng 1108×716.
- Vùng cuộn của màn thread phải đặt nội dung ngắn ở trên, kể cả khi `stick_bottom` đang bật. Chưa kiểm trên app.
