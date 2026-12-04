# Emza P06 — Parallel workers và Git worktree

POC M1-T11 chạy hai tiến trình mock provider, một tiến trình trên mỗi worktree Git. Mỗi ca tạo một repo riêng dưới `/tmp/emza-p06-*`. Test điều phối hai worker bằng tín hiệu sẵn sàng và pipe stdin, commit hai bản sửa trên hai nhánh rồi hợp nhất trong worktree tích hợp thứ ba. `main` trong repo fixture chỉ nhận fast-forward đến đúng revision vừa qua test.

```sh
cd poc/P06-worktrees
cargo test --locked -- --nocapture --test-threads=1
```

Yêu cầu Rust 1.99.1, `/usr/bin/git` và `/bin/sh`. Suite được xác minh với Apple Git 2.54.0 trên macOS arm64. Có thể thêm `--offline` trước `--` khi Cargo cache đã có dependency. Mỗi lệnh chạy dưới môi trường fixture với Git config hệ thống và cá nhân bị vô hiệu, hooks tắt và danh tính commit giả lập. Ba ca lần lượt kiểm tra merge sạch, conflict cùng dòng và merge sạch có regression. Sau mỗi ca, Git dọn các worktree bằng `git worktree remove`, rồi harness đóng thư mục fixture.

[Kết quả P06 và lệnh kiểm chứng](../../docs/poc/results/P06.md)
