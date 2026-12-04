# M2 — Platform foundation, run 1: vertical UI slice on a mock provider — plan
Owner: PO, TL: TL. Started: 2026-12-01. Status: **IN PROGRESS**. The M2-T01 skeleton is complete.
Basis: [ADR-0016](../../../adr/ADR-0016-delivery-priority-exception-ui-slice.md) (proposed), STATUS.md section "2026-12-01 15:50 — Owner decision".

## Goal
Deliver a vertical slice that runs on a development machine without a real provider or credentials:

```
emza-desktop (Rune: S1 shell, S2 sidebar, S3 chat, S4 composer, S5 inspector, S6 banner)
   │  emza-client (cursor/gap/reconnect)          ← protocol only (F5, F6)
   │  JSON lines over UDS, 64 KiB frames (P10)
emza-server (daemon)
   ├─ transport ──► application ports ◄── runtime (RunState, run service)
   ├─ storage (SQLite, migration, P14)  ◄─┘
   └─ plugin-host ── stdio SDK ──► emza-providers-mock (replay fixture P02/P03)
```

Users can create a group/thread, send a message, watch the bot stream its reply, click Stop, and see the correct run state after closing and reopening the UI. Any unavailable data (usage, resume, steer) appears as `Unknown` or is hidden.

## Scope
- **In scope:**
  - M2-01 Rust workspace, M2-01a xtask, M2-01b local CI.
  - The portions needed for the slice from M2-02 domain, M2-03 SQLite migrations, M2-04 per-run event append/replay, M2-05 daemon (without a supervisor), and M2-09 mock provider.
  - Brought forward from M3 under ADR-0016: M3-01 native shell, M3-05 group/thread/chat/composer, M3-06 streaming + interrupt + minimal inspector.
  - Everything runs on the mock provider.
- **Out of scope (non-goals for this run):**
  - Real providers, accounts, onboarding (M3-02/03), and real resume.
  - Settings schema (M2-06), vault ACL (M2-07), package registry (M2-08).
  - Supervisor, tonic/gRPC (ADR-0004 remains open), remote/cluster.
  - At-rest DB encryption (ADR-0010), FTS, terminal/workbench.
  - Tasks/Changes/Artifacts tabs, team/multi-bot, docking/multi-window (`slice-1-screens.md` §0).
  - Remote CI and push.
  - Work on other M2 foundation items only if a slice task requires them, and record the work in break-task.

