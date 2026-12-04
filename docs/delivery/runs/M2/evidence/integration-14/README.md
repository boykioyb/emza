# Tích hợp lần 14 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp hai làn:
- **Lát 2 của hợp đồng 12** (làn backend): daemon nhận file đính kèm thật.
- **Lô 17.1** (làn UI): huy hiệu, header và feed giống demo Rune.

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `m2/attachments-wire` (cắt từ `m2/integration` `96b091e`) | `73b01eb` | `78dd5f0` |
| `m2/composer-polish` (đã gộp `m2/integration` `a2dcf63` bằng `12bab06`) | `51bdb9f` | `d7c2a25` |

- **Lát 2** (`04bf29d`, `5ef34d4`, `d18f120`, `85d946a`, `6016f55`, `d25aa32`, `73b01eb`):
  - Provider đọc byte của tin qua host, không bao giờ qua đường dẫn (SDK, `plugin-host`, mock).
  - Storage v5 (bảng `attachment`) và kho file theo hash.
  - Daemon phục vụ `attachment.*` và chạy run có file; e2e thêm mục `[attachments]`.
  - `6016f55` siết trần 16 file mỗi tin (vì khung 64 KiB) và cho host phục vụ chuỗi đọc. Commit này cũng sửa test hay hỏng của hợp đồng 11.
  - [ADR-0025](../../../../../adr/ADR-0025-attachments.md); evidence riêng của làn: [attachments-wire](../attachments-wire/README.md).
- **Lô 17.1** (`5bc7c22`, `95c894e`, `5a4d47d`, `b3f22b7`, `f7b595c`, `f10add5`, `f456fe4`, `51bdb9f`):
  - huy hiệu nền đặc, viền 1 pt, chữ trắng từ token `v2-avatar-*`;
  - header chỉ còn nút Inspector, cùng tổng token khi mọi run đều đo được (không hiện tiền);
  - rail thu gọn có nút tìm;
  - feed kiểu danh sách session của demo: nhãn "Cũ hơn / Hôm qua / Hôm nay", một kiểu giờ ngắn, hàng 32 pt, thanh "Thread mới" mỏng, feed trống là một dòng mờ.
  - Evidence riêng của làn: [demo-parity](../demo-parity/README.md).
- **Xung đột:** chỉ ở tài liệu, vì hai làn cùng thêm mục.
  - `STATUS.md`: giữ mục của cả hai làn.
  - `docs/adr/decisions.md`: lấy dòng ADR-0025 mới của lát 2, giữ dòng ADR-0026.
  - Code, `Cargo.toml` và `Cargo.lock` tự gộp; `cargo metadata --locked --offline` sạch.
- **Tác giả:** `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' a2dcf63..d7c2a25` trống).
- **Session cha duyệt ba cạnh phụ thuộc mới của lát 2:**
  1. `sha2` ở `emza-storage`: kho file tự băm từng khúc và kiểm khớp trước khi lưu.
  2. `base64` ở `emza-sdk`: codec dòng stdio khi provider đọc byte qua host.
  3. Cạnh nội bộ `providers-mock → protocol` (F7 cho phép), chỉ để lấy `Sha256Hasher`.

## Gate (`target/` riêng của worktree này, trên `d7c2a25`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 947 pass, 0 fail, 4 ignored; advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 53 PASS, có `[demo]` và `[attachments]` (log daemon không chứa tên hay nội dung file); cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt); commit được kiểm ở [head.txt](head.txt).

## Sửa lại điều lần 12 đã ghi
- [Lần 12](../integration-12/README.md) ghi bộ đệm socket 1 MiB ở hai đầu. Điều đó đúng với `1705d8a`, không còn đúng từ lần này.
- `6016f55` bỏ phần đặt bộ đệm phía daemon. Lý do là số đo riêng từng đầu: với 20 MiB và client poll 60 Hz trên macOS, chỉ client đặt `SO_SNDBUF` thì mất 103 khung hình; chỉ daemon đặt thì 1299.
- Giờ chỉ socket của client xin bộ đệm gửi lớn; daemon như trước lô.

## Giới hạn
- **DB v5 một chiều với binary cũ:**
  - Build từ `7bdcda2` gặp DB v5 thì in một câu rõ ràng và thoát 78.
  - Build cũ hơn chỉ in `internal error` và thoát 70.
  - `scripts/dev-desktop.sh` và `scripts/e2e-slice.sh` dùng thư mục tạm.
  - `~/.emza/emza.sqlite` trên máy (sửa lần cuối 01/12) chưa bị đụng. Không chạy daemon trực tiếp trên nó khi chưa chép `emza.sqlite` cùng `emza.sqlite.attachments/`.
- **UI chưa dùng đính kèm:** Lô 18 của làn UI.
- **Rủi ro đã biết của lát 2:**
  - Linux chưa đo bộ đệm.
  - Chưa có hạn mức tổng cho file chưa gắn.
  - Chưa đo độ trễ tới 250 ms mỗi lượt của các lệnh khác khi provider đang đọc.
  - Không log nội dung file mới được kiểm bằng log ở mức info và debug, chưa chứng minh cho mọi đường log.
- **Lô 17.1:**
  - Mutant `headings-not-reread` còn sống, giữ như phần phòng thủ (giải trình trong [demo-parity](../demo-parity/README.md)).
  - Sau `f456fe4` (chỉ sửa test), làn UI chạy fmt, clippy và test hai crate chứ không chạy lại ci-local; ci-local ở bảng trên bao trọn commit đó.
- **Chưa xem trên màn 1x thật của owner;** VoiceOver chưa kiểm.
- **Bố cục thread còn chờ owner chọn mẫu.** Mẫu ở `docs/ui/mockups/owner-1x/` chưa commit; cần chọn giữa neo đáy và composer theo nội dung.
