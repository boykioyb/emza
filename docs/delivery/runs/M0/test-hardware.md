# M0-T04 — Test hardware and platform matrix for the M1 POCs

Checked: **2026-12-01**. The "Current dev machine" section comes from commands actually run on this machine (`sw_vers`, `uname`, `sysctl`, `system_profiler`). Unchecked items are recorded as `UNKNOWN`; missing hardware is recorded as `MISSING`, **to be provided by the user**.

## 1. Current dev machine (checked)

| Property | Value |
|---|---|
| Model | MacBook Pro, Apple M4 chip, arm64 |
| RAM | 16 GB |
| Disk | 460 GiB, ~78 GiB free |
| macOS | 27.0 (build 26A428) |
| Rust | rustc/cargo 1.94.1 (latest stable 1.100.1, needs updating) |
| Claude Code | 2.1.322 (latest 2.1.333) |
| Codex CLI | 0.167.0 (latest 0.172.0) |
| Other tools | rustup 1.29.0, brew, docker (`/usr/local/bin/docker`, daemon not checked), ssh. Not installed: `cargo-deny`, Apple `container`, tart, lima |
| Enabled keyboards/IMEs | **U.S.** only; system language en-US. **Vietnamese and Japanese IMEs not enabled** |
| Provider login (Claude/Codex) | UNKNOWN (not checked, to avoid touching credentials) |

## 2. Per-POC matrix

| POC (critical *) | Needs | Available | Status | Notes |
|---|---|---|---|---|
| P01* Rune UI, VN/JP IME, resize, split, streaming | native macOS, **Rune's upstream toolchain at commit `71add23e` is Rust 1.99.1** (edition 2024); actual MSRV UNKNOWN, checked by P01; the dev machine is on 1.94.1, Xcode command line tools/Metal GPU (built into Apple silicon), Telex/VNI and Hiragana/Kana enabled, an external display or resizing, ideally both Retina and non-Retina displays | M4 machine + macOS 27.0 | **PARTIAL** | IMEs only need adding in System Settings (free). Physical JIS keyboard: UNKNOWN/MISSING, not required. Rune = anomalyco/rune (pre-release, see version-candidates section 2) |
| P02* Claude Code headless | Claude Code CLI + an authorized test account | CLI available (2.1.322) | **UNKNOWN** | Test account and usage rights: needs the user |
| P03* Codex app-server | Codex CLI + a test account | CLI available (0.167.0) | **UNKNOWN** | Needs the user to provide an account |
| P04* 2 accounts per provider | 2 Claude accounts + 2 Codex accounts (test, permitted) | Unknown | **MISSING (needs the user)** | Stored through the Vault, never printed to logs |
| P05* Quota and billing | Accounts with a subscription plan (test accounts provided by the user). Headless nodes in ADR-0013 order: (1) a LaunchAgent in a logged-in user session, (2) disable provider OAuth for that node, (3) **an API key only when the user grants a budget in advance** (API keys bill per API use, violating policy A if applied on our own). "Headless means API key only" is never the default | UNKNOWN | **MISSING (needs the user)** | Costs not authorized: no paid calls without approval. The Codex adapter uses a **method allowlist** per the pinned version (ADR-0013): every method outside the allowlist is refused by default, including new/unknown unclassified methods; only the quota-read group is allowed. Two side-effect cases are explicitly blocked: consuming an earned reset and sending a nudge email to the workspace owner. Reading quota, consuming resets and sending emails are three different operations; the per-version contract is confirmed in P03/P05 |
| P06 Parallel worktrees | git, a sample repo | git available (rechecked in M1) | OK, expected | The repo is not a git repo yet (`Is a git repository: false`) |
| P07 Cross-provider/node handoff | P02+P03, 2 nodes | as P02/P03/P11 | Dependent | |
| P08* OS sandbox + gateway | macOS with `sandbox-exec`, a test/mock Slack account, checks blocking curl/subprocess/browser | `sandbox-exec` available (DEPRECATED) | **PARTIAL** | Slack: mocked, nothing really sent. A separate macOS machine/user would allow testing cross-project denial without data risk: MISSING |
| P09 Native PTY | Sample TUI terminals (vim, htop, claude), Unicode | Available | OK, expected | |
| P10* Daemon IPC and remote | A local daemon, reconnects; remote needs a second machine or loopback | 1 machine | **PARTIAL** | Loopback is enough for the first version; real remote needs a second machine |
| P11* 2 Mac Mini nodes | **2 Apple silicon Mac Minis**, same LAN, SSH, updated macOS; optionally a switch/Ethernet | **0 Mac Minis confirmed** | **MISSING (needs the user)** | Needed: model/chip/RAM, macOS version, network address, SSH account, enrollment rights. At minimum this MacBook can be node 1, but ≥1 more Mac Mini is still needed, ideally 2 to match the spec |
| P12* Partition/crash | P11 + a way to cut the network (turn off Wi-Fi/Ethernet or `pfctl`), simulated power loss via kill -9 | As P11 | **MISSING (per P11)** | Partitions can be simulated with `pfctl` on the test machine, needs admin rights |
| P13 Plugin runtime | Dev machine | Available | OK, expected | |
| P14 Vault + SQLite | Dev machine, Keychain | Available | OK, expected | Headless Keychain needs checking on a Mac Mini: UNKNOWN |
| P15 Resource lifecycle | RAM/CPU measurement, long durations | M4 16 GB | OK, expected | 16 GB may be tight with many concurrent workers; not measured |
| P16 Browser/UI automation | Chrome/Edge/Brave, a separate profile, Accessibility + Screen Recording permissions | UNKNOWN | UNKNOWN | macOS permissions must be enabled manually by the user |

