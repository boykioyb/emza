# M0-T04 — Version candidates

Checked on **2026-12-01** (Asia/Saigon) by DevOps. Update at 13:30: Rune = anomalyco/rune.
Sources include the crates.io API (`/api/v1/crates/<crate>/<version>` for the license and `rust-version` of the exact listed version), GitHub API (`gh api`), npm registry, `static.rust-lang.org`, and commands run on the dev machine. These are **candidates** only, with no versions pinned, no installations, and no costs incurred. Pinning happens in M1 (see `rust-conventions.md`). Unverified items are marked `UNKNOWN`.
"Activity" means the most recent push to the upstream repository as of the check date. Risk scale is H (high) / M (medium) / L (low).

## 1. Toolchain and platform

| Item | Latest version | Upstream link | Date checked | License | Maturity / activity | Risk | Alternatives |
|---|---|---|---|---|---|---|---|
| Rust stable | 1.100.1 (2026-11-25) | https://static.rust-lang.org/dist/channel-rust-stable.toml · https://github.com/rust-lang/rust | 2026-12-01 | Apache-2.0 / MIT | Very high, push on 2026-12-01 | L. The dev machine is on 1.94.1 and needs an update. MSRV must follow Rune and its dependencies (UNKNOWN until M1). | Pin an older 1.9x version if Rune or a dependency has yet to support the latest version |
| cargo-deny (CI gate) | 0.22.2 (2026-11-27) | https://github.com/EmbarkStudios/cargo-deny | 2026-12-01 | Apache-2.0 / MIT | Good, push on 2026-11-27. Not installed on the dev machine (`cargo deny` is unavailable). | L | cargo-audit, cargo-vet |

## 2. UI "Rune" (confirmed as anomalyco/rune)

The owner confirmed on 2026-12-01 that Rune means https://github.com/anomalyco/rune. **`rune-rs/rune` is a separate project** (a scripting language published as the `rune` crate 0.14.2 on crates.io, listed here only to avoid confusion and excluded from the UI).

