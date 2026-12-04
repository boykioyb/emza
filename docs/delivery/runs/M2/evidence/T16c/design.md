# T16c — đóng rồi mở lại UI thấy lại lịch sử và trạng thái run: thiết kế (làn backend)

Người làm: làn backend (TL làm thay Dev-7, Dev-3, Dev-4, Dev-1). Nguồn quyết định: `quyet-dinh-session-cha.md`, mục "T16c" (phương án A) và Lô 3. Tài liệu này là bước 1; code chỉ viết sau khi tự review.

Mục tiêu: người dùng tắt UI giữa lúc bot đang trả lời hoặc sau khi xong, mở lại, thấy các tin đã gửi, câu trả lời của bot, và trạng thái đúng của từng run (kể cả run bị mất khi daemon chết). Không tạo bất kỳ event giả nào.

## 0. Hiện trạng (đọc từ code, 2026-12-02)

- `run.start` chỉ tạo hàng `run` (`create_run`); text của user **không được lưu** ở đâu. Bảng `message` (migration v1) có sẵn nhưng không ai ghi.
- Không có lệnh liệt kê run của thread. UI live chỉ biết một thread (thread đầu của `thread.list`) và bắt đầu transcript trống.
- Daemon mở DB rồi mới `bind` socket (`apps/server/src/main.rs:73-83`), nên hai daemon dùng hai socket vẫn chung được một DB.
- Run đang chạy mà daemon chết thì `run.state` kẹt ở `streaming` mãi; subscribe lại không bao giờ có event cuối.
- Pump của transport poll `run_events` mỗi 10 ms cho mọi subscription cho tới khi thấy event cuối. Run đã xong mà client subscribe lại (reconnect) thì subscription sống mãi và poll mãi.
- Wire `run_id` là handle `"<thread_id>:<run_id>"` (`wiring.rs::run_handle`).

## 1. Wire: `thread.history` (Hợp đồng chốt 7)

### Yêu cầu (client → server)
```json
{"type":"thread.history","request_id":"q-7","thread_id":"t-9f…","before":"t-9f…:r-3a…","limit":20}
```
- `thread_id` bắt buộc. `before` tùy chọn: run handle đứng ngay sau trang này (trang đầu bỏ trống). `limit` tùy chọn, mặc định 20, server cắt về ≤ 50 (0 → 1).
- `ThreadCommand::History` là variant mới trong `emza-protocol` (cộng thêm, không đổi frame cũ; `strict_tag!` vẫn bắt tag không phải chuỗi).

### Trả lời
```json
{"type":"ack","request_id":"q-7","result":{"history":{
  "runs":[{"run_id":"t-9f…:r-8c…","state":"completed","user_text":"…","created_at":"2026-12-02T01:02:03.456Z","last_seq":12,"duration_ms":1500}],
  "next_before":"t-9f…:r-3a…"}}}
```
- `runs` xếp **mới nhất trước**, theo `(created_ms DESC, id DESC)` (tie-breaker ổn định, `persistence.md`). `next_before` có mặt khi còn run cũ hơn, chính là `run_id` cuối của `runs`.
- `state` là một trong `queued|starting|streaming|tool_running|interrupting|interrupted|completed|failed|disconnected|lost`; enum có `#[serde(other)] Unknown` để bản UI cũ không vỡ khi server thêm trạng thái.
- `user_text`: `None` với run tạo trước migration v2 (không có message). `last_seq`: seq cao nhất đã ghi (0 = chưa có event). `duration_ms`: chỉ có với run đã kết thúc (`updated − created`), không có thì `None` (UI hiện "không rõ", không hiện 0).
- Phạm vi: mọi truy vấn có `WHERE thread_id = ?`. `before` thuộc thread khác, không tồn tại hoặc không phân tích được thì `invalid_request` (không lộ run của thread khác bằng thông báo khác nhau).

