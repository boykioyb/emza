# Evidence M2-T16c · Desktop với daemon thật

TL, 2026-12-01 (làm thay Dev-7 theo brief PO). Đã làm lại theo 4 điểm của PO lúc 21:3x. **Trạng thái: SUBMITTED.**

- Trên cửa sổ native thật với daemon thật: gõ không cần click → Enter → thấy bubble user và câu trả lời của mock (đang trả lời, xong, có usage, lỗi đã che).
- Titlebar không còn bị nút macOS đè.
- Header chat dùng `Breadcrumb` (có `Avatar`), footer dùng `StatusBar`.
- Gõ bằng bàn phím của người thật và bộ gõ IME (A-IME-1…4) **chưa** được kiểm.

## Ảnh cửa sổ native với daemon thật (bản build cuối)

- **Cách chụp:** `screencapture -l <window_id> -o`, kích thước 2200×1440 (Retina).
- **Nguồn:** `scripts/dev-desktop.sh`, gồm daemon `emza-server` thật, kênh dev, mock provider và socket trong thư mục tạm 0700.
- **Thời điểm:** 4 ảnh đầu chụp lúc 21:56–21:57 trên code cuối cùng của lần làm lại này, sau khi `ci-local` và `--check` đã chạy xong.

| Ảnh | Kịch bản | Thấy gì |
|---|---|---|
| [native-idle-breadcrumb-statusbar.png](native-idle-breadcrumb-statusbar.png) | `slow` | Vừa nối daemon, chưa gửi. Chữ "Emza · Runtime cục bộ" nằm sau 3 nút macOS, không bị đè. Header `[R] Runtime cục bộ / Trò chuyện`. Sidebar chỉ có `# general`, không còn "research". Footer `Runtime cục bộ … ● Đã kết nối` |
| [native-streaming.png](native-streaming.png) | `slow` | **Đang trả lời.** Bubble user "Viết giúp tôi một đoạn dài để thử stream", Leader "Đang trả lời", chữ stream tự xuống dòng có con trỏ, footer run `… · tokens: Unknown · 0 bước`, nút **Dừng** |
| [native-done-slow.png](native-done-slow.png) | `slow` | **Đã xong.** Cùng run, "Hoàn tất", `16.6s · tokens: Unknown · 0 bước`, composer trống, nút Gửi |
| [native-done-usage.png](native-done-usage.png) | `usage` | Bubble user "Đọc README và tóm tắt giúp tôi". Leader "Hoàn tất", `Hello`, `Công cụ · Read · xong`, `0.1s · tokens: 14 (observed) · 1 bước` (mock báo 12 input + 2 output). `Context: Unknown` |
| [native-error-masked.png](native-error-masked.png) | `error` | Bubble user "Thử lỗi hạn mức". Leader "Lỗi", khung đỏ chỉ có `provider_quota` / `Provider báo đã hết hạn mức.` (T14-F01). `tokens: Unknown` |
| [native-typed-no-click.png](native-typed-no-click.png) | `usage` | Chữ đã vào ô nhập dù **không click** trước khi gõ (sửa focus). Chụp trước khi gắn Breadcrumb/StatusBar |

Ảnh **trước khi sửa** (giữ lại làm đối chứng):

| Ảnh | Lỗi |
|---|---|
| [window-idle.png](window-idle.png) | Nút đóng/thu nhỏ/phóng to đè lên "Emza · Runtime cục bộ". Sidebar còn group mẫu "research" |
| [window-after-send.png](window-after-send.png) | Khung chat trống sau khi gõ và Enter: phím không vào ô nhập vì chưa có gì được focus |
| [native-streaming-overflow-before-fix.png](native-streaming-overflow-before-fix.png) | T16c-F01: chuỗi `xxx…` không có chỗ ngắt chạy ra ngoài cửa sổ. Titlebar cũ |

