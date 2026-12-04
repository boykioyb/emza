# M0-T04 — Test hardware and platform matrix for M1 POCs

Checked on **2026-12-01**. The "Current dev machine" section uses output from commands run on this machine (`sw_vers`, `uname`, `sysctl`, `system_profiler`). Unverified items are marked `UNKNOWN`. Unavailable hardware is marked `MISSING` and **must be provided by the user**.

## 1. Current dev machine (verified)

| Property | Value |
|---|---|
| Model | MacBook Pro, Apple M4 chip, arm64 |
| RAM | 16 GB |
| Disk | 460 GiB, ~78 GiB free |
| macOS | 27.0 (build 26A428) |
| Rust | rustc/cargo 1.94.1 (latest stable 1.100.1, update needed) |
| Claude Code | 2.1.322 (latest 2.1.333) |
| Codex CLI | 0.167.0 (latest 0.172.0) |
| Other tools | rustup 1.29.0, brew, docker (`/usr/local/bin/docker`, daemon unverified), ssh. Missing: `cargo-deny`, Apple `container`, tart, lima |
| Enabled keyboards/IMEs | **U.S.** only, system language en-US. **Vietnamese and Japanese IMEs not enabled** |
| Provider login (Claude/Codex) | UNKNOWN (left unchecked to avoid accessing credentials) |

## 2. POC matrix

| POC (critical *) | Requirements | Available | Status | Notes |
|---|---|---|---|---|
| P01* Rune UI, VN/JP IME, resize, split, streaming | Native macOS, **upstream Rune toolchain at commit `71add23e` is Rust 1.99.1** (edition 2024). Actual MSRV is UNKNOWN and will be checked in P01. The dev machine is on 1.94.1. Requires Xcode command line tools/Metal GPU (available on Apple silicon), Telex/VNI and Hiragana/Kana enabled, an external monitor or window resizing, preferably both Retina and non-Retina displays | M4 machine + macOS 27.0 | **PARTIAL** | Add IMEs in System Settings at no cost. Physical JIS keyboard: UNKNOWN/MISSING, optional. Rune = anomalyco/rune (pre-release, see version-candidates section 2) |
| P02* Claude Code headless | Claude Code CLI + authorized test account | CLI available (2.1.322) | **UNKNOWN** | Test account and usage authorization needed from the user |
| P03* Codex app-server | Codex CLI + test account | CLI available (0.167.0) | **UNKNOWN** | User must provide the account |
| P04* 2 accounts per provider | 2 Claude accounts + 2 Codex accounts (authorized test accounts) | Unknown | **MISSING (user input required)** | Store through Vault and keep credentials out of logs |
| P05* Quota and billing | Subscription account (test account supplied by the user). For headless nodes, follow ADR-0013 in order: (1) LaunchAgent in a logged-in user session, (2) disable provider OAuth for that node, (3) **use an API key only if the user authorizes a budget in advance** (API keys incur API charges, so using one without approval conflicts with policy A). Do not make "API key only for headless" the default | UNKNOWN | **MISSING (user input required)** | Spending is unauthorized until approved. The Codex adapter uses a **method allowlist** for the pinned version (ADR-0013) and rejects every other method by default, including new or unknown unclassified methods. Only quota-read methods are allowed. Two side effects are explicitly blocked: consuming an earned reset and sending a nudge email to the workspace owner. Reading quota, consuming a reset, and sending email are distinct operations. P03/P05 verify the version-specific contract |
| P06 Parallel worktrees | git, sample repo | git available (recheck in M1) | OK, expected | The current repo is not yet a Git repository (`Is a git repository: false`) |
| P07 Cross-provider/node handoff | P02+P03, 2 nodes | As for P02/P03/P11 | Dependent | |
| P08* OS sandbox + gateway | macOS with `sandbox-exec`, test/mock Slack account, and denial checks for curl/subprocess/browser | `sandbox-exec` available (DEPRECATED) | **PARTIAL** | Slack: use the mock, with no real sends. A dedicated macOS machine or user is recommended to test cross-project denials without risking data: MISSING |
| P09 Native PTY | Sample terminal TUIs (vim, htop, claude), Unicode | Available | OK, expected | |
| P10* Daemon IPC and remote | Run the daemon locally and reconnect. Remote requires 1 additional machine or loopback | 1 machine | **PARTIAL** | Loopback suffices for the first version. Actual remote testing needs a second machine |
| P11* 2 Mac Mini nodes | **2 Apple silicon Mac Minis** on the same LAN, with SSH and up-to-date macOS. Optional: 1 switch/Ethernet | **0 Mac Minis confirmed** | **MISSING (user input required)** | Need model/chip/RAM, macOS version, network address, SSH account, and enrollment authorization. This MacBook can serve as node 1 at a minimum, but ≥1 additional Mac Mini is needed, ideally 2 to match the spec |
| P12* Partition/crash | P11 + a way to cut the network (disable Wi-Fi/Ethernet or use `pfctl`), with kill -9 to simulate power loss | As for P11 | **MISSING (depends on P11)** | `pfctl` can simulate a partition on the test machine and requires admin privileges |
| P13 Plugin runtime | Dev machine | Available | OK, expected | |
| P14 Vault + SQLite | Dev machine, Keychain | Available | OK, expected | Headless Keychain needs verification on a Mac Mini: UNKNOWN |
| P15 Resource lifecycle | Measure RAM/CPU over extended periods | M4 16 GB | OK, expected | 16 GB may be tight with multiple concurrent workers and has not been measured |
| P16 Browser/UI automation | Chrome/Edge/Brave, dedicated profile, Accessibility + Screen Recording permissions | UNKNOWN | UNKNOWN | The user must enable macOS permissions manually |

