# M1-07 / M1-T00 — Pin toolchain Rust + Rune

Trạng thái: **PASS** (non-critical phần chưa kiểm ghi ở "Chưa kiểm chứng")
Người làm: DevOps. Ngày kiểm: 2026-12-01 (Asia/Saigon). Không chi phí, không credential, không git init/push.

## Môi trường
- macOS 27.0 (Darwin 27.0.0), arm64, Apple M4, RAM 16 GB
- rustup 1.29.0. Default toolchain máy giữ nguyên `stable` = rustc 1.94.1 (không đổi toàn máy).

## Bản pin
| Mục | Giá trị | Nguồn / ngày |
|---|---|---|
| Rune git rev | `71add23e500d76f4fc62802b5b8203ed111c6c03` (2026-12-01T06:59+01:00, nhánh `dev`) | https://github.com/anomalyco/rune · 2026-12-01 |
| Rust | **1.99.1** (rustc 58cf8f9c3 2026-10-13; cargo 1.99.1; clippy 0.1.99; rustfmt 1.10.0) | `rust-toolchain.toml` của Rune tại rev pin |
| Edition | 2024 (workspace Rune) | Cargo.toml:205 |
| Targets | `wasm32-unknown-unknown` | rust-toolchain.toml của Rune |
| cargo-deny | 0.22.2 (cài bằng `cargo +1.99.1 install cargo-deny --locked`) | crates.io |

Lý do chọn rev: upstream `dev` lúc kiểm là `27807fd848260913acc089f959a8f72bdd275bb5` (hơn candidate 1 commit, `feat(text): El::no_wrap_range`, 32 file). Cùng toolchain 1.99.1. Giữ candidate `71add23e` vì đã ghi trong M0 và commit mới chỉ thêm tính năng text, không cần cho M1. P01 có thể nâng rev nếu cần `no_wrap_range`; khi đó ghi ADR/cập nhật file này.

MSRV Emza = bản pin 1.99.1 (theo yêu cầu M1-T00). MSRV thực tế của Rune (bản cũ nhất build được): UNKNOWN, không thử.

## Lệnh và kết quả (exit code thật)
Chạy trong `poc/rune-upstream/` (clone blobless, checkout rev pin; thư mục này có `rust-toolchain.toml` nên cargo tự dùng 1.99.1).

| # | Lệnh | Exit | Kết quả |
|---|---|---:|---|
| 1 | `rustup toolchain install 1.99.1 --profile minimal -c clippy -c rustfmt -t wasm32-unknown-unknown --no-self-update` | 0 | installed, ~11s |
| 2 | `cargo +1.99.1 --version` / `rustc +1.99.1 -vV` | 0 | 1.99.1 |
| 3 | `cargo build -p hello` | 0 | Finished dev, 1m02s (1 warning dead_code trong rune, không phải lỗi) |
| 4 | `cargo run -q -p hello -- --snap ../out/hello.png --scene on` (headless) | 0 | PNG 640x400 (6146 byte); gpu init 354.5 ms, first frame 13.6 ms |
| 5 | `cargo test -q -p hello` | 0 | 1 passed, 0 failed |
| 6 | `cargo clippy --version`, `cargo fmt --version` | 0 | clippy 0.1.99, rustfmt 1.10.0 |
| 7 | `cargo deny --version` (trước khi cài) | không ghi (lệnh qua pipe) | `no such command: deny` |
| 8 | `cargo +1.99.1 install cargo-deny --locked` | 0 | cargo-deny 0.22.2 |
| 9 | `cargo deny --version` | 0 | cargo-deny 0.22.2 |

Evidence file: `poc/out/hello.png` (ảnh headless). Chưa chạy `cargo deny check` trên workspace Rune/Emza.

## Đề xuất `rust-toolchain.toml` (chưa tạo ở root — làm ở M2)
```toml
[toolchain]
channel = "1.99.1"
components = ["clippy", "rustfmt"]
targets = ["wasm32-unknown-unknown"]
profile = "minimal"
```
Kèm khi dùng Rune làm git dependency: `rune = { git = "https://github.com/anomalyco/rune", rev = "71add23e500d76f4fc62802b5b8203ed111c6c03" }` + khối `[patch.crates-io]` 8 crate cùng rev (xem version-candidates.md §2).

## Chưa kiểm chứng
- Chỉ chạy headless (`--snap`); chưa mở cửa sổ GUI thật, chưa kiểm IME/resize (thuộc P01).
- Chưa thử Rune làm dependency từ crate ngoài (git dep + `[patch]`), chỉ build example trong repo upstream.
- Chưa build target wasm32; chưa `cargo deny check` (cần cấu hình deny.toml, M2).
- MSRV thực tế của Rune; macOS 27 chưa được upstream xác nhận (build/chạy thực tế OK trên máy này).
- `poc/rune-upstream/` và `poc/out/` là artifact thử, không đưa vào sản phẩm; `target/` chiếm dung lượng (xoá được).
