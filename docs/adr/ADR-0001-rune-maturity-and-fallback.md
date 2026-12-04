# ADR-0001: Rune maturity và phương án fallback cho native UI

- **Status:** proposed · needs-POC (P01; P16 phần semantic automation; P09 phần render terminal)
- **Owner:** TL · POC executor đề xuất: Dev-8 (Frontend) · **User approval bắt buộc** nếu đổi stack UI
- **Nguồn:** `docs/adr/decisions.md` (open ADR #1), R01, `docs/engineering/ui-conventions.md`, `docs/ui/workspace.md`
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** phải đóng trước M3 (native shell); M1 exit cần P01 có evidence hoặc blocker + mitigation

## Context
R01 chốt Rust native + Rune, macOS first, core không phụ thuộc Node/Electron. UI cần: IME tiếng Việt/Nhật, resize/split không clipping, streaming chat dài, multiwindow, layout dock/resize, terminal, accessibility và semantic automation (R12, R16).

Sự thật upstream (kiểm 2026-12-01, xem Evidence) — đây là đọc tài liệu, **chưa phải kết quả POC**:
- "Rune" trong spec là `anomalyco/rune` ("Native UI framework"), **không phải** `rune-rs/rune` (ngôn ngữ scripting nhúng, trùng tên). Mọi tài liệu/dependency phải ghi đúng URL để tránh nhầm crate.
- Repo tạo 2026-10-22 (khoảng 6 tuần tuổi), MIT, ~9.1k stars, 120 open issues, **không có release/tag**. README: "Rune is pre-release. Pin a rev of `dev`; `dev` is never rewritten."
- App phải đặt `[patch.crates-io]` ở workspace root cho `winit`, `sctk-adwaita`, `parley_engine`, `wgpu-hal`, `naga`, `accesskit_*` trỏ về cùng rev Rune (bản vendored có patch).
- README nói có snapshot `rune-ui 0.0.0-dev.N` trên crates.io; crates.io API trả về không có crate `rune-ui` lúc kiểm → coi như **chưa dùng được**, chỉ dùng git rev.
- Upstream **không nhận pull request** ("We don't take pull requests"), chỉ nhận issue.
- `rust-toolchain.toml` của Rune: channel `1.99.1`, workspace edition `2024`.
- Tài liệu mô tả có: IME preedit/commit qua winit (`text_input`, `App::on_ime`, `Ime::Preedit/Commit`), CJK font fallback, nhiều cửa sổ (`run_windows`, `open_window`), AccessKit (NSAccessibility), Keychain qua `rune::credentials`, virtual rows, headless `--tree/--snap/--script` với virtual clock, `rune-kit` (diff split, tree row, tabs, menu), crate `rune-mermaid` trong workspace.
- `PLAN.md` của chính upstream (rev `71add23e5`): "today `TextEdit` stores a plain `String`, desktop IME arrives through winit"; định chuyển sang shell riêng + `NSTextInputClient` "because winit's IME is incomplete"; "Top three risks: text input and text quality (IME on three desktops…)". → IME là **rủi ro số 1 do upstream tự nhận**, P01 phải kiểm trước mọi việc khác.
- Không thấy trong tài liệu: framework docking (→ app tự làm layout tree), widget terminal emulator (→ tự render với parser terminal), live inspector socket (README: "still no live inspector socket").
- Số đo upstream: frame CPU mean 0.13 ms, p95 0.29 ms (headless, Apple silicon, rev `cce775da4`, 2026-10-26). Đây là claim của upstream, không phải benchmark của Emza.

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Rune, pin git rev `dev`, dùng trực tiếp | Đúng R01; GPU native; headless tree hỗ trợ P16/R16; IME/a11y có sẵn | Pre-release, không release, không nhận PR, phải patch winit/wgpu toàn workspace, API đổi nhanh |
| B | A + cô lập Rune sau `design-system` + `apps/desktop`, mirror source tại rev đã pin, local patch queue | Giới hạn blast radius; core/server/node không biết Rune; build được khi upstream đổi | Thêm công bảo trì mirror/patch; vẫn phụ thuộc chất lượng Rune |
| C | Native Rust UI khác (ứng viên để đánh giá nếu P01 fail: GPUI, Slint, iced, egui, Makepad) | Có thể trưởng thành hơn | **Chưa kiểm upstream lần này → UNKNOWN**; đổi stack cần user approval |
| D | AppKit qua binding Rust (objc2) | Native macOS thật, IME chuẩn hệ điều hành | Chỉ macOS, chi phí UI rất lớn, mất cross-platform |
| E | Electron/web stack | Hệ sinh thái lớn | **Loại** theo R01; CLAUDE.md cấm âm thầm thay |

## Trade-offs
Rune cho UI hiện đại và tooling headless rất hợp với self-development, đổi lại rủi ro trưởng thành cao (bus factor, không có cam kết API, không đóng góp ngược được). Phương án B giữ được lợi ích của A nhưng biến rủi ro thành chi phí bảo trì có kiểm soát, và vì runtime độc lập UI (R02), việc thay UI sau này không động đến core.

## Decision dự kiến
Chọn **B**:
1. M1 (P01) pin một commit SHA của `dev`, ghi vào `version-candidates.md`; toolchain Emza ≥ toolchain Rune yêu cầu ở rev đó.
2. Chỉ `crates/design-system` và `apps/desktop` được phụ thuộc Rune (rule trong `docs/architecture/dependency-graph.md`).
3. Mirror Rune tại rev đã pin (README có hướng dẫn "From a mirror or without network"); bump rev có chủ đích, chạy lại bộ kiểm P01 headless trước khi nhận.
4. Tiêu chí kích hoạt fallback (đo trong P01; ngưỡng số chốt sau baseline): mất/nhân đôi ký tự với IME tiếng Việt (Telex/VNI của macOS) hoặc tiếng Nhật; clipping/mất input khi resize/split; streaming chat dài làm frame p95 vượt ngưỡng; multiwindow không dùng được; crash không workaround.
5. Nếu kích hoạt: cập nhật ADR này với evidence, đánh giá C/D, **xin quyết định của user**. Không tự đổi stack.

## Consequences
- Ngoại lệ với `rust-conventions.md` ("avoid unpinned Git dependencies"): Rune là git dependency **đã pin rev** + `[patch.crates-io]` ở root → cần `cargo-deny` cho phép đúng nguồn git này. Ghi ở ADR-0015.
- Docking, terminal view và tab/split layout là việc của Emza (design-system + workbench), không mong đợi Rune cung cấp.
- Bump Rune là thay đổi có review, không tự động.
- Rủi ro license: Rune MIT, có `THIRD_PARTY_NOTICES.md` cho asset đi kèm (font…) → review license ở M0-T04/M2 `cargo deny`.

## POC để đóng
- **P01**: IME vi/ja (bộ gõ macOS: Vietnamese Telex/VNI, Japanese Romaji/Kana), resize/split, streaming dài, multiwindow, đo frame latency trên phần cứng tham chiếu; thử `rune-mermaid` cho viewer MVP (liên quan ADR-0009).
- **P16**: AccessKit tree + headless `--tree/--script` đủ cho semantic UI automation không.
- **P09** (phần UI): render PTY output (ANSI, Unicode, resize) bằng Rune.

## Evidence (kiểm 2026-12-01)
- https://github.com/anomalyco/rune — GitHub API: created 2026-10-22, license MIT, default branch `dev`, head `71add23e500d76f4fc62802b5b8203ed111c6c03` (2026-12-01T05:59:52Z), releases `[]`, tags `[]`.
- https://github.com/anomalyco/rune/blob/dev/README.md — pre-release, pin rev, `[patch.crates-io]`, không nhận PR.
- https://github.com/anomalyco/rune/blob/dev/crates/rune/README.md — mục Text fields (IME), Multiple windows, Accessibility, Keeping secrets, Agent tooling (headless), Measured.
- https://github.com/anomalyco/rune/blob/dev/rust-toolchain.toml — `channel = "1.99.1"`.
- https://github.com/anomalyco/rune/blob/71add23e500d76f4fc62802b5b8203ed111c6c03/PLAN.md — dòng 27, 32, 36, mục 4.6 "Text editing and IME".
- Đối chiếu chéo: `docs/delivery/runs/M0/version-candidates.md` §2 (DevOps, M0-T04) — cùng kết luận, thêm rủi ro bus factor và 8 crate patch.
- https://crates.io/api/v1/crates/rune-ui — không có crate lúc kiểm.
- Phân biệt: https://github.com/rune-rs/rune — "An embeddable dynamic programming language for Rust" (không liên quan).

## Unknown
Hành vi IME tiếng Việt thực tế; hiệu năng chat 10k message; docking; khả năng tương thích Rune với toolchain/dependency khác của Emza; tốc độ thay đổi API giữa các rev.
