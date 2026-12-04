# M0-T04 — Version candidates

Ngày kiểm: **2026-12-01** (Asia/Saigon). Người kiểm: DevOps. Cập nhật 13:30: Rune = anomalyco/rune.
Nguồn: crates.io API (`/api/v1/crates/<crate>/<version>`: license và `rust-version` theo đúng version ghi), GitHub API (`gh api`), npm registry, `static.rust-lang.org`, và lệnh chạy trên máy dev. Chỉ là **candidate**: không pin, không cài, không chi phí. M1 mới pin (xem `rust-conventions.md`). Chưa kiểm được ghi `UNKNOWN`.
"Hoạt động" = lần push gần nhất của repo upstream tại ngày kiểm. Rủi ro: H cao / M trung bình / L thấp.

## 1. Toolchain và nền tảng

| Hạng mục | Version mới nhất | Link upstream | Ngày kiểm | License | Maturity / hoạt động | Rủi ro | Alternatives |
|---|---|---|---|---|---|---|---|
| Rust stable | 1.100.1 (2026-11-25) | https://static.rust-lang.org/dist/channel-rust-stable.toml · https://github.com/rust-lang/rust | 2026-12-01 | Apache-2.0 / MIT | Rất cao, push 2026-12-01 | L. Máy dev đang 1.94.1, cần update. MSRV phải theo Rune và dependencies (UNKNOWN đến M1) | Pin 1.9x cũ nếu Rune/dep chưa hỗ trợ |
| cargo-deny (gate CI) | 0.22.2 (2026-11-27) | https://github.com/EmbarkStudios/cargo-deny | 2026-12-01 | Apache-2.0 / MIT | Tốt, push 2026-11-27. Chưa cài trên máy dev (`cargo deny` không có) | L | cargo-audit, cargo-vet |

## 2. UI "Rune" (đã xác nhận: anomalyco/rune)

owner xác nhận ngày 2026-12-01: Rune = https://github.com/anomalyco/rune. **Không phải `rune-rs/rune`** (đó là ngôn ngữ script, crate `rune` 0.14.2 trên crates.io; không dùng cho UI, chỉ ghi để tránh nhầm).