**Cách nhập liệu khi chụp:**
- Không có người gõ. Tôi gửi sự kiện bàn phím tổng hợp (CGEvent) vào cửa sổ đang chạy nền: chữ rồi Return, **không click**.
- App đi đúng đường thật: ô nhập Rune → `Chat::submit` → `run.start` qua socket → daemon → mock → event → giao diện. Không có hook gửi giả, không sửa code để chụp.
- Vì vậy ảnh **không** chứng minh việc gõ bằng bàn phím của người thật hay bằng bộ gõ IME.

## Bốn điểm PO yêu cầu

### 1. T14-F01: lỗi từ wire không lên màn hình

- `chat/view.rs` `safe_error(code)` chỉ trả cặp (mã, thông điệp) cố định cho các mã trong `emza_protocol::error_code`, cộng hai mã do desktop tự sinh (`disconnected`, `protocol`). Mã lạ thành `unknown_error · Run gặp lỗi.`
- Không có chỗ nào in `error.message`, cả trên màn hình lẫn trong `.label()`.
- Test hồi quy: `chat::tests_composer::t14_f01_error_text_from_the_wire_is_never_shown`.
  - Có ca dùng đúng chuỗi PO đưa: `provider_quota` + message `"Bearer abc123 /Users/user/.ssh"`.
  - Test kiểm nhãn của `run-error-*` là `provider_quota · Provider báo đã hết hạn mức.` và chuỗi gốc không có trong bất kỳ text hay nhãn nào.
  - Test kiểm thêm từng mảnh `Bearer`, `abc123`, `.ssh`, `/Users/`, `FAKE_tok_123`, `sk-FAKE`.
- Mutation: thay `safe_error` bằng mã và message gốc thì test exit 101.

### 2. Phím không vào ô nhập trên cửa sổ thật

- **Nguyên nhân:** sau khi app mở, không có phần tử nào được focus. CGEvent gửi vào cửa sổ (và phím người dùng gõ trước khi click) rơi vào khoảng không, nên `window-after-send.png` trống. Đây không phải lỗi transport: headless gửi phím thẳng vào phần tử đã focus nên vẫn PASS.
- **Sửa** (`chat/live.rs` `step`): khi phase chuyển từ bootstrap sang `Ready`, gọi `tx.focus_when_shown(composer::INPUT, false)`. Rune focus ô nhập ngay khi nó hiện và bỏ yêu cầu này nếu người dùng đã gõ hoặc click chỗ khác trước.
- **Test:** `t16c_composer_has_focus_after_bootstrap_without_a_click` chạy bootstrap, kiểm `composer-input` có focus, rồi gõ "chào" + Enter mà không click và kiểm có `run.start` và `user-bubble-0`. Mutation: bỏ dòng focus thì exit 101.
- **Native:** 4 ảnh ở trên đều gõ không click.

### 3. Titlebar

- `shell/mod.rs`: `App::new(spec).titlebar(Titlebar::new(40.0))`. App tự vẽ dải titlebar, macOS giữ 3 nút của nó ở trong dải.
- `shell/view.rs` `titlebar`: padding trái `insets.leading + space::MD` và padding phải `insets.trailing + space::MD`, lấy từ `Cx::chrome_insets()`. Rune báo phần nút hệ thống chiếm: bên trái trên macOS, bên phải trên Windows. Dải được đánh dấu `.window_drag()`.
- Test: `shell::tests::titlebar_keeps_clear_of_the_window_controls` đặt `ChromeInsets` (trái 76, phải 138) bằng `Runtime::set_chrome_insets`, rồi kiểm chữ tiêu đề bắt đầu sau 76 và nút Cài đặt kết thúc trước mép phải trừ 138.
- Mutation: bỏ `insets.leading` hoặc bỏ `insets.trailing` thì exit 101.

### 4. Breadcrumb, StatusBar, Avatar; bỏ group "research" khi chạy live

- **Header chat** (`chat/view.rs`): `Breadcrumb { project, title, note }` của Design, có `Avatar` bên trong.
  - Live: `Runtime cục bộ / Trò chuyện`.
  - Fixture: thêm ghi chú `Dữ liệu mô phỏng`.
  - Thay header tự vẽ cũ. Key `thread-header`, role `heading`, nhãn `project / title`.
