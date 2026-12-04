# Tích hợp lần 13 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp nhánh giao diện `m2/composer-polish` của làn UI, gồm ba lô:
- **Lô 16.1:** "Thread mới" thành nút chữ nhẹ; một toolbar chung cho composer của feed và của thread.
- **Lô 19:** theme OpenCode của Rune làm nền cho design system (ADR-0026).
- **Lô 20:** màn thread kiểu Slack / MausBot, owner yêu cầu thẳng với làn UI.

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `m2/composer-polish` (cắt từ `m2/integration` `96b091e`) | `c3d4adb` | `2f9e1dd` |

- **Các commit:**
  - `5cfc548` (code) và `a03a85e` (evidence): Lô 16.1. Nút "Thread mới" và "+ Thread con" thành nút chữ nhẹ. Composer sáng có nền trung tính; nút Gửi lúc tắt là ô xám mờ.
  - `4e4b618` (code) và `582f5e0` (evidence): Lô 19. `Kit` và `Palette` lấy từ `rune-theme-opencode` (repo Rune, rev `71add23`, MIT); font InterVariable và IBM Plex Mono (OFL); accent xanh dương theo theme. Phần riêng của Emza giữ nguyên: high contrast, scrim, vòng focus, Unknown. [ADR-0026](../../../../../adr/ADR-0026-opencode-theme-as-ui-base.md).
  - `77355da` (code) và `c3d4adb` (evidence): Lô 20. Mỗi tin của hai bên là một hàng phẳng căn trái (avatar, tên, giờ, nội dung). Thread con là chip gọn theo nội dung.
- **Session cha đã duyệt ảnh trước khi gộp:** `opencode-theme/compare/` và `slack-thread/compare/`.
- **Xung đột:** chỉ ở `docs/adr/decisions.md`, nơi hai làn cùng thêm một dòng vào bảng ADR. Giữ cả dòng ADR-0025 lẫn ADR-0026.
  - `Cargo.toml` và `Cargo.lock` tự gộp: `base64`, `sha2` từ làn backend; `rune-theme-opencode` từ làn UI.
  - `cargo metadata --locked --offline` sạch.
- **Tác giả:** `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' 96b091e..c3d4adb` trống).

## Gate (`target/` riêng của worktree này, trên `2f9e1dd`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 879 pass, 0 fail, 4 ignored; advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 47 PASS, có `[demo]`; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt).

## Giới hạn
- **Huy hiệu chữ chưa giống demo.**
  - Spike lấy token `avatar-*`, nên ra nền nhạt (hoặc tối) với chữ màu.
  - Demo dùng nền đặc, bão hoà, chữ trắng.
  - Đã giao làn UI sửa cùng phần bố cục còn lại của Lô 17.1: nhãn ngày gom, giờ ngắn, hàng 32 pt, bỏ icon trùng trên header.
- **Ảnh so sánh của làn UI chụp bằng kịch bản `normal`.** Kịch bản `demo` (markdown, khối code) có trên integration từ lần 12, nhưng chưa có trên nhánh của làn UI khi chụp.
- **Chưa xem trên màn 1x thật của owner;** VoiceOver chưa kiểm.
- **Đính kèm:** daemon thật chưa phục vụ (lát 2 của làn backend); UI chưa có (Lô 18).
