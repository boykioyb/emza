# ADR-0015: Giải quyết xung đột convention phát hiện ở M0

- **Status:** proposed · không cần POC (trừ mục 6 cần P01) · đóng ở review M0 (M0-T07)
- **Owner:** TL
- **Nguồn:** M0-T02 khi đối chiếu `docs/engineering/*`, `docs/architecture/*`, brief của PO, `runs/M0/audit-requirements.md` (BA-1), `runs/M0/version-candidates.md` (DevOps)
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** đóng trước M2-01

## Context
Đối chiếu tài liệu thấy các chỗ mâu thuẫn hoặc chưa chốt. Mỗi mục dưới đây là một quyết định nhỏ, đảo ngược được. Chuẩn MUST không bị đổi; chỗ nào lệch so với chuẩn được ghi là ngoại lệ có lý do và ngày review.

## Quyết định dự kiến

| # | Xung đột / chỗ chưa chốt | Nguồn | Quyết định dự kiến | Lý do |
|---|---|---|---|---|
| 1 | Tên file ADR: `NNNN-short-title.md` (git-delivery) vs `ADR-NNN-<slug>.md` (brief PO M0-T02) | `git-delivery.md`, brief M0-T02 | `docs/adr/ADR-NNNN-<slug>.md` (4 chữ số + tiền tố `ADR-`) | Giữ đánh số 4 chữ số của chuẩn, thêm tiền tố để grep/liên kết. Nếu T07 muốn đúng nguyên văn chuẩn thì đổi tên bằng script, không ảnh hưởng nội dung |
| 2 | ID plugin canonical: "reverse-domain or publisher/name (choose canonical in M0)" | `plugin-conventions.md` | `<publisher>/<name>`, mỗi phần lowercase kebab-case `[a-z0-9-]`; first-party dùng publisher `emza`. Settings key namespace `<publisher>.<name>.<key>` | Ngắn, dễ đọc, không phụ thuộc sở hữu domain; map 1-1 sang thư mục registry |
| 3 | Vị trí code POC M1 | CLAUDE.md, `repository-layout.md` không có `poc/` | `poc/Pxx-<slug>/` ở root, mỗi POC là Cargo project độc lập, **không** là member của workspace sản phẩm; bị xóa hoặc lưu trữ sau M1 | POC không được làm bẩn graph sản phẩm; rule "không scaffold" vẫn giữ |
| 4 | Desktop/CLI/supervisor cần client typed nhưng không được kéo `application`/`transport` | `architecture-rules.md` (UI không gọi runtime/DB), target tree chưa có crate client | Thêm `crates/client` (chỉ phụ thuộc `protocol`) | Giữ desktop không phụ thuộc application/runtime; transport giữ phía server |
| 5 | Version event: `event_type` có `.v1` và còn `schema_version` | `protocol-events.md` | `event_type` mang **major** (`task.accepted.v1`, đổi khi breaking); `schema_version` là **revision additive** trong cùng major (số nguyên tăng dần) | Hai trường có hai vai trò, không trùng |
| 6 | Rune là git dependency + `[patch.crates-io]` 8 crate vs "avoid unpinned Git dependencies" | `rust-conventions.md`, ADR-0001, `version-candidates.md` §2 | **Ngoại lệ có thời hạn**: cho phép đúng nguồn `https://github.com/anomalyco/rune` pin `rev` (SHA đầy đủ), `[patch.crates-io]` cùng `rev`; `deny.toml` `allow-git` chỉ URL này. Review mỗi lần bump và tại M3 | Không có bản phát hành nào trên crates.io; pin SHA thỏa tinh thần "pinned" |
| 7 | Mock provider đặt ở đâu | M2-09, `repository-layout.md` chỉ có `providers/{claude-code,codex}` | `packages/providers/mock/` — đi qua cùng SDK contract; chỉ được bật ở build/profile dev/test, không bao giờ tự fallback ở production | `rust-conventions.md`: "No mock fallback silently used in production" |
| 8 | Telemetry crate gây cycle | `architecture-rules.md` ("Telemetry adapters must not introduce dependency cycles") | Chỉ `apps/*` phụ thuộc `crates/telemetry`; library crate chỉ dùng facade `tracing` | Không crate thư viện nào trỏ ngược vào adapter telemetry |
| 9 | Capability crate gọi nhau | `architecture-rules.md` ("cross-capability dependencies via explicit contracts, no cycles") | Capability crate (runtime, scheduler, cluster, governance, vault, storage, security, settings, plugin-host, learning, maintenance, workbench, transport) **không** phụ thuộc lẫn nhau; giao tiếp qua port ở `application`, ghép ở composition root | Không cycle, test từng capability với fake port |
| 10 | Tên binary | target tree chỉ có tên thư mục | `emza-desktop`, `emza-server`, `emza-node`, `emza` (CLI), `emza-supervisor`; package crate `emza-<name>` | Theo quy tắc `emza-*` của `repository-layout.md` |
| 11 | Namespace proto | `protocol-events.md` | Package proto `emza.v1`; mỗi service một file (`goal.proto`, `task.proto`…) | Như chuẩn |
| 12 | Phạm vi "encrypted sync" (R09) và "marketplace" (R10) | audit CG-02, CG-03 | Encrypted sync = M11 (post-MVP), MVP chỉ vault local-first + backup/restore (ADR-0010). Marketplace công khai = M10; MVP chỉ cài package local (M6-05). Đề xuất PO thêm chú thích chéo trong `requirements.md`/`mvp-scope.md` ở T07 | Không tự sửa requirement đã thống nhất |
| 13 | SDK ở đâu và packages được phụ thuộc gì | `repository-layout.md` (`sdk/` ở root), `architecture-rules.md` ("Plugins depend on public SDK/protocol only") | `sdk/` ở root, package `emza-sdk`, không phụ thuộc crate nội bộ nào. Allowlist cho `packages/*`: `sdk` và `protocol`; dự kiến chỉ dùng `sdk` | SDK là contract công khai có version riêng, không bị kéo theo thay đổi wire nội bộ |
| 14 | Biến môi trường và tách Stable/Dev chưa có tên chuẩn | `repository-layout.md` ("Stable and Dev use separate directories, IPC endpoints and credentials") | Prefix env `EMZA_`; kênh `stable`/`dev` là một giá trị cấu hình duy nhất quyết định data dir, tên socket UDS, service name trong Keychain. Bundle identifier macOS: **UNKNOWN** (cần tên tổ chức), chốt trước M3 | Một nguồn quyết định cách ly, tránh dùng nhầm credential Stable trong Dev |

## Consequences
`docs/architecture/dependency-graph.md` và `docs/delivery/runs/M0/architecture-skeleton.md` dùng các quyết định trên. xtask M2 kiểm mục 3, 4, 8, 9, 13 bằng rule máy đọc được.

## POC để đóng
Không cần POC, trừ mục 6 (P01 xác nhận build được với pin rev + patch). Đóng ở review M0-T07.
