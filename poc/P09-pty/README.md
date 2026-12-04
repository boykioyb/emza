# Emza P09 — Native PTY

POC M1-T05 kiểm tra PTY trên macOS. Daemon giữ tiến trình con, trạng thái màn hình VT và lease theo tab. Client headless trong `tests/p09.rs` mở socket riêng, gửi input/resize và đọc snapshot qua Unix domain socket. Xem tiêu chí và kết quả ở [P09.md](../../docs/poc/results/P09.md).

## Chạy

Yêu cầu Rust 1.99.1, locale `en_US.UTF-8` và Vim/less của hệ thống trong `/usr/bin`. Test tự tạo thư mục fixture riêng trong `/tmp`, chạy daemon riêng và dọn sau mỗi ca.

```sh
cd poc/P09-pty
cargo test --locked -- --nocapture
```

`src/lib.rs` định nghĩa request/response cho POC. Mỗi frame là độ dài 4 byte big-endian rồi đến JSON. `Open` chọn một fixture cố định. Client có thể quan sát bằng `Snapshot`. `Input`, `Resize` và `Release` yêu cầu token của chính kết nối đang giữ lease trên tab. Nếu `Written.bytes` thấp hơn độ dài yêu cầu, client có thể gửi tiếp phần còn lại. Release hoặc ngắt socket thu hồi lease ngay khi daemon xử lý sự kiện đó.

Daemon có tối đa 4 tab và 4 kết nối đang xử lý, 100 hàng scrollback mỗi tab, và giới hạn lưới 60×160, input 256 byte, request 4 KiB, response 512 KiB. Deadline đọc hoặc ghi frame là 5 giây. Khi nhận SIGTERM hoặc sau 20 giây, daemon đóng socket và PTY, rồi thu hồi tiến trình con trực tiếp. Giao thức phục vụ fixture local, dùng thư mục 0700, socket 0600 và kiểm tra UID của peer. Các giới hạn này dùng cho POC.
