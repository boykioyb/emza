# Tích hợp lần 12 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp lát 1 của hợp đồng 12 (đính kèm thật trong M2, Lô 18; owner chốt "làm luôn đi"), cùng kịch bản mock `demo` giàu nội dung (Lô 17.2), từ làn backend.

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `m2/attachments-wire` (cắt từ `m2/integration` `96b091e`) | `1705d8a` | `a3beb1c` |

- **Các commit:**
  - `52b8b08`: kịch bản mock `demo` (ba lượt khác nhau rồi lặp: Markdown có tiêu đề, danh sách, chữ đậm, inline code, khối code, trích dẫn; 1 đến 3 công cụ mỗi lượt). `scripts/dev-desktop.sh` không có `--check` thì dùng `demo`; `--check` giữ `usage`, `no_usage`, `slow`. e2e thêm mục `[demo]`.
  - `5b8fba4`: protocol + transport. Năm lệnh `attachment.limits|begin|chunk|finish|cancel`; `attachment_ids` ở `run.start` (ack echo `attachments`); `RunSummary.attachments`; `capabilities.attachments: Option<bool>` (vắng là chưa rõ); mười ba câu lỗi cố định; fixture; [ADR-0025](../../../../../adr/ADR-0025-attachments.md).
  - `5579cf5`: client. `attachment_limits()`, `start_run_with(thread, text, ids)` (kiểm echo), `AttachmentUpload` (sans-IO, cửa sổ 8 khúc, hash dần), bộ đệm socket 1 MiB ở hai đầu.
  - `1705d8a`: ngân sách gửi chung 640 KiB cho mọi upload của một client, để mười file cùng lúc không làm rớt link.
- **Gộp:** không có xung đột. Tác giả `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' 96b091e..1705d8a` trống).
- **Session cha duyệt năm điểm làn backend nêu:**
  1. cạnh ngoài `emza-client → nix`; pin `base64 =0.22.1` và `sha2 =0.11.3` (cùng các crate kéo theo, `Cargo.lock` +56 dòng);
  2. `thread.create` không nhận `attachment_ids`;
  3. mock ở `packages/providers/mock`;
  4. bộ đệm 1 MiB cho mọi kết nối UDS;
  5. bẫy daemon cũ: UI phải gọi `attachment_limits` trước, và chỉ gửi id khi lệnh đó thành công.

## Gate (`target/` riêng của worktree này, trên `a3beb1c`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 861 pass, 0 fail, 4 ignored; advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 47 PASS, có mục `[demo]`; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt).

## Giới hạn
- **Daemon thật chưa phục vụ `attachment.*`.** Hiện chỉ `MemoryBackend` (test) phục vụ thật; daemon trả "unknown command type", và client đổi câu đó thành `unsupported`. Storage v5, mock đọc byte, e2e `[attachments]` và đột biến thuộc lát 2 của làn backend.
- **Evidence riêng của làn (`evidence/attachments-wire/`) chưa có;** đi cùng lát 2. Gate ở trên là gate của nhánh tích hợp sau khi gộp.
- **Giao diện chưa có đính kèm:** Lô 18 của làn UI, làm sau spike theme (Lô 19).
