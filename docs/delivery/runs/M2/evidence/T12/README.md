# Evidence M2-T12 · Sidebar S2

Dev-8, 2026-12-01. Scope là group/thread và lịch sử mẫu trong bộ nhớ. Dùng Theme, ThreadRow và fixture protocol của T10/T10a. S1 giữ layout dock/rail/drawer của Dev-7. Chế độ rail mở được drawer. Storage và cuộc gọi provider thuộc T16.

| Ca | Headless | Quan sát |
|---|---|---|
| S2-1 | PASS | Chọn thread đổi tiêu đề và lịch sử. Replay cập nhật row từ running sang done, kể cả đang xem thread khác. |
| S2-2 | PASS | Unread còn khi lịch sử dài chưa tới cuối. Cuộn tới cuối xóa unread và giữ số reply. |
| S2-3 | PASS | ↑/↓ di chuyển focus, Enter mở, ←/→ gập/mở group, F2 đổi tên. Kiểm accessible label bằng cây Rune. |
| S2-4 | PASS | Tiêu đề Việt/Nhật 200 ký tự bị cắt bằng ellipsis, vẫn nằm trong sidebar. |
| S2-5 | PASS headless | 1.000 thread mẫu, dưới 80 row được dựng ở đầu và cuối danh sách. Chọn sau khi cuộn chỉ đổi state cục bộ. Độ mượt trackpad trên cửa sổ native còn chờ QA. |
| S2-6 | PASS | Inbox/My Work/Calendar không vào Tab order và click không tạo command. |

Có thêm test cho tạo group, ⌘N, tìm tiếng Việt có dấu/Nhật và thử lại khi lỗi tải. Test ở `apps/desktop/src/slice_tests.rs`. Test desktop trong CI có 64 pass. [Log CI](../T15/ci-local.txt).

Ảnh chụp từ binary Rune đã build, 1440×800 tại 0,5 s của fixture normal. [Dark](sidebar-dark.png) · [Light](sidebar-light.png).

```sh
cargo build -p emza-desktop --locked --offline
EMZA_PREFS_DIR="$(mktemp -d)" EMZA_SHELL_PHASE=ready target/debug/emza-desktop --theme dark --size 1440x800 --at 0.5 --snap docs/delivery/runs/M2/evidence/T12/sidebar-dark.png
```

QA (Dev-6/QA-1) kiểm tay Tab, phím mũi tên, click chuột phải, cuộn trackpad 1.000 dòng và thử lại ở rail/drawer. Kiểm VoiceOver đọc đúng tiêu đề, trạng thái và số reply.
