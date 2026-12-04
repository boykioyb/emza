# ADR-0009: Web runtime tùy chọn cho HTML/React/Mermaid artifact

- **Status:** proposed (phần MVP: không có web runtime) · deferred (phần M9-04) · needs-POC (P01 cho MVP; POC mới cho M9)
- **Owner:** TL · **User approval bắt buộc** nếu đưa web runtime vào (thêm web stack)
- **Nguồn:** decisions.md (open ADR #9), R01 ("web runtime tùy chọn còn cần quyết định"), `composer-workbench.md`, `architecture-rules.md`
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** phần MVP đóng trước M6 (viewer cơ bản); phần đầy đủ trước M9

## Context
MVP chỉ cần viewer cơ bản Markdown/code/image/diff. HTML/React/Mermaid compatibility là optional isolated Web Runtime, native core không đổi. `architecture-rules.md`: không bắt buộc Node/Electron/web runtime; JS artifact runtime cần ADR riêng.

Upstream: workspace Rune có crate `rune-mermaid` (thấy trong danh sách `crates/` ở rev `dev` ngày 2026-12-01), nhưng README của crate không tồn tại (HTTP 404) → khả năng thực tế **UNKNOWN**.

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | MVP không có web runtime; Mermaid native nếu P01 xác nhận, nếu không thì hiển thị source | Đúng R01; không thêm attack surface | Không render được HTML/React artifact |
| B | WebView hệ thống (WKWebView) trong process riêng, sandbox, không có quyền host | Tương thích HTML cao | Thêm web stack; IPC/bảo mật phức tạp |
| C | Nhúng engine JS/HTML riêng | Kiểm soát cao | Rất nặng |

## Trade-offs
A giữ MVP gọn và an toàn. B là ứng viên hợp lý cho M9 nhưng là thay đổi stack đáng kể → cần user.

## Decision dự kiến
1. **MVP: A.** Không web runtime. Viewer MVP native (Markdown, code, image, diff). Mermaid native là nice-to-have nếu P01 thấy `rune-mermaid` dùng được.
2. **M9:** đánh giá B trong process cô lập (không truy cập DB/secret, chỉ qua artifact SDK có scope), viết ADR bổ sung và xin user duyệt.

## Consequences
Artifact contract cơ bản trong core không phụ thuộc web. Artifact HTML/React trong MVP hiển thị dạng source + export.

## POC để đóng
- Phần MVP: **P01** (thử `rune-mermaid` và viewer native).
- Phần M9: POC mới đề xuất **P17 — web runtime isolation** (chưa thêm vào `docs/poc/plan.md`; cần PO/QA duyệt khi lập kế hoạch M9).
