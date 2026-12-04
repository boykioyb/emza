# M1-07 / M1-T00 — Pin toolchain Rust + Rune

Status: **PASS** (non-critical unchecked parts are listed under "Not verified")
Done by: DevOps. Checked: 2026-12-01 (Asia/Saigon). No cost, no credentials, no git init/push.

## Environment
- macOS 27.0 (Darwin 27.0.0), arm64, Apple M4, RAM 16 GB
- rustup 1.29.0. The machine's default toolchain stays `stable` = rustc 1.94.1 (not changed machine-wide).

## Pins
| Item | Value | Source / date |
|---|---|---|
| Rune git rev | `71add23e500d76f4fc62802b5b8203ed111c6c03` (2026-12-01T06:59+01:00, branch `dev`) | https://github.com/anomalyco/rune · 2026-12-01 |
| Rust | **1.99.1** (rustc 58cf8f9c3 2026-10-13; cargo 1.99.1; clippy 0.1.99; rustfmt 1.10.0) | Rune's `rust-toolchain.toml` at the pinned rev |
| Edition | 2024 (workspace Rune) | Cargo.toml:205 |
| Targets | `wasm32-unknown-unknown` | Rune's rust-toolchain.toml |
| cargo-deny | 0.22.2 (installed with `cargo +1.99.1 install cargo-deny --locked`) | crates.io |

Why this rev: upstream `dev` at check time was `27807fd848260913acc089f959a8f72bdd275bb5` (1 commit past the candidate, `feat(text): El::no_wrap_range`, 32 files). Same 1.99.1 toolchain. The `71add23e` candidate is kept because it was recorded in M0 and the new commit only adds a text feature not needed for M1. P01 may bump the rev if it needs `no_wrap_range`; in that case record an ADR/update this file.

Emza MSRV = the 1.99.1 pin (per M1-T00). Rune's actual MSRV (oldest version that builds): UNKNOWN, not tried.

## Commands and results (real exit codes)
Run in `poc/rune-upstream/` (blobless clone, pinned rev checked out; the directory has a `rust-toolchain.toml` so cargo uses 1.99.1 automatically).

| # | Command | Exit | Result |
|---|---|---:|---|
| 1 | `rustup toolchain install 1.99.1 --profile minimal -c clippy -c rustfmt -t wasm32-unknown-unknown --no-self-update` | 0 | installed, ~11s |
| 2 | `cargo +1.99.1 --version` / `rustc +1.99.1 -vV` | 0 | 1.99.1 |
| 3 | `cargo build -p hello` | 0 | Finished dev, 1m02s (1 dead_code warning in rune, not an error) |
| 4 | `cargo run -q -p hello -- --snap ../out/hello.png --scene on` (headless) | 0 | PNG 640x400 (6146 bytes); gpu init 354.5 ms, first frame 13.6 ms |
| 5 | `cargo test -q -p hello` | 0 | 1 passed, 0 failed |
| 6 | `cargo clippy --version`, `cargo fmt --version` | 0 | clippy 0.1.99, rustfmt 1.10.0 |
| 7 | `cargo deny --version` (before installing) | not recorded (piped command) | `no such command: deny` |
| 8 | `cargo +1.99.1 install cargo-deny --locked` | 0 | cargo-deny 0.22.2 |
| 9 | `cargo deny --version` | 0 | cargo-deny 0.22.2 |

Evidence file: `poc/out/hello.png` (headless image). `cargo deny check` not yet run on the Rune/Emza workspace.

## Proposed `rust-toolchain.toml` (not yet created at the root — done in M2)
```toml
[toolchain]
channel = "1.99.1"
components = ["clippy", "rustfmt"]
targets = ["wasm32-unknown-unknown"]
profile = "minimal"
```
When using Rune as a git dependency, add: `rune = { git = "https://github.com/anomalyco/rune", rev = "71add23e500d76f4fc62802b5b8203ed111c6c03" }` + a `[patch.crates-io]` block for 8 crates at the same rev (see version-candidates.md §2).

## Not verified
- Headless only (`--snap`); no real GUI window opened, IME/resize not checked (belongs to P01).
- Rune not yet tried as a dependency of an external crate (git dep + `[patch]`), only the example built inside the upstream repo.
- The wasm32 target not built; no `cargo deny check` (needs deny.toml configuration, M2).
- Rune's actual MSRV; macOS 27 not confirmed by upstream (builds/runs fine on this machine in practice).
- `poc/rune-upstream/` and `poc/out/` are trial artifacts, not shipped; `target/` takes space (deletable).