## Sources
- UI: Design's `docs/ui/slice-1-screens.md` (S1–S6, acceptance S1-1…S6-3, A-IME-1…4, §8 Unknown, §9 contracts, §10 handoff). Also see `docs/ui/workspace.md` (tokens) and `docs/ui/composer-workbench.md`. Design is working on the flow in parallel. UI tasks should reread the spec as it changes and proceed in the meantime.
- Architecture: `docs/engineering/*` (layout, rules, conventions), `docs/architecture/dependency-graph.md` §1.3–1.5, ADR-0014, ADR-0015.
- Reuse from POCs (read and copy selectively, with no POC crate imports per ADR-0015 #3):
  - P02/P03: stream-json and JSONL fixtures.
  - P10: framing and replay cursor.
  - P14: rusqlite `open`/`migrate_to` at `=0.43.0`.
  - P01: how to use Rune `Runtime` in headless mode.

## Blocking gates (ADR-0016 #3)
1. `scripts/ci-local.sh` exits 0, including:
   - fmt, check, `clippy -D warnings`, test, and doctest.
   - `cargo xtask check-architecture` exits 0, and the self-test that injects a forbidden edge must exit 1.
   - check-graph exits 0, and its self-test must exit 1.
2. Each task has tests for its own acceptance criteria. UI tests use Rune `Runtime` in headless mode (find/press/frame).
3. No open Major security finding affects the feature (ADR-0016 #4). Security must first review any task that enables network access, runs a real CLI, or handles credentials.
4. **A-IME (M2-T00) gates the composer:** If it fails, stop M2-T13 and write an ADR per ADR-0001. Keep the existing stack.

**Non-blocking:** QA review (Dev-6, Dev-5) follows and creates new tasks. TL review findings at Minor/Nit severity are also non-blocking.

## Exit criteria for this run (separate from the unchanged M2 exit gate)
- Every task in break-task is DONE with evidence or BLOCKED with a reason.
- An E2E scenario (M2-T16) runs with one command on a development machine, with a redacted log.
- test-checklist is up to date. review.md includes a TL review and a follow-up QA review (non-blocking).
- STATUS.md records the commands, exit codes, changed files, and blockers.

## Risks
| Risk | Impact | Mitigation |
|---|---|---|
| Rune IME (Telex/VNI/Hiragana) has yet to be tested manually (P01 BLOCKED) | The composer is unusable for Vietnamese and Japanese users if IME fails | Run M2-T00 first. If it fails, write an ADR and propose options. Any switch to a web stack must be explicit. |
| The provider contract changes after P04/P05 | Rework plugin-host/runtime | The UI only knows `emza-protocol`. Use tri-state capabilities and route the mock through the SDK contract. |
| Blocking review has been removed | Logic errors may slip through | Require acceptance tests for each task and conduct a follow-up QA review within 1 day. |
| Rune is a git dependency | Upstream changes may break the build | Pin the revision + 9 patches (ADR-0015 #6), keep `Cargo.lock`, and build with `--offline --locked`. |
| Two bots edit the same crate | Changes get overwritten, as in P07 | Each task owns a crate or module. Run `ls` before creating a file and give advance notice before changing someone else's crate. |

## T24 → Rune kit migration plan (T25–T31), 2026-12-02
Basis: on 2026-12-02, the owner decided to "use the entire Rune kit" (PO assigned T24). See [ADR-0017](../../../adr/ADR-0017-rune-kit-ui-foundation.md), the [catalog](../../../ui/rune-kit-catalog.md), and the [gap audit](../../../ui/rune-kit-gap-audit.md) (38 rows, 11 GAPs, guard baseline of 26 lines across 12 files).

**Principles for all slices:**
- Each slice covers one screen. If a slice removes a pattern, lower that file's `kit-baseline` in the same diff (the `check-ui-kit` guard fails with `STALE` if the baseline is not lowered and with `NEW` if a new pattern is added). In the slice's gap audit row, change "Current" to "Kit" or record `GAP-NN`.
- Preserve tested behavior: keyboard shortcuts (⌘K, ⌘N, ⌘,, ⌘⇧I, Esc, Enter), T13 IME (`A-IME`), T20-fix traffic lights (`tests_lights.rs`), `live_source`, `safe_error`, and Unknown. Explain any changes to existing test assertions in review.md.
- Avoid new hex/px values in views. Use tokens from `Theme`/`Kit`.
- Evidence: `docs/delivery/runs/M2/evidence/T2x-<tên>/` contains `ci-local.log` and `dev-desktop-check.log` (exit 0), @2x light/dark/HC screenshots taken with the same flags as `evidence/T24-rune-kit-foundation/scripts/snap.sh`, and composites [current | after | kit sample] produced with `AFTER=<snap sau> evidence/T24-rune-kit-foundation/scripts/compose.sh T2x`. The "current" and kit sample images are already in `evidence/T24-rune-kit-foundation/composites/`.

**Slices and order:**

```
T24 (foundation: ADR-0017, catalog, gap audit, guard)  ✔
 ├─ T25 shell/sidebar/header ── TL ── POC SplitView + GAP-09 first; finalize S2-3 with Design/BA-1
 ├─ T26 chat + composer ─────── TL ── enable markdown feature; IME gate
 ├─ T27 inspector ───────────── Dev-7 ┐
 ├─ T28 ⌘K palette ──────────── Dev-8    ├ sequence T25 → T26 → T27…T30 → T31 (owner 2026-12-02);
 ├─ T29 settings ────────────── Dev-8    │ file boundaries are only to prevent overlapping edits
 └─ T30 banner/toast/status ─── Dev-7 ┘
T31 clean up design-system + gallery ─ Dev-7, Design approves images ── after T25–T30
```

| Slice | Screen | Gap audit | Effort | Proposed owner | Parallel work | File boundaries |
|---|---|---|---|---|---|---|
| T25 | Shell, sidebar, header | #1–13 | L | TL | No (touches the shared frame and traffic lights) · **SUBMITTED 2026-12-02** (completed after the parent's batch 2: 48 pt header, gate rerun) | `apps/desktop/src/shell/{view,header,layout,mod}.rs` except the T28/T30 portions, `sidebar/view.rs`, DS `tab_bar.rs`, `breadcrumb.rs`, `thread_row.rs`, `avatar.rs` |
| T26 | Chat, composer | #14–24 | L | TL | No, follows T25 · **SUBMITTED 2026-12-02** | `apps/desktop/src/chat/*`, DS `composer_frame.rs`, `stream_text.rs`, `message_bubble.rs`, `run_footer.rs`, `unknown.rs`; `Cargo.toml` (`markdown` feature) |
| T27 | Inspector | #25–27 | M | Dev-7 | No, follows T26 · **SUBMITTED 2026-12-02** | `apps/desktop/src/inspector/*`, DS `inspector_tab.rs` (delete) |
| T28 | ⌘K palette | #28–30 | M | Dev-8 | No, follows T27 (extract `shell/palette.rs`) · **SUBMITTED 2026-12-02** | `apps/desktop/src/shell/palette.rs` (new). In `shell/view.rs`, change only 2 call sites (`body.child(palette(..))` and pushing the overlay into `layer`), and notify TL first. |
| T29 | Settings | #31–32 | S | Dev-8 | No, follows T28 · **SUBMITTED 2026-12-02** | `apps/desktop/src/shell/settings.rs` |
| T30 | Banner, status bar, toast | #33–36 | M | Dev-7 | No, follows T29 · **SUBMITTED 2026-12-02** | `apps/desktop/src/banner/*`, DS `connection_banner.rs`, `status_bar.rs`. Mount `ToastRegion` in `layer` in `shell/view.rs` (one line, notify TL first). |
| T31 | Clean up DS + gallery | #37–38, recheck #18/#23 | S | Dev-7 (code), Design (image approval) | After T25–T30 · **SUBMITTED 2026-12-02** (awaiting owner review of the images) | `crates/design-system/src/{components/*,gallery.rs,lib.rs}`, gap audit, bring the baseline to 0 |

**Migration exit criteria:** The `kit-baseline` block is empty, every remaining custom-drawn line is marked `// kit-gap: GAP-NN`, and no "Custom-drawn" or "Hybrid" gap audit row lacks a GAP. Composites cover all 6 slices, and the owner reviews and accepts them.

**Risks specific to this plan:**

| Risk | Slice | Mitigation |
|---|---|---|
| `SplitView` has no click-to-open drawer or floating inspector (`GAP-09`), and the traffic lights may be misaligned | T25 | Allow 0,5 days for the POC on the working branch before removing existing code: build `SplitView` + `titlebar_inset` + `sidebar_peek`, run `tests_lights.rs`, and capture screenshots at 540/900/1440. If the POC fails, keep the custom drawer/floating inspector with `// kit-gap: GAP-09` and migrate the rest. |
| The kit's `Sidebar` keyboard model (one Tab stop + arrow keys) differs from current S2-3 (multiple Tab stops) | T25 | Design/BA-1 finalizes S2-3 before coding. If there is no response that day, default to the kit and record the decision in the review. |
| `TextArea::plain` has no preedit/candidate tests yet | T26 | Keep existing A-IME tests and add a test for committing Telex/VNI through `Runtime`. The owner/Dev-6 handles manual IME checks (as in T00). |
| `rune-highlights` increases build time (unmeasured) | T26 | Time `cargo build -p emza-desktop` before and after and record the result in the evidence. The kit's `markdown` necessarily pulls in `syntax` (`markdown = ["syntax", "dep:pulldown-cmark"]`), so they cannot be separated. If build time is unacceptable, record the measurements and let PO decide whether to defer `Markdown`. |
| The kit has fixed English a11y labels (`GAP-07`) | All slices | File an upstream proposal and leave the vendored source alone. |
| Two people edit `shell/view.rs` | T25, T28, T30 | Follow the boundaries in the table above. T28/T30 touch only the documented call sites and notify TL first. |

**Plan non-goals:** Updating the Rune revision, enabling `mermaid`/`math`, adding screens (Tasks/Changes/Artifacts), changing the protocol contract, or running manual checks on real macOS/VoiceOver (still requires the owner).

## Remaining M2 work (reviewed 2026-12-02, after T24)
Sources: `break-task.md`, `test-checklist.md`, `review.md`, STATUS.md, `docs/delivery/milestones.md`, `docs/delivery/backlog.md`. The review covered the documentation and checked code only where noted. Run 1 does not yet meet its exit criteria (see "Exit criteria for this run"). Most tasks are still SUBMITTED and have yet to move to DONE.

### 1. Migrate to the Rune kit
Run T25 → T26 → T27…T30 → T31 in sequence. See "T24 → Rune kit migration plan" above. **T25–T31 SUBMITTED (2026-12-02)**, baseline 26 → 13 → 10 → 8 → 4 → 3 → 2 → 0 lines. **The `kit-baseline` block is empty** (T31). The owner still needs to review and accept the composites. Exit criterion: empty `kit-baseline` block (met in T31).

### 1b. Group feed layout (Batch 12, T32)
On 2026-12-02, the owner decided to replace the sidebar tree with a group feed. **T32 SUBMITTED on `m2/feed`** (UI workstream). It depends on contract 10, which is already in `m2/integration`. The feed branch has yet to be merged. The task is listed in `break-task.md`, with design and evidence in `evidence/group-feed-ui/`. The new approach supersedes `m2/threads` (thread tree, WIP `887b0d6`), which will stay unmerged. "Reused" lists the parts carried forward.

### 2. Outstanding acceptance criteria
| Work | Task | Owner | Notes |
|---|---|---|---|
| Reopening the UI after closing it must restore history and run state | T16, T16c | Dev-7 (T16c) | Main run 1 flow (see "Goal"). **Awaiting parent approval for wire changes + migration v2** (submitted 2026-12-02). The runtime currently does not persist user text and has no command for listing a thread's runs. |
| ~~E2E: interrupt mid-run, client recovers after daemon restart, DB persists across restarts~~ | T16b | Dev-4 | **Done (A2, 2026-12-02)**: `e2e-slice.sh --real` exit 0, 36 PASS |
| S4-3, S4-4, NFC normalization on send, "Stop and send" dialog | T13 | Dev-7 | **NFC and "Stop and send" complete (headless). The first half of S4-4 is PASS. S4-3 and the restart portion of S4-4 are NOT DONE** (UI workstream, 2026-12-02). S4 in test-checklist remains PARTIAL. |
| S3-2, S3-7/8, S3-10/11, performance targets | T14 | Dev-7 | **S3-7 (UI portion), S3-10 PASS headless**. S3-8 BLOCKED (T16c). Performance targets NOT RUN. S3 in test-checklist remains PARTIAL. |
| Queued stage, native performance, full output, and S6 with VoiceOver | T15 | Dev-8 | S5 and S6 are PARTIAL in test-checklist. |
| Check the peer uid ("reject peers with a different uid") | T08a | Dev-1 | T08a evidence, "Unmet criteria" section |
| A-IME-1…4 (Telex, VNI, Hiragana) on a real machine | T00 | Dev-6 + tester providing keyboard input | BLOCKED-USER. Gates T13 moving to DONE and release. |
| T19–T24 in a real macOS window: VoiceOver, trackpad, fullscreen, double-click zoom | T19–T24 | owner | BLOCKED-USER |

### 3. Open QA findings
| Finding | Severity | Owner | Notes |
|---|---|---|---|
| T02-F01: `{"type":7}` decodes to `RunCompleted` | Major (correctness) | Dev-2 | **FIXED (A2)**: `strict_tag!`, tests for all 5 tagged types. Awaiting Dev-5 confirmation. |
| T05-F01: host does not kill the provider child process | Minor in M2, Major in M3 | Dev-2 | **BLOCKED-PARENT**: requires `nix` (`signal` feature) in `crates/plugin-host`. Asked the parent. Must be fixed before M3. |
| T09-F01: client creates a cursor for a run it has yet to subscribe to | Minor | Dev-4 | **FIXED (A2)** |
| T09-F02, T09-F03: RunLost followed by an endless resubscribe loop, and the connection never reaches `lost` | Minor | Dev-4 | F02 **FIXED (A2)**. F03 **DECIDED**: add a way for the server to report a lost run. The connection retries indefinitely per spec §7 and has no new "lost" state. |
| T02-F02, T03-F02, T09-F04 | Minor/Info | Dev-2, Dev-4 | T03-F02 and T09-F04 **FIXED (A2)**. T02-F02 **PARTIAL** (`validate()` is called by the client but has yet to be called by transport). |
| T07-F03: `Completed` immediately after `Starting` still emits `run.completed` | Info | PO to decide | |
| T03-F01: DB file is created with 0644 permissions | Minor | Dev-4 | The daemon already blocks this with a 0700/0600 permission check (`apps/server/src/wiring/worker.rs:264`). The storage crate itself still needs a fix. |
| T14-F02/F03/F04, T15-F03/F04, "0.000 ms observed" portion of T15-F05 | Minor | Dev-7, Dev-8 | T14-F02/F03/F04 **FIXED (T26)**. T15-F03/F04/F05 **FIXED (T27)**. |
| T20-FIX-F01, T20-FIX-F02, T21-F02 | Minor | TL, with Design (UX) for T20-FIX-F02 and T21-F02 | T20-FIX-F01 **FIXED**. T20-FIX-F02 and T21-F02 **proposed in review.md, awaiting Design**. |
| T23-F01: open the context menu from the keyboard | Minor | TL | **FIXED (T25)**: Menu key / Shift+F10 from Rune core. VoiceOver action BLOCKED-USER. |
| T24-F01, T24-F02 | Minor | TL | Accepted in ADR-0017. Monitor. |

Independent review: T18–T24 have only self-reviews so far. Proposed reviewers are Dev-6 (UI), DevOps (`check-ui-kit` guard), and Security (`math` feature). T17 convention: every DONE task gets a review entry within 1 day.

### 4. M2 milestone work outside run 1
The run 1 "Scope" lists these items as non-goals. The M2 exit gate (`milestones.md`) still requires them, so plan a later run and assign owners.
| Backlog | Work | Current state |
|---|---|---|
| M2-05 | Daemon supervisor | Daemon exists (T08a/T08b). Supervisor is still pending. |
| M2-06 | Settings schema | Not started |
| M2-07 | Vault ACL | Not started |
| M2-08 | Package registry (complete) | Not started. T05 only covers spawning the provider. |
| M2-01b | CI runs macOS UI + Linux headless, with gate failures blocking merge | Only `scripts/ci-local.sh` on macOS so far. Remote CI is still pending. |
| M2 exit gate | Restart/replay/migration, UI-independent runtime, scoped queries, bounded queues | Individual tests exist (T03, T07, T08b), but no one has evaluated the gate. |
> Run 2 plan for the items above (PROPOSED, awaiting owner approval): [run2/plan.md](run2/plan.md).

### 5. Tracking discrepancies
- ~~`test-checklist.md`: T02 row~~: corrected after rerunning the tests (28 tests, A2). The T03 and T09 rows were also updated.
- ~~`break-task.md` lacks an M2-T18 row~~: added (T25, per STATUS.md).
- All changes since baseline commit `add2035` are still uncommitted. The owner decides whether to commit.
- M2 in `milestones.md` moved to IN PROGRESS during this review.
