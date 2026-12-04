# ADR-0008: Cô lập plugin — WASM hay process riêng

- **Status:** proposed · needs-POC (P13; P08 phần sandbox)
- **Owner:** TL · POC executor đề xuất: Dev-2 (Backend) · Review bảo mật: Security
- **Nguồn:** decisions.md (open ADR #8), R10, `plugins-settings.md`, `plugin-conventions.md`, `security.md`
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** đóng trước M2-08 (package registry, contract SDK) và M3 (provider plugin chạy thật)

## Context
Plugin-first; first-party theo cùng SDK. Cấm truy cập DB trực tiếp, export secret, nạp native dynamic library tùy ý, shell không giới hạn. Ứng viên: isolated process hoặc WASM/WIT; tránh Rust dynamic ABI. Provider plugin (Claude Code, Codex) phải spawn CLI bên ngoài và giữ process sống lâu (ADR-0002).

Runtime WASM cụ thể (ví dụ wasmtime) và mức hỗ trợ component model: **chưa kiểm upstream lần này → UNKNOWN**.

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Process riêng, nói protocol SDK có version qua stdio/UDS, chạy trong OS sandbox (ADR-0003) | Spawn được CLI; crash isolation tự nhiên; ngôn ngữ tùy ý | Overhead process; cần sandbox OS cho từng plugin |
| B | WASM component (WIT) chạy in-process | Cô lập bộ nhớ tốt, khởi động nhanh, capability-based | Không spawn process/PTY nếu host không cấp shim; tooling chưa kiểm |
| C | Native dylib | Nhanh | Cấm theo chuẩn (ABI không ổn định, không cô lập) |
| D | Chỉ declarative resource | An toàn nhất | Không đủ cho provider/integration |

## Trade-offs
Provider và integration cần process/network → A phù hợp. B tốt cho plugin tính toán thuần/viewer nhỏ nhưng chưa cần trong MVP. D luôn dùng cho skill/bot/team/theme/template.

## Decision dự kiến
1. Ba tầng: **declarative** (skill, bot, team, workflow, theme, template, knowledge, policy, layout) — không có code; **process plugin** (provider, integration, infrastructure, MCP bridge) — process riêng + OS sandbox + capability đã grant; **WASM** — để dành post-MVP (M9+) cho viewer/mini app, ADR riêng.
2. IPC plugin: framed message có version SDK, giới hạn kích thước, deadline, health check, quarantine khi crash/timeout.
3. Plugin không bao giờ nhận handle DB; mọi truy cập dữ liệu qua host API có ACL.

## Consequences
SDK MVP = protocol process + manifest `emza.toml`. Mock provider (M2) đi qua cùng contract để test plugin-host. Chi phí: mỗi provider session là một process (được tính trong resource governor).

## POC để đóng
- **P13**: cài local plugin, settings động, tool có scope, crash isolation, timeout/quarantine.
- **P08**: plugin process bị sandbox chặn network/file ngoài grant.

## POC evidence / rủi ro (M1, cập nhật 2026-12-01)
Status giữ **proposed · needs-POC**: P13 chưa có kết quả.
- **P08** (Security, `docs/poc/results/P08.md`) và TL kiểm lại (ADR-0003 mục "POC evidence / rủi ro"):
  - P08 ghi `(deny default)` abort exit 134 trên macOS 27.0 (26A428). TL tìm ra nguyên nhân: profile thiếu `(allow file-read* (literal "/"))`.
  - Có baseline đúng thì process trong Seatbelt `(deny default)` chạy được; network, exec ngoài allowlist, đọc file ngoài grant và ghi file đều bị chặn.
  - Profile thiếu baseline thì plugin chết ngay khi khởi động (fail-closed), không lọt.
  - Decision dự kiến #1 (process plugin + OS sandbox) giữ nguyên.
- **Rủi ro read rộng** (ADR-0003, hệ quả 2): grant read của plugin phải sinh từ capability đã duyệt (project root, data dir riêng của plugin) và không bao giờ gồm thư mục DB/vault của Emza. Cùng với #3 (không cấp handle DB), đây là hai lớp thực thi luật "plugin không truy cập DB". Lớp sandbox chặn đọc file DB **chưa kiểm**, chuyển sang P13 / P08 lượt 2.
- **P14** (Dev-4, `docs/poc/results/P14.md`): `MATCH` thô trên bảng FTS trả 60 dòng của vault khác; cách ly chỉ đúng khi đi qua gateway `search()`. Vậy plugin đọc được file DB là vượt scope vault, củng cố #3.
- **Fallback:** bản macOS nào Seatbelt không dùng được thì tắt process plugin có capability network/file (E của ADR-0003). Plugin declarative vẫn chạy.