- **Footer cửa sổ** (`shell/view.rs` `status_bar`): `StatusBar { left: project, health }`.
  - `health` lấy theo `State.connection`. Chưa có trạng thái kết nối thì là `Health::Unknown` ("Chưa rõ"), không bao giờ hiện là đã kết nối.
  - Desktop chưa có đường dẫn workspace nên bên trái là tên project.
- **Sidebar live** (`chat/live.rs` `ready`): khi chưa có thread nào dùng group, thay group mẫu của `Sidebar::default()` bằng group của thread daemon (`general`). Tôi chỉ dùng API công khai của sidebar, không sửa `sidebar/`.
- **Test:**
  - `t16c_fixture_chat_has_breadcrumb_header_and_unknown_status_bar`;
  - ca live trong `t16c_bootstrap_lists_then_creates_a_thread_and_shows_unknown_context`: nhãn header, không có ghi chú mock, footer `Runtime cục bộ, Đã kết nối`;
  - `t16c_live_sidebar_has_no_sample_groups`.
- **Mutation** (đều exit 101):
  - Unknown hiện thành Connected;
  - bỏ footer;
  - bỏ ghi chú fixture;
  - live bị gắn nhãn mock;
  - bỏ đoạn thay group.

## Một lệnh

```sh
scripts/dev-desktop.sh                              # build, chạy daemon (dev + mock), mở cửa sổ app
EMZA_MOCK_SCENARIO=slow scripts/dev-desktop.sh      # mock trả chậm ~15 s, để thử nút Dừng
EMZA_MOCK_SCENARIO=error scripts/dev-desktop.sh     # run lỗi provider_quota
scripts/dev-desktop.sh --check                      # headless, không mở cửa sổ (dùng cho CI/QA)
```

- Script build `emza-server`, `emza-providers-mock` và `emza-desktop` ở chế độ offline, locked.
- Daemon chạy với `EMZA_CHANNEL=dev`. Socket và DB nằm trong thư mục tạm quyền 0700. Khi app đóng hoặc khi nhấn Ctrl+C, script tắt daemon và xóa thư mục tạm.
- Script không đọc hay ghi `~/.emza`. Không dùng mạng, credential hay CLI provider thật, nên không tốn chi phí.
- Kịch bản mock: `usage` (mặc định), `no_usage`, `error`, `slow`, `disconnect`, `no_interrupt`.
- Exit code:
  - 0 khi xong;
  - 1 khi check fail;
  - 2 khi build hoặc harness lỗi;
  - nếu daemon từ chối khởi động, script trả về mã của daemon kèm giải thích: 78 config, 73 DB/socket, 75 socket bận…
- Sau mỗi lần chụp, tôi dừng script bằng SIGTERM rồi kiểm tra: còn 0 tiến trình `emza-server`/`emza-desktop` và 0 thư mục `/tmp/emza-desktop.*`.

## Lệnh và kết quả (lần làm lại, 2026-12-01 ~22:00)

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `CARGO_TARGET_DIR=target/tl-t02b scripts/ci-local.sh` | 0 | `CI-LOCAL: PASS`. Các gate fmt, check, clippy, test, doctest, check-architecture, arch-selftest, check-graph, graph-selftest và cargo-deny đều khớp kỳ vọng. 257 test pass, 1 ignored (test cần daemon, chạy trong `--check`) | [ci-local-20261201-rework.txt](ci-local-20261201-rework.txt) |
| `CARGO_TARGET_DIR=target/tl-t02b scripts/dev-desktop.sh --check` | 0 | `usage`, `no_usage`, `slow` 3/3 PASS với daemon thật | [dev-desktop-check-20261201-rework.txt](dev-desktop-check-20261201-rework.txt) |
| `cargo fmt --all -- --check` | 0 | | |
| `cargo test -p emza-desktop --offline --locked -- t14_f01 t16c_ titlebar_keeps_clear` | 0 | 7 pass, 1 ignored | |
| `cargo test -p emza-desktop --offline --locked` | 0 | 85 pass, 1 ignored | |
| Dọn sau khi chụp và `--check` | | 0 tiến trình emza, 0 thư mục `/tmp/emza-desktop.*` | |

