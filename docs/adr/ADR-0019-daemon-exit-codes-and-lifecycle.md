# ADR-0019: Hợp đồng mã thoát và vòng đời của daemon (supervisor, `system.health`)

- **Status:** proposed (subagent chuỗi `m2/r2-supervisor` viết theo mục 5.1 của `run2/plan.md`; TL chốt qua Q7 và Q8, mặc định theo plan) · bảng mã thoát và hợp đồng wire là **chốt**, ngưỡng thời gian là **PROVISIONAL** (chưa đo trên tải thật)
- **Owner:** TL
- **Ngày:** 2026-12-03
- **Nguồn:** `docs/delivery/runs/M2/run2/plan.md` mục 5.1, 7 (R1, R5), 12 (Q7, Q8); [ADR-0004](ADR-0004-ipc-rpc-transport-versioning.md) (đề xuất 2, bảng exit code của node); [ADR-0028](ADR-0028-features-first-then-tests.md).
- **Không đổi:** các lệnh wire cũ; việc daemon dọn socket khi dừng; cách chọn provider; `emza-server --version`.
- **Chưa kiểm chứng (Unknown/PARTIAL, ghi rõ ở mục 6):** daemon bị SIGKILL cùng provider thật có tiến trình cháu; đĩa đầy; mã thoát khi storage báo hỏng/quyền ở bước mở DB.

## Context
- Từ run 1, daemon thoát với 0/64/69/70/73/75/78 nhưng không có bảng nào nói **supervisor làm gì** với từng mã. launchd chỉ phân biệt 0 với khác 0 (ADR-0004), nên một DB hỏng hoặc một instance khác đang chạy sẽ bị restart mãi.
- Daemon chưa nói được nó đang `starting`, `ready` hay đang kẹt. Một worker bị chặn hợp lệ (ghi vào provider chờ tối đa 30 s, SQLite `busy_timeout` 5 s) trông giống một worker treo nếu chỉ nhìn "có trả lời hay không".
- Daemon mở DB và migrate **trước** khi `bind`: lúc migration dài, supervisor chỉ thấy "connection refused", không phân biệt được với daemon chết.

## Quyết định

### 1. Phương án
**B của plan 5.1:** `apps/supervisor` (`emza-supervisor`) là tiến trình cha của daemon; launchd/systemd (M8) chỉ giữ supervisor sống. Không dùng A (launchd một mình: không health, không đếm crash-loop), không dùng C (daemon tự giám sát: một process treo không tự thấy mình treo).

### 2. Bảng mã thoát của daemon (`emza-server`)

| Mã | Tên sysexits | Nguồn sinh ra | Supervisor |
|---|---|---|---|
| 0 | `EX_OK` | Dừng sạch: SIGTERM/SIGINT/SIGHUP, hoặc supervisor chết (lifeline EOF, mục 5) | **Không restart.** Supervisor coi là "đã dừng theo yêu cầu" và thoát 0 |
| 64 | `EX_USAGE` | Tham số sai | Không restart, báo lỗi |
| 69 | `EX_UNAVAILABLE` | Thiếu `HOME` và không có `--socket` | Không restart, báo lỗi |
| 70 | `EX_SOFTWARE` | Bất biến vỡ, accept loop lỗi, **wedge storage** (lỗi storage không retry được lúc chạy), lỗi khởi động chưa phân loại được (mục 6) | **Restart có backoff + jitter**, đếm crash-loop |
| 73 | `EX_CANTCREAT` | Không tạo/mở được socket hoặc đường dẫn DB riêng tư (quyền, đường dẫn) | Không restart, báo lỗi |
| 75 | `EX_TEMPFAIL` | Một daemon khác đang chạy (socket có người trả lời) hoặc khóa DB đang bị giữ | **Không restart, không giết, không nhận nuôi**; báo "instance khác" |
| 78 | `EX_CONFIG` | Cấu hình sai (provider không cấu hình được, `EMZA_ATTACH_*` sai); DB mới hơn bản này (`schema_newer`); (đã dự trù) DB hỏng / thiếu bước migration | Không restart, báo lỗi: restart không sửa được |
| 101 | (panic Rust) | `panic!` | Restart có backoff, đếm crash-loop |
| chết do tín hiệu | | SIGKILL/SIGSEGV/SIGABRT… không do supervisor gửi | Restart có backoff, đếm crash-loop |
| mã khác | | Không có trong bảng | Coi như crash (restart có backoff), log mã |
| (health quá hạn) | | `system.health` không trả lời K lần liên tiếp, `last_tick_age_ms` quá ngưỡng, `starting` quá lâu, hoặc `provider=down` quá hạn | Supervisor **SIGTERM, chờ có hạn, SIGKILL nhóm tiến trình**, rồi xử như crash |
| (đĩa đầy) | | `SQLITE_FULL` | **Dự trù, chưa có mã:** R2-01 ánh xạ thành lỗi retryable riêng; supervisor sẽ không restart vì đĩa đầy (restart không giúp). Đến lúc đó daemon không thoát |

