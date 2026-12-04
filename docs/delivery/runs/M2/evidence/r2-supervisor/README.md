# Evidence: chuỗi supervisor (R2-10, R2-11, R2-12)

- **Nhánh:** `m2/r2-supervisor` (từ `861a708`). **Trạng thái:** code xong, **chưa có test acceptance** (ADR-0028 #4). Không task nào lên quá SUBMITTED.
- **Hợp đồng:** [ADR-0019](../../../../../adr/ADR-0019-daemon-exit-codes-and-lifecycle.md) (bảng mã thoát, ngưỡng PROVISIONAL, lifeline).

## Việc đã làm
| Task | Nội dung | File chính |
|---|---|---|
| R2-10 | `system.health` (contract 13): `SystemCommand::Health`, `Health`, fixture round-trip; `Backend::health` không mặc định; 2 kết nối health-only dự trữ khi 64 kết nối thường đã đầy; `emza_client::system_health`; ADR-0019 | `crates/protocol/src/health.rs`, `crates/protocol/tests/{system_health.rs,fixtures/system-health-*.json}`, `crates/transport/src/{backend,server,wire,memory}.rs`, `crates/client/src/health.rs` |
| R2-11 | Health thật từ atomics; thứ tự khởi động lock, bind, `starting`, mở store + migrate + spawn provider, `ready`; lỗi provider thì fail run, lỗi storage thì exit 70; `start` kiểm `admission_error`; `--lifeline-stdin` | `apps/server/src/{main.rs,wiring.rs,wiring/lifecycle.rs,wiring/worker.rs,wiring/attachments.rs}`, `crates/runtime/src/service.rs`, `crates/application/src/provider.rs`, `crates/plugin-host/src/lib.rs` |
| R2-12 | `apps/supervisor` (`emza-supervisor`): nhóm tiến trình riêng, poll health, bảng mã thoát, backoff + jitter, breaker `crash_loop`, SIGTERM rồi `killpg`, lifeline | `apps/supervisor/**`, `Cargo.toml`, `docs/architecture/dependency-graph.md` |

## Lệnh sàn (mã thoát thật, ghi từ file đầu ra, không qua pipe; `--locked --offline`)
Chạy trên cây làm việc cuối (sau commit R2-12 và sửa cửa sổ `starting`):
| Lệnh | Exit |
|---|---|
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy -p emza-protocol -p emza-transport -p emza-client -p emza-runtime -p emza-application -p emza-plugin-host -p emza-server -p emza-supervisor -p emza-tests-harness --all-targets -- -D warnings` | 0 |
| `cargo test` cùng danh sách crate, `-j2` | 0 |
| `cargo run -p xtask -- check-architecture` | 0 (17 crate, 28 cạnh nội bộ, 28 cạnh ngoại) |
| `check-architecture --inject supervisor:storage` / `--inject supervisor:runtime` | 1 / 1 (đúng: cạnh cấm bị bắt) |
| `cargo deny check` | 0 (advisories, bans, licenses, sources ok); `Cargo.lock` chỉ thêm gói `emza-supervisor` |
| script `check-graph` (python) của `ci-local.sh` trên `dependency-graph.md` | 0 |
| `cargo check --workspace --exclude emza-desktop --exclude emza-design-system --all-targets` | 0 |
| `scripts/secret-scan.sh` | 0 (PASS, 0 findings) |
Không build, không test `emza-desktop`, `emza-design-system`. Kiểm bằng script: 53 literal hoặc pattern `AckResult` trong `apps/desktop` đều có `..`, nên trường `health` mới không làm vỡ chúng; `ThreadCommand` không đổi nên các `match` đầy đủ của desktop không đổi.

## Kiểm tay (không phải test acceptance; để R2-13 làm thành test)
Daemon thật (`emza-server` + mock) và supervisor, ngưỡng rút ngắn bằng `--unsafe-thresholds`:
| Ca | Kết quả |
|---|---|
| `system.health` daemon thật | `phase=ready`, `provider=up`, `schema_version=5`, `queue_capacity=32`, `last_tick_age_ms` ~10 ms |
| 64 kết nối thường chiếm hết, rồi `system.health` | trả lời bình thường; `thread.list` trên slot dự trữ bị từ chối "too many connections" (retryable) |
| `kill -9` daemon | supervisor log `daemon ended signal=9`, `restarting delay_ms=98`, daemon mới chạy lại, health trả lời |
| `kill -9` **supervisor** | daemon dừng sạch trong dưới 1 s (lifeline EOF), socket đã dọn. Cơ chế `std::io::pipe` hoạt động trên macOS cho ca mock; **chưa kiểm trên Linux** |
| SIGTERM supervisor | cả hai thoát 0, không còn provider mồ côi (mock) |
| Daemon giả thoát 0/64/69/73/75/78 | supervisor thoát đúng mã đó, đúng 1 lần spawn (không restart) |
| Daemon giả thoát 70/101/3/SIGSEGV | restart có backoff (81 ms, 205 ms với trần 200 ms), sau 4 crash `crash_loop`, supervisor thoát 70 |
| `SIGSTOP` daemon thật | health im lặng 5 lần, supervisor `reason=unresponsive`, SIGTERM chờ hết hạn rồi SIGKILL nhóm, daemon mới chạy sau ~5 s |
| Provider mock `disconnect` | run fail `provider_failed`, daemon không thoát, health `provider=down`; sau hạn 600 ms supervisor `reason=provider_down` và restart |
| `EMZA_ATTACH_MAX_BYTES=oops` (78) | daemon thoát 78, supervisor thoát 78, một lần spawn |
| Instance thứ hai trên cùng DB | 75, không restart, instance đầu không bị chạm |
| `--daemon` không tồn tại | log `cannot start the daemon`, thoát 71 |
| Ngưỡng dưới sàn 35 s không có `--unsafe-thresholds` | từ chối, thoát 64 |

## Chưa làm / chưa kiểm (không tuyên bố)
- **`phase=starting` khi migration dài:** chỉ có cơ chế (socket bind trước, atomics `starting`), chưa quan sát bằng tay: DB trống `ready` sau 18 đến 85 ms nên probe luôn thấy `ready`. Cần một DB lớn hoặc migration giả (R2-13).
- **Worker bị chặn, `last_tick_age_ms` tăng mà health vẫn trả lời:** chưa quan sát. `SIGSTOP` đóng băng cả tiến trình nên không chứng minh được; cần ca chặn worker riêng (R2-13).
- **Cửa sổ giữa `listening` và `ready`:** đo được 18 đến 85 ms trên DB trống. `scripts/e2e-slice.sh` và `scripts/dev-desktop.sh` chờ `-S socket` rồi gửi lệnh ngay, nên một lệnh thường **chờ `ready` tối đa 10 s** thay vì bị từ chối (`Worker::call`); `system.health` không chờ. Kiểm tay: 6 lần liên tiếp `thread.list` gửi ngay khi socket xuất hiện đều trả `ack`. Chưa chạy `e2e-slice.sh --real` (việc của session cha).
- **R2-13** (test chấm supervisor, failure injection, `scripts/supervisor-check.sh`): thuộc pha test.
- **Mã mở DB do storage:** `crates/storage` chỉ báo `E_STORAGE` cho mọi lỗi mở DB khác `E_SCHEMA_NEWER`. DB hỏng hoặc thiếu bước migration vẫn thoát **70** (bị restart tới khi breaker dừng), thay vì 78; quyền sai ở bước mở file vẫn 70, không 73 (chỉ các kiểm tra của `private_db_path` ra 73). Daemon đã nhận sẵn tên mã `E_DB_CORRUPT`, `E_MIGRATION` (78) và `E_DB_ACCESS` (73) để chuỗi storage (R2-01) chỉ cần phát ra.
- **Đĩa đầy:** cần lỗi retryable riêng của R2-01; chưa có, supervisor chưa có nhánh "degraded".
- **Provider thật có tiến trình cháu, daemon bị SIGKILL:** PARTIAL/Unknown (mục 5 của ADR-0019), cố ý để M3.
- `provider=down` có thể chậm một run: `PluginHost::is_alive` chỉ thấy provider chết khi đọc/ghi thất bại (không `try_wait` để giữ leader chưa reap cho `killpg` của T05-F01).
- Ngưỡng chưa đo trên tải thật (PROVISIONAL).
- Lifeline và `std::io::pipe`: chưa kiểm trên Linux.

## Quyết định tự chọn
1. `system.health` là `SystemCommand` riêng (không thêm biến thể vào `ThreadCommand`): các `match` đầy đủ của UI (`apps/desktop/src/chat/tests_t16c.rs`) không đổi nên `emza-desktop` vẫn biên dịch mà không phải sửa.
2. Slot dự trữ (2 kết nối health-only, tối đa 5 s) thay vì socket thứ hai.
3. `ProviderSession::is_alive` trả `Option<bool>` mặc định `None` (không bịa `true`).
4. `provider=down` dính (sticky) sau khi provider vi phạm giao thức, vì phiên provider không sửa được trong M2.
5. Daemon dùng `invalid_request` từ encoder (event quá cỡ frame) như lỗi do provider.
6. Bảng mã thoát và ngưỡng: xem ADR-0019 mục 2 và 6. Backoff 1 s, nhân đôi, trần 60 s, jitter 80..120%, breaker 5 crash trong 300 s, poll 5 s, K = 8, `stall` 45 s.
7. Mã thoát của supervisor: 0, mã của daemon cho 64/69/73/75/78, 70 `crash_loop`, 71 không spawn được.
8. Test cũ đổi có chủ ý: `apps/server/tests/db_lock.rs` (`a_database_from_a_newer_version...`): daemon `bind` trước khi mở DB nên dòng log `listening` (có đường dẫn socket) đứng trước; câu thông báo cố định vẫn là dòng cuối và không có gì sau nó.

## Lưu ý
- `crates/plugin-host/tests/mock_provider.rs::the_largest_file_is_read_without_waiting_a_poll_for_every_chunk` (giới hạn 3 s) thất bại một lần khi chạy song song với nhiều crate khác (13 s tổng); chạy riêng hoặc `-j2` thì qua (1.2 s). Không liên quan thay đổi này (chỉ thêm `is_alive`). Session cha nên chạy lại ở `ci-local`.
- `scripts/daemon-sigterm-check.sh` mục "provider reaped" đếm theo `pgrep -f "emza-providers-mock.*--scenario"` trên cả máy, nên thất bại khi session khác đang chạy mock (đã thấy một provider `--scenario demo` của `.worktrees/m2-integration`). Theo dõi riêng bằng đường dẫn binary của worktree này: 0 provider sau SIGTERM.
- **Cần session cha:** không có thay đổi ở `apps/desktop` hay `crates/design-system`. `apps/desktop` không bị ảnh hưởng vì `ThreadCommand` không đổi.

## Chạy supervisor bằng tay
Xem `apps/supervisor/README.md` mục "Run by hand".