## 3. OS / architecture / CI matrix

| Item | Required value | Available | Status |
|---|---|---|---|
| Minimum supported macOS | **UNKNOWN** (Rune dev bundle specifies macOS 13.0+, unsettled for Emza) | 27.0 only | MISSING: at least 1 older macOS version (N-1 proposed) for compatibility testing, pending decision |
| Architecture | arm64. No x86_64 requirement yet | arm64 | OK. Intel requirement: UNKNOWN |
| Headless Linux (`testing-ci.md` has a Linux job) | 1 Linux runner or Docker | Docker available (daemon unverified) | UNKNOWN |
| macOS CI runner | GitHub Actions macOS or self-hosted | UNKNOWN | UNKNOWN. Runner spending is not authorized, so do not provision one |
| Emza deployment/storage decision | SQLite and PostgreSQL by deployment model: **proposed** in [ADR-0005](../../../adr/ADR-0005-sqlite-vs-postgresql-deployment.md) (only P14 gates M2, and `.remote` needs P11/P12 before M5). Emza has not finalized a deployment decision | Docker available (daemon unverified) | No effect on the desktop POC matrix. The 2026-11-24 Docker Compose decision (web, worker, Caddy, PostgreSQL) is specific to **pm-cookpit** and does not apply to Emza |

## 4. Missing hardware and inputs from the user

1. **2 Mac Minis** (P11/P12, critical): model, chip, RAM, macOS, network, SSH, and permissions.
2. **Test accounts** for Claude Code ×2 and Codex ×2, plus confirmation of permitted scope and spend (P02–P05, critical).
3. ~~Confirm "Rune"~~ **Completed 2026-12-01**: anomalyco/rune. Still UNKNOWN for P01/P16: Telex/VNI/Japanese IME, docking, multi-window limitations, VoiceOver, and terminal widget (see version-candidates).
4. Enable **Vietnamese and Japanese IMEs** on the dev machine (the user, or the agent with approval, must change the system settings).
5. A second machine with an older macOS version for compatibility testing (recommended, optional for now).
6. A spending decision for a macOS CI runner (if used).