### Ngân sách frame (64 KiB) — phải sửa 1
Text một `run.start` có thể tới 48 KiB sau khi escape (`MAX_TEXT_JSON_BYTES`), nên một trang 20 run dễ vượt 64 KiB và client sẽ ngắt kết nối (`uds.rs`: body > `MAX_FRAME_BYTES` → `down()`).
- Transport (không phải backend) áp ngân sách cho mọi `Backend`: backend trả tối đa `limit` run; transport dựng đúng frame `ack` rồi **tuần tự bỏ run cuối** cho tới khi `serde_json` của cả frame (kể cả newline) ≤ `MAX_FRAME_BYTES`, và đặt `next_before` = run cuối còn lại. Dựng frame thật (không ước lượng) nên `request_id` dài cũng được tính.
- Luôn giữ ít nhất một run; một run đơn lẻ không vừa frame (chỉ xảy ra khi `request_id` cực lớn) thì trả `internal` "history entry too large", không cắt text âm thầm.
- Test: 30 run, mỗi run `user_text` ~40 KiB: ra nhiều trang (1 run/trang), mọi frame ≤ 64 KiB, nối các trang bằng `next_before` thì đủ 30 run đúng thứ tự không trùng, kết nối không rớt.

### Backend port
`Backend::thread_history(&self, thread_id, before: Option<&str>, limit: usize) -> Result<HistoryPage, ErrorBody>` với `HistoryPage { runs: Vec<RunSummary>, next_before: Option<String> }` (kiểu protocol). Có default `invalid_request`/`unsupported` để các impl khác (MemoryBackend, test) không vỡ; `MemoryBackend` cài một bản đơn giản cho test socket.

### Event kết thúc subscription (sửa pump)
`RunEvents` thêm `finished: bool` (run ở trạng thái cuối). Pump bỏ subscription khi `sub.sent >= last_seq && finished`, kể cả khi không có event cuối trong log (run `lost`). Hệ quả: reconnect không còn để lại subscription poll mãi cho run đã xong. Không đổi wire của event.

## 2. Migration v2 — dùng `message.run_id` (mục 4, bỏ `run.user_text`)

`SCHEMA_VERSION = 2`:
```sql
-- up
ALTER TABLE message ADD COLUMN run_id TEXT;            -- NULL = tin không thuộc run (và mọi hàng v1)
CREATE UNIQUE INDEX message_by_run ON message(run_id) WHERE run_id IS NOT NULL;
CREATE INDEX run_by_thread_created ON run(thread_id, created_ms DESC, id DESC);
-- down
DROP INDEX run_by_thread_created;
DROP INDEX message_by_run;
ALTER TABLE message DROP COLUMN run_id;
```
- Không khai `REFERENCES run(id)` trên cột mới: SQLite không cho `DROP COLUMN` một cột nằm trong khóa ngoại, mà bước down phải chạy được (`persistence.md`: test rollback). Tính toàn vẹn nhờ `create_run` tạo run và message trong **cùng một transaction** nên không có message mồ côi; index duy nhất đảm bảo mỗi run có tối đa một tin user. Đây là lý do cụ thể cho việc không dùng FK.
- Down làm mất liên kết run↔message (dữ liệu cột bị bỏ); message vẫn còn. Ghi trong test và `persistence`: rollback v2→v1 mất `run_id`, không mất message/run.
- `ThreadRepository::create_run(thread, run, user_text: &str)` (đổi chữ ký, 3 chỗ gọi: runtime, test runtime, test storage): trong **một** transaction `IMMEDIATE`: INSERT `run` (queued) + INSERT `message(author='user', body, run_id)` + UPDATE `thread.last_activity_ms`. Lỗi bất kỳ thì không có run lẫn message. `append_message(User)` giữ nguyên cho chỗ khác.
- Text bot **không** lưu thành message (non-goal): vẫn lấy từ replay `message.delta`. Ghi vào follow-up.
- Truy vấn history (một lệnh, không N+1): `run` JOIN scalar subquery `message.body` (author user) và `MAX(seq)` từ `run_event`, `WHERE r.thread_id = ?1 AND (?2 IS NULL OR (r.created_ms, r.id) < (?3, ?2))`, `ORDER BY r.created_ms DESC, r.id DESC LIMIT ?4`. `before` được tra trong cùng `thread_id` trước (không có thì `E_NOT_FOUND` → `invalid_request`).
- Test (theo `persistence.md`): cài mới = v2; nâng từ v1 (tạo DB bằng `migrate_to(1)`, chèn dữ liệu v1, mở bằng bản mới → v2, hàng cũ còn nguyên, run cũ `user_text = None`, history chạy được); rollback v2→v1 chạy được và v1 còn dùng được; mở lại ở v2 vẫn v2; DB v3 giả vẫn bị từ chối (`E_SCHEMA_NEWER`); tạo run lỗi giữa chừng thì không còn message (rollback giao dịch).

