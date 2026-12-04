# ADR-0001: Rune maturity and fallback options for native UI

- **Status:** proposed · needs-POC (P01; the semantic automation portion of P16; the terminal rendering portion of P09)
- **Owner:** TL · Proposed POC executor: Dev-8 (Frontend) · **User approval is required** to change the UI stack
- **Sources:** `docs/adr/decisions.md` (open ADR #1), R01, `docs/engineering/ui-conventions.md`, `docs/ui/workspace.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** must close before M3 (native shell). M1 exit requires P01 evidence or a documented blocker and mitigation.

## Context
R01 specifies native Rust + Rune, macOS first, with no Node/Electron dependency in the core. The UI needs Vietnamese and Japanese IME, resize and split without clipping, streaming in long chats, multiple windows, docking and resizable layouts, a terminal, accessibility, and semantic automation (R12, R16).

Upstream findings (checked 2026-12-01, see Evidence) come from the documentation and **do not constitute POC results**:
- "Rune" in the spec is `anomalyco/rune` ("Native UI framework"), **a different project from** `rune-rs/rune` (an embedded scripting language with the same name). All documentation and dependencies must use the correct URL to avoid crate confusion.
- The repo was created on 2026-10-22 (about 6 weeks old), is MIT-licensed, has ~9.1k stars and 120 open issues, and has **no releases or tags**. README: "Rune is pre-release. Pin a rev of `dev`; `dev` is never rewritten."
- The app must set `[patch.crates-io]` at the workspace root for `winit`, `sctk-adwaita`, `parley_engine`, `wgpu-hal`, `naga`, and `accesskit_*`, pointing them to the same Rune rev (the patched vendored versions).
- The README mentions a `rune-ui 0.0.0-dev.N` snapshot on crates.io. The crates.io API showed no `rune-ui` crate when checked. Treat it as **unavailable for now** and use only the Git rev.
- Upstream **does not accept pull requests** ("We don't take pull requests") and accepts issues only.
- Rune's `rust-toolchain.toml` specifies channel `1.99.1` and workspace edition `2024`.
- The documentation describes IME preedit/commit through winit (`text_input`, `App::on_ime`, `Ime::Preedit/Commit`), CJK font fallback, multiple windows (`run_windows`, `open_window`), AccessKit (NSAccessibility), Keychain through `rune::credentials`, virtual rows, headless `--tree/--snap/--script` with a virtual clock, `rune-kit` (diff split, tree row, tabs, menu), and the `rune-mermaid` crate in the workspace.
- Upstream's own `PLAN.md` (rev `71add23e5`) says "today `TextEdit` stores a plain `String`, desktop IME arrives through winit". It plans to move to a custom shell + `NSTextInputClient` "because winit's IME is incomplete" and lists "Top three risks: text input and text quality (IME on three desktops…)". Upstream identifies IME as its **number 1 risk**. P01 must check it first.
- The documentation does not show a docking framework (the app must implement its own layout tree), a terminal emulator widget (render using a terminal parser), or a live inspector socket (README: "still no live inspector socket").
- Upstream measurements: mean frame CPU time 0.13 ms, p95 0.29 ms (headless, Apple silicon, rev `cce775da4`, 2026-10-26). These are upstream figures. Emza has yet to benchmark them.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Use Rune directly, pinned to a Git rev of `dev` | Meets R01, provides native GPU rendering, supports P16/R16 with a headless tree, and provides IME and accessibility (a11y) | Pre-release, no releases or PRs accepted, requires workspace-wide winit/wgpu patches, rapidly changing API |
| B | A + isolate Rune behind `design-system` + `apps/desktop`, mirror the source at the pinned rev, and maintain a local patch queue | Limits the impact of changes, keeps core/server/node unaware of Rune, and can build when upstream changes | Additional mirror and patch maintenance, still depends on Rune quality |
| C | Other native Rust UI frameworks (candidates to evaluate if P01 fails: GPUI, Slint, iced, egui, Makepad) | May be more mature | **Upstream sources were not checked this time → UNKNOWN**. Changing stacks requires user approval |
| D | AppKit through Rust bindings (objc2) | Native macOS UI, standard OS IME | macOS only, very high UI development cost, loss of cross-platform support |
| E | Electron/web stack | Large ecosystem | **Excluded** by R01. CLAUDE.md prohibits a silent switch |

## Trade-offs
Rune provides a modern UI and headless tooling well suited to developing Emza itself, with significant maturity risks (bus factor, no API stability commitments, and no path to contribute changes upstream). Option B retains A's benefits and turns the risk into a manageable maintenance cost. Because the runtime is independent of the UI (R02), replacing the UI later leaves the core unaffected.

## Proposed decision
Choose **B**:
1. In M1 (P01), pin a commit SHA from `dev` and record it in `version-candidates.md`. Use an Emza toolchain ≥ Rune's requirement at that rev.
2. Only `crates/design-system` and `apps/desktop` may depend on Rune (rule in `docs/architecture/dependency-graph.md`).
3. Mirror Rune at the pinned rev (the README has a "From a mirror or without network" section). Update the rev deliberately and rerun the P01 headless checks before adopting it.
4. Fallback triggers (measure in P01, set numeric thresholds after establishing the baseline): dropped or duplicated characters with Vietnamese IME (macOS Telex/VNI) or Japanese IME, clipping or lost input on resize/split, long streaming chats pushing frame p95 over the threshold, unusable multiwindow support, or crashes with no workaround.
5. If triggered, update this ADR with evidence, evaluate C/D, and **ask the user to decide**. A stack change requires that decision.

## Consequences
- Exception to `rust-conventions.md` ("avoid unpinned Git dependencies"): Rune is a Git dependency **pinned to a rev** with `[patch.crates-io]` at the root, so `cargo-deny` must allow that exact Git source. Record this in ADR-0015.
- Emza owns docking, the terminal view, and tab/split layouts (design-system + workbench). Rune is not expected to provide them.
- Rune rev updates require review and are made manually.
- License risk: Rune is MIT-licensed and includes `THIRD_PARTY_NOTICES.md` for bundled assets (fonts, etc.). Review licenses in M0-T04/M2 `cargo deny`.

## POCs required for closure
- **P01**: vi/ja IME (macOS input methods: Vietnamese Telex/VNI, Japanese Romaji/Kana), resize/split, long streaming sessions, multiple windows, and frame latency on reference hardware. Try `rune-mermaid` for the MVP viewer (related to ADR-0009).
- **P16**: determine whether the AccessKit tree + headless `--tree/--script` are sufficient for semantic UI automation.
- **P09** (UI portion): render PTY output (ANSI, Unicode, resize) with Rune.

## Evidence (checked 2026-12-01)
- https://github.com/anomalyco/rune — GitHub API: created 2026-10-22, license MIT, default branch `dev`, head `71add23e500d76f4fc62802b5b8203ed111c6c03` (2026-12-01T05:59:52Z), releases `[]`, tags `[]`.
- https://github.com/anomalyco/rune/blob/dev/README.md — pre-release, pin rev, `[patch.crates-io]`, no PRs accepted.
- https://github.com/anomalyco/rune/blob/dev/crates/rune/README.md — sections Text fields (IME), Multiple windows, Accessibility, Keeping secrets, Agent tooling (headless), Measured.
- https://github.com/anomalyco/rune/blob/dev/rust-toolchain.toml — `channel = "1.99.1"`.
- https://github.com/anomalyco/rune/blob/71add23e500d76f4fc62802b5b8203ed111c6c03/PLAN.md — lines 27, 32, 36, section 4.6 "Text editing and IME".
- Cross-check: `docs/delivery/runs/M0/version-candidates.md` §2 (DevOps, M0-T04) reaches the same conclusion and adds the bus-factor risk and the 8 patched crates.
- https://crates.io/api/v1/crates/rune-ui — no crate at the time of the check.
- Separate project: https://github.com/rune-rs/rune — "An embeddable dynamic programming language for Rust" (unrelated).

## Unknown
Actual Vietnamese IME behavior, performance with 10k chat messages, docking, Rune compatibility with Emza's other toolchain and dependency requirements, and the rate of API change between revs.
