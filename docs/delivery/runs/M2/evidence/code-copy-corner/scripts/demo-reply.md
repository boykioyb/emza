Được, mình thêm phần kiểm tra và chạy thử.

Đây là hàm kiểm tra tính liên tục của `seq`:

```rust
fn is_contiguous(seqs: &[u64]) -> bool {
    seqs.windows(2).all(|pair| pair[1] == pair[0] + 1)
}
```

Các bước tiếp theo:

1. Chạy `cargo test -p emza-client`.
2. Chạy `scripts/e2e-slice.sh --real` và đọc mục `[restart]`.
3. Ghi kết quả vào `STATUS.md`.