**Lệch so với `sysexits.h` và ADR-0004:** `sysexits.h` định nghĩa 75 là `EX_TEMPFAIL` (thử lại sau được). Bảng này dùng 75 cho "instance khác đang chạy, **không** restart", theo đúng cách run 1 đã dùng nó. Hệ quả: một công cụ ngoài đọc `sysexits.h` sẽ tưởng 75 là "thử lại"; supervisor của ta thì không. Giữ 75 để không đổi mã đã phát hành. ADR-0004 đặt 77 (bị thu hồi) và 65/76 cho node: chúng thuộc `apps/node` (M5) và không dùng ở daemon cục bộ.

**Tách mã khởi tạo storage khỏi 70** (đề xuất plan 5.1): lỗi mở DB do quyền/đường dẫn → 73; DB mới hơn, hỏng, thiếu bước migration → 78; 70 chỉ còn cho bất biến vỡ, accept loop, wedge. Phần đã làm: `schema_newer` → 78; `private_db_path` (quyền, đường dẫn) → 73 trước khi mở DB. Phần **chưa làm được trong chuỗi này**: `crates/storage` chỉ báo `E_STORAGE` cho mọi lỗi mở DB khác (hỏng, thiếu bước, SQLite từ chối), nên daemon chưa phân biệt được và để 70. Daemon đã nhận tên mã dự trù `E_DB_CORRUPT`, `E_MIGRATION` (→ 78) và `E_DB_ACCESS` (→ 73) để chuỗi storage (R2-01) chỉ cần phát ra. Tới lúc đó, một DB hỏng bị restart tới khi breaker dừng (mục 4): chậm nhưng không mất dữ liệu.

### 3. Hợp đồng `system.health` (contract 13)
- Lệnh `system.health` (kiểu `SystemCommand`, tách khỏi `ThreadCommand` để không đổi các `match` của UI), ack mang `result.health`. Thêm vào, không đổi lệnh cũ; daemon cũ trả "unknown command type" và client biến thành `HealthError::Unsupported`.
- Reply: `protocol`, `daemon_version`, `schema_version?`, `phase` (`starting|ready|draining`), `admitting`, `provider` (`up|down|unknown`), `queue_depth?`, `queue_capacity?`, `last_tick_age_ms?`, `uptime_ms`. Trường chưa biết thì **vắng**, không bao giờ là 0; `phase` hoặc `provider` lạ (daemon mới hơn) decode thành `Unknown`.
- ≤ 1 KiB (`HEALTH_MAX_BYTES`); không đường dẫn, env, tên provider, nội dung run.
- **Không đi qua hộp thư lệnh của worker.** Reply đọc các atomics do vòng worker cập nhật mỗi lượt. Nếu đi qua hộp thư (hạn `CALL_TIMEOUT` 10 s) thì không phân biệt được "bận" với "treo".
- `Backend::health` **không có cài đặt mặc định**: mọi backend, kể cả `MemoryBackend`, cài tường minh. Một mặc định `starting` sẽ khiến supervisor giết một backend khỏe; một mặc định `ready` sẽ che một backend hỏng.
- **Health trả lời khi 64 kết nối thường đã đầy:** chọn **chừa slot** (không dùng socket thứ hai, vì socket thứ hai cần thêm đường dẫn, quyền, dọn dẹp và một bề mặt tấn công nữa). Khi 64 slot thường đã đầy, tối đa `HEALTH_RESERVED_CONNECTIONS` = 2 kết nối kế tiếp được nhận ở chế độ health-only: chỉ trả lời `system.health` rồi đóng, sống tối đa 5 s, mọi lệnh khác bị từ chối "too many connections". Giới hạn: một client cùng uid chiếm cả 2 slot dự trữ liên tục (mỗi kết nối ≤ 5 s) vẫn có thể làm supervisor thấy `Refused`; supervisor **không** tính `Refused` là daemon treo (chỉ log).
- `phase`:
  - `starting`: socket đã bind, khóa DB đã giữ, đang mở/migrate store và spawn provider; `system.health` trả lời ngay, lệnh khác **chờ `ready` tối đa 10 s** (cùng hạn `CALL_TIMEOUT` của lệnh thường) rồi mới bị từ chối bằng lỗi retryable "daemon is starting". Lý do: `scripts/e2e-slice.sh` và `scripts/dev-desktop.sh` coi "socket tồn tại" là "daemon phục vụ được"; cửa sổ giữa `listening` và `ready` đo được 18 đến 85 ms trên DB trống, và một lệnh đến trong đó không được nhận lỗi;
  - `ready`: phục vụ lệnh;
  - `draining`: đang dừng; không nhận run mới.

