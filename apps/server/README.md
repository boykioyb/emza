# emza-server

- **Purpose:** local daemon composition root: wires transport, storage, runtime, plugin-host.
- **Public API (M2-T08a):** binary `emza-server [--socket PATH] [--lifeline-stdin]`; socket default `$EMZA_SOCKET` or `$HOME/.emza/run/emza.sock`; `EMZA_LOG_DEBUG=1`. Exit: 0 ok, 64 bad args, 69 no HOME, 73 cannot create socket, 75 already running, 78 config or local state a restart cannot fix (a provider that cannot be configured; a database written by a newer version of Emza, reported in one fixed sentence on stderr and left untouched), 70 any other failure to start or accept loop failed. Backend comes from `wiring::backend()` (T08b).
  - **Vòng đời (R2-10, R2-11, [ADR-0019](../../docs/adr/ADR-0019-daemon-exit-codes-and-lifecycle.md)):** thứ tự khởi động là cấu hình (78), đường dẫn DB riêng tư (73), khóa DB (75), `bind` socket, rồi trong thread worker: mở store, migrate, quét `lost`, spawn provider, `ready`. Trước `ready`, `system.health` trả `phase=starting` ngay; lệnh khác chờ `ready` tối đa 10 s (script chờ socket không bị lỗi trong vài chục ms đầu) rồi mới bị từ chối (retryable). `system.health` đọc các atomics trong `wiring/lifecycle.rs`, không qua hộp thư worker.
  - **Phân loại lỗi:** lỗi do provider (crash, timeout, `invalid_provider_event`, event quá cỡ) thì run fail, daemon không thoát, `provider=down` khi tiến trình provider đã chết hoặc đã vi phạm giao thức. Lỗi storage hoặc bất biến thì `admitting=false`, `phase=draining`, thoát 70. Sau đó `run.start` bị từ chối.
  - `--lifeline-stdin`: stdin là đầu đọc của ống do supervisor giữ đầu ghi; EOF thì dừng sạch (thoát 0). Không có cờ thì không đọc stdin.
- **Allowed deps:** internal: see `deps crate` line for server (`docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** main.rs only wires; no business logic.
- **Tests:** `cargo test -p emza-server`.
- **Filled by:** M2-T08 (`docs/delivery/runs/M2/break-task.md`).

## Cấu hình wiring T08b

- **Chọn provider (R2-44, [ADR-0021](../../docs/adr/ADR-0021-package-registry-and-manifest.md)):** kênh `dev`/`test` chọn provider **qua registry gói**: `EMZA_PROVIDER` là id gói (`emza/mock-provider` khi không đặt), daemon seed gói built-in từ binary cạnh `emza-server` (hoặc `EMZA_MOCK_BIN`), hỏi `launch_spec` **một lần** lúc khởi động rồi chạy binary từ thư mục đã băm `<đường dẫn DB>.packages/packages/<digest>/`. `EMZA_PROVIDER_PROGRAM` và `EMZA_PROVIDER_ARGS` bị từ chối ở dev/test (thoát 78). Kênh `stable` giữ đường env: `EMZA_PROVIDER` (tên trong `hello`) + `EMZA_PROVIDER_PROGRAM` (+ `EMZA_PROVIDER_ARGS`), và từ chối provider dev/test (tên hoặc id) với thoát 78. Gói không `enabled`, đã `quarantined`, đang chờ duyệt, sai kênh, hay hash lệch: thoát 78 với một câu cố định (`provider_package_unusable`).
- `EMZA_MOCK_SCENARIO` (chỉ dev/test; không nằm trong allowlist env của provider production) chọn scenario của mock; mock tự mặc định `usage`. `EMZA_MOCK_BIN` chọn đường dẫn tuyệt đối đến binary mock.
- **Wire `package.*` (hợp đồng 15):** `package.list|install|enable|disable|uninstall`, actor là uid của peer; `install` chỉ ở dev/test, chỉ từ thư mục local tuyệt đối, publisher `emza` bị từ chối. Khai báo settings của gói được đăng ký lúc gói `enabled` (và lúc khởi động cho gói đang `enabled`), bị bỏ khi `disable`/`uninstall`; giá trị đã lưu được giữ (mồ côi, `get_effective` trả `setting_unknown`).
- `EMZA_DB` là đường dẫn tuyệt đối đến SQLite, mặc định `$HOME/.emza/emza.sqlite`. Thư mục chứa cần quyền riêng tư. Daemon tạo thư mục mới với 0700 và DB mới với 0600.
- **Đính kèm (hợp đồng 12, ADR-0025):** file nằm ở `<đường dẫn DB>.attachments/` (thư mục 0700, file 0600; một thư mục cho mỗi DB nên hai DB cùng thư mục không đụng nhau): `uploads/<id>.part` cho phiên đang tải (dọn lúc khởi động), `blobs/<aa>/<sha256>` cho file đã lưu (cùng nội dung là một blob). Giới hạn qua env, số sai hoặc ngoài khoảng thì thoát 78 với đúng một câu, không có giá trị mặc định ngầm: `EMZA_ATTACH_MAX_BYTES` (1 đến 1073741824, mặc định 20971520), `EMZA_ATTACH_MAX_FILES` (1 đến 16, mặc định 10), `EMZA_ATTACH_TTL_SECONDS` (60 đến 2592000, mặc định 86400: file đã tải mà chưa gắn vào tin thì hết hạn và bị dọn cùng blob của nó). Tối đa 16 phiên tải mở cùng lúc; phiên im quá 10 phút bị bỏ. DB v5 là một chiều với bản cũ (`E_SCHEMA_NEWER`), như v4.
- Worker sở hữu SQLite và provider. Hàng đợi command có giới hạn; replay dùng cursor loại trừ và phân trang. Run handle được coi như chuỗi opaque và dùng lại được khi mở SQLite. Khôi phục run đang chạy sau daemon crash và tự khởi động lại provider chưa được kiểm.

```sh
cargo build --offline --locked -p emza-server -p emza-providers-mock
workdir="$(mktemp -d)"
EMZA_CHANNEL=test EMZA_MOCK_SCENARIO=usage \
  EMZA_DB="$workdir/emza.sqlite" \
  target/debug/emza-server --socket "$workdir/emza.sock"
```

## Run the daemon (MVP, dev/test channel)

```
cargo build -p emza-server -p emza-providers-mock
mkdir -p ~/.emza && chmod 700 ~/.emza
EMZA_CHANNEL=dev EMZA_MOCK_SCENARIO=usage target/debug/emza-server
# socket: $EMZA_SOCKET or ~/.emza/run/emza.sock ; DB: $EMZA_DB or ~/.emza/emza.sqlite (dir 0700)
```
- `EMZA_MOCK_SCENARIO`: `usage` (default of the mock), `no_usage`, `error`, `slow`, `disconnect`, `no_interrupt` (scenario is fixed per daemon).
- `stable` has no default provider: set `EMZA_PROVIDER` and `EMZA_PROVIDER_PROGRAM` (the dev/test provider is refused there, exit 78).
- SIGTERM/SIGINT/SIGHUP: stops accepting, removes the socket, reaps the provider, exit 0 (`scripts/daemon-sigterm-check.sh`).
- Provider env is the fixed allowlist `emza_plugin_host::env::ALLOWED_ENV`; the parent environment is not forwarded.
