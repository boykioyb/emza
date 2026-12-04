# ADR-0001: Rune maturity and the native UI fallback

- **Status:** proposed · needs-POC (P01; the semantic automation part of P16; the terminal rendering part of P09)
- **Owner:** TL · proposed POC executor: Dev-8 (Frontend) · **User approval required** if the UI stack changes
- **Sources:** `docs/adr/decisions.md` (open ADR #1), R01, `docs/engineering/ui-conventions.md`, `docs/ui/workspace.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** must close before M3 (native shell); M1 exit needs P01 with evidence or a blocker + mitigation

## Context
R01 settles native Rust + Rune, macOS first, a core independent of Node/Electron. The UI needs: Vietnamese/Japanese IME, resize/split without clipping, long streaming chats, multiwindow, dock/resize layouts, a terminal, accessibility and semantic automation (R12, R16).

Upstream facts (checked 2026-12-01, see Evidence) — this is from reading the docs, **not a POC result**:
- "Rune" in the spec is `anomalyco/rune` ("Native UI framework"), **not** `rune-rs/rune` (an embedded scripting language with the same name). Every doc/dependency must use the correct URL to avoid picking the wrong crate.
- Repo created 2026-10-22 (about 6 weeks old), MIT, ~9.1k stars, 120 open issues, **no releases/tags**. README: "Rune is pre-release. Pin a rev of `dev`; `dev` is never rewritten."
- Apps must set `[patch.crates-io]` at the workspace root for `winit`, `sctk-adwaita`, `parley_engine`, `wgpu-hal`, `naga`, `accesskit_*` pointing at the same Rune rev (patched vendored copies).
- The README mentions `rune-ui 0.0.0-dev.N` snapshots on crates.io; the crates.io API returned no `rune-ui` crate at check time → treated as **not usable**, git rev only.
- Upstream **does not accept pull requests** ("We don't take pull requests"), only issues.
- Rune's `rust-toolchain.toml`: channel `1.99.1`, workspace edition `2024`.
- The docs describe: IME preedit/commit through winit (`text_input`, `App::on_ime`, `Ime::Preedit/Commit`), CJK font fallback, multiple windows (`run_windows`, `open_window`), AccessKit (NSAccessibility), Keychain through `rune::credentials`, virtual rows, headless `--tree/--snap/--script` with a virtual clock, `rune-kit` (split diff, tree row, tabs, menu), a `rune-mermaid` crate in the workspace.
- Upstream's own `PLAN.md` (rev `71add23e5`): "today `TextEdit` stores a plain `String`, desktop IME arrives through winit"; it plans a dedicated shell + `NSTextInputClient` "because winit's IME is incomplete"; "Top three risks: text input and text quality (IME on three desktops…)". → IME is the **number 1 risk by upstream's own admission**; P01 must check it before anything else.
- Not found in the docs: a docking framework (→ the app builds its own layout tree), a terminal emulator widget (→ render it ourselves with a terminal parser), a live inspector socket (README: "still no live inspector socket").
- Upstream measurements: frame CPU mean 0.13 ms, p95 0.29 ms (headless, Apple silicon, rev `cce775da4`, 2026-10-26). This is upstream's claim, not an Emza benchmark.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Rune, pinned to a `dev` git rev, used directly | Matches R01; native GPU; the headless tree supports P16/R16; IME/a11y built in | Pre-release, no releases, no PRs accepted, winit/wgpu must be patched workspace-wide, fast-moving API |
| B | A + Rune isolated behind `design-system` + `apps/desktop`, source mirrored at the pinned rev, a local patch queue | Limits the blast radius; core/server/node do not know Rune; still builds when upstream changes | Extra mirror/patch maintenance; still depends on Rune's quality |
| C | Another native Rust UI (candidates to evaluate if P01 fails: GPUI, Slint, iced, egui, Makepad) | Possibly more mature | **Upstream not checked this time → UNKNOWN**; a stack change needs user approval |
| D | AppKit through Rust bindings (objc2) | Truly native macOS, OS-standard IME | macOS only, very high UI cost, loses cross-platform |
| E | Electron/web stack | Large ecosystem | **Excluded** by R01; CLAUDE.md forbids silently switching |

## Trade-offs
Rune offers a modern UI and headless tooling that fits self-development very well, at the cost of high maturity risk (bus factor, no API commitment, no way to contribute back). Option B keeps A's benefits but turns the risk into controlled maintenance cost, and because the runtime is UI-independent (R02), replacing the UI later does not touch the core.

## Proposed decision
Choose **B**:
1. M1 (P01) pins a `dev` commit SHA, recorded in `version-candidates.md`; Emza's toolchain ≥ the toolchain Rune requires at that rev.
2. Only `crates/design-system` and `apps/desktop` may depend on Rune (rule in `docs/architecture/dependency-graph.md`).
3. Mirror Rune at the pinned rev (the README has "From a mirror or without network" instructions); rev bumps are deliberate, rerunning the headless P01 checks before accepting.
4. Fallback triggers (measured in P01; numeric thresholds settled after the baseline): lost/duplicated characters with Vietnamese (macOS Telex/VNI) or Japanese IME; clipping/lost input on resize/split; long streaming chats pushing frame p95 over the threshold; unusable multiwindow; crashes with no workaround.
5. If triggered: update this ADR with evidence, evaluate C/D, **ask the user for a decision**. No unilateral stack change.

## Consequences
- Exception to `rust-conventions.md` ("avoid unpinned Git dependencies"): Rune is a git dependency **with a pinned rev** + `[patch.crates-io]` at the root → `cargo-deny` must allow exactly this git source. Recorded in ADR-0015.
- Docking, the terminal view and tab/split layout are Emza's work (design-system + workbench), not expected from Rune.
- Rune bumps are reviewed changes, never automatic.
- Licence risk: Rune is MIT, with `THIRD_PARTY_NOTICES.md` for bundled assets (fonts…) → licence review in M0-T04/M2 `cargo deny`.

## POC to close
- **P01**: vi/ja IME (macOS input methods: Vietnamese Telex/VNI, Japanese Romaji/Kana), resize/split, long streaming, multiwindow, frame latency on the reference hardware; try `rune-mermaid` for the MVP viewer (related to ADR-0009).
- **P16**: whether the AccessKit tree + headless `--tree/--script` are enough for semantic UI automation.
- **P09** (UI part): render PTY output (ANSI, Unicode, resize) with Rune.

## Evidence (checked 2026-12-01)
- https://github.com/anomalyco/rune — GitHub API: created 2026-10-22, license MIT, default branch `dev`, head `71add23e500d76f4fc62802b5b8203ed111c6c03` (2026-12-01T05:59:52Z), releases `[]`, tags `[]`.
- https://github.com/anomalyco/rune/blob/dev/README.md — pre-release, pin a rev, `[patch.crates-io]`, no PRs accepted.
- https://github.com/anomalyco/rune/blob/dev/crates/rune/README.md — sections Text fields (IME), Multiple windows, Accessibility, Keeping secrets, Agent tooling (headless), Measured.
- https://github.com/anomalyco/rune/blob/dev/rust-toolchain.toml — `channel = "1.99.1"`.
- https://github.com/anomalyco/rune/blob/71add23e500d76f4fc62802b5b8203ed111c6c03/PLAN.md — lines 27, 32, 36, section 4.6 "Text editing and IME".
- Cross-check: `docs/delivery/runs/M0/version-candidates.md` §2 (DevOps, M0-T04) — same conclusion, adding the bus factor risk and the 8 patched crates.
- https://crates.io/api/v1/crates/rune-ui — no crate at check time.
- Disambiguation: https://github.com/rune-rs/rune — "An embeddable dynamic programming language for Rust" (unrelated).

## Unknown
Actual Vietnamese IME behaviour; chat performance at 10k messages; docking; Rune's compatibility with Emza's other toolchain/dependencies; the pace of API change between revs.
