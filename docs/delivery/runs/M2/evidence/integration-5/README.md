# Tích hợp lần 5 · `m2/integration` (2026-12-02)

TL (session cha thay TL). Gộp phần daemon của hợp đồng chốt 10, để làn UI (`m2/feed`) chạy feed với daemon thật thay cho transport giả.

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `claude/exciting-kowalevski-5531f9` | `a2fc68d` (storage: trang group, feed thẻ thread) và `25879c6` (transport, server: `group.list`, `group.create`, `thread.list` theo `kind`) | `96c5552` |

- **Xung đột:** không có (thử trước bằng `git merge-tree --write-tree`).
- **Tác giả:** `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' 8586f27..25879c6` trống).
- **Phụ thuộc mới:** cạnh `emza-server → unicode-normalization` (chuẩn hoá NFC tiêu đề group), đã khai trong allowlist kiến trúc; `Cargo.lock` thêm 1 dòng. `cargo deny` trong ci-local: advisories, bans, licenses, sources đều ok.
- **Từ báo cáo của làn backend:** không cần migration. Phép đo 20 000 thread cho trang chậm nhất 4,6 ms (ngưỡng 10 ms đặt trước khi đo). Phép đo là test `#[ignore]` `measure_the_pages_over_20000_threads` (`crates/storage/tests/feed.rs`); log đo sẽ nằm ở evidence `group-feed-wire/` của làn backend. Lần gộp này không chạy lại phép đo.

## Gate (`target/` riêng của worktree này)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 619 pass, 0 fail, 3 ignored | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | E2E-SLICE: PASS, cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code của cả bốn lệnh ghi lúc chạy ở [exits.txt](exits.txt).

Ba test bị bỏ qua: test round-trip với daemon thật của desktop (chạy riêng trong `--check`) và hai phép đo (phân trang `thread.list`, feed 20 000 thread).

## Giới hạn
- **e2e chưa có mục cho hợp đồng 10:** `e2e-slice.sh --real` vẫn chỉ phủ các luồng cũ cùng phân trang `thread.list`. Mục e2e cho `group.list`/`group.create`/feed, client pager cho group và feed, đột biến, ADR-0023 và evidence `group-feed-wire/` là phần còn lại của làn backend.
- **Chưa có giao diện feed:** làn UI đang làm trên nhánh `m2/feed`; desktop ở nhánh này chưa gọi API mới nào.
