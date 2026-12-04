# M2-T14 — S3 Chat streaming

Ngày 2026-12-01, macOS arm64, Rust 1.99.1, Rune `71add23e`. Phạm vi là UI debug với replay T10a trên hợp đồng T02. Fixture và case tổng hợp dùng dữ liệu mẫu. Composer thuộc T13. IPC, gửi lệnh và reconnect thật thuộc T16.

| Lệnh | Exit | Bằng chứng |
|---|---:|---|
| `cargo test --locked --offline -p emza-desktop chat::tests -- --nocapture --test-threads=1` | 0 | 9 test, gồm 7/7 fixture. [Log](headless.txt) |
| `cargo build --locked --offline -p emza-desktop` | 0 | Build debug từ worktree riêng. [Log](snapshots.txt) |
| `target/debug/emza-desktop --theme <dark hoặc light> --size 1100x720 --snap <ảnh> --tree <cây>` | 0 × 6 | Chọn fixture/offset bằng biến môi trường bên dưới. [Log](snapshots.txt) |
| `cargo fmt -p emza-desktop -- --check` | 0 | Format riêng desktop đạt. |
| `scripts/ci-local.sh` | 1 | Gate fmt khác kỳ vọng ở `apps/server/src/main.rs`, `crates/telemetry/src/lib.rs`, `crates/transport/src/{memory,server,wire}.rs`. Check, Clippy, test, doctest, kiến trúc, graph và cargo-deny đều đạt exit mong đợi. Desktop 44/44. [Log](ci-local.txt) |

| Trạng thái | `EMZA_CHAT_SCENARIO` | `EMZA_CHAT_AT_MS` | Dark | Light |
|---|---|---:|---|---|
| Đang trả lời | `normal` | 250 | [PNG](streaming-dark.png) | [PNG](streaming-light.png) |
| Đã dừng | `interrupted` | 600 | [PNG](interrupted-dark.png) | [PNG](interrupted-light.png) |
| Lỗi | `failed` | 1000 | [PNG](failed-dark.png) | [PNG](failed-light.png) |

Đã đối chiếu cây và ảnh đầu ra. Sáu PNG đều 2200×1440 px. Cây xác nhận trạng thái, user bubble, nút Dừng hoặc Thử lại có focus và nằm trong khung tương ứng. Mã lỗi là `provider_failed`. Màu nền dark và light khác nhau.

## Acceptance và kiểm tay

| Điều kiện | Kết quả |
|---|---|
| S3-1 | PASS headless. User và Starting có ở frame đầu tiên. Delta hiển thị từ mốc fixture 200 ms. |
| S3-2 | PARTIAL. 5.010 ký tự đã render và giữ nội dung. 20 mẫu update+frame debug có p95 49,06 ms, max 51,82 ms. Mẫu headless vượt 16 ms. Native chưa đo. |
| S3-3 | PASS headless. Cuộn lên giữ offset khi có delta; nút Tin mới về đáy và khôi phục follow. |
| S3-4, S3-5 | PASS headless. Dừng chuyển UI ngay. Sau 5 s thiếu ack báo chưa xác nhận. Event Interrupted khóa phần text đã nhận. |
| S3-6 | PASS headless. Kiểm mã lỗi và click Thử lại. Run mẫu mới có hàng riêng, giữ hàng lỗi. |
| S3-7, S3-8 | NOT RUN. Cần gắn view với client thật và dữ liệu lịch sử tại T16 để kiểm mất mạng, resume và reopen. |
| S3-9 | PASS headless. Kiểm clipboard trong bộ nhớ, bảng cuộn ngang trong bubble ở 500 pt và nội dung Việt/Nhật. |
| S3-10 | PARTIAL. 2.000 tin kiểm virtual rows, shell có trạng thái loading/empty. Loading lịch sử và thread rỗng với dữ liệu thật đang chờ kết nối sidebar/client. |
| S3-11 | PARTIAL. Label của body/status được kiểm headless và view dùng `LiveRegion::Polite`. Chưa nghe VoiceOver trên macOS. |
| S3-12 | PASS headless. Fixture unknown vẫn append đúng và không lộ nội dung nội bộ. |

Kiểm tay trên bản debug bằng `EMZA_CHAT_SCENARIO=interrupted cargo run --locked -p emza-desktop`, bấm Dừng sau khi có delta và trước ack ở giây thứ 6. Với `failed`, đợi mã lỗi rồi bấm Thử lại, kiểm hàng lỗi còn nguyên. Với `no-interrupt-support`, kiểm không có nút Dừng. Preview replay mặc định chạy 0,1× để có thời gian thao tác.

Đã đổi `apps/desktop/src/chat/{mod,state,view,format,tests}.rs`, `apps/desktop/src/main.rs`, `apps/desktop/src/shell/{mod,state,view}.rs`, bỏ cầu token `shell/theme.rs`. Shell dùng `Theme`, `InspectorTab` và nội dung của `ConnectionBanner`. Nút khởi động runtime vẫn dùng shell binding do API banner tại pin hiện tại không cho gắn handler vào nút con. Giữ nguyên `dev_source.rs`, design-system và phần client đang tích hợp.
