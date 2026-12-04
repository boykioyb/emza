# Tích hợp lần 6 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp phần còn lại của hợp đồng chốt 10 (làn backend) và giao diện feed kiểu MausBot (Lô 12, M2-T32, làn UI). Đây là lần đầu mã của cả hai làn chạy chung trên một nhánh.

## Gộp gì
| Bước | Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|---|
| 1 | `claude/exciting-kowalevski-5531f9`: `GroupPager` trong client, mục e2e `[feed]`, ADR-0023, NFC (Unicode Normalization Form C) cho tiêu đề thread ở daemon, evidence `group-feed-wire/` | `74ec729` | `19ddcc4` |
| 2 | `m2/feed`: sidebar group, feed thẻ thread gốc, màn hình thread, thẻ thread con, các dialog tạo (evidence `group-feed-ui/`) | `ab7e51b` | `779dfad` |

- **Thử trước** bằng `git merge-tree --write-tree`:
  - bước 1 không xung đột;
  - bước 2 chỉ xung đột `STATUS.md`: hai bên cùng thêm một mục mới vào cùng chỗ. Giữ cả hai, mục backend trước.
  - `break-task.md` và `test-checklist.md` tự gộp được.
- **Tác giả:** `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' c181870..74ec729 c181870..ab7e51b` trống).
- `m2/feed` đã gộp `m2/integration` `c181870` trước đó, nên `Cargo.lock` không xung đột: `jiff` của desktop và `unicode-normalization` của server cùng có mặt.

## Gate (`target/` riêng của worktree này, trên `779dfad`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (lần 1) | **1** | mọi gate xanh (690 pass, 0 fail, 3 ignored) trừ `cargo-deny` | [ci-local.log](ci-local.log) |
| `cargo fetch --locked` | 0 | tải `jiff-static v1.0.3` từ crates.io (checksum khoá trong `Cargo.lock`) | [cargo-fetch.log](cargo-fetch.log) |
| `scripts/ci-local.sh` (chạy lại) | 0 | 690 pass, 0 fail, 3 ignored; `cargo deny`: advisories, bans, licenses, sources ok | [ci-local-rerun.log](ci-local-rerun.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow PASS (gồm group → thread → thread con trên daemon thật) | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 38 PASS, gồm mục `[feed]` của hợp đồng 10; E2E-SLICE: PASS, cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt).

### Vì sao `cargo deny` đỏ ở lần 1
- **Nguyên nhân:** `deny.toml` đặt `[graph] all-features = true`, nên `cargo deny` dựng đồ thị với feature `static` của `jiff`, kéo theo `jiff-static`. Build của desktop không bật feature này, nên crate chưa từng được tải vào cache cargo. Vì vậy `cargo metadata` (cargo-deny gọi ở chế độ offline) báo "failed to download `jiff-static v1.0.3`".
- **Làn UI không gặp lỗi này** vì đã chạy ci-local với `EMZA_CI_DENY=0` và ghi rõ là SKIPPED.
- **Cách sửa:** `cargo fetch --locked` tải crate còn thiếu, rồi chạy lại toàn bộ ci-local.
- **Kết quả:** license của `jiff`, `jiff-core` và `jiff-static` qua được allowlist. Bộ cảnh báo `duplicate` y hệt lần 5 (so bằng `diff`), nên `jiff` không thêm bản trùng nào.
- **Ghi chú:** ở máy sạch hoặc CI, cần `cargo fetch` có mạng trước `cargo deny`; build offline vẫn không cần `jiff-static`.

## Thử bằng tay
```bash
scripts/dev-desktop.sh
```
Lệnh mở app với daemon thật và provider giả, trong một thư mục tạm 0700: không mạng, không credential, không tốn tiền, không đụng `~/.emza`.

## Giới hạn
- **Chưa kiểm bằng mắt trên cửa sổ macOS thật**, chưa kiểm VoiceOver và gõ tiếng Việt qua A-IME (BLOCKED-USER). Làn UI chỉ có 14 ảnh `--snap` offscreen.
- **Daemon thật với nhiều trang** (hơn 50 thread gốc, hơn 100 group) mới được phủ ở test có transport giả và e2e của wire, chưa phủ qua giao diện.
- **Còn mở từ review của Lô 12:** request `group.list` / `thread.list` chưa có timeout riêng (L12-F06); dấu chưa đọc không lưu qua phiên; trần 20 trang thẻ con bị cắt mà không báo.
- **Số đo 20 000 thread** (của làn backend, lần gộp này không đo lại): thường 2,8 ms một trang; có một lần một trang roots lên 8,9 ms, vẫn dưới ngưỡng 10 ms nhưng biên mỏng.
- **`m2/threads`** (WIP `887b0d6`) không gộp và đã nghỉ: Lô 12 thay thế nó.