### 4. Thứ tự khởi động và phân loại lỗi trong daemon (R2-11, Q8)
- **Thứ tự:** phân tích cấu hình (78) → đường dẫn DB riêng tư (73) → **khóa DB** (75/73) → **`bind`** (75/73) → health `starting` → mở store + migrate + quét `lost` + spawn provider → `ready`. Lỗi ở bước sau `bind` được ghi vào atomics và daemon thoát với mã tương ứng (78 hoặc 70).
- **Lỗi do provider** (crash, timeout, `invalid_provider_event`, event quá cỡ, auth, quota): **fail run, daemon không thoát**; đếm lỗi liên tiếp (chỉ để log); `provider=down` khi tiến trình provider đã chết hoặc đã vi phạm giao thức. Run kế tiếp của một provider đã chết cũng fail ngay. Respawn provider trong tiến trình hoãn tới M3 (Q8).
- **Lỗi storage/bất biến:** thử lại tối đa 3 lần liên tiếp (lỗi retryable) hoặc ngay (không retry được), rồi `admitting=false`, `phase=draining`, log chỉ có mã, thoát **70**.
- `Wiring::start` kiểm `admission_error`: sau lỗi đó `run.start` trả lỗi rõ và **không** để run ở `Queued`.
- `provider=down` kéo dài quá hạn thì supervisor restart daemon (cùng đường khôi phục: khởi động lại, quét `lost`, replay). Provider hỏng tất định thì breaker `crash_loop` dừng và báo.

### 5. Dọn tiến trình: lifeline supervisor → daemon
- Supervisor tạo ống `std::io::pipe()` (ổn định từ Rust 1.87, không thêm crate, chạy macOS và Linux) cho mỗi lần spawn, giữ đầu ghi, đưa đầu đọc cho daemon làm **stdin**. Daemon chạy với `--lifeline-stdin` thì có một thread chặn đọc stdin; EOF (supervisor chết, kể cả SIGKILL, vì kernel đóng đầu ghi) → daemon dừng sạch như nhận SIGTERM (thoát 0). Không có cờ thì daemon không đọc stdin (chạy tay trong terminal không bị ảnh hưởng).
- macOS không có `PDEATHSIG`. Ứng viên kqueue (`nix` feature `event`) **không dùng**: phải thêm feature vào pin `nix` và chưa đọc API.
- Supervisor chỉ kill `Child` do chính nó giữ: `Command::process_group(0)` cho daemon, `killpg` nhóm đó (nhóm do nó tạo, leader chưa được reap nên pid không thể bị tái sử dụng). Không kill theo tên hay pid lưu file. **Không nhận nuôi** daemon đang chạy từ trước: gặp mã 75 chỉ báo.
- Daemon → provider: daemon `killpg` nhóm provider khi dừng (T05-F01, đã có ở `PluginHost`).
- **PARTIAL/Unknown:** daemon bị SIGKILL (không phải dừng sạch) cùng một provider thật có tiến trình cháu: provider ở nhóm riêng nên `killpg` của supervisor không chạm tới. Với mock, provider thoát khi stdin EOF nên ca này PASS mà không chứng minh gì cho provider thật. Cần định danh nhóm + thời điểm khởi tạo trước khi kill (không kill theo pid cũ); giải ở M3 cùng T05-F01. Không tuyên bố đã giải.