| Hạng mục | Giá trị đã kiểm (2026-12-01, GitHub API + đọc README/ARCHITECTURE/PLAN/CHANGELOG qua API; không clone, không build) |
|---|---|
| Link | https://github.com/anomalyco/rune · docs: `crates/rune/README.md`, `ARCHITECTURE.md`, `PLAN.md`, `CHANGELOG.md` |
| Mô tả upstream | "Rune: Native UI framework". README: GPU-rendered Rust UI framework cho macOS, Windows, Linux, iOS và web, có renderer, text, layout, spring riêng. Chạy được headless (render PNG, dump element tree, giả lập input) |
| Version / commit | **Chưa có release và chưa có tag** (0 release, tag rỗng). Nhánh mặc định `dev`. Commit mới nhất lúc kiểm: `71add23e50`, 2026-12-01T05:59:52Z ("fix(file-dialog): portal dialogs on Wayland …"). README: "Rune is pre-release. Pin a rev of `dev`; `dev` is never rewritten." Version trong workspace/ CHANGELOG: UNKNOWN (chưa đối chiếu) |
| crates.io | Crate `rune` trên crates.io là rune-rs, **không phải** repo này. Tên `rune-ui` **chưa tồn tại** trên crates.io (kiểm 2026-12-01). README nói maintainers có script phát hành snapshot `0.0.0-dev.N` dưới tên `rune-ui`, chưa publish. Cách dùng được hỗ trợ: git dependency pin `rev` |
| Cách phụ thuộc | `rune = { git = "https://github.com/anomalyco/rune", rev = "<dev rev>" }` **và** khối `[patch.crates-io]` bắt buộc ở workspace root cùng `rev` cho 8 crate vendored/patched: `winit`, `sctk-adwaita`, `parley_engine`, `wgpu-hal`, `naga`, `accesskit_windows`, `accesskit_macos`, `accesskit_atspi_common`. Mâu thuẫn với `rust-conventions.md` ("avoid unpinned Git deps" vẫn thoả nếu pin rev, nhưng cần `cargo deny` cấu hình cho git source) |
| Toolchain / edition | `rust-toolchain.toml` tại commit [`71add23e`](https://github.com/anomalyco/rune/blob/71add23e500d76f4fc62802b5b8203ed111c6c03/rust-toolchain.toml): channel **1.99.1**, edition **2024**, resolver 3, target `wasm32-unknown-unknown`. Đây là **toolchain upstream Rune dùng tại commit đó, không phải ngưỡng tối thiểu**. MSRV thực tế (bản Rust cũ nhất build được) và `rust-version` khai báo: **UNKNOWN**, P01 phải kiểm. Máy dev đang 1.94.1; Rust stable hiện 1.100.1 |
| License | **MIT** (© Anomaly); có `THIRD_PARTY_NOTICES.md` cho asset đi kèm (font Inter OFL…). License của các crate vendored/patched (winit, wgpu, naga…): UNKNOWN, cần `cargo deny` ở M2 |
| Maturity / hoạt động | Repo tạo 2026-10-22 (khoảng 6 tuần tuổi), ~3.9k commit, ~9.1k sao, 14 contributor, push 2026-12-01 (hằng ngày), 120 issue mở, không archived. **Không nhận pull request** ("We don't take pull requests"; chỉ nhận issue, "our agents usually turn it around fast"). Pre-release, API đổi nhanh (CHANGELOG ~3.2k dòng) |
| macOS | Có: nền tảng ưu tiên (README, PLAN "macOS + Windows + Linux together"). Có crate `rune-mac` (window-frame helpers), CoreText text, Metal/wgpu, AccessKit macOS, menu/Dock/notification native. Dev bundle macOS 13.0+ (theo README mục đóng gói; macOS 27.0 trên máy dev chưa được upstream xác nhận: UNKNOWN) |
| IME | Có `crates/rune-edit` ("IME composition"), `platform/ime/`; chặn Return/Escape trong lúc preedit. **Nhưng** PLAN.md ghi rõ: hiện IME desktop đi qua **winit**; mục tiêu là shell riêng + `NSTextInputClient`, và "winit's IME is incomplete"; PLAN liệt kê text input/IME là **rủi ro số 1**. `TextEdit` hiện lưu `String` thuần. **Telex/VNI và Nhật (Hiragana/Kana): không thấy tài liệu hoặc test nói cụ thể, UNKNOWN** (chỉ có CJK trong fuzz layout, không phải IME) |
| Multi-window | README có mục "Multiple windows and overlays", changelog nhắc multi-window desktop. Giới hạn với app Emza: UNKNOWN (chỉ mới đọc tiêu đề mục) |
| Docking / split / tab layout | Không thấy docking tool-window hay layout tree kiểu Emza trong tài liệu đã đọc (chỉ thấy "Dock" của macOS, flex/Taffy layout, sticky, virtual rows). Layout tree dock/detach/fullscreen theo `docs/ui/workspace.md`: **UNKNOWN, rất có thể phải tự xây** |
| Accessibility | Có: AccessKit (`accessibility` feature mặc định, bản patch vendored), cùng cây dùng cho agent inspector. Kiểm bằng VoiceOver thật: UNKNOWN |
| Headless / automation (P16, self-development) | Có: chạy headless, render PNG, dump element tree, script input (click, key, drag/drop file), `rune dev` hot reload, `rune doctor`, `rune check`. Điểm mạnh cho P16 và `self-development.md`. Mức đủ dùng cho UI automation của chính Emza: UNKNOWN |
| Terminal / PTY widget | Không thấy tài liệu widget terminal trong phần đã đọc: UNKNOWN (P09 có thể phải tự nối PTY + emulator vào Rune) |
| Rủi ro | **H.** (1) Chưa release, không tag, tuổi ~6 tuần, API đổi mỗi ngày; (2) bắt buộc patch 8 crate qua git: khó audit/license/advisory, khó đảm bảo reproducible build offline; (3) IME qua winit "incomplete": rủi ro trực tiếp cho tiếng Việt/Nhật (P01 critical); (4) không nhận PR, mọi fix phụ thuộc maintainer hoặc phải fork; (5) upstream dùng toolchain 1.99.1; MSRV thực tế UNKNOWN nên có thể buộc workspace theo; (6) docking, terminal widget, hiệu năng streaming dài: UNKNOWN; (7) bus factor: repo của tổ chức `anomalyco`, mức hỗ trợ dài hạn UNKNOWN |
| Alternatives (chỉ đề xuất cho ADR, chưa kiểm version, UNKNOWN) | GPUI (Zed), Slint, egui, iced; Tauri/webview chỉ nếu người dùng duyệt đổi stack (CLAUDE.md cấm tự thay) |
| Việc cần P01 kiểm | Telex/VNI và Hiragana/Kana trong text field thật (preedit, dấu, chọn ứng viên), clipping khi resize, split/multi-window, latency frame khi stream, VoiceOver, build (thử toolchain 1.99.1 của upstream, xác định MSRV thực tế) và pin `rev` + patch. Ghi `rev` đã dùng vào ADR |

## 3. Lưu trữ

| Hạng mục | Version mới nhất | Link | Ngày kiểm | License | Maturity / hoạt động | Rủi ro | Alternatives |
|---|---|---|---|---|---|---|---|
| SQLx (repo layout dùng SQLx cho storage, có nhánh PostgreSQL) | 0.9.1 (2026-11-18) | https://github.com/launchbadge/sqlx | 2026-12-01 | MIT OR Apache-2.0 (crates.io sqlx 0.9.1: https://crates.io/api/v1/crates/sqlx/0.9.1, kiểm 2026-12-01) | Cao, 17.8k sao, push 2026-11-29. 795 issue mở | M. 0.9 mới; SQLite writer đơn cần kiểm pool và FTS5 ở P14 | rusqlite, diesel |
| rusqlite | 0.43.0 (2026-11-15) | https://github.com/rusqlite/rusqlite | 2026-12-01 | MIT | Cao, 4.6k sao, push 2026-11-30 | L. Sync API; cần bọc thread/`spawn_blocking`. Lệch với layout SQLx nếu chọn | SQLx |
| libsqlite3-sys (bundled SQLite) | 0.40.0 (2026-11-11) | https://github.com/rusqlite/rusqlite | 2026-12-01 | MIT | Cao | L. Version SQLite bundled: UNKNOWN (chưa mở crate) | SQLite hệ thống (macOS) |

## 4. PTY / terminal

| Hạng mục | Version | Link | Ngày kiểm | License | Maturity | Rủi ro | Alternatives |
|---|---|---|---|---|---|---|---|
| portable-pty | 0.9.0 (phát hành **2025-02-11**, crates.io) | https://crates.io/crates/portable-pty/0.9.0 · repo https://github.com/wezterm/wezterm (crate nằm trong repo) | 2026-12-01 | MIT (crates.io v0.9.0). Repo wezterm GitHub báo NOASSERTION: cần đọc LICENSE, UNKNOWN | Repo sống (push 2026-11-30, 29.8k sao) nhưng **bản crate cuối đã ~22 tháng tuổi** (2025-02-11 đến 2026-12-01); release GitHub cuối của wezterm 2024-02-03 (~34 tháng) | M-H. Release thưa, phụ thuộc một maintainer; `rust-version` không khai báo (UNKNOWN) | `nix::pty` / `rustix` tự viết, `pty-process` (chưa kiểm) |
| alacritty_terminal (emulator) | 0.26.0 (2026-04-06) | https://github.com/alacritty/alacritty | 2026-12-01 | Apache-2.0 | Cao, 66k sao, push 2026-11-18 | M. API nội bộ, không ổn định semver | vt100, wezterm-term |
| vt100 (parser) | 0.18.1 (2026-10-19) | https://github.com/doy/vt100-rust | 2026-12-01 | MIT | Trung bình, 127 sao, 1 maintainer | M. Unicode/TUI đầy đủ chưa kiểm (P09) | alacritty_terminal |

## 5. IPC / RPC / serialization

| Hạng mục | Version | Link | Ngày kiểm | License | Maturity | Rủi ro | Alternatives |
|---|---|---|---|---|---|---|---|
| tokio | 1.54.1 (2026-10-21) | https://github.com/tokio-rs/tokio | 2026-12-01 | MIT | Rất cao | L | async-std (không khuyến nghị), smol |
| tonic (gRPC, candidate trong `protocol-events.md`) | 0.14.9 (2026-10-29) | https://github.com/grpc/grpc-rust | 2026-12-01 | MIT | Cao, repo đã chuyển sang org `grpc`, push 2026-12-01 | M. Chưa 1.0; kiểm Unix socket + mTLS + stream replay ở P10/P11 | axum + JSON/WebSocket, Cap'n Proto (chưa kiểm), tarpc (chưa kiểm) |
| prost | 0.14.6 (2026-11-12) | https://github.com/tokio-rs/prost | 2026-12-01 | Apache-2.0 | Cao | L. Cần `protoc` hoặc crate thay thế trong CI (UNKNOWN) | protobuf (rust-protobuf), buffa (chưa kiểm) |
| axum (HTTP/WS nếu cần) | 0.8.9 (2026-04-14) | https://github.com/tokio-rs/axum | 2026-12-01 | MIT | Cao | L | warp, actix-web |
| rustls | 0.23.46 (2026-11-12); đang có 0.24.0-dev.3 | https://github.com/rustls/rustls | 2026-12-01 | Apache-2.0 OR ISC OR MIT (crates.io rustls 0.23.46: https://crates.io/api/v1/crates/rustls/0.23.46, kiểm 2026-12-01; repo GitHub báo NOASSERTION, file LICENSE chưa đọc) | Cao | L-M. Tonic 0.14 yêu cầu bản rustls nào: UNKNOWN | native-tls (không dùng) |
| interprocess (local socket) | 2.4.11 (2026-11-30) | https://github.com/kotauskas/interprocess | 2026-12-01 | 0BSD OR Apache-2.0 (crates.io interprocess 2.4.11: https://crates.io/api/v1/crates/interprocess/2.4.11, kiểm 2026-12-01) | Trung bình, 613 sao | M. Tonic đã hỗ trợ UDS sẵn, có thể không cần | `tokio::net::UnixListener` |
| serde | 1.0.229 (2026-07-18) | https://github.com/serde-rs/serde | 2026-12-01 | MIT OR Apache-2.0 | Chuẩn de-facto | L | — |
| serde_json | 1.0.154 (2026-10-11) | https://github.com/serde-rs/json | 2026-12-01 | MIT OR Apache-2.0 | Chuẩn | L | simd-json |
| postcard | 1.2.0 stable; 2.0.0-rc.2 (2026-11-29) | https://github.com/jamesmunns/postcard | 2026-12-01 | MIT OR Apache-2.0 (crates.io postcard 1.2.0: https://crates.io/api/v1/crates/postcard/1.2.0, kiểm 2026-12-01; 2.0.0-rc.2 chưa kiểm license: UNKNOWN) | Trung bình | M. Không tự mô tả schema, ít hợp wire versioning | protobuf |
| rmp-serde (MessagePack) | 1.3.1 (2025-12-23) | https://github.com/3Hren/msgpack-rust | 2026-12-01 | MIT | Trung bình, push 2025-12-23 | M. Ít hoạt động | CBOR (chưa kiểm) |
| bincode | 3.0.0 (2025-12-16) | https://github.com/bincode-org/bincode | 2026-12-01 | MIT (crates.io bincode 3.0.0: https://crates.io/api/v1/crates/bincode/3.0.0, kiểm 2026-12-01; GitHub không nhận license, file LICENSE repo chưa đọc) | **Repo archived** | **H. Không dùng cho wire format.** | postcard, protobuf |
| thiserror | 2.0.21 (2026-09-23) | https://crates.io/crates/thiserror/2.0.21 · https://github.com/dtolnay/thiserror | 2026-12-01 | MIT OR Apache-2.0 (crates.io, đúng version ghi) | Chuẩn de-facto, ~2.0 tỷ lượt tải | L | — |
| anyhow | 1.0.105 (2026-11-23) | https://crates.io/crates/anyhow/1.0.105 · https://github.com/dtolnay/anyhow | 2026-12-01 | MIT OR Apache-2.0 (crates.io, đúng version ghi) | Chuẩn de-facto; chỉ dùng ở biên binary theo `rust-conventions.md` | L | — |
| tracing | 0.1.44 (2025-12-18) | https://crates.io/crates/tracing/0.1.44 · https://github.com/tokio-rs/tracing | 2026-12-01 | MIT (crates.io, đúng version ghi) | Chuẩn, nhưng bản 0.1.x cuối đã ~11 tháng tuổi | L | — |
| uuid | 1.29.3 (2026-11-17) | https://crates.io/crates/uuid/1.29.3 · https://github.com/uuid-rs/uuid | 2026-12-01 | Apache-2.0 OR MIT (crates.io, đúng version ghi) | Chuẩn; `rust-version` 1.89.0 | L | — |

## 6. Provider CLI

| Hạng mục | Version mới nhất | Link | Ngày kiểm | License | Maturity | Rủi ro | Alternatives |
|---|---|---|---|---|---|---|---|
| Claude Code CLI | npm `@anthropic-ai/claude-code` latest/next **2.1.333** (2026-11-30), dist-tag `stable` **2.1.330**. Máy dev đang chạy 2.1.322 | https://github.com/anthropics/claude-code · https://www.npmjs.com/package/@anthropic-ai/claude-code | 2026-12-01 | Không phải OSS: npm ghi `SEE LICENSE IN README.md`, GitHub không nhận license (điều khoản thương mại Anthropic) | Phát hành gần như hằng ngày, 157k sao, 16k issue mở | **H.** Phát hành rất nhanh nên format stream/flag có thể đổi; headless login, 2 account/profile (P04), resume/compact/interrupt (P02), quota (P05) đều **UNKNOWN** cho đến POC. Dùng làm external CLI (R01 cho phép) | Anthropic API / Agent SDK trực tiếp (chi phí khác, cần duyệt) |
| Codex CLI / app-server | npm `@openai/codex` **0.172.0** (2026-12-01); GitHub release ổn định `rust-v0.172.0` (2026-11-24); đang có alpha `0.174.0-alpha.13`. Máy dev: 0.167.0 | https://github.com/openai/codex | 2026-12-01 | Apache-2.0 | Rất cao, 137k sao, push 2026-12-01 | **H.** `codex app-server` ghi nhãn `[experimental]` ngay trong `--help` (kiểm trên máy dev), có `generate-ts` sinh binding theo protocol. Protocol có thể đổi giữa version; P03 phải ghi fixture theo version. Login/2 account: UNKNOWN | `codex exec` (non-interactive), OpenAI API |

## 7. Sandbox macOS

| Hạng mục | Version | Link | Ngày kiểm | License | Maturity | Rủi ro | Alternatives |
|---|---|---|---|---|---|---|---|
| `sandbox-exec` / Seatbelt (có sẵn macOS) | theo OS (máy dev: macOS 27.0) | Evidence local, không phải upstream: `man sandbox-exec` trên máy dev (macOS 27.0, build 26A428) ghi DEPRECATED; `ls /usr/bin/sandbox-exec` có binary. Kiểm 2026-12-01 | 2026-12-01 | Apple | `man` ghi rõ **DEPRECATED**, nhưng binary còn tại `/usr/bin/sandbox-exec` | **H.** Apple có thể gỡ; không có tài liệu SBPL chính thức. Hiệu quả chặn Slack send / curl / subprocess / cross-project (P08): UNKNOWN | App Sandbox + XPC (cần ký/entitlements), container |
| Anthropic sandbox-runtime (`srt`) | npm `@anthropic-ai/sandbox-runtime` 0.0.83 | https://github.com/anthropic-experimental/sandbox-runtime | 2026-12-01 | Apache-2.0 | Tham khảo thiết kế; repo "experimental", 7.3k sao, push 2026-11-13 | M-H. Version 0.0.x, là Node (R01 cấm core phụ thuộc Node). Chỉ dùng làm tài liệu tham chiếu | Tự viết profile Seatbelt |
| Apple `container` | 1.7.1 | https://github.com/apple/container | 2026-12-01 | Apache-2.0 | Tốt, push 2026-11-30 | M. Là Linux container, không sandbox tiến trình macOS native; yêu cầu macOS/Apple silicon, chưa cài trên máy dev | Docker Desktop (có `/usr/local/bin/docker`, daemon chưa kiểm) |

## Tổng hợp rủi ro cao (báo PO/TL)

1. **Rune = anomalyco/rune (đã xác nhận 2026-12-01), pre-release**: chưa release/tag, không có trên crates.io, phải pin git `rev` + patch 8 crate, toolchain upstream tại commit `71add23e` là Rust 1.99.1 (edition 2024; MSRV thực tế UNKNOWN). IME đi qua winit ("incomplete" theo PLAN của upstream), docking/terminal widget UNKNOWN. Ảnh hưởng P01 (critical), P09, P16.
2. **Provider CLI đổi liên tục** (Claude Code ra bản gần như mỗi ngày; Codex app-server là `[experimental]`): fixture phải gắn version, có thể vỡ giữa POC.
3. **Sandbox macOS**: `sandbox-exec` DEPRECATED; P08 critical chưa có phương án thay thế đã kiểm.
4. **portable-pty** phát hành thưa (0.9.0 từ 2025-02); **bincode** archived, không dùng.
5. **Tonic/SQLx** chưa 1.0 và vừa lên minor mới: cần kiểm P10/P14.
6. License các crate trong phụ lục đã đối chiếu theo registry đúng version (điền vào bảng 3–5); chưa đọc LICENSE trong repo, chưa chạy `cargo deny`/advisory (chưa cài `cargo-deny`): ghi UNKNOWN, M2 làm.

## Phụ lục — license và `rust-version` theo registry (crates.io, đúng version, kiểm 2026-12-01)

Mỗi dòng đối chiếu `https://crates.io/api/v1/crates/<crate>/<version>`. `rust-version` là giá trị crate **tự khai báo**; `None` = không khai báo (UNKNOWN). Cột này chỉ là dữ kiện để M1 chọn MSRV, **không** phải quyết định.

| Crate | Version | License (registry) | `rust-version` | Ngày phát hành |
|---|---|---|---|---|
| thiserror | 2.0.21 | MIT OR Apache-2.0 | 1.77 | 2026-09-23 |
| anyhow | 1.0.105 | MIT OR Apache-2.0 | 1.68 | 2026-11-23 |
| tracing | 0.1.44 | MIT | 1.65.0 | 2025-12-18 |
| uuid | 1.29.3 | Apache-2.0 OR MIT | 1.89.0 | 2026-11-17 |
| tokio | 1.54.1 | MIT | 1.85 | 2026-10-21 |
| tonic | 0.14.9 | MIT | 1.88 | 2026-10-29 |
| prost | 0.14.6 | Apache-2.0 | 1.85 | 2026-11-12 |
| axum | 0.8.9 | MIT | 1.80 | 2026-04-14 |
| rustls | 0.23.46 | Apache-2.0 OR ISC OR MIT | 1.71 | 2026-10-14 |
| interprocess | 2.4.11 | 0BSD OR Apache-2.0 | 1.75 | 2026-11-30 |
| serde | 1.0.229 | MIT OR Apache-2.0 | 1.56 | 2026-07-18 |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | 1.71 | 2026-10-11 |
| postcard | 1.2.0 | MIT OR Apache-2.0 | 1.88 | 2026-11-21 |
| rmp-serde | 1.3.1 | MIT | 1.85 | 2025-12-23 |
| bincode | 3.0.0 | MIT | 1.85.0 | 2025-12-16 |
| sqlx | 0.9.1 | MIT OR Apache-2.0 | **1.94.0** | 2026-11-18 |
| rusqlite | 0.43.0 | MIT | 1.89.0 | 2026-11-15 |
| libsqlite3-sys | 0.40.0 | MIT | 1.88.0 | 2026-11-11 |
| vt100 | 0.18.1 | MIT | 1.85 | 2026-10-19 |
| alacritty_terminal | 0.26.0 | Apache-2.0 | 1.85.0 | 2026-04-06 |
| portable-pty | 0.9.0 | MIT | None (UNKNOWN) | 2025-02-11 |
| cargo-deny | 0.22.2 | MIT OR Apache-2.0 | **1.95.0** | 2026-11-27 |

Ghi chú: `rune` (rune-rs, không phải Emza Rune) 0.14.2 và `rune-ui` không nằm trong bảng. `postcard` 1.2.0 có `rust-version` 1.88. License ở bảng 3–5 phía trên đã được điền theo registry (đúng version trong bảng này, kiểm 2026-12-01). Chưa đọc file LICENSE trong repo của từng crate, và chưa chạy `cargo deny` (cần Rust ≥ 1.95.0, máy dev đang 1.94.1). Phiên bản khác phụ lục (ví dụ postcard 2.0.0-rc.2) giữ UNKNOWN.