## 3. Khóa độc quyền và quét `lost` — phải sửa 2

### Khóa
- `emza-storage` thêm `DbLock::acquire(path)`: mở (tạo `0600`) file kèm `<db>.lock` rồi `File::try_lock()` (std, flock độc quyền, Rust ≥ 1.89; toolchain pin là 1.99.1 nên không cần crate mới). Không lấy được thì `E_LOCKED` ("another daemon holds this database"). Lock gắn với open file description: tiến trình chết là kernel tự nhả, không có file khóa "mồ côi".
- Dùng file sidecar chứ không khóa chính file DB, để không tranh với khóa fcntl của SQLite.
- `Wiring::open` làm theo thứ tự: **(1)** `DbLock::acquire` **(2)** mở `SqliteStore` **(3)** quét `lost` **(4)** mới spawn provider và nhận lệnh. `Wiring` giữ `DbLock` cho tới khi bị drop (đời daemon). Hiện `config.spawn()` chạy trước khi mở store; đổi thứ tự để daemon bị từ chối không spawn provider.
- `main.rs` (đã ở thứ tự "mở DB rồi mới bind", nên khóa chặn trước cả bind): lỗi `E_LOCKED` thoát với **exit 75** (cùng nghĩa với "daemon khác đang chạy"), thông báo rõ nguồn gốc, không lộ đường dẫn.

### Quét
- `SqliteStore::mark_unfinished_runs_lost() -> u64`: một `UPDATE run SET state='lost', updated_ms=? WHERE state NOT IN ('interrupted','completed','failed','lost')`. Chỉ đặt `run.state`. **Không chèn event nào** (mục 3): log `run_event` giữ nguyên, không có `run.failed` giả.
- Chỉ chạy sau khi giữ khóa, đúng một lần lúc khởi động. Log `INFO "runs marked lost"` kèm số lượng (không kèm id hay text).
- Test: (a) daemon A có run `streaming` giữ khóa; daemon B mở cùng DB bị `E_LOCKED`; trạng thái và số event run của A không đổi. (b) A bị drop giữa run; C mở lại cùng DB thì run thành `lost`, số event không đổi, `append_run_event` vào run đó bị từ chối (`E_INVALID_STATE`). (c) Tiến trình thật: hai `emza-server` cùng `EMZA_DB` khác socket: cái thứ hai exit 75 (script `e2e-slice.sh` hoặc test tích hợp), run của cái đầu không đổi.

## 4. Không giả event — phải sửa 3

- `lost` xuất hiện trên wire **chỉ** qua chuỗi `"lost"` trong `RunSummary.state`. Đã xác nhận ở `RunStatus` ↔ cột `run.state` dùng đúng chuỗi của `state_str` (có sẵn `'lost'` trong CHECK của migration v1).
- UI lấy **trạng thái cuối** từ summary, không suy từ đuôi replay (xem mục 5: replay có thể đang dang dở).
- Khi nhận `Resumed` (kết nối lại; liên quan T09-F03) UI gọi lại `thread.history` trang đầu cho thread đang mở và đối chiếu: run đã bind mà summary báo `lost` hoặc trạng thái cuối khác thì chuyển theo summary. Đây là đường "server báo mất run" cho trường hợp daemon khởi động lại (đường `RunLost` qua lỗi `replay_unavailable` của T09-F03 vẫn giữ).

## 5. Luồng UI (chỉ trong file làn backend sở hữu)