### 6. Ngưỡng và breaker (PROVISIONAL, cấu hình được bằng cờ của supervisor)
| Tham số | Mặc định | Lý do |
|---|---|---|
| Chu kỳ poll health | 5 s | Đủ thưa để không tạo tải, đủ dày để thấy treo trong một phút |
| Hạn mỗi lần probe | 3 s | Reply nhỏ và đọc từ atomics |
| Health không trả lời liên tiếp K | 8 lần (40 s) | **Sàn > 35 s**: worker có thể bị chặn hợp lệ 30 s (ghi provider) + 5 s (`busy_timeout`). Cờ chỉ cho K × chu kỳ dưới 35 s khi có `--unsafe-thresholds` (dành cho test) |
| `last_tick_age_ms` tối đa khi `ready` | 45 s | Cùng sàn, cộng dư 10 s |
| `starting` tối đa | 300 s | Migration dài hợp lệ; quá thì coi là kẹt |
| Chờ socket xuất hiện sau spawn | 30 s | Daemon bind ngay sau khi giữ khóa DB |
| `provider=down` liên tục | 60 s | Cho một lỗi thoáng qua, rồi restart |
| Backoff | 1 s gốc, nhân đôi, trần 60 s, jitter ±20% | Jitter lấy từ `RandomState` của std, không thêm crate |
| Reset bộ đếm backoff | sau khi daemon `ready` liên tục 60 s | |
| Breaker `crash_loop` | 5 crash trong cửa sổ 300 s | Vượt thì **dừng restart**, log, supervisor thoát 70 |
| Chờ SIGTERM trước SIGKILL nhóm | 10 s | |

Không có ngưỡng nào được đo trên tải thật; khi có số đo (R2-13, soak M8) thì sửa bảng này, không sửa lặng lẽ trong code.

### 7. Mã thoát của chính supervisor
0 = dừng theo yêu cầu (SIGTERM/INT/HUP, hoặc daemon thoát 0); mã của daemon (64, 69, 73, 75, 78) khi daemon thoát với mã không restart; 70 = breaker `crash_loop`; 71 (`EX_OSERR`) = không spawn được daemon; 64 = tham số sai.

### 8. Log
Supervisor chỉ log **mã** và lý do cố định (`exit`, `signal`, `reason`, `attempt`, `delay_ms`): không env, không đường dẫn, không nội dung run, không chuyển tiếp stderr của daemon vào log của nó (stderr của daemon vẫn chảy ra stderr chung). Daemon giữ cách log của run 1, trong đó dòng `listening` của transport có đường dẫn socket (đường dẫn người dùng tự chọn bằng `--socket`/`EMZA_SOCKET`; chưa đổi, ghi ở đây để không nói quá).

## Hệ quả
- Supervisor chỉ phụ thuộc `emza-client`, `emza-protocol`, `emza-telemetry` và `nix`; **không** `storage` hay `runtime` (kiểm bằng `cargo xtask check-architecture`).
- `crates/client` có thêm một hàm duy nhất, `system_health`, ngoài `Client`: một kết nối ngắn với hạn cứng cho mỗi lần probe.
- Việc kiểm chứng (R2-13: kill -9 ở từng pha, SIGSTOP, provider chết kéo dài, DB mới hơn, supervisor bị kill -9, migration dài) thuộc pha test (ADR-0028). Đến lúc đó, bảng mục 2 và mục 6 chưa được coi là đã kiểm.

## Phương án đã loại
- **Socket health riêng:** thêm bề mặt (đường dẫn, quyền, dọn socket, kiểm uid lần hai) mà một slot dự trữ đã giải được.
- **Health đi qua hộp thư worker:** không phân biệt bận với treo.
- **kqueue cho lifeline:** chỉ macOS, cần thêm feature `nix`, chưa đọc API; ống `std::io::pipe` chạy cả hai OS.
- **Daemon tự respawn provider:** hoãn M3 (Q8).
