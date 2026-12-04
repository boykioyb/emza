# Thiết kế: group feed (Lô 12, làn UI, nhánh `m2/feed`)

Tài liệu sống: ghi quyết định trước khi viết code, cập nhật khi đổi. Hợp đồng: Lô 12 của file quyết định (bố cục kiểu MausBot); wire: hợp đồng 10 (`group.list`, `group.create`, `thread.list` theo `kind`, thẻ `ThreadSummary`).

## 1. Bố cục

- **Sidebar:** danh sách group (đứng thay project tới M3), xếp theo `last_activity_at` giảm dần. Mỗi hàng: icon, tên, dòng xem trước (`latest_thread_title`), giờ, chấm chưa đọc. Nút "Group mới". Giữ Inbox, My Work, Calendar (tắt), Cài đặt, ô tìm (lọc group). Không còn thread trong sidebar, không `Tree`, không đổi tên/lưu trữ/ghim thread.
- **Feed của group** (route `Feed`): thread gốc dạng thẻ, cũ ở trên, mới ở dưới, dính đáy; cuộn lên nạp trang cũ hơn. Composer "Bắt đầu thread trong <group>"; nút "Thread mới" (dialog, ngày điền sẵn).
- **Màn hình thread** (route `Thread`): breadcrumb "Group › Thread [› Thread con]" (từng đoạn bấm được), chat của thread xen thẻ thread con theo giờ tạo (chỉ thread gốc), composer "Trả lời…", nút "+ Thread con" (chỉ thread gốc).
- **Điều hướng:** mở thẻ đẩy một `Frame` vào ngăn xếp (route trước + vị trí cuộn); nút quay lại, Esc, ⌘[ lấy ra. Esc không cướp Esc của overlay, ô tìm có chữ, hay Settings.
- **Bàn phím:** feed là một điểm Tab (danh sách), ↑/↓/Home/End/PageUp/PageDown dời con trỏ thẻ, Enter mở; `active_descendant` trỏ thẻ. Mỗi thẻ là `listitem` có tên truy cập đủ ("tiêu đề, N reply, M thread con, reply cuối …, đang trả lời").

## 2. Mô hình dữ liệu (`workspace/state.rs`)

`Workspace` thay `Sidebar`. Khoá là id của daemon (chuỗi), không có số cục bộ.

| Kiểu | Trường chính |
|---|---|
| `GroupRow` | `id`, `title`, `created_at`, `last_activity_at`, `thread_count`, `preview` (`latest_thread_title`), `seen_at` (để suy ra chấm chưa đọc) |
| `Card` | `id`, `group_id`, `parent_id`, `title`, `created_at`, `last_activity_at`, `run_count`, `child_count`, `last_run_state` (các trường thẻ là `Option`: "chưa biết" không bao giờ là 0) |
| `Feed` | `cards: Vec<id>` (cũ trước), `next_before`, `loaded`, `loading_older`, `error`, `cursor`, `at_bottom`, `rows_epoch`, `draft` (composer của group) |
| `Route` | `Feed(group_id)` hoặc `Thread(thread_id)` |
| `Frame` | `route`, `scroll` (ô chia sẻ `Rc<Cell<..>>` do `on_scroll_offset` ghi) |
| `Dialog` | `NewGroup`, `NewThread{group}`, `NewChild{parent}` (nhóm lấy từ **cha**, không từ "group đang chọn": lỗi High của pha 2) |

Chat vẫn là `Chat` của T13/T14/T16c; `State::chat` là chat của thread đang mở (route `Thread`), các chat khác đậu ở `Live::parked` (cơ chế đã làm ở pha 2, đổi khoá từ `ThreadId` sang id daemon).

## 3. Live (`chat/live.rs`) v3

Việc của `Live`: nói chuyện với daemon, ghi kết quả vào `Workspace`, không giữ bản sao hiển thị.

| Việc | Wire | Ghi chú |
|---|---|---|
| Khởi động | `group.list` (các trang, trần 20 trang) | Xong thì `Phase::Ready`. Daemon cũ (`unsupported`) ⇒ sidebar và màn hình chính nói rõ "Runtime chưa hỗ trợ group, hãy cập nhật", không dữ liệu giả. Lỗi khác (không phải link rớt) không phải RuntimeDown |
| Mở feed | `thread.list kind=roots` (trang đầu, mặc định 50) | Dev-7 về mới-trước, chèn vào `Feed.cards` theo thứ tự cũ-trước; trang cũ hơn nối vào đầu khi cuộn lên (`request_older`) |
| Mở thread gốc | `thread.list kind=children` mọi trang, trần 20 | Thẻ con xen với run theo `created_at` |
| Mở thread | `thread.history` (như T16c: trang đầu, replay 3 run mới, "Tải nội dung") | Một request một lúc; chat theo thread như pha 2 |
| Tạo thread từ composer của feed | `thread.create` rồi `run.start` cả tin | Tiêu đề = dòng đầu, NFC, cắt theo byte của daemon (512 B) ở ranh giới grapheme; thẻ mới ở cuối feed, **không tự mở** |
| "Thread mới" / "+ Thread con" | `thread.create` (Dialog) | Dialog giữ tới khi daemon trả lời; một yêu cầu một lúc; ack trễ vẫn thêm thẻ; ack lệch `parent_id` (daemon cũ) báo "Runtime chưa hỗ trợ thread con" **và** nói thread gốc đã bị tạo nhầm |
| "Group mới" | `group.create` | Group mới lên đầu sidebar và được mở |
| Cập nhật sau hành động | cục bộ | `run.start` ack: `run_count += 1`, `last_run_state`, `last_activity_at`; run kết thúc: `last_run_state` thật; group lên đầu danh sách |
| Link về | `group.list` lại, trang đầu của feed đang mở (gộp theo id), history của thread đang mở | Dữ liệu cũ được giữ, không xoá |

Chuyển từ tin nhắn tiếng Việt của pha 2: "Tạo group" không còn bị tắt (có `group.create`), đổi tên/lưu trữ/F2 bỏ hẳn.

## 4. Thẻ thread con xen trong chat (`chat/rows.rs`)

Hàm thuần `rows(chat, children)`; khung nhìn dựng `virtual_rows` từ `Vec<Row>` (`Run(idx)` hoặc `Card(id)`), khoá hàng `run-{id}` / `row-card-{id}`, phiên bản danh sách = băm của chính `Vec<Row>` cộng `rows_epoch`.

- **Thứ tự:** `rows = merge(runs, thẻ con)` theo thời gian tạo. Run nạp từ history có `created_at`; run gửi trong phiên này không có và tính là **mới nhất**; thẻ có `created_at` từ daemon (ack của `thread.create`, trang `children`). Thẻ bằng giờ với một run thì đứng **sau** run đó. Danh sách thẻ con phải cũ trước (`Workspace::apply_children` chèn trang cũ hơn lên đầu).
- **Thẻ con cũ hơn run cũ nhất đang hiện chỉ xuất hiện khi không còn run cũ hơn nào có thể tới**, tức `Chat::runs_may_come_before() == false`: trang đầu của history đã về (`history_loaded`) **và** không còn trang cũ hơn (`more_pages`, chỉ `next_before.is_some()`). "Phần trả lời chưa tải" (run đã liệt kê, chỉ thiếu nội dung) **không** giữ thẻ lại. Nhờ vậy thứ tự đúng bất kể hai nguồn (history, trang con) nạp xong trước hay sau.
- **Thread không có history để chờ** thì `Chat::mark_history_loaded()`: thread tạo từ composer của feed (chat đậu có đúng một run), `thread.history` bị từ chối, hoặc hết `HISTORY_TIMEOUT`. Không có điều này thẻ con của thread ấy không bao giờ hiện (lỗi review 2).
- Fixture: không có history, `runs_may_come_before() == false`.
- `rows_epoch` tăng khi chèn trước hàng đang có (history cũ hơn); thẻ con đổi làm đổi băm.
- **Bàn phím:** thẻ con trong chat là điểm Tab riêng (`card::view_in_thread`), Enter/Space mở, tên truy cập như thẻ ở feed. Hàng ảo ngoài màn hình không dựng nên Tab chỉ tới thẻ đang dựng (như chân bong bóng).
- Giới hạn đã biết: trần `MAX_PAGES` (20 trang) cho danh sách thẻ con cắt im lặng; chưa báo trên màn hình.

## 4b. Thời gian hiển thị

`jiff` (đã có từ pha 2): cùng ngày địa phương → `HH:MM`; khác ngày → `dd-mm`; khác năm → `dd-mm-yyyy`. Hàm nhận "bây giờ" tiêm được để test.

## 5. Lấy từ `m2/threads` `887b0d6`

Danh sách "đã lấy / không lấy" nằm ở [README](README.md#đã-lấy-từ-m2threads-887b0d6).

## 5b. Quyết định thêm khi viết (khác bản thiết kế đầu)

- **Phiếu (`ticket`) cho yêu cầu tạo.** Mỗi lần submit dialog/composer có một `ticket`; câu trả lời mang nó về. `Workspace` có `waiting` (ticket mà cờ `creating` thuộc về, sống qua timeout), `dialog_ticket` (ticket của dialog đang mở, `None` khi đóng) và `Feed.compose_ticket`. Câu trả lời trễ **thêm thẻ/group** nhưng chỉ đóng dialog, hiện lỗi hay mở group khi ticket khớp dialog còn mở; không xoá nháp composer nếu nháp đã khác tin đã gửi; không chuyển màn hình. Timeout tính theo từng yêu cầu (`create_deadlines`), yêu cầu vẫn nằm trong `pending` sau timeout. Dialog đã đóng vẫn chặn dialog mới (`creating`) cho tới khi yêu cầu có kết cục (trả lời hoặc timeout).
- **Composer trễ vẫn bắt đầu run:** ack `thread.create` tới muộn (sau lỗi "chưa trả lời") vẫn thêm thẻ và gửi `run.start` với tin gốc (tin đã thật sự gửi; câu báo lỗi chỉ nói "chưa rõ, xem feed trước khi tạo lại"). Nháp chỉ bị xoá khi còn đúng là tin đó.
- **Esc → quay lại** chạy ở bắt phím toàn cửa sổ (trước control đang focus), nên nhường khi có IME đang soạn trong ô nào (`composing`), khi có overlay/dialog/câu hỏi "Dừng rồi gửi", Settings (đóng Settings trước), inspector (đóng inspector trước), hoặc ô tìm có chữ. Không còn Esc-dừng-run ở composer (không có từ trước).
- **Tiêu điểm:** mở thẻ → composer của thread (vòng focus chỉ khi bằng phím); quay lại → danh sách feed (hoặc composer thread cha); bước breadcrumb tương tự; khởi động xong, composer của feed có focus không vòng (T16c: sau khi mở app không phím nào có chỗ nhận).
- **Con trỏ danh sách group** (`Workspace.group_cursor`): ↑/↓ dời focus **không** mở group (mở sẽ nạp feed cho mọi hàng đi qua); click/Enter/Space mở. Kit chỉ cho hàng "current" giữ focus, nên con trỏ là trạng thái riêng.
- **Cuộn:** `on_scroll_offset` ghi `Rc<Cell<Scroll>>` (feed trong `Feed.scroll`, transcript theo thread trong `Workspace::thread_scroll`); `back` đặt `restore_scroll`, `shell::poll` gọi `nav::restore` → `scroll_to_instant`. Sau khi dựng lại, hàng được đo lại nên offset lệch vài điểm; test so vị trí **thẻ đang xem** (±30 điểm), không so offset.
- **Breadcrumb:** bước tới thread cha từ thread con cắt ngăn xếp tới khung của cha (như bước tới feed), không chồng thêm.
- **Danh sách group lớn:** id các hàng và hàng "current" tính một lần mỗi khung (`Rc<Vec<usize>>`), không mỗi hàng.
- **Dấu chưa đọc không lưu qua phiên:** `seen_at` khởi đầu bằng `last_activity_at` của lần `group.list` đầu mỗi phiên.

## 5c. Sau review độc lập (opus, chỉ đọc)

- **Ack trước khi link rớt không bị bỏ:** `Live::step` đọc `take_replies()` trước `notices()`. `notices` bỏ cuộc với mọi request còn chờ; ack đã giải mã xong thì phải được xử lý trước (không thì mất `thread.create`, `run.start` chưa gắn id, tin composer chưa gửi).
- **Dev-7 con mới nhất xếp cuối:** `Workspace::apply_children(.., Page)`: `Older` chèn đầu; `Newest` (lần đầu hoặc nạp lại sau khi link về) cập nhật thẻ đã biết và đặt thẻ mới ở **cuối**. `Pending::Children` mang `older` (có cursor hay không).
- **Run gửi trong phiên có giờ:** ack của `run.start` đóng dấu `created_at` = lúc ack (`Chat::stamp`) để thẻ con tạo sau nó đứng sau nó. Run chưa ack vẫn là "mới nhất".
- **Hai khe yêu cầu:** `request` (dialog) và `compose_request` (composer) riêng; `take_request` lấy cả hai, `requests()` lặp cho tới khi hết. `dialog_failed` không còn xoá khe.
- **Trang cũ trả lời thiếu `threads`:** giữ thẻ, xoá `older_wanted`, không tự hỏi lại.
- **Nạp lại bị từ chối:** feed (hoặc danh sách group) đã có dữ liệu thì **giữ** dữ liệu, hiện một dòng `feed-note` "Chưa làm mới được: …". Feed lỗi ngay lần đầu được hỏi lại khi link về, khi mở lại group, và khi bấm "Thử lại" ở banner (`relist` + `refresh_feed`).
- **⌘N không thay dialog đang mở.** Bước breadcrumb là đường quay lại thì khôi phục vị trí cuộn lúc rời màn hình đó (`Workspace::go_to` trả `Scroll`).
- **Chưa làm (ghi nhận):** request danh sách (`group.list`, `thread.list`) không có timeout riêng: daemon im lặng mà link còn thì `Loading` kéo dài tới khi link rớt (L12-F06).

## 6. Fixture (debug không có daemon)

`Workspace::fixture()`: 2 group, feed vài thẻ, một thread gốc có 2 thread con và chat mẫu (`FIXTURE_THREAD`), để snap và test chạy không cần daemon. Tạo group/thread ở chế độ fixture làm cục bộ.

## 7. Kiểm thử

Headless trên `Mock` mở rộng của `tests_t16c.rs`: `group.list`, `thread.list` theo `kind` (phân trang), `thread.create`, `group.create`, daemon cũ (`unsupported`, ack thiếu `list_kind`). Đột biến cho: điều hướng (back/Esc/⌘[), xen thẻ, tạo thread, nạp trang cũ, nhóm của thread con.