File: `chat/live.rs`, hàm reload trong `chat/state.rs`, `apps/desktop/src/live_source.rs` (không cần đổi nếu `Client` đủ), `apps/desktop/src/main.rs` (không cần đổi trừ khi lộ ra), test mới `chat/tests_t16c.rs`. `crates/client` thêm `Client::thread_history(thread, before, limit) -> request_id` (một hàm, cùng kiểu `list_threads`).

### Tải lịch sử
1. Sau `thread.list` → `ready(thread)`, `Live` đặt cờ `history = Wanted`. Khi lựa chọn trong sidebar đã đứng yên (xem debounce) và đang xem thread daemon, gửi `thread.history{thread_id, limit: 20}` (`Pending::History`).
2. Nhận trang: chuyển mỗi `RunSummary` thành `Run` cũ → chèn **trước** các run của phiên này, theo thứ tự thời gian. Mỗi run lịch sử:
   - `prompt = user_text`, `time = HH:MM UTC` từ `created_at`, `wire_id = run_id`.
   - run kết thúc (`completed|interrupted|failed|lost`) khởi tạo ở `Starting` + `replay` (đích `last_seq`, trạng thái cuối từ summary, `duration_ms`), vì `Run::apply` đóng băng text khi trạng thái đã cuối; trạng thái cuối chỉ đặt **sau khi** replay xong (đã áp seq = `last_seq`; hoặc ngay nếu `last_seq = 0`). Trạng thái cuối luôn lấy từ summary; nếu event cuối (ví dụ `run.failed` kèm lỗi cụ thể) đã đặt trạng thái cuối giống thì giữ bản giàu thông tin hơn.
   - run chưa kết thúc (daemon vẫn sống): bind + subscribe, nhận tiếp live như cũ.
   - Ánh xạ: `completed→Completed`, `interrupted→Interrupted`, `failed→Failed(code:"failed", "Run đã lỗi; chi tiết lỗi tải cùng nội dung")`, `lost→Failed(code:"run_lost", "Daemon dừng khi run đang chạy; trạng thái cuối chưa rõ.", retryable:true)` (dùng lại câu của đường RunLost hiện có), `Unknown`/trạng thái lạ → `Failed(code:"unknown_state")`, không bịa "hoàn tất".
3. **Replay có giới hạn (mục 5 quyết định):** chỉ subscribe-từ-đầu (`since = None`) cho `INITIAL_REPLAY_RUNS = 3` run kết thúc **mới nhất** trong trang cộng mọi run chưa kết thúc. Run cũ hơn hiện câu hỏi + trạng thái cuối (+ thông báo "nội dung trả lời chưa tải") và tải khi cần: `Live::load_older()` gửi trang kế bằng `next_before`, và replay theo đúng quy tắc cho trang đó. Trigger "người dùng cuộn lên" cần hook trong `chat/view.rs` (file của làn UI) → hỏi session cha; trong lúc chờ, hàm và test của nó có sẵn, hook chỉ là một lời gọi.
4. Số event: replay của một run bị giới hạn 256 event/vòng poll của pump và 512 KiB text/run (đã có `MAX_REPLY_BYTES`); `Live::apply` giữ cổng `MAX_ORPHANS`.
5. Id nội bộ của run UI (`usize`): `next_id()` đổi thành `max(id)+1` trên mọi run, và `retry` dùng `next_id()` thay vì `id + 1`, vì run lịch sử được chèn trước (id không còn tăng theo vị trí). Không đổi `Outgoing`/`Pending::Start(id)`.

### Debounce khi đổi thread bằng bàn phím — mục 5
- `Live::note_selection(selected, clock)` ghi lại lần đổi lựa chọn cuối. Chỉ gửi `thread.history` (và subscribe/replay) khi `clock − last_change ≥ HISTORY_DEBOUNCE (250 ms)`. Giữ ↓ qua 30 hàng chỉ sinh **tối đa 1** request history sau khi dừng, 0 subscribe cho các hàng đã lướt qua. Lần mở app đầu tiên không bị trễ (`last_change` khởi tạo là −∞).
- `Resumed` đặt lại `Wanted` và đi qua cùng đường debounce.
- Evidence ghi số request và số event: mở app với 25 run lịch sử (1 `thread.list`, 1 `thread.history`, 3 subscribe + chưa kết thúc), đổi lựa chọn 40 lần trong 0,64 s (0 request), dừng thì 1 request.