## 3. OS / architecture / CI matrix

| Item | Needed | Available | Status |
|---|---|---|---|
| Minimum supported macOS | **UNKNOWN** (the Rune dev bundle says macOS 13.0+, not settled for Emza) | Only 27.0 | MISSING: at least 1 older macOS (proposed N-1) for compatibility checks, not settled |
| Architecture | arm64; no x86_64 requirement yet | arm64 | OK; Intel: requirement UNKNOWN |
| Headless Linux (`testing-ci.md` has a Linux job) | 1 Linux runner, or Docker | Docker available (daemon not checked) | UNKNOWN |
| macOS CI runner | GitHub Actions macOS or self-hosted | UNKNOWN | UNKNOWN. Runner costs not authorized: not created |
| Emza deployment/storage decision | SQLite and PostgreSQL per deployment model: **proposed** in [ADR-0005](../../../adr/ADR-0005-sqlite-vs-postgresql-deployment.md) (blocking M2 only needs P14; `.remote` needs P11/P12 before M5). No deployment decision has been settled for Emza | Docker available (daemon not checked) | Does not affect the desktop POC matrix. Note: the Docker Compose decision (web, worker, Caddy, PostgreSQL) of 2026-11-24 belongs to **pm-cookpit** and does not apply to Emza |

## 4. Missing hardware/inputs — to be provided by the user

1. **2 Mac Minis** (P11/P12, critical): model, chip, RAM, macOS, network, SSH, permissions.
2. **Test accounts** Claude Code ×2 and Codex ×2 + confirmation of the permitted scope/cost (P02–P05, critical).
3. ~~Confirm "Rune"~~ **Done 2026-12-01**: anomalyco/rune. Still UNKNOWN for P01/P16: Telex/VNI/Japanese IME, docking, multi-window limits, VoiceOver, terminal widget (see version-candidates).
4. Enable the **Vietnamese and Japanese IMEs** on the dev machine (the user, or the agent when permitted; a system settings change).
5. A second, older machine/macOS for compatibility checks (recommended, not required).
6. A cost decision for a macOS CI runner (if used).