- Mutation (mỗi lần sửa tạm một chỗ, chạy test liên quan, rồi khôi phục): cả 9 mutation đều exit 101. Danh sách mutation nằm ở 4 mục trên.
- Log của lượt trước: [ci-local-20261201-f01.txt](ci-local-20261201-f01.txt), [dev-desktop-check-20261201-f01.txt](dev-desktop-check-20261201-f01.txt), [dev-desktop-check-20261201.txt](dev-desktop-check-20261201.txt).

## Chế độ live trong app

- **Chọn nguồn:** bản release luôn dùng daemon. Bản debug chỉ dùng daemon khi `EMZA_DESKTOP_SOURCE=live`; ngoài ra vẫn dùng `dev_source`. Socket lấy từ `EMZA_SOCKET`, mặc định `$HOME/.emza/run/emza.sock`.
- **Thread và run** (`chat/live.rs`):
  - Lấy thread qua `thread.list`; nếu chưa có thì tạo bằng `thread.create("general", "Trò chuyện")`.
  - `run.start` gắn với `run_id` trong ack.
  - Nút Dừng gửi `run.interrupt`.
  - Event đi qua `live_source::EventSource` (T16a).
- **Unknown:** token, context và quota nếu không được báo thì hiện `Unknown`, không hiện 0.
- **Mất kết nối trước khi có ack:** run thành Failed `disconnected` và draft được trả lại.

## Chưa xác minh / giới hạn

- **Chưa có người gõ thật trên cửa sổ native.** Ảnh dùng sự kiện tổng hợp. Bàn phím thật và bộ gõ Telex/VNI/Nhật (A-IME-1…4) vẫn BLOCKED-USER: cần người chạy `scripts/dev-desktop.sh` và gõ thử. T13 vẫn **không DONE** cho tới khi A-IME-1…4 PASS.
- **Trạng thái kết nối hiện ở hai chỗ:** badge trên titlebar và `StatusBar` ở footer. Tôi giữ badge vì test S1 dựa vào nó. Hai vùng `role=status` có thể bị đọc hai lần với VoiceOver (chưa thử). Đề xuất: Design/Dev-8 chọn một chỗ.
- **Bên trái `StatusBar`** là tên project chứ không phải đường dẫn workspace như spec, vì desktop chưa có dữ liệu này.
- **Thay group mẫu của sidebar:** chỉ làm khi chưa có thread nào. Đồng bộ nhiều thread hay nhiều group từ daemon chưa làm.
- **App không tự khởi động daemon.** Nút "Khởi động" chỉ thử kết nối lại.
- **Lịch sử:** chưa tải lại khi mở lại app. Ca "đóng/mở lại UI thấy đúng trạng thái" của T16 nằm ở `scripts/e2e-slice.sh` (T16b, client example), chưa chạy qua UI.
  - **2026-12-02 (làn backend):** đã làm. UI tải lịch sử bằng `thread.history` và replay run, có test headless và chạy với daemon thật; xem [../T16c-backend/README.md](../T16c-backend/README.md). Giới hạn còn lại: run cũ chưa replay chưa có dòng "nội dung chưa tải" (bong bóng trả lời trống); sidebar live vẫn chỉ một thread.
- **Việc cần Dev-8** (vùng của Dev-8, tôi không sửa):
  - Inspector (`inspector/state.rs` `safe_error`) chỉ map 3 mã lỗi, các mã khác thành `unknown_error`; nên dùng chung hàm với chat.
  - `StreamText` trong `crates/design-system` vẫn dùng `.wrap()`; fix xuống dòng đang nằm ở `chat/view.rs`.
  - Ô bảng trong `chat/format.rs` chưa có `wrap_anywhere`.