## 6. Hợp đồng, tài liệu, log

- `break-task.md`: thêm "Hợp đồng chốt 7: `thread.history`" dưới tiêu đề "Làn backend" (cú pháp ở mục 1, thứ tự sắp xếp, ngân sách, mã lỗi, ví dụ frame).
- Fixture + round trip: `crates/protocol/tests/fixtures/thread-history-request.json`, `thread-history-ack.json`, `thread-history-last-page.json` (không `next_before`), `thread-history-unknown-state.json`; test round trip và một test "tag số bị từ chối" cho `thread.history` (thêm vào test T02-F01 hiện có cho `ThreadCommand`).
- Log: transport chỉ log `kind = "thread.history"`, `request_id` (đã có). Không log text hay run handle. Lỗi daemon đi qua `wire_error` → `error_map::port_to_wire` (`safe_error`); UI giữ `safe_error` hiện có. Test: gửi history có user text chứa marker, chụp log của `Log` giả → marker không xuất hiện.
- "TL làm thay": Dev-3 (runtime, `ports.rs`), Dev-4 (storage, client), Dev-1 (transport, daemon wiring), Dev-7 (UI reload).

## 7. Việc không làm / ngoài phạm vi
- Lưu text bot thành message (follow-up); supervisor; settings; mirror mọi thread daemon vào sidebar; tạo thread daemon từ "Thread mới".
- Không thêm crate ngoài: khóa dùng `std::fs::File::try_lock`.

## 8. Rủi ro đã thấy
| Rủi ro | Giảm thiểu |
|---|---|
| Đổi chữ ký `create_run` chạm 3 crate | Compiler chỉ ra hết; test runtime/storage cập nhật cùng commit |
| `File::try_lock` trên FS mạng (NFS) không đáng tin | DB local là yêu cầu có sẵn (`persistence.md`: không dùng DB trên NAS); ghi trong README storage |
| Daemon cũ (không có `thread.history`) với UI mới | Server cũ trả `invalid_request` "unknown command type" → UI coi history không có, vẫn chạy như cũ (không treo ở `Loading`) |
| Merge với `m2/ui` vào `chat/state.rs` | Chỉ thêm hàm/trường phục vụ history; sửa tối thiểu `next_id`/`retry` (ghi trong báo cáo) |

## 9. Kết quả tự review (subagent opus, 2026-12-02) và sửa đổi thiết kế

Review độc lập tìm 12 điểm. Điểm 1–3 làm sai trạng thái nên thiết kế **đổi** như sau (đè lên mục 1, 3, 4, 5 ở trên khi mâu thuẫn):