| Item | Verified value (2026-12-01, GitHub API and README/ARCHITECTURE/PLAN/CHANGELOG read via the API, with no clone or build) |
|---|---|
| Link | https://github.com/anomalyco/rune · docs: `crates/rune/README.md`, `ARCHITECTURE.md`, `PLAN.md`, `CHANGELOG.md` |
| Upstream description | "Rune: Native UI framework". The README describes a GPU-rendered Rust UI framework for macOS, Windows, Linux, iOS, and the web, with its own renderer, text, layout, and spring systems. Headless operation supports rendering PNGs, dumping the element tree, and simulating input. |
| Version / commit | **No releases or tags yet** (0 releases, empty tag list). Default branch `dev`. The latest commit at the time of the check was `71add23e50`, 2026-12-01T05:59:52Z ("fix(file-dialog): portal dialogs on Wayland …"). README: "Rune is pre-release. Pin a rev of `dev`; `dev` is never rewritten." Version in the workspace/CHANGELOG: UNKNOWN (not checked). |
| crates.io | The `rune` crate on crates.io belongs to rune-rs, **a separate project**. The name `rune-ui` **does not yet exist** on crates.io (checked 2026-12-01). The README says the maintainers have a script for releasing snapshots `0.0.0-dev.N` under `rune-ui`, with none published yet. The supported method is a Git dependency pinned by `rev`. |
| Dependency setup | `rune = { git = "https://github.com/anomalyco/rune", rev = "<dev rev>" }` **plus** a required workspace-root `[patch.crates-io]` block at the same `rev` for 8 vendored/patched crates: `winit`, `sctk-adwaita`, `parley_engine`, `wgpu-hal`, `naga`, `accesskit_windows`, `accesskit_macos`, `accesskit_atspi_common`. This conflicts with `rust-conventions.md` ("avoid unpinned Git deps" is still satisfied by pinning a rev, but the Git source must be configured for `cargo deny`). |
| Toolchain / edition | `rust-toolchain.toml` at commit [`71add23e`](https://github.com/anomalyco/rune/blob/71add23e500d76f4fc62802b5b8203ed111c6c03/rust-toolchain.toml) lists channel **1.99.1**, edition **2024**, resolver 3, and target `wasm32-unknown-unknown`. This is **the toolchain upstream Rune uses at that commit**. The actual MSRV (the oldest Rust version that builds it) and declared `rust-version` are **UNKNOWN** and must be checked in P01. The dev machine is on 1.94.1 and current Rust stable is 1.100.1. |
| License | **MIT** (© Anomaly). `THIRD_PARTY_NOTICES.md` covers bundled assets (Inter font OFL…). Licenses for vendored/patched crates (winit, wgpu, naga…) are UNKNOWN and need `cargo deny` in M2. |
| Maturity / activity | The repository was created on 2026-10-22 (about 6 weeks old), with ~3.9k commits, ~9.1k stars, 14 contributors, a push on 2026-12-01 (daily activity), 120 open issues, and no archive status. **Pull requests are not accepted** ("We don't take pull requests"). Only issues are accepted, and "our agents usually turn it around fast". Pre-release, with rapid API changes (CHANGELOG ~3.2k lines). |
| macOS | Supported and prioritized (README, PLAN "macOS + Windows + Linux together"). Includes the `rune-mac` crate (window-frame helpers), CoreText text, Metal/wgpu, AccessKit on macOS, and native menus, Dock, and notifications. Dev bundle supports macOS 13.0+ (README packaging section). Upstream support for the dev machine's macOS 27.0 remains UNKNOWN. |
| IME | Includes `crates/rune-edit` ("IME composition") and `platform/ime/`. Blocks Return/Escape during preedit. **However**, PLAN.md says desktop IME currently uses **winit**, with a dedicated shell and `NSTextInputClient` as the goal, and that "winit's IME is incomplete". PLAN lists text input/IME as the **number 1 risk**. `TextEdit` currently stores a plain `String`. **Telex/VNI and Japanese (Hiragana/Kana) are UNKNOWN because no specific documentation or tests were found** (CJK appears only in layout fuzzing, outside IME). |
| Multi-window | The README has a "Multiple windows and overlays" section, and the changelog mentions multi-window support on desktop. Limits for Emza are UNKNOWN because only the section heading was read. |
| Docking / split / tab layout | The reviewed documentation shows no docking tool window or Emza-style layout tree (only the macOS "Dock", flex/Taffy layout, sticky elements, and virtual rows). The layout tree for dock/detach/fullscreen in `docs/ui/workspace.md` is **UNKNOWN and will very likely need a custom implementation**. |
| Accessibility | AccessKit is available (the `accessibility` feature is enabled by default and uses a vendored patch). The agent inspector uses the same tree. Verification with real VoiceOver is UNKNOWN. |
| Headless / automation (P16, self-development) | Supported features include headless operation, PNG rendering, element tree dumps, scripted input (click, key, file drag/drop), `rune dev` hot reload, `rune doctor`, and `rune check`. This is a strength for P16 and `self-development.md`. Whether it meets Emza's own UI automation needs is UNKNOWN. |
| Terminal / PTY widget | No terminal widget documentation was found in the material reviewed. UNKNOWN (P09 may need to connect a PTY and emulator to Rune). |
| Risk | **H.** (1) No releases or tags, ~6 weeks old, with daily API changes. (2) Patching 8 crates via Git complicates audits, license and advisory checks, and reproducible offline builds. (3) winit IME is "incomplete", directly affecting Vietnamese and Japanese (P01 critical). (4) The repo accepts no PRs, so fixes depend on maintainers or a fork. (5) Upstream uses toolchain 1.99.1. The actual MSRV is UNKNOWN and could force the workspace to adopt that toolchain. (6) Docking, terminal widgets, and long-running streaming performance are UNKNOWN. (7) Bus factor: organization `anomalyco` owns the repository, and the level of long-term support is UNKNOWN. |
| Alternatives (ADR proposals only, versions unverified, UNKNOWN) | GPUI (Zed), Slint, egui, iced. Tauri/webview only with user approval to change stacks (CLAUDE.md prohibits unilateral changes). |
| P01 checks needed | Telex/VNI and Hiragana/Kana in a real text field (preedit, diacritics, candidate selection), resize clipping, split/multi-window, frame latency during streaming, VoiceOver, build (try upstream toolchain 1.99.1 and establish the actual MSRV), and pinned `rev` + patch. Record the `rev` used in the ADR. |

## 3. Storage

| Item | Latest version | Link | Date checked | License | Maturity / activity | Risk | Alternatives |
|---|---|---|---|---|---|---|---|
| SQLx (the repository layout uses SQLx for storage, with a PostgreSQL branch) | 0.9.1 (2026-11-18) | https://github.com/launchbadge/sqlx | 2026-12-01 | MIT OR Apache-2.0 (crates.io sqlx 0.9.1: https://crates.io/api/v1/crates/sqlx/0.9.1, checked 2026-12-01) | High, 17.8k stars, push on 2026-11-29. 795 open issues. | M. 0.9 is new. SQLite's single writer requires checking the pool and FTS5 in P14. | rusqlite, diesel |
| rusqlite | 0.43.0 (2026-11-15) | https://github.com/rusqlite/rusqlite | 2026-12-01 | MIT | High, 4.6k stars, push on 2026-11-30 | L. Synchronous API requires wrapping in a thread/`spawn_blocking`. Choosing it would depart from the SQLx layout. | SQLx |
| libsqlite3-sys (bundled SQLite) | 0.40.0 (2026-11-11) | https://github.com/rusqlite/rusqlite | 2026-12-01 | MIT | High | L. Bundled SQLite version is UNKNOWN (the crate has yet to be inspected). | System SQLite (macOS) |

## 4. PTY / terminal

| Item | Version | Link | Date checked | License | Maturity | Risk | Alternatives |
|---|---|---|---|---|---|---|---|
| portable-pty | 0.9.0 (released **2025-02-11**, crates.io) | https://crates.io/crates/portable-pty/0.9.0 · repo https://github.com/wezterm/wezterm (the crate lives in the repository) | 2026-12-01 | MIT (crates.io v0.9.0). The wezterm GitHub repository reports NOASSERTION. LICENSE still needs review, so the repository license is UNKNOWN. | The repository is active (push on 2026-11-30, 29.8k stars), but **the latest crate release is ~22 months old** (2025-02-11 to 2026-12-01). The latest wezterm GitHub release was 2024-02-03 (~34 months). | M-H. Infrequent releases, reliance on one maintainer, and no declared `rust-version` (UNKNOWN) | Custom `nix::pty` / `rustix` implementation, `pty-process` (unchecked) |
| alacritty_terminal (emulator) | 0.26.0 (2026-04-06) | https://github.com/alacritty/alacritty | 2026-12-01 | Apache-2.0 | High, 66k stars, push on 2026-11-18 | M. Internal API without SemVer stability | vt100, wezterm-term |
| vt100 (parser) | 0.18.1 (2026-10-19) | https://github.com/doy/vt100-rust | 2026-12-01 | MIT | Medium, 127 stars, 1 maintainer | M. Full Unicode/TUI support remains unchecked (P09). | alacritty_terminal |

## 5. IPC / RPC / serialization

| Item | Version | Link | Date checked | License | Maturity | Risk | Alternatives |
|---|---|---|---|---|---|---|---|
| tokio | 1.54.1 (2026-10-21) | https://github.com/tokio-rs/tokio | 2026-12-01 | MIT | Very high | L | async-std (discouraged), smol |
| tonic (gRPC, candidate in `protocol-events.md`) | 0.14.9 (2026-10-29) | https://github.com/grpc/grpc-rust | 2026-12-01 | MIT | High, repository moved to the `grpc` organization, push on 2026-12-01 | M. Pre-1.0. Check Unix socket + mTLS + stream replay in P10/P11. | axum + JSON/WebSocket, Cap'n Proto (unchecked), tarpc (unchecked) |
| prost | 0.14.6 (2026-11-12) | https://github.com/tokio-rs/prost | 2026-12-01 | Apache-2.0 | High | L. CI needs `protoc` or a replacement crate (UNKNOWN). | protobuf (rust-protobuf), buffa (unchecked) |
| axum (HTTP/WS if needed) | 0.8.9 (2026-04-14) | https://github.com/tokio-rs/axum | 2026-12-01 | MIT | High | L | warp, actix-web |
| rustls | 0.23.46 (2026-11-12), with 0.24.0-dev.3 available | https://github.com/rustls/rustls | 2026-12-01 | Apache-2.0 OR ISC OR MIT (crates.io rustls 0.23.46: https://crates.io/api/v1/crates/rustls/0.23.46, checked 2026-12-01. GitHub reports NOASSERTION and the LICENSE file has yet to be read.) | High | L-M. The rustls version Tonic 0.14 requires is UNKNOWN. | native-tls (excluded) |
| interprocess (local socket) | 2.4.11 (2026-11-30) | https://github.com/kotauskas/interprocess | 2026-12-01 | 0BSD OR Apache-2.0 (crates.io interprocess 2.4.11: https://crates.io/api/v1/crates/interprocess/2.4.11, checked 2026-12-01) | Medium, 613 stars | M. Tonic already supports UDS, so this may be unnecessary. | `tokio::net::UnixListener` |
| serde | 1.0.229 (2026-07-18) | https://github.com/serde-rs/serde | 2026-12-01 | MIT OR Apache-2.0 | De facto standard | L | — |
| serde_json | 1.0.154 (2026-10-11) | https://github.com/serde-rs/json | 2026-12-01 | MIT OR Apache-2.0 | Standard | L | simd-json |
| postcard | 1.2.0 stable, 2.0.0-rc.2 (2026-11-29) | https://github.com/jamesmunns/postcard | 2026-12-01 | MIT OR Apache-2.0 (crates.io postcard 1.2.0: https://crates.io/api/v1/crates/postcard/1.2.0, checked 2026-12-01. License for 2.0.0-rc.2 remains unchecked and UNKNOWN.) | Medium | M. The schema is not self-describing, making it less suitable for wire versioning. | protobuf |
| rmp-serde (MessagePack) | 1.3.1 (2025-12-23) | https://github.com/3Hren/msgpack-rust | 2026-12-01 | MIT | Medium, push on 2025-12-23 | M. Limited activity | CBOR (unchecked) |
| bincode | 3.0.0 (2025-12-16) | https://github.com/bincode-org/bincode | 2026-12-01 | MIT (crates.io bincode 3.0.0: https://crates.io/api/v1/crates/bincode/3.0.0, checked 2026-12-01. GitHub did not recognize the license and the repository LICENSE has yet to be read.) | **Repo archived** | **H. Excluded from the wire format.** | postcard, protobuf |
| thiserror | 2.0.21 (2026-09-23) | https://crates.io/crates/thiserror/2.0.21 · https://github.com/dtolnay/thiserror | 2026-12-01 | MIT OR Apache-2.0 (crates.io, exact version listed) | De facto standard, ~2.0 billion downloads | L | — |
| anyhow | 1.0.105 (2026-11-23) | https://crates.io/crates/anyhow/1.0.105 · https://github.com/dtolnay/anyhow | 2026-12-01 | MIT OR Apache-2.0 (crates.io, exact version listed) | De facto standard, for use only at binary boundaries per `rust-conventions.md` | L | — |
| tracing | 0.1.44 (2025-12-18) | https://crates.io/crates/tracing/0.1.44 · https://github.com/tokio-rs/tracing | 2026-12-01 | MIT (crates.io, exact version listed) | Standard, though the latest 0.1.x release is ~11 months old | L | — |
| uuid | 1.29.3 (2026-11-17) | https://crates.io/crates/uuid/1.29.3 · https://github.com/uuid-rs/uuid | 2026-12-01 | Apache-2.0 OR MIT (crates.io, exact version listed) | Standard, `rust-version` 1.89.0 | L | — |

## 6. Provider CLI

| Item | Latest version | Link | Date checked | License | Maturity | Risk | Alternatives |
|---|---|---|---|---|---|---|---|
| Claude Code CLI | npm `@anthropic-ai/claude-code` latest/next **2.1.333** (2026-11-30), dist-tag `stable` **2.1.330**. The dev machine runs 2.1.322. | https://github.com/anthropics/claude-code · https://www.npmjs.com/package/@anthropic-ai/claude-code | 2026-12-01 | Proprietary. npm shows `SEE LICENSE IN README.md` and GitHub does not recognize the license (Anthropic commercial terms). | Near-daily releases, 157k stars, 16k open issues | **H.** Rapid releases mean stream formats and flags may change. Headless login, 2 accounts/profiles (P04), resume/compact/interrupt (P02), and quota (P05) are all **UNKNOWN** until the POCs. Use as an external CLI (R01 permits this). | Direct use of Anthropic API / Agent SDK (different costs, requires approval) |
| Codex CLI / app-server | npm `@openai/codex` **0.172.0** (2026-12-01), stable GitHub release `rust-v0.172.0` (2026-11-24), and available alpha `0.174.0-alpha.13`. Dev machine: 0.167.0. | https://github.com/openai/codex | 2026-12-01 | Apache-2.0 | Very high, 137k stars, push on 2026-12-01 | **H.** `codex app-server` is labeled `[experimental]` in `--help` (checked on the dev machine), with `generate-ts` to generate bindings from the protocol. The protocol may change between versions. P03 must record version-specific fixtures. Login/2 accounts: UNKNOWN. | `codex exec` (non-interactive), OpenAI API |

## 7. macOS sandbox

| Item | Version | Link | Date checked | License | Maturity | Risk | Alternatives |
|---|---|---|---|---|---|---|---|
| `sandbox-exec` / Seatbelt (built into macOS) | OS version (dev machine: macOS 27.0) | Local evidence only. On the dev machine (macOS 27.0, build 26A428), `man sandbox-exec` shows DEPRECATED, and `ls /usr/bin/sandbox-exec` shows the binary. Checked 2026-12-01. | 2026-12-01 | Apple | `man` explicitly says **DEPRECATED**, though the binary remains at `/usr/bin/sandbox-exec`. | **H.** Apple could remove it, and there is no official SBPL documentation. Effectiveness at blocking Slack sends / curl / subprocesses / cross-project access (P08): UNKNOWN. | App Sandbox + XPC (requires signing/entitlements), container |
| Anthropic sandbox-runtime (`srt`) | npm `@anthropic-ai/sandbox-runtime` 0.0.83 | https://github.com/anthropic-experimental/sandbox-runtime | 2026-12-01 | Apache-2.0 | Design reference, "experimental" repository, 7.3k stars, push on 2026-11-13 | M-H. Version 0.0.x and uses Node (R01 prohibits a core dependency on Node). Use only as reference material. | Custom Seatbelt profile |
| Apple `container` | 1.7.1 | https://github.com/apple/container | 2026-12-01 | Apache-2.0 | Good, push on 2026-11-30 | M. Runs Linux containers and cannot sandbox native macOS processes. Requires macOS/Apple silicon and is not installed on the dev machine. | Docker Desktop (`/usr/local/bin/docker` exists, daemon unchecked) |

## High-risk summary (report to PO/TL)

1. **Rune = anomalyco/rune (confirmed 2026-12-01), pre-release**. No releases or tags, unavailable on crates.io, and requires pinning a Git `rev` and patching 8 crates. The upstream toolchain at commit `71add23e` is Rust 1.99.1 (edition 2024, actual MSRV UNKNOWN). IME uses winit ("incomplete" per the upstream PLAN). Docking and terminal widgets are UNKNOWN. Affects P01 (critical), P09, and P16.
2. **Provider CLIs change continually** (Claude Code releases almost daily, and Codex app-server is `[experimental]`). Fixtures must identify the version and may break between POCs.
3. **macOS sandbox**. `sandbox-exec` is DEPRECATED. Critical P08 has yet to verify a replacement.
4. **portable-pty** has infrequent releases (0.9.0 from 2025-02). **bincode** is archived and excluded.
5. **Tonic/SQLx** are pre-1.0 and recently moved to new minor versions. Verify in P10/P14.
6. The appendix crate licenses were checked against the registry for the exact versions (recorded in tables 3–5). Repository LICENSE files and `cargo deny`/advisory checks are pending (`cargo-deny` is not installed). Record UNKNOWN and check in M2.

## Appendix — registry license and `rust-version` (crates.io, exact version, checked 2026-12-01)

Each row was checked against `https://crates.io/api/v1/crates/<crate>/<version>`. The crate **declares** its own `rust-version`. `None` means it makes no declaration (UNKNOWN). The column provides input for M1's MSRV selection. The decision itself has **yet to be made**.

| Crate | Version | License (registry) | `rust-version` | Release date |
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

Note: `rune` (the rune-rs project, separate from Emza Rune) 0.14.2 and `rune-ui` are outside the table. `postcard` 1.2.0 declares `rust-version` 1.88. Licenses in tables 3–5 above come from the registry (exact versions in this table, checked 2026-12-01). The LICENSE files in the individual crate repositories have yet to be read and `cargo deny` has yet to run (it requires Rust ≥ 1.95.0, and the dev machine is on 1.94.1). Versions outside the appendix (e.g. postcard 2.0.0-rc.2) remain UNKNOWN.