1. **Client giữ `request_id` subscribe tới khi run kết thúc** (không xóa ngay khi nhận `ack`), kể cả subscribe tự gửi lúc reconnect, để lỗi đến *sau* ack (từ pump) thành `RunLost`. Pump **giữ** subscription khi lỗi tạm (`retryable`: `queue_full`, `timeout`), chỉ bỏ khi lỗi cuối.
2. **Pump báo run bị mất bằng error frame:** run ở trạng thái cuối nhưng log không có event cuối (`lost`) và đã phát hết `last_seq` thì pump gửi frame `error` (`replay_unavailable`, "run was lost") theo `sub.request_id` rồi bỏ subscription. Đó là reply chứ không phải event, nên không giả event; client biến nó thành `RunLost` (đường T09-F03). Vì vậy **`Resumed` không cần đối chiếu trạng thái từ trang 1**; reload sau `Resumed` chỉ thêm run chưa biết (dedupe theo `wire_id`).
3. **Mô hình replay tách khỏi "đóng băng":** `Run` có `replay: Option<Replay{until_seq, started}>`. Run lịch sử đã kết thúc được dựng ngay ở trạng thái cuối lấy từ summary (không giả `Starting`, không vào `busy`/`in_flight`/`can_stop`); trong lúc `replay` còn `Some`, event chỉ **bổ sung nội dung** (text, tool, usage, chi tiết lỗi của `run.failed`), tuyệt đối không đổi trạng thái. `replay` xóa khi seq ≥ `until_seq` hoặc sau watchdog 10 s (lúc đó chỉ ghi "nội dung trả lời chưa tải"). Run cũ chưa replay có `replay = None` và nội dung chưa tải; `load_older` đặt `replay` rồi subscribe. Thời lượng lấy từ `duration_ms` của summary lúc dựng (`lost` → `None`).
4. `lost` scan **suy từ event cuối trong log**: `run.completed|run.failed|run.interrupted` → đúng trạng thái đó; còn lại → `lost`. (Runtime ghi event cuối trước, ghi state sau; crash giữa hai bước không biến run xong thành `lost`.) Vẫn không ghi event.
5. Lỗi khóa: chỉ `TryLockError::WouldBlock` là `E_LOCKED`; lỗi khác là `E_STORAGE`. `worker::backend()` lấy khóa trước và thoát **75** trực tiếp (không đi qua `port_to_wire`); `Wiring` giữ khóa ở trường **cuối** để nhả sau khi store đóng.
6. **Ngân sách frame:** `next_before` ứng viên được tính **trước** khi đo; cộng kích thước từng run (không tuần tự hóa lại cả frame mỗi lần bỏ); cuối cùng dựng frame thật một lần để khẳng định ≤ 64 KiB.
7. **Prompt/Retry:** run lịch sử có `user_text` thì `prompt = Some(text)`; không có (trước v2) thì `retry_blocked = true` (nút Thử lại tắt), không bao giờ lấy text của run khác. Chấp nhận việc run retry của phiên cũ hiện câu hỏi hai lần.
8. **Thứ tự:** `created_ms` tăng chặt trong từng thread (`max(now, last+1)`), truy vấn join `message.thread_id = r.thread_id`.
9. **Chèn run cũ phá `virtual_rows_append_only()` của `chat/view.rs`** (file của làn UI). `Chat.rows_epoch: u64` tăng mỗi lần chèn trước; **cần hook ở view (bump `virtual_rows_version` + giữ neo cuộn)** → hỏi session cha. Lần tải đầu (trước khi gửi tin nào) là nối vào danh sách trống nên không cần hook.
10. **Timeout và lỗi của history:** `Pending::History` hết hạn sau 10 s → coi là không có lịch sử (không lặp); mọi lỗi history (server cũ trả `invalid_request`) → không có lịch sử, UI chạy như cũ. Ack hỏng không decode được cũng đi vào đường timeout.
11. Client đánh dấu cursor `done` khi run có event cuối và bỏ khỏi danh sách resubscribe lúc reconnect; debounce dùng `tx.wake_at(last_change + 250 ms)` chứ không dựa `IDLE_WAKE`.
12. Bổ sung test: `EXPLAIN QUERY PLAN` dùng index, v2 `up` lỗi thì giữ v1, sao lưu/khôi phục (copy sau checkpoint mở lại được), fixture client cũ gặp ack mới (trường lạ) và client mới gặp server cũ (error frame), pump bỏ subscription của run `lost` và của run xong resubscribe ở cursor. Down v2→v1 **mất `run_id`**: ghi rõ trong doc migration và test (persistence.md: "không hứa down khi mất dữ liệu" — chỉ dùng cho rollback khẩn cấp, có sao lưu).

> Đính chính (2026-12-02, pha thread 2 cấp): mục 2 nói SQLite không cho `DROP COLUMN` một cột nằm trong khóa ngoại. Kiểm lại với SQLite 3.54.1 của rusqlite: `ALTER TABLE … ADD COLUMN … REFERENCES …` rồi `DROP INDEX` + `DROP COLUMN` chạy được. Quyết định không dùng FK cho `message.run_id` vẫn đứng (giao dịch + index duy nhất đủ), chỉ lý do ở trên không đúng.
