# M2 — Test checklist (run 1: vertical UI slice on a mock provider)

- UI criteria come from `docs/ui/slice-1-screens.md`, and foundation criteria come from `break-task.md`. This file records status and evidence only.
- Valid statuses: NOT RUN / PASS / PARTIAL / FAIL / BLOCKED / BLOCKED-USER / PROVISIONAL.
- **Blocking:** section A (deterministic gates), A-IME (gates the composer), and the Security section.
- **Non-blocking:** the "Follow-up QA" column (ADR-0016 #3).

## A. Deterministic gates (`scripts/ci-local.sh`, rerun for each task)

| Gate | Command | Expected | Status | Evidence |
|---|---|---|---|---|
| fmt | `cargo fmt --all -- --check` | 0 | PASS (T01) | `evidence/ci-local-20261201.txt` |
| check | `cargo check --workspace --all-targets --locked` | 0 | PASS (T01) | As above |
| clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | PASS (T01) | As above |
| test | `cargo test --workspace --locked` | 0 | PASS (T01): 22 tests | As above |
| doctest | `cargo test --workspace --doc --locked` | 0 | PASS (T01) | As above |
| check-architecture | `cargo xtask check-architecture` | 0 | PASS (T01): 15 crates, 25 internal edges | As above |
| arch self-test | `… --inject domain:storage` | 1 | PASS (T01). The additional cases `desktop:storage`, `providers-mock:storage`, `--inject-ext domain:tokio`, and `application:rusqlite` all exit 1. | STATUS.md 2026-12-01 M2 |
| check-graph | python check-graph `dependency-graph.md` | 0 | PASS | As above |
| graph self-test | `--inject-crate domain:storage` | 1 | PASS | As above |
| cargo-deny | `EMZA_CI_DENY=1 scripts/ci-local.sh` | 0 | NOT RUN: requires `deny.toml` and network access to the advisory DB (T01b) | |
| build offline | `cargo build --workspace --offline --locked` | 0 | PASS (T01), including Rune rev `71add23e` | STATUS.md |
| kit-guard (T24, T25) | `cargo run -p xtask -- check-ui-kit` | 0 | PASS (T25): 48 files, 13 baseline lines / 12 entries, 2 `kit-gap` exemptions, 13 GAPs (T24: 26 lines / 15 entries / 11 GAPs) | `evidence/T25-shell-sidebar/ci-local.log` |
| kit-guard self-test (T24) | `… check-ui-kit --inject 'apps/desktop/src/chat/view.rs:let probe = text_input(&draft, style);'` | 1 | PASS (T24): `FAIL NEW … raw-text-input` | As above |

## B. Foundation (backend)

| Item | Task | Status | Evidence | Follow-up QA |
|---|---|---|---|---|
| §9 contract round-trips, unrecognized events become `Unknown`, missing usage becomes `None`, and non-string `type` values are rejected (T02-F01) | T02 | PASS · 28 tests (18 unit + 10 fixture): round-trip for each event, required envelope, envelope retained for unrecognized events, missing usage is `None`, 14 unexpected `type` values rejected across 5 types, and RFC 3339 timestamps. This row was corrected in A2 (previously: PARTIAL "3 skeleton tests"). Only the client calls `validate()` (T02-F02 PARTIAL). | `cargo test -p emza-protocol --offline --locked` exit 0 · A2 (`docs/delivery/runs/M2/evidence/A2-backend-findings/README.md`) | Dev-5 |
| Fresh migration + reopen, complete replay after restart, duplicate seq rejected, scoped queries, gapless log closed after terminal state | T03 | PASS · 13 `emza-storage` tests (11 existing + `a_runs_log_is_gapless_and_starts_at_one`, `a_finished_run_takes_no_more_events`). T03-F01 (DB file mode 0644) remains open. | `cargo test -p emza-storage --offline --locked` exit 0 | Dev-5 |
| Mock: 6 deterministic scenarios, no network/credentials/CLI, development channel only | T04 | NOT RUN | | Dev-5 |
| Plugin-host: version mismatch rejected, crashes do not take down the daemon, interrupt ack/unsupported, env allowlist | T05 | NOT RUN | | Dev-5 |
| Run stays alive when the UI disconnects, interrupt completes only on ack, no fabricated completion, bounded queue | T07 | NOT RUN | | Dev-5 |
| Frames > 64 KiB rejected, unknown uid rejected, reconnect with `since_seq` loses or duplicates no events | T08 | NOT RUN | | Dev-5 / QA-2 |
| Resubscribe on a gap, connection state follows §4, UI thread stays unblocked, only subscribed runs have cursors, `RunLost` is terminal | T09 | PASS · 19 `emza-client` tests (2 unit, 14 mock, 3 real UDS), plus E2E with a real daemon. Connection retries indefinitely per spec §7 and has no "lost" state (T09-F03 DECIDED). | `cargo test -p emza-client --offline --locked` exit 0 · `scripts/e2e-slice.sh --real` exit 0, 36 PASS | Dev-5 |
| Run state machine matches §4 (terminal state remains unchanged, disconnect → resync/lost, no fabricated completion) | domain | PASS (skeleton, 4 tests) | `cargo test -p emza-domain` | Dev-5 |

## C. UI (by ID in `slice-1-screens.md`)

| Group | Task | Status | Evidence | Follow-up QA |
|---|---|---|---|---|
| Token: text/window, text/surface, secondary/window ≥ 4.5 (WCAG AA) dark + light | T10 | PASS (skeleton) | `cargo test -p emza-design-system` | Dev-6 |
| Shell renders sidebar + main (headless Runtime) | T11 | PASS (skeleton) | `cargo test -p emza-desktop` | Dev-6 |
| S1-1…S1-6 | T11 | PASS (headless, S1-1 timing of ≤1 s has yet to be measured on a real machine, PROVISIONAL) | `cargo test -p emza-desktop` exit 0. Screenshots: `evidence/T11/` | Dev-6 |
| S2-1…S2-6 | T12 | PASS headless | T12 (`docs/delivery/runs/M2/evidence/T12/README.md`) | Dev-6 |
| S3-1…S3-12 | T14 | PARTIAL · 7/7 fixtures. Performance targets and cases needing runtime/VoiceOver are outstanding. | Per-case results table (`docs/delivery/runs/M2/evidence/T14/README.md`) | Dev-6 |
| S4-1…S4-8 | T13 | PARTIAL · PASS headless for S4-1, S4-2, S4-5, S4-6, S4-7 (input → Send, no 📎 or @ yet), S4-8, locking while busy, Stop, and `run.failed`. S4-3 and S4-4 are outstanding. **Mark DONE and release only once A-IME-1…4 PASS** | T13 (`docs/delivery/runs/M2/evidence/T13/README.md`) · real daemon: T16c (`docs/delivery/runs/M2/evidence/T16c/README.md`) | Dev-6 |
| S5-1…S5-9 | T15 | PARTIAL · mock suite exit 0. Missing the queued milestone, native performance, and full output. | T15 (`docs/delivery/runs/M2/evidence/T15/README.md`) | Dev-6 |
| T16c in a native window with a real daemon: typing without clicking → user bubble + mock reply, unobstructed title bar, `Breadcrumb`/`StatusBar`, no sample groups in the live sidebar | T16c | PASS (synthetic events, no manual typing) · `t16c_composer_has_focus_after_bootstrap_without_a_click`, `titlebar_keeps_clear_of_the_window_controls`, `t16c_fixture_chat_has_breadcrumb_header_and_unknown_status_bar`, `t16c_live_sidebar_has_no_sample_groups`. 5 native screenshots. | T16c (`docs/delivery/runs/M2/evidence/T16c/README.md`) | Dev-6 |
| S6-1…S6-3 | T15 + T09 | PARTIAL · simulated headless exit 0. Awaiting daemon/composer and VoiceOver. | T15 (`docs/delivery/runs/M2/evidence/T15/README.md`) | Dev-6 |
| §8 Unknown: no fabricated usage/quota/cost values | T10, T15 | PASS headless | T15 (`docs/delivery/runs/M2/evidence/T15/README.md`) | Dev-6 |
| T22 Settings is its own screen in the content panel (no popover/dialog). Open with ⌘, / header / sidebar / ⌘K. Esc or Back returns to the previous thread and keeps the draft. The sidebar row is selected. | T22 | PASS headless · `t22_settings_is_a_screen_in_the_content_panel_not_a_dialog`, `t22_every_entry_point_opens_the_same_screen`, `t22_escape_and_back_return_to_the_thread_with_the_draft_and_focus`, `t22_thread_new_thread_and_inspector_leave_settings`, `t22_sidebar_marks_settings_as_the_current_place` | T22 (`docs/delivery/runs/M2/evidence/T22-settings-screen/README.md`) | Dev-6 |
| T22 shows only real settings, without paths or secrets. Shows Unknown when a value is unavailable. | T22 | PASS headless · `t22_only_real_settings_and_unknown_is_shown` | T22 (`docs/delivery/runs/M2/evidence/T22-settings-screen/README.md`) | Dev-6 |
| T22 theme persists when reopening the app (file round-trip + new runtime) | T22 | PASS headless · `theme_round_trips_and_falls_back_to_system`, `theme_survives_a_save_and_load_through_the_file`, `t22_theme_is_saved_and_read_back_after_a_restart` | T22 (`docs/delivery/runs/M2/evidence/T22-settings-screen/README.md`) | Dev-6 |
| T22 Tab order, focus ring, a11y names, Esc to close. Layout follows the Rune demo in dark/light/HC and at 420. | T22 | PASS headless + `--snap` offscreen · `t22_tab_order_focus_ring_names_and_escape`, `t22_layout_follows_the_rune_settings_demo`, `t22_controls_segmented_switch_and_motion`, `t22_minimum_width_fits_without_cut_text` | T22 (`docs/delivery/runs/M2/evidence/T22-settings-screen/README.md`) | Dev-6 |
| T22 in a real macOS window: ⌘, on a physical keyboard, Esc, VoiceOver reads switch rows, and system theme changes in "Automatic" mode | T22 | BLOCKED-USER (owner needs to run `scripts/dev-desktop.sh`) | | Dev-6 |
| T23 Create Group, Rename, and Archive use the kit `Dialog`: full-window scrim, centered panel, width ≤ `size::DIALOG`, ✕ "Close", secondary-colored description, right-aligned ghost Cancel before the primary button, and primary disabled when the name is empty | T23 | PASS headless + `--snap` offscreen · `t23_group_dialog_is_the_kit_dialog_with_a_disabled_primary`, `t23_archive_dialog_uses_the_destructive_preset`, `t23_high_contrast_overlays_keep_an_edge` | T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`) | Dev-6 |
| T23 Enter submits. Esc / ✕ / outside click / Cancel closes without changing data, and outside clicks do not pass through. Focus moves to the input on open and returns to the opener on close. Creating a group scrolls to and focuses it. | T23 | PASS headless · `t23_group_dialog_submits_with_enter_and_focuses_the_new_group`, `t23_every_way_out_closes_the_group_dialog_and_returns_focus`, `t23_rename_dialog_saves_with_enter_and_returns_to_the_row`, `t23_every_way_out_closes_the_rename_dialog_and_returns_to_the_row` | T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`) | Dev-6 |
| T23 name field: truncate by grapheme. Show errors below the field as a danger caption with role `alert`. IME preedit is neither truncated nor submitted. | T23 | PASS headless (simulated IME) · `t23_title_field_limits_graphemes_and_shows_the_error_as_a_caption`, `t23_title_field_keeps_ime_composition`, `clamp_title_cuts_at_the_grapheme_limit_and_keeps_shorter_text` | T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`) | Dev-6 |
| T23 right-clicking a row opens the kit `Menu` at the pointer (Pin, Rename… F2, Archive… danger). Esc / outside click closes it and returns focus to the row. | T23 | PASS headless · `t23_right_click_opens_the_kit_context_menu`, `t23_menu_pin_and_rename` | T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`) | Dev-6 |
| T23 ⌘K palette no longer uses px (T21-F01). Leaving Settings opened through ⌘K returns focus to the composer (T22-F01). | T23 | PASS headless · `t23_palette_geometry_is_tokens`, `t23_leaving_settings_opened_from_the_palette_returns_to_the_composer` | T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`) | Dev-6 |
| T23 in a real macOS window: scrim/shadow/animation, outside click with the trackpad, right-click (ctrl-click, two fingers), real Telex IME in the name field, VoiceOver reads the dialog and error | T23 | BLOCKED-USER (owner needs to run `scripts/dev-desktop.sh`) | | Dev-6 |
| T23 open the context menu from the keyboard (Menu / ⇧F10) | T23, T25 | PASS headless (T25, T23-F01 FIXED): `t25_menu_key_and_shift_f10_open_the_thread_menu_below_the_row` (both keys, menu at the row's bottom left, Esc returns focus to the row). A11y action `ShowContextMenu`: the row exposes the action (`t25_every_thread_row_offers_…`). Invoking it and testing VoiceOver are BLOCKED-USER. A MacBook has no Menu key: use fn+Shift+F10. | T25 (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/README.md`) | Dev-6 |
| No hex values in `apps/desktop` (except the token mapping function) | T10 | NOT RUN (add an xtask check or grep in ci-local) | | Dev-6 |

## A-IME: composer gate (blocks T13)

| Case | Real machine | Status | Evidence |
|---|---|---|---|
| A-IME-1 Telex | macOS 27.0, Vietnamese Telex input method | BLOCKED-USER: requires someone to type on a real machine (P01 BLOCKED) | |
| A-IME-2 VNI | | BLOCKED-USER | |
| A-IME-3 Japanese Hiragana (Enter confirms without sending, candidate window position) | | BLOCKED-USER | |
| A-IME-4 Backspace during preedit, undo, paste, NFC | | BLOCKED-USER (NFC on send is pending) | |
| A-IME-5 Preserve preedit while the bot streams | | PASS with headless simulation. Real-machine testing is BLOCKED-USER. | T13 (`docs/delivery/runs/M2/evidence/T13/README.md`) |

Headless mode only simulates `Ime::Preedit/Commit` (Enter and Send during preedit do not send, see T13 (`docs/delivery/runs/M2/evidence/T13/README.md`)). A-IME-1…4 still require someone to type with an actual input method in a window opened with `scripts/dev-desktop.sh`.

## Security (blocks affected features, ADR-0016 #4)

| Item | Status | Notes |
|---|---|---|
| No real credentials in fixtures, logs, or commits | PASS (T01) | The skeleton has no fixtures. Sample test tokens have a `FAKE` prefix. |
| `unsafe_code = forbid`, forbid unwrap/expect/panic in production code | PASS (T01) | Workspace lint |
| The plugin has no path to the DB (F7) | PASS (T01) | xtask: injecting `providers-mock:storage` exits 1 |
| Desktop does not call the runtime/DB directly (F5) | PASS (T01) | xtask: injecting `desktop:storage` exits 1 |
| Wire errors (messages, unknown codes) never appear on screen or in chat a11y labels (T14-F01) | PASS headless + native screenshot | `t14_f01_error_text_from_the_wire_is_never_shown` (includes the case `"Bearer abc123 /Users/demo/.ssh"`). Screenshot (`docs/delivery/runs/M2/evidence/T16c/native-error-masked.png`). |
| Open Major finding affecting the slice | None | The slice does not use P16-F02/F04 (egress), P07 F1/F3 (M4 checkpoint), or P08 (real CLI). |
| Daemon socket `0600`, peer uid check | NOT RUN | T08 |
| Env allowlist when spawning the plugin | NOT RUN | T05 |

## T24: Rune kit foundation (ADR-0017)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Guard catches all 5 patterns (`raw-text-input`, `hand-modal`, `hand-scrim`, `abs-overlay`, `hand-role`) | Equivalence partitioning: one case per pattern. Valid cases are ignored: `kit::TextInput`, similar name `my_text_input(`, method `dialog.scrim(`, and non-interactive role `heading`. | Unit test passes | PASS | `ui_kit::tests::flags_each_hand_drawn_pattern`, `ignores_kit_calls_comments_and_test_modules` |
| Guard ignores comments, strings after `//`, `#[cfg(test)] mod`, and test files | Error guessing | No matches | PASS | `ignores_kit_calls_comments_and_test_modules`, `skips_test_files` |
| Ratchet in both directions | Boundary values: baseline = n, n+1 (NEW), n−1 (STALE) | Correct message | PASS | `baseline_holds_and_ratchets_both_ways`, `new_file_without_baseline_fails` |
| Marker `// kit-gap: GAP-NN` | Decision table: declared gap → exempt, unrecognized gap → `UNKNOWN-GAP` | Correct | PASS | `declared_gap_marker_exempts_and_unknown_one_fails` |
| Malformed gap audit (missing block, unknown rule, duplicate line) | Error guessing | Parse error | PASS | `rejects_malformed_audit_blocks` |
| `cargo deny check` across 5 kit feature configurations | Once per feature | exit 0 | PASS (license/advisory/bans/sources) | `evidence/T24-rune-kit-foundation/features/deny-*.log` |
| No kit features enabled in T24 | Review `Cargo.toml` | `default-features = false`, no added features | PASS | `git diff Cargo.toml` (no feature changes) |
| `pub use rune_kit::*` preserves app behavior | Full workspace test suite + dev-desktop `--check` | exit 0 | See ci-local.log | `evidence/T24-rune-kit-foundation/{ci-local,dev-desktop-check}.log` |
| "Current" screenshots for 6 states across T25–T30 | Run `scripts/snap.sh` | 6 × exit 0 | PASS | `evidence/T24-rune-kit-foundation/snap-commands.log` |

**Add for every T25–T31 slice:** the guard baseline drops for the correct files (no `STALE`/`NEW`), existing keyboard/IME/traffic light/`live_source`/`safe_error` tests still pass, and composites show [current | after | kit sample].

## T25: shell, sidebar, and header on the kit (ADR-0017)

> **Status: SUBMITTED after batch 2.** The PASS rows below were rerun with `size::HEADER` = 48 pt (ci-local 401 pass, `--check` 3/3, 27 screenshots including Settings dark/light/HC, `--chrome` 6/6, `tests_t22` passes with unchanged assertions). Additions are at the end of this section.

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| `SplitView` POC: 3 width-dependent arrangements, `titlebar_inset`, `PaneState` ↔ prefs, grip, ⌘⇧I, border/radius, peek | One test per POC question | 10/10 | PASS | `tests_t25_poc.rs`, POC.md (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/POC.md`) |
| Traffic lights stay clear in every layout | `tests_lights.rs` (12 widths × open/collapsed, fullscreen, drag, double-click) keeps the same conditions, with only the keys changed. `--chrome` on 6 screenshots. | exit 0, "0 overlapping elements" | PASS headless/offscreen. Real macOS window BLOCKED-USER. | `ci-local.log`, `snap-commands.log` |
| Kit frame, Vietnamese labels, toggles omit unwired shortcuts, 48 pt strip | `t25_frame_is_the_kit_split_view_with_vietnamese_names` | pass | PASS | |
| Width and open/closed state are saved after dragging and after ⌘⇧I, with no intermediate saves | `t25_widths_and_open_states_are_saved…` (including reading the file back) | pass | PASS. `sync_prefs` in `poll` has yet to be checked in a real window. | |
| Dragging the sidebar below half the minimum collapses it to the rail. Reopening restores the previous width. Layout stays stable during the drag. | `t25_dragging_the_sidebar_shut…`, mutation | Pass, fails without the fix | PASS | `mutation.log` |
| S2-3 follows the kit: ↑/↓, Home/End, Enter/Space on a group, F2, Tab in/out at the group cursor, no →/← | `slice_tests::s2_3_keyboard_moves_through…`, 4 mutations | pass | PASS (headless) | |
| ↑/↓ keeps the drawer/Settings open. Enter opens the selection fully. | `t25_arrows_in_the_drawer_select_without_closing_it…` | pass | PASS | |
| Search: IME preedit/commit, Esc clears text before closing anything, 200-grapheme limit | `t25_search_takes_ime_input…`, `t25_esc_clears_the_search…`, `t25_search_is_limited…` | pass | PASS (simulated IME, A-IME-1…4 BLOCKED-USER) | |
| Esc closes the drawer, and selecting a thread also closes it | `t25_drawer_closes_with_esc…` | pass | PASS | |
| Guard baseline 26 → 13, no `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| @2x screenshots: dark/light/HC × open/collapsed × 1440, 420, plus 900/700/540, open drawer, and composites | `scripts/snap.sh` (24), `compose.sh` (2) | exit 0 | PASS (offscreen) | Screenshots (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/snaps/`), composites (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/composites/`) |
| In a real macOS window: drag/zoom at the 8 pt edge, fullscreen, trackpad, VoiceOver reads the grip and menu | | | BLOCKED-USER | |

| 48 pt header: `size::HEADER`, `tests_t22`, `tests_lights`, all fixed assertions for 44/52/23 | `cargo test -p emza-desktop -p emza-design-system` after the token change | Pass with unchanged assertions | PASS | `evidence/T25-shell-sidebar/ci-local.log` |
| Settings after the 48 pt change: dark, light, HC, traffic lights at the new y position | `snap.sh` (`settings-1440-*`), `--chrome` | exit 0, "0 overlapping elements", traffic lights y = 25 | PASS (offscreen) | Screenshots (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/snaps/`) |
| Collapse button in the Tab order | Tried `hide_sidebar_toggle()` + `IconButton` (see review) | In the Tab order while preserving S1-5 | COULD NOT IMPLEMENT. Reverted to A: `t20_tab_order…` asserts the button is the **last** Tab stop. T25-F01 is open. | `tests_t20.rs` |
| "Create Group" focuses the new group header and leaves the selected thread unchanged, including in a long list (80 threads, virtualized) | `t23_group_dialog_submits_with_enter_and_focuses_the_new_group`, `t23_a_new_group_in_a_long_list_still_takes_focus` | Focus on `Entry::Group(id)`, with `cursor_group` and `selected` unchanged | PASS | `ci-local.log` |
| Holding ↓ in the sidebar sends no requests to the daemon | `t25_holding_down_in_the_sidebar_sends_nothing_to_the_daemon` | 1 frame (thread.list at bootstrap), 0 frames after 30 × ↓ | PASS (measurement only, debounce belongs to T16c) | `ci-local.log` |
| GAP-14 declared, no `UNKNOWN-GAP`/`STALE` from the guard | `check-ui-kit` | exit 0, 14 gaps | PASS | `ci-local.log` |

## T26: chat and composer on the kit (ADR-0017)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Enable the `markdown` feature: license/advisory and architecture | `cargo deny check`, `check-architecture` | exit 0 | PASS | `evidence/T26-chat-composer/cargo-deny.log` |
| Build cost of `rune-highlights` | `cargo build -p emza-desktop` after cleaning 3 crates | Measurement | 6,0 s → 23,5 s (debug). Release not measured. | `build-time-{before,after}.log` |
| Streaming Markdown reply: open fence, caret ▍, caret removed when complete | `t26_streaming_markdown_draws_an_open_fence_and_a_caret`, mutation | Pass, fails without the fix | PASS | `mutation.log` |
| Links render as text, with no Tab stop or automatic opening | `t26_links_in_a_reply_are_text_not_tab_stops`, mutation | pass | PASS (external-opening policy still pending with Security) | |
| S3-9 code can be copied, wide tables scroll horizontally, and long words stay inside the window | `s3_9_…`, `s3_9b_…` (assertions changed, reason in review) | pass | PASS (headless) | |
| T14-F02 truncates replies at 512 KiB, F03 ignores events from other runs, F04 exits the historical "đang chạy công cụ" state | `t14_f02_…`, `t14_f03_…`, `t14_f04_…`, 3 mutations | Pass, fails without the fix | PASS | `mutation.log` |
| IME in `TextArea::plain`: Telex, VNI, Japanese, Enter during composition, preedit while the bot streams | Existing A-IME tests run unchanged + `t26_textarea_commits_vni_and_telex_…` | pass | PASS with simulation. Real-machine A-IME-1…4 **BLOCKED-USER**. | |
| Tool line, run error, footer, and Unknown chip use the kit. "Unknown" never becomes 0. `safe_error` | `t20_…`, `t14_f01_…`, `t21_context_chip_…`, `--check` | pass | PASS | `dev-desktop-check.log` |
| Guard baseline 13 → 10, no `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| @2x dark/light/HC + streaming screenshots and composites | `scripts/snap.sh` (5), `compose.sh` | exit 0 | PASS (offscreen) | Screenshots (`docs/delivery/runs/M2/evidence/T26-chat-composer/snaps/`), composites (`docs/delivery/runs/M2/evidence/T26-chat-composer/composites/`) |



## T27: inspector on the kit (ADR-0017)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Tab bar: one Tab stop, ←/→ moves and selects, Home/End goes to either end | `t27_inspector_tabs_are_one_tab_stop_with_arrow_keys`, mutation `tabs-follow` | Pass, fails without the fix | PASS (headless) | `mutation.log` |
| S5-5 redact UI and clipboard, S5-6 timeline/raw follows replay, S5-7 provider error, S5-8 large tool output | `s5_5_…`…`s5_8_…` (tab keys changed) | pass | PASS | `ci-local.log` |
| T15-F03 counts dropped events and reports them in Timeline + Raw | `t15_f03_…`, `t27_inspector_says_dropped_events_…`, mutation | Pass, fails without the fix | PASS | `mutation.log` |
| T15-F04 truncates inspector replies at 64 KiB and shows a note | `t15_f04_…`, mutation | Pass, fails without the fix | PASS | `mutation.log` |
| T15-F05 a single delta has no streaming duration (Unknown, no "0.000 ms") | `t15_f05_…`, mutation | Pass, fails without the fix | PASS | `mutation.log` |
| Unknown never becomes 0. `safe_error` applies, and Raw shows only filtered `SafeEvent`. | `s5_5_…`, `t14_f01_…`, `--check` | pass | PASS | `dev-desktop-check.log` |
| Guard baseline 10 → 8, no `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| @2x Overview dark/light/HC + Timeline, Tools, Raw screenshots and composites | `scripts/snap.sh` (6), `compose.sh` | exit 0 | PASS (offscreen) | Screenshots (`docs/delivery/runs/M2/evidence/T27-inspector/snaps/`), composites (`docs/delivery/runs/M2/evidence/T27-inspector/composites/`) |
| "Raw" label versus "Raw Events" in the wireframe | See S5 wireframe | Match or record a decision | Parent chose (a) provisionally. **Design to review images** (T27-F01). | `quyet-dinh-session-cha.md` Batch 4 |
| Real macOS window, VoiceOver reads `tablist`/`Collapsible` | | | BLOCKED-USER | |


## T28: ⌘K palette on the kit (ADR-0017)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| ⌘K opens and focuses the filter field, lists commands before threads, and resets each time | `t28_opens_on_the_field_…`, mutations `reset-on-open`, `focus-field` | Pass, fails without the fix | PASS (headless) | `evidence/T28-palette/mutation.log` |
| Filter by command labels and thread titles across NFC/NFD. Match all words and show a clear empty state. | `t28_filter_matches_commands_and_threads_across_nfc_and_nfd`, mutation `nfc-fold` | Pass, fails without the fix | PASS | |
| ↑/↓ wraps, Home/End works only when the filter is empty, Enter runs the highlighted row, and clicking runs the clicked row | `t28_arrows_…`, `t28_enter_on_a_thread_…`, `t28_home_and_end_…` | pass | PASS | |
| IME: keystrokes during preedit never reach the list | `t28_keys_during_an_ime_composition_do_not_reach_the_list` (simulated), mutation `ime-guard` | Pass, fails without the fix | PASS with simulation. **Real IME BLOCKED-USER**. | |
| Filter finds threads hidden in the sidebar (collapsed groups or sidebar search) | `t28_filter_finds_threads_the_sidebar_hides`, `threads_in_order_…`, mutation `hidden-threads` | Pass, fails without the fix | PASS | `mutation.log` |
| Highlight stays on the same ID when the list changes underneath it | `t28_the_highlight_stays_on_its_row_when_the_list_changes_under_it` | Enter opens the previously highlighted row | PASS | |
| 9 rows fit without scrolling. A short window contains the dialog. | `t28_a_full_list_fits_the_body_and_a_short_window_keeps_the_dialog_inside` | Fits inside the window | PASS | |
| "Find Thread…" reopens a sidebar collapsed to the rail (wide window) | `t28_tìm_thread_opens_a_sidebar_folded_to_the_rail`, mutation `expand-folded-sidebar` | Sidebar opens and the search field has focus | PASS | `mutation.log` |
| Disabled rows are skipped and cannot be selected | `t28_rows_that_cannot_run_…`, mutation `skip-disabled` | Pass, fails without the fix | PASS | |
| Panel size stays constant while filtering | `t28_the_panel_keeps_one_height_…` | Rect stays unchanged | PASS | |
| "Find Thread…" focuses sidebar search (drawer in a narrow window) | `t28_tìm_thread_moves_focus_to_the_sidebar_search` | Focus on `thread-search` | PASS | |
| Esc, ✕, and clicking outside close and return focus to the opener | `t28_esc_closes_and_focus_goes_back_…` | `palette-open` has focus | PASS | |
| Displayed shortcuts match actual shortcuts | `t28_the_shown_shortcuts_are_the_real_ones` (through `actions::map_key`) | ⌘N, ⌘, | PASS | |
| Geometry: `size::PALETTE` width, centered, `size::PALETTE_H` body height, kit surface | `t23_palette_geometry_is_tokens`, `t21_palette_uses_…` | pass | PASS | |
| Open Settings from the palette, then return to the composer on exit | `t22_every_entry_point_…`, `t23_leaving_settings_opened_from_the_palette_…`, mutation `settings-focus` | pass | PASS | |
| Guard baseline 8 → 4, no `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| @2x dark/light/HC, filtered, and narrow-window screenshots and composites | `scripts/snap.sh` (5), `compose.sh` | exit 0 | PASS (offscreen) | Screenshots (`docs/delivery/runs/M2/evidence/T28-palette/snaps/`), composites (`docs/delivery/runs/M2/evidence/T28-palette/composites/`) |
| Real IME in the filter field, VoiceOver, real macOS window | | | BLOCKED-USER | |


## T29: Settings on the kit (ADR-0017)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Switch thumb and outline are visible in HC (≥ 7:1 for the thumb on the accent track, strong off-state outline) | `t29_high_contrast_switch_knob_and_off_outline_read_against_the_track` (design-system), mutation `hc-knob` | Pass, fails without the fix | PASS | `mutation.log` |
| The "Tương phản cao" row uses the kit `Switch`: Space and Return toggle it, one Tab stop, label reads like the other rows, and track is at the right edge | `t29_the_high_contrast_row_is_a_kit_switch_that_reads_like_the_other_rows`, `t22_controls_segmented_switch_and_motion`, 4 mutations | Pass, fails without the fix | PASS (headless) | `evidence/T29-settings/mutation.log` |
| Header leaves room for traffic lights (T20-fix) | `tests_lights.rs`, `--chrome` | Pass unchanged | PASS | `ci-local.log` |
| Guard baseline 4 → 3, no `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| @2x dark/light/HC, HC enabled, and narrow-window screenshots and composites | `scripts/snap.sh` (5), `compose.sh` | exit 0 | PASS (offscreen) | Screenshots (`docs/delivery/runs/M2/evidence/T29-settings/snaps/`), composites (`docs/delivery/runs/M2/evidence/T29-settings/composites/`) |
| VoiceOver reads the row in a real macOS window | | | BLOCKED-USER | |


## T30: banner, status bar, and toast on the kit (ADR-0017)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Banner is a Card with the correct state accent, inline kit buttons (including "Details"), and `role=status` | `t30_the_banner_is_a_card_…`, mutations `banner-tint`, `banner-details` | Pass, fails without the fix | PASS (headless) | `evidence/T30-banner-status-toast/mutation.log` |
| Banner wraps at 420 pt and stays in the panel. A long unbroken name does not push the button out. | `t30_the_banner_wraps_…`, `a_long_unbroken_provider_name_stays_inside_the_banner` (design-system) | pass | PASS | |
| Banner: copy omits retry counts (many attempts = one message). Accent ≥ 3:1 (HC ≥ 7:1). Appearing/disappearing preserves composer focus and keeps chat at the bottom when already there. | `consecutive_retries_do_not_change_the_text`, `t30_banner_state_colours_read_on_the_panel`, `t30_a_banner_coming_and_going_…` (chat), mutation `attempt-in-text` | pass | PASS | `mutation.log` |
| Banner preserves keys, roles, labels, and S6 behavior (disconnect, retry, recovery) | `s6_1_through_s6_3_…`, `banner_is_status_role_with_text_and_action`, `runtime_down_banner_offers_restart_…` | Pass unchanged | PASS | `ci-local.log` |
| Status bar: text in a Badge, "Chưa rõ" never becomes "Đã kết nối" | `t30_the_status_bar_says_…` | pass | PASS | |
| Toast after every copy (code, reply, event JSON) | `s3_9_…`, `t19_bot_hover_…`, `s5_5_…` (assertions added), mutation `inspector-copy` | Toast appears | PASS | |
| Toast reports success only when the clipboard accepts the copy. On rejection it reports that the copy failed. | `t30_a_copy_reports_what_the_clipboard_said`, mutation `copy-lies` | Pass, fails without the fix | PASS | |
| Toast dismisses itself and has no buttons (no ✕). The second toast resets the timer. It keeps focus in place, omits the copied content, appears at the top right, and leaves surrounding clicks unblocked. | `t30_a_copy_shows_a_toast_…`, `t30_a_second_copy_…`, `t30_a_toast_takes_no_focus_…`, `t30_the_toast_sits_top_right_…`, mutations `toast-expires`, `toast-restart` | Pass, fails without the fix | PASS | |
| Reduced motion: appears and dismisses with the setting on or off | `t30_a_toast_shows_and_goes_away_with_reduced_motion_on_and_off` | Pass (slide cannot be observed headless) | Partial PASS. Real machine **BLOCKED-USER**. | |
| Guard baseline 3 → 2, no `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| @2x banner dark/light/HC, 4 types, narrow view, and toast screenshots and composites | `scripts/snap.sh` (9), `compose.sh` | exit 0 | PASS (offscreen) | Screenshots (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/snaps/`), composites (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/composites/`) |
| VoiceOver reads the banner/toast live region in a real macOS window | | | BLOCKED-USER | |


## T31: clean up design-system, with an empty `kit-baseline` (ADR-0017)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| `kit-baseline` is empty. Every remaining custom-drawn line caught by the guard carries `kit-gap:`. | `check-ui-kit` | exit 0, "0 baseline hits in 0 entries" | PASS | `evidence/T31-ds-cleanup/ci-local.log` |
| Guard accepts an empty block and still fails when the block is missing | `an_empty_baseline_block_is_valid_and_a_missing_one_is_not` | pass | PASS | |
| No remaining references to DS `ThreadRow`/`StreamText`. Sidebar row data still works as before. | `cargo check`, `sidebar::row::tests`, `tests_t19`, `slice_tests::s2_*` | exit 0, pass | PASS | `ci-local.log` |
| The ✕ button on `AttachmentChip` uses the kit (`IconButton`) and keeps the `chip-remove` key | `too_large_chip_states_reason_in_text` | pass | PASS | |
| Gallery runs (4 variants) | `scripts/snap.sh` (4), design-system gallery tests | exit 0 | PASS (offscreen) | Screenshots (`docs/delivery/runs/M2/evidence/T31-ds-cleanup/snaps/`) |
| Design/owner reviews and accepts the T25–T30 composites | Review images | Acceptance | **AWAITING OWNER** | |


## Batch 12: group feed (UI workstream, branch `m2/feed`, 2026-12-02)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Sidebar groups: order, preview, time, unread dot, one Tab stop, 1000 windowed rows, and truncation of long names | `workspace::tests_screens::*`, `tests_state::news_in_a_group_…` | pass | PASS (headless) | `evidence/group-feed-ui/` |
| Feed: oldest at the top, newest at the bottom, ↑/↓/Home/End/Enter, Tab sidebar → feed → composer, local composer | `tests_screens::the_feed_*`, `the_composer_makes_a_card_*` | pass | PASS (headless) | |
| Thread: breadcrumb, back (button, Esc, ⌘[), Esc yields to IME, breadcrumb steps trim the stack, and feed and transcript scroll positions are preserved | `tests_screens::a_card_opens_…`, `esc_during_an_ime_…`, `a_breadcrumb_step_…`, `back_restores_the_scroll_…`, `chat::tests_t16c::lo12_back_from_a_child_…` | pass | PASS (headless, card position ±30 points) | |
| Interleave child cards by creation time. Cards wait for older pages but do not wait on an unloaded history. Threads with no history still show cards. | `chat::rows::tests` (8), `tests_t16c::lo12_*`, `tests_feed::a_thread_made_by_the_composer_*`, `child_cards_show_when_the_history_is_refused_*` | pass | PASS (headless) | |
| Child cards in chat are Tab stops. Enter/Space opens them. | `tests_screens::child_cards_among_the_messages_*` | pass | PASS (headless) | |
| Create threads from composer (first line is the title, run follows thread creation) or dialog. Children use the parent's group. Block duplicate submission, retry after timeout, preserve the new dialog, draft, and screen on late ack, and handle connection loss. | `chat::tests_feed::*` (17), `tests_state::*` (24), `shell::tests_t23::*` | pass | PASS (headless, `Mock` follows real wire responses) | |
| Old daemon: `group.list` "unknown command type", `thread.list` omits `list_kind`, and a child thread is mistakenly created at the root | `tests_feed::an_old_daemon_*`, `a_roots_list_without_its_echo_*`, `a_refused_roots_list_*` | Clear message, no RuntimeDown, no raw wire text | PASS (headless) | |
| With a real daemon implementing contract 10 (group, thread, child thread, reopen) | `scripts/dev-desktop.sh --check` | exit 0 (3 scenarios) | PASS | `evidence/group-feed-ui/dev-desktop-check.log` |
| Backend E2E | `scripts/e2e-slice.sh --real` | exit 0 | PASS | `evidence/group-feed-ui/e2e-slice-real.log` |
| Release build | `cargo check -p emza-desktop --release --locked --offline` | exit 0 | PASS | `release-check.log` |
| Batch 12 mutation testing | `A2-backend-findings/scripts/mutate.py` (37 `L12/*`, 15 moved from sidebar) | 52/52 fail | PASS | `evidence/group-feed-ui/mutation.log` |
| Scroll on return in a real macOS window, VoiceOver reads cards, A-IME | Manual | | **BLOCKED-USER** | |

## Batch 13: UI polish (UI workstream, branch `m2/polish`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Scrim 12 % light, 30 % dark, 45 % HC. Light-mode dialog is white with a thin outline. | `kit::tests::*`, `t23_high_contrast_overlays_keep_an_edge` | pass | PASS (headless) | `evidence/ui-polish/` |
| Primary button always uses accent (faded when disabled). Send and dialog buttons share the same source (reversing T21/T23). | `the_disabled_primary_is_the_accent_faded`, `lo13_send_is_…`, `t23_…disabled_primary` | pass | PASS (headless) | |
| Remove Inbox/My Work/Calendar. Simplify chrome (project name once, footer dot + text). | `the_sidebar_has_no_fake_…`, `the_chrome_names_the_project_once_…`, `t30_…` | pass | PASS (headless) | |
| Empty states and conditional ✕ for search | `the_empty_main_pane_explains_a_group_…`, `the_search_clear_button_shows_only_when_there_is_text` | pass | PASS (headless) | |
| Feed cards: one-line metadata, hide 0, caption at 12, focus ring only for keyboard input | `a_card_says_its_meta_on_one_line_…`, `captions_are_twelve_points_on_screen`, `the_feed_list_shows_focus_only_from_the_keyboard` | pass | PASS (focus ring: the preceding condition + `feed-keyboard-*` screenshots) | |
| Batch 13 mutation testing | `A2-backend-findings/scripts/mutate.py` (13 `L13/*`) | 13/13 fail | PASS | `evidence/ui-polish/mutation.log` |
| 1x text on the owner's real display, VoiceOver, A-IME | Manual | | **BLOCKED-USER** | |

## Batch 15: native UI based on the opencode demo (UI workstream, branch `m2/shell-native`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Sidebar: "Find" row (opens the palette, closes the drawer) and "New Group" with icons. No search field. The sidebar rail omits "Find". | `t28_the_sidebar_find_row_opens_the_palette_on_its_field`, `t28_a_sidebar_folded_to_the_rail_has_no_find_row`, `the_sidebar_has_find_and_new_group_rows_and_no_search_field`, `t20_sidebar_*` | pass | PASS (headless) | `evidence/shell-native/` |
| One-line group with an ID-tinted letter badge, without folder icon, second line, or time. Tooltip and accessible name include the time. | `a_group_is_one_line_with_a_letter_badge`, `a_group_badge_keeps_its_tint_when_the_group_is_renamed` | pass | PASS (headless) | |
| Badges: five distinct colors, text ≥ 4,5:1 on every tile/background in light/dark/HC | `every_tint_reads_on_the_layers_and_the_letter_reads_on_its_tile`, `a_keyed_tint_follows_the_key_not_the_name` | pass | PASS (WCAG luminance, sRGB blending) | |
| Single-line "Project / Group / Thread" breadcrumb, last step bold, no tabs, shrinks and truncates with "…" at 420 pt | `t19_thread_header_is_one_breadcrumb_with_the_project_first_and_no_tabs`, `t20_the_thread_screen_has_no_view_tabs`, `t20_a_long_breadcrumb_is_cut_before_it_reaches_the_header_actions` | pass | PASS (headless) | |
| Feed: one-line threads, relative time, day labels, prepending an older page does not shift the visible row | `a_feed_row_is_one_line_with_the_time_at_the_right`, `a_day_heading_stands_over_the_first_row_of_each_day_only`, `an_older_page_in_front_leaves_the_row_in_view_where_it_is`, `time::tests::*`, `card::tests::*` | pass | PASS (headless) | |
| Relative times update each clock minute | `the_times_on_screen_move_on_each_minute_without_any_other_change` | pass | PASS (headless) | |
| Child thread in chat: link row supports Tab/Enter/Space/click | `a_child_thread_in_a_chat_is_a_link_row_with_a_hook_and_a_chevron` | pass | PASS (headless) | |
| Bot message has a dim single-line header, dim "Đã dùng N công cụ ›", aligned metadata, "(đo được)", and "Ngữ cảnh: chưa rõ" (light and dark) | `lo15_bot_reply_has_a_one_line_dim_header_aligned_meta_and_dim_tools`, `t21_context_chip_is_one_dim_caption_line_saying_chua_ro`, `s5_2_and_s5_3_*` | pass | PASS (headless) | |
| Batch 15 mutation testing | `evidence/shell-native/scripts/mutate.py` (`L15/*`) | 21/21 fail (+ 1 equivalent mutant replaced) | PASS | `evidence/shell-native/mutation.log` |
| Before | after | demo screenshots, 1x and 2x, light and dark | `scripts/snap.sh`, `scripts/compare.py` | Screenshots present | PASS (offscreen) | `evidence/shell-native/{before,after,compare}/` |
| 1x text on a real display, VoiceOver (names of group/thread/link rows), A-IME in palette filter | Manual | | **BLOCKED-USER** | |

## Batch 14.2: project switcher (UI workstream, branch `m2/shell-native`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Button + menu: projects, ✓, "New Project". Keyboard: Enter opens, ↓/↑ navigates, Enter selects, and Esc closes and restores focus. | `the_menu_lists_the_projects_…`, `the_menu_opens_from_the_keyboard_…`, `a_project_is_picked_from_the_keyboard_…`, `in_the_drawer_the_menu_opens_over_it_…` | pass | PASS (headless) | `evidence/project-ui/` |
| Sidebar lists only groups in the open project. "New Group" creates a group there. Breadcrumb includes the project. | `the_sidebar_lists_the_groups_of_the_project_on_screen_and_names_it`, `picking_another_project_swaps_the_groups_…` | pass | PASS (mock daemon) | |
| Late responses stay in their projects: `group.list` read in the same poll as selection, late `group.create`, late `project.create` | `groups_still_being_listed_for_a_project_left_…`, `a_late_group_answer_goes_to_its_own_project`, `a_late_project_answer_adds_the_project_without_moving_the_user` | pass | PASS (mock daemon) | |
| "New Project": name required, opens a new empty project, dedicated rejection message, timeout like group creation | `a_new_project_needs_a_name_…`, `a_refused_project_name_…`, `a_project_that_is_never_answered_times_out_like_a_group` | pass | PASS (mock daemon) | |
| Remember the project (prefs, safe ID, validate against the list, fixture does not overwrite it) | `the_project_of_last_time_is_chosen_…`, `the_last_project_is_kept_only_when_it_is_a_safe_id`, `a_run_without_a_daemon_does_not_overwrite_the_saved_project` | pass | PASS (headless) | |
| Old or downgraded daemon: no switcher or `*_in` calls. Other rejections leave the switcher in place. | `a_daemon_that_predates_projects_…`, `a_daemon_downgraded_under_the_user_…`, `a_transient_refusal_of_project_list_keeps_the_switcher` | pass | PASS (mock daemon) | |
| Esc goes to the open menu and leaves the inspector/Settings/thread behind it open | `escape_belongs_to_the_open_menu_not_to_the_screens_behind_it` | pass | PASS (headless) | |
| Stale cursor: list again once | `a_stale_cursor_lists_the_projects_and_the_groups_again_…` | pass | PASS (mock daemon) | |
| Real daemon: default project, create a project and a group in it, return to the default | `t16c_real_daemon_round_trip_through_the_composer` (Batch 14.2 phase) | exit 0 | PASS | `evidence/project-ui/dev-desktop-check.log` |
| Batch 14.2 mutation testing | `evidence/shell-native/scripts/mutate.py L142` (`L142/*`) | 20/20 fail | PASS | `evidence/project-ui/mutation.log` |
| Before | after | demo screenshots, 1x and 2x, light and dark | `scripts/snap.sh`, `scripts/compare.py` | Screenshots present | PASS (offscreen) | `evidence/project-ui/{before,after,compare}/` |
| Menu in a real macOS window, VoiceOver (button, menu, ✓ via `menuitemcheckbox`), sidebar collapsed to rail | Manual | | **BLOCKED-USER** | |

## Batch 14.3 (UI): rename projects (UI workstream, branch `m2/shell-native`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Dialog (current name preselected) sends `project.rename`. The name changes in the button, menu, and breadcrumb, and `last_activity_at` stays unchanged. | `renaming_the_project_on_screen_asks_the_daemon_and_shows_the_new_name_everywhere`, `a_rename_dialog_needs_a_project_on_screen_and_a_rename_changes_the_title_only` | pass | PASS (mock daemon) | `evidence/rename-ui/` |
| If the daemon lacks rename support, show a Vietnamese message, keep the name, and allow retry. Also cover an invalid name and a missing project (list again). | `a_daemon_that_cannot_rename_says_so_and_nothing_changes`, `a_refused_new_name_and_a_project_that_is_gone_…` | pass | PASS (mock daemon) | |
| Blank or unchanged name sends nothing. Timeout follows other create operations. | `a_blank_name_or_the_same_name_asks_the_daemon_for_nothing`, `a_rename_that_is_never_answered_times_out` | pass | PASS (mock daemon) | |
| Fixture mode renames in place | `in_fixture_mode_the_switcher_swaps_projects_…` (rename portion) | pass | PASS (headless) | |
| Real daemon: rename through the UI with a daemon that serves `project.rename`. Success is required, the button, menu, and breadcrumb show the new name, the daemon persists it (list again), and `last_activity_at` stays unchanged. | `t16c_real_daemon_round_trip_through_the_composer` (Batch 14.3 phase, tightened in `41e4c63`) | exit 0 | PASS | `evidence/rename-ui/real-daemon/` |
| Batch 14.3 mutation testing | `evidence/shell-native/scripts/mutate.py L143` (`L143/*`) | 7/7 fail | PASS | `evidence/rename-ui/mutation.log` |
| Historical rejection text "Runtime chưa hỗ trợ đổi tên dự án" | The `Mock` tests above (the real daemon no longer rejects it) | pass | PASS (mock daemon) | |
| VoiceOver reads the new menu item | Manual | | **BLOCKED-USER** | |

## Batch 18.1: attachments as two-line cards in horizontal rows (UI workstream, branch `m2/ui-attachment-cards`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| 196 x 44 card, radius 8, white fill like the reference (`Theme::field` rather than the gray `surface` layer), same border in every state (no red border) | `a_card_is_196_by_44_with_the_same_neutral_edge_in_every_state`, `the_cards_edge_is_weak_in_light_and_visible_in_dark_and_high_contrast` | pass | PASS (headless, light and dark) | `evidence/attachment-cards/` |
| 28 icon cell, radius 6, sunken fill distinct from the card. File icon, with a red warning when the file cannot be sent. | `the_icon_cell_is_sunk_and_shows_the_file_or_the_warning`, `a_card_that_cannot_go_is_red_in_words_and_icon_and_keeps_the_same_neutral_edge` | pass | PASS | |
| Name at 13/600 in strong text color. Line 2 at 12/16 in `text-base` or `danger`. All text ≥ 4.5:1 on the card and panel backgrounds. | `chip_status_words_are_readable_text_in_every_state` (rewritten for cards) | pass | PASS (light and dark) | |
| Line 2: size / "Đang tải N%" / "25 MB, quá 20 MB" / reason without "Lỗi:". Accessible label includes name, size, and status and reads the size once. Tooltip includes full name and line 2. | `the_second_line_and_the_accessible_name_say_the_state`, `attach::tests::sizes_are_said_in_binary_units_and_the_size_over_a_limit_rounds_up`, `a_refusal_of_the_daemon_is_a_red_chip_with_its_reason_in_words` | pass | PASS | |
| Long names and reasons truncate with "…". Cards remain 196 x 44, and tooltips show the full text. | `a_long_name_or_reason_is_cut_and_the_tooltip_says_it_whole` | pass | PASS | |
| ✕ at 24, always visible, reachable by Tab, named for the file | `the_remove_button_is_24_points_always_shown_and_named`, `too_large_chip_states_reason_in_text` | pass | PASS | |
| Horizontal rows wrap with 8 spacing in both directions. 5 files form 3 + 2 in the thread composer. A 760-wide feed also fits 3 per row. | `five_cards_make_two_rows_of_three_and_two_with_eight_points_between`, `five_files_in_the_thread_composer_make_two_rows_of_three_and_two`, `the_feed_composer_wraps_its_cards_too_and_says_the_provider_line_once` | pass | PASS (headless at 1100 x 720 and 1108 x 716: `at_the_owners_window_the_five_demo_cards_are_three_and_two_…`) | |
| One provider warning per composer, below cards (gap 6) and above input (gap 8), 12 text in `warning`, 13 icon. Shown only when a file is stored and the provider has yet to declare support, with yes/no from `capabilities.attachments`. | `the_provider_line_shows_once_under_the_cards_until_the_provider_says_it_can`, `the_provider_line_is_one_row_of_twelve_between_the_cards_and_the_field`, `a_provider_that_says_nothing_about_attachments_is_unknown_not_a_yes`, `attach::tests::a_stored_file_is_a_plain_card_and_the_provider_line_is_owed_once_while_it_never_said`, `attach::tests::the_provider_line_waits_for_a_stored_file_…` | pass | PASS | |
| Provider says no: red card as in Batch 18, Send disabled | `a_provider_that_said_it_takes_no_attachments_blocks_them` | pass | PASS | |
| Below sent messages: same cards, no ✕, line 2 shows only file size, 6 below text and 8 between cards | `the_cards_under_a_sent_message_are_the_same_with_the_size_alone_six_below_its_words`, `the_chips_under_a_sent_message_have_no_remove_button` | pass | PASS | |
| Cards keep the same parent when the warning appears or disappears (no flicker) | `the_provider_line_shows_once_under_the_cards_…` (the `chip-remove` count no longer includes an `exiting` copy) | pass | PASS | |
| Real daemon: dropped file, pasted image, and picked file reach the daemon. Warning appears once in the feed. | `t18_real_daemon_takes_a_file_and_a_pasted_image` (`dev-desktop.sh --check`) | pass | PASS (real daemon, 4/4, on `23120a6`) | `evidence/attachment-cards/dev-desktop-check.log` |
| Batch 18.1 mutation testing | `evidence/shell-native/scripts/mutate.py LAC` (`LAC/*`) | 33/33 fail | PASS (full run on merge commit `23120a6`. The prior run on code with gray card fill was discarded after screenshots revealed the background issue.) | `evidence/attachment-cards/mutation.log` |
| Batch 18 mutation testing on the new code | `mutate.py L18` | 36/36 fail | PASS (35 in the full run. Mutant 36, `uploading-counts-as-stored`, did not apply because the anchor matched twice after adding `provider_may_not_read`. The anchor was made unique and the mutant failed in a separate run.) | `evidence/attachment-cards/mutation-l18.log` |
| Reference | after | before screenshots, 1108×716, 1x/2x, light/dark, thread (a) and feed (c), cards beside the screen 3 reference | `scripts/snap.sh`, `scripts/compare.py` | Screenshots present | PASS (offscreen). **Awaiting parent session approval**. | `evidence/attachment-cards/{mockup,after,before,compare}/` |
| Tooltip on hover (rendered by AppKit on macOS), VoiceOver reads cards and warning, real display | Manual | | **BLOCKED-USER** | |

## Batch 21.1: code block copy button in the top right (UI workstream, branch `m2/ui-copy-corner`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Button sits inside the block in the top-right corner. There is no row below the block. | `lo211_the_copy_button_is_in_the_blocks_top_right_corner_and_there_is_no_row_under_it` | pass | PASS (headless) | `evidence/code-copy-corner/` |
| Visible when hovering over the block itself or when the button has focus. Hidden when idle. Fill matches the block. Clicking copies the correct source and shows a toast. | `lo211_the_copy_button_shows_on_hover_or_focus_covers_the_code_and_copies_the_source` | pass | PASS (headless, light and dark) | |
| Wide block scrolls horizontally while the button stays in place. Tab reaches the button after the block. | `lo211_the_button_stays_in_the_corner_when_a_wide_block_scrolls_sideways` | pass | PASS | |
| Streaming: button stays in the corner and copies the portion received so far | `lo211_a_block_that_is_still_arriving_has_the_button_in_the_corner_too` | pass | PASS | |
| Icon ≥ 3:1 against the block fill | `the_copy_glyph_reads_on_the_code_blocks_fill` | pass | PASS | |
| Batch 21.1 mutation testing | `evidence/shell-native/scripts/mutate.py LCC` (`LCC/*`) | 7/7 fail | PASS (equivalent eighth mutant removed) | `evidence/code-copy-corner/mutation.log` |
| Before \| after screenshots, 1x, light and dark, idle and hovered | `scripts/snap.sh`, `scripts/compare.py` | Screenshots present | PASS (offscreen). **Awaiting parent session approval**. | `evidence/code-copy-corner/compare/` |
| Real display (mouse, Tab), VoiceOver | Manual | | **BLOCKED-USER** | |

## Batch 22: remove child threads from the UI and add the Leader row (UI workstream, branch `m2/ui-no-child-threads`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| No "Child Thread" button or dialog (top bar, Tab order, any thread) | `lo22_there_is_no_child_thread_button_and_no_child_dialog`, `lo21_the_last_step_of_the_path_and_cmd_bracket_are_the_way_back`, `t19_tab_order_reaches_header_tabs_between_sidebar_and_messages` | pass | PASS (headless) | `evidence/no-child-threads/` |
| No child-thread counts (feed row, accessible label, secondary line) | `counts_leave_out_zero_and_unknown`, `the_feed_stacks_cards_…`, `a_card_says_its_meta_on_one_line_…`, `the_line_never_counts_child_threads_whatever_the_card_says` | pass | PASS | |
| Parent threads with legacy children still show working links after the Leader row. Tab follows chronological order. | `lo22_child_threads_that_already_exist_…`, `lo21_child_threads_are_a_list_of_flat_links_…`, `lo21_tab_walks_the_chips_…`, `a_card_opens_its_thread_and_back_…` | pass | PASS | |
| "New Group" prefills and selects today's date. "New Thread" starts blank. | `a_group_dialog_starts_with_today_selected_and_a_thread_dialog_with_nothing`, `t23_group_dialog_…`, `t23_thread_dialog_…` | pass | PASS | |
| Leader row: position, gap 8, in empty and populated threads, bot tile, 14/600 and 14/400 text with line height 20, no time, no focus, label | `lo22_an_empty_thread_has_the_form_…`, `lo22_the_leader_row_is_the_bots_tile_and_one_sentence`, `lo22_the_leader_row_is_in_a_thread_with_messages_…`, `chat::rows::tests` | pass | PASS | |
| Bot name defined in one place | `lo22_only_the_bot_module_spells_the_bots_name` | pass | PASS | |
| Empty thread has exactly one Leader row and no fabricated content (rewritten) | `t14_s3_10_an_empty_thread_shows_the_composer_and_nothing_invented` | pass | PASS | |
| Real daemon: a child thread created by another client appears as a link after reopening the UI. Typing the group name replaces the selected date. | `t16c_real_daemon_round_trip_through_the_composer` (`dev-desktop.sh --check`) | pass | PASS (real daemon) | `evidence/no-child-threads/dev-desktop-check.log` |
| Rerun Batch 22 and Batch 21 mutation testing | `evidence/shell-native/scripts/mutate.py L22`, `L21` | 17/17 and 19/19 fail | PASS | `evidence/no-child-threads/mutation.log`, `evidence/thread-form/mutation.log` |
| Reference \| after \| before screenshots, 1x, light, empty in dark mode, legacy data, feed | `scripts/snap.sh`, `scripts/compare.py` | Screenshots present | PASS (offscreen). **Awaiting parent session approval**. | `evidence/no-child-threads/compare/` |
| Real display, VoiceOver reads the Leader row and follows Tab order | Manual | | **BLOCKED-USER** | |

## Batch 21: thread screen layout from the owner-approved mockup (UI workstream, branch `m2/composer-polish`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Anchor content to the top and pin the composer to the bottom (stick_bottom enabled) | `lo21_short_content_starts_at_the_top_of_the_list_with_stick_bottom_on` | pass | PASS (headless) | `evidence/thread-form/` |
| Thread header, secondary line omitting missing data, opening line (no time when `created_at` is missing) | `the_line_says_only_what_the_summary_told`, `the_line_says_when_a_thread_with_messages_last_had_news`, `the_opening_line_says_when_and_stops_at_this_without_a_time`, `lo21_an_empty_thread_has_the_form_of_a_full_one`, `lo21_the_head_leaves_out_what_the_daemon_did_not_tell` | pass | PASS (headless) | |
| `Row::Opening` appears only once there are no older runs. Consecutive child threads form one virtualized row (a single column). Key it by the preceding row and keep that key when adding cards. Each line is a flat 26-high link with 2 spacing, no border, and no fill. | `the_opening_event_is_first_and_only_once_nothing_older_can_come`, `cards_that_follow_one_another_are_one_row_keyed_by_what_they_follow`, `lo21_child_threads_are_a_list_of_flat_links_each_a_button_in_time_order`, `a_child_thread_in_a_chat_is_a_flat_link_with_a_hook_and_no_chevron` | pass | PASS (headless) | |
| Child threads: one button per line, chronological Tab order, readable name, "chưa có tin" or "N trả lời · cuối HH:MM" with unavailable parts omitted, link contrast ≥ 4.5:1 | `lo21_tab_walks_the_chips_in_time_order_and_enter_opens_one`, `child_cards_among_the_messages_are_reachable_and_open_with_enter_and_space`, `a_child_threads_line_says_what_it_holds_and_leaves_out_what_is_not_known`, `the_standard_palettes_come_from_the_opencode_theme_with_aa_fallbacks`, `all_text_tokens_meet_aa_on_all_layers` | pass | PASS (headless) | |
| Composer is 640 wide, gives a thread-specific hint, and sits at the bottom | `lo21_the_composer_says_what_the_thread_needs_and_is_640_wide_at_the_bottom`, `t20_messages_and_composer_share_a_centred_reading_column` | pass | PASS (headless) | |
| No Back button. The final path step (a named button) and ⌘[ go back. Esc stays in the thread while typing. "Child Thread" appears in the bar outside child threads. | `lo21_the_last_step_of_the_path_and_cmd_bracket_are_the_way_back`, `lo21_esc_does_not_leave_a_thread_while_a_draft_is_being_typed`, `t19_thread_header_is_one_breadcrumb_…` | pass | PASS (headless) | |
| Frame: sidebar at 256, "GROUP", simulation notice on the left | `lo21_the_frame_has_the_mockups_sidebar_label_and_status_line` | pass | PASS (headless) | |
| Run metrics line follows the reference, with "token: Unknown" when unmeasured | `RunFooter` test, `all_seven_protocol_fixtures_project_into_headless_chat`, `s5_2_and_s5_3_distinguish_unknown_from_observed_usage` | pass | PASS (headless) | |
| Batch 21 mutation testing | `evidence/shell-native/scripts/mutate.py L21` (`L21/*`) | 21/21 fail | PASS | `evidence/thread-form/mutation.log` |
| Reference | after | before screenshots, 1108×716, 1x/2x, light/dark, (a) empty, (b) populated, (c) long | `scripts/snap.sh`, `scripts/compare.py` | Screenshots present | PASS (offscreen). **Awaiting parent session approval**. | `evidence/thread-form/{mockup,after,before,compare}/` |
| `--check` sends a real file | `t18_real_daemon_takes_a_file_and_a_pasted_image` | | **DONE in Batch 18** | `evidence/attachments-ui/` |
| Real display, VoiceOver reads chips, path steps, and opening row | Manual | | **BLOCKED-USER** | |

## Batch 18: attachments in thread and feed composers (UI workstream, branch `m2/composer-polish`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Probe `attachment.limits` on each connection. Disable attachments with a reason until it replies. Send no file or ID to old daemons, including in `dispatch`. | `the_paperclip_is_off_with_its_reason_until_the_daemon_has_answered_and_then_it_works`, `a_daemon_that_predates_attachments_gets_no_file_and_no_id` | pass | PASS (mock daemon uses real-daemon responses) | `evidence/attachments-ui/` |
| Multi-file picker, drop, image paste, and file paste. Chips stay in order. Send waits until storage completes. Daemon stores the exact file bytes. | `files_chosen_in_the_dialog_…`, `a_message_goes_with_its_files_in_chip_order_…`, `files_dropped_on_the_thread_and_an_image_pasted_…`, `files_pasted_are_chips_…` | pass | PASS (headless) | |
| Show a red chip before sending bytes (too large, empty, unreadable, over the file count, too many files at once, daemon rejection). ✕ frees the slot. | `a_file_over_the_limit_or_past_…`, `a_refusal_of_the_daemon_is_a_red_chip_…`, `attach::tests::*` | pass | PASS | |
| ✕ cancels an in-progress upload. Upload replies are handled for threads the user left and in the feed. Re-upload after connection loss. | `x_on_a_chip_that_is_going_up_cancels_…`, `uploads_of_a_thread_the_user_left_…`, `a_link_cut_during_an_upload_…` | pass | PASS | |
| File-only messages are rejected. IDs follow chip order. If `run.start` is refused, files return with the same IDs. Expired IDs and retries trigger re-upload. | `files_alone_are_not_a_message`, `a_refused_start_…`, `an_id_the_daemon_calls_invalid_…`, `retrying_a_message_with_files_…` | pass | PASS | |
| Feed: files accompany the first message of the new thread. The feed waits for file uploads to finish. | `the_new_thread_made_by_the_feed_…`, `the_feed_does_not_start_a_thread_while_…` | pass | PASS | |
| Chips in messages (no ✕) and in history (no retry). Provider support undeclared / refused. | `the_chips_under_a_sent_message_…`, `the_files_of_a_run_from_history_…`, `a_stored_chip_says_the_provider_…`, `a_provider_that_said_it_takes_no_attachments_…` | pass | PASS | |
| Polling continues while files are being read or uploaded. Stop returns focus to the input. | `the_poll_keeps_coming_…`, `after_dừng_the_focus_is_in_the_field_…` | pass | PASS | |
| Real daemon: drop a file, paste an image, pick a file. Provider reads back all bytes (name, size, sha256). Chips appear in history after reopening the UI. | `t18_real_daemon_takes_a_file_and_a_pasted_image` (`dev-desktop.sh --check`) | pass | PASS (real daemon) | `evidence/attachments-ui/dev-desktop-check.log` |
| Batch 18 mutation testing | `evidence/shell-native/scripts/mutate.py L18` (`L18/*`) | 36/36 fail | PASS (full run of 36 on `5643c90`: 35 failed. The sole survivor got its own test and failed on rerun. 4 survivors from earlier runs were addressed.) | `evidence/attachments-ui/mutation.log` |
| Native macOS file picker, drag and drop from Finder, paste a real screenshot, VoiceOver reads chips and paperclip | Manual | | **BLOCKED-USER** | |

## Batch 17.1: badges, header, and feed match the Rune demo (UI workstream, branch `m2/composer-polish`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Badge: solid fill, border, white letter from `v2-avatar-*` tokens, ≥ 4.5:1 for all 14 colors, stable color by ID, HC keeps derived tints | `the_standard_tints_are_the_themes_avatar_tokens`, `badge_letters_are_white_and_read_at_four_and_a_half_to_one_on_their_tile`, `a_keyed_tint_follows_the_key_not_the_name`, `a_group_badge_keeps_its_tint_when_the_group_is_renamed` | pass | PASS (headless) | `evidence/demo-parity/` |
| Header keeps only Inspector (and measured token counts). ⌘K and Settings still open. Rail has a Find button. | `t19_titlebar_actions_are_named_icon_buttons`, `t20_actions_and_breadcrumb_share_the_panel_header`, `t28_a_sidebar_folded_to_the_rail_has_no_find_row`, T22 tests (all Settings entry points, Tab, Esc) | pass | PASS (headless) | |
| Header token count appears only when every run is `Observed` and loaded. No "$". | `lo17_measured_tokens_is_the_sum_only_when_every_run_observed`, `lo17_the_header_says_the_threads_tokens_only_when_they_were_measured` | pass | PASS (headless) | |
| Feed: group labels, one short time format, 32 pt rows spaced 40 apart, no count line, slim New Thread bar at the column edge, one dim empty-state line, errors remain errors, and labels refresh at midnight | `buckets_are_today_yesterday_then_older_by_the_readers_day`, `ago_reads_minutes_hours_days_then_the_date_in_one_short_style`, `a_heading_stands_over_the_first_row_of_each_group_only`, `lo17_feed_rows_are_32_tall_…`, `lo17_an_empty_feed_is_one_dim_line_…`, `lo17_the_groups_move_on_when_the_day_changes`, `feed_secondary_text_uses_…` | pass | PASS (headless) | |
| Batch 17.1 mutation testing | `evidence/shell-native/scripts/mutate.py L17` (`L17/*`) | 13/14 fail | PASS (1 defensive mutant could not be demonstrated, see README) | `evidence/demo-parity/mutation.log` |
| Before | after | demo screenshots, 1280×820, 1x and 2x, light and dark, rich reply (Markdown, code block) | `scripts/snap.sh`, `scripts/compare.py` | Screenshots present | PASS (offscreen) | `evidence/demo-parity/{after,compare}/` |
| Real display, VoiceOver reads feed rows and the new rail button, focus ring on a 32 pt row next to the following row | Manual | | **BLOCKED-USER** | |

## Batch 20: Slack-style thread screen (UI workstream, branch `m2/composer-polish`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| User and bot messages use the same flat, left-aligned row with avatar + name + time, one aligned content column, no fill, and no outline. Group labels are "Bạn, 09:00" / "Leader, 09:00". | `lo20_both_senders_are_flat_left_aligned_rows_with_an_avatar_a_name_and_a_time`, `t20_messages_and_composer_share_a_centred_reading_column`, `lo15_bot_reply_has_a_one_line_dim_header_aligned_meta_and_dim_tools`, `labels` test for `MessageBubble` | pass | PASS (headless, light and dark) | `evidence/slack-thread/` |
| No gap between bot name and content | `lo15_bot_reply_…` | pass | PASS (headless) | |
| Child thread is a compact chip aligned with the text. It remains a Tab stop and opens with Enter/Space/click. | `a_child_thread_chip_is_as_wide_as_its_content_and_lined_up_with_the_text`, `a_child_thread_in_a_chat_is_a_link_row_…` | pass | PASS (headless) | |
| Batch 20 mutation testing | `evidence/shell-native/scripts/mutate.py L20` (`L20/*`) | 6/6 fail | PASS | `evidence/slack-thread/mutation.log` |
| Before | after | demo screenshots, 1280×820, 1x and 2x, light and dark | `scripts/snap.sh`, `scripts/compare.py` | Screenshots present | PASS (offscreen) | `evidence/slack-thread/{after,compare}/` |
| Real display, VoiceOver reads message rows, rich content (Markdown, code block) | Manual / `demo` scenario | | **BLOCKED-USER** / not checked | |

## Batch 19: Rune's OpenCode theme as the foundation (spike, UI workstream, branch `m2/composer-polish`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Standard kit uses the theme's typography and colors. The HC kit still comes from the seed. Emza's focus ring applies to the kit. | `kit_cache_is_per_scheme_and_contrast`, `the_type_scale_is_the_opencode_themes`, `the_kit_carries_emzas_focus_ring_colour` | pass | PASS (headless) | `evidence/opencode-theme/` |
| Standard palette comes from the theme. Text colors below 4.5:1 fall back to existing Emza colors. All text colors are ≥ 4.5:1 across 4 layers, including `success`. | `the_standard_palettes_come_from_the_opencode_theme_with_aa_fallbacks`, `all_text_tokens_meet_aa_on_all_layers`, `the_fallback_palettes_meet_aa_on_all_layers` | pass | PASS (headless) | |
| Load fonts through `AppSpec` (Inter, IBM Plex Mono, 3 files) | `lo19_the_app_loads_the_themes_fonts` | pass | PASS (headless) | |
| Badges use `avatar-*` tokens with color keyed by ID. HC preserves derived tints ≥ 4.5:1. | `the_standard_tints_are_the_themes_avatar_tokens`, `the_themes_badge_letters_keep_three_to_one_on_their_tile`, `in_high_contrast_every_tint_…`, `a_group_badge_keeps_its_tint_when_the_group_is_renamed` | pass | PASS (headless) | |
| The Connected dot uses `success` instead of accent | `lo19_the_connected_dot_is_the_success_colour` | pass | PASS (headless) | |
| Batch 19 mutation testing | `evidence/shell-native/scripts/mutate.py L19` (`L19/*`) | 9/9 fail | PASS | `evidence/opencode-theme/mutation.log` |
| Before | after | demo screenshots, 1280×820, 1x and 2x, light and dark | `scripts/snap.sh`, `scripts/compare.py` | Screenshots present | PASS (offscreen). **Awaiting parent session approval**. | `evidence/opencode-theme/{before,after,compare}/` |
| Real 1x display, VoiceOver, frame time after the `Theme::kit()` cache expires | Manual | | **BLOCKED-USER** / not measured | |

## Batch 16.1: "New Thread" button and composer (UI workstream, branch `m2/composer-polish`, 2026-12-03)

| Item | Technique | Expected | Status | Evidence |
|---|---|---|---|---|
| Lightweight "New Thread": icon + label, no fill or border at rest, fill on hover, height 28, name and ⌘N tooltip, still opens the dialog. "Child Thread" uses the same style. | `thread_moi_is_a_light_action_not_a_boxed_button` | pass | PASS (headless, light and dark) | `evidence/composer-polish/` |
| One toolbar for both composers: same keys, order, and margins. Disabled Attach gives a reason and stays out of the Tab order. Context is thread-only. Send/Stop is last. | `the_feed_and_the_thread_composers_share_one_toolbar`, `lo16_the_thread_composer_toolbar_is_attach_context_then_the_action`, `lo16_the_composer_toolbar_has_attach_an_optional_context_and_the_action_last` (no mode/model/reasoning-effort text) | pass | PASS (headless) | |
| Light composer fill is neutral. Dark keeps `layer_01`. | `the_light_composer_is_neutral_white_and_the_dark_one_keeps_its_layer`, `the_light_field_is_the_windows_white_and_the_others_keep_their_layer` | pass | PASS (headless) | |
| Disabled Send is a faint tile with a faint arrow. Enabled Send uses accent (feed and thread). | `lo16_send_is_a_faint_tile_when_disabled_and_the_accent_when_enabled`, `the_quiet_send_is_a_faint_neutral_tile_with_a_faint_arrow`, `the_feed_send_is_faint_until_there_is_something_to_send`, `t20_composer_is_taller_…` | pass | PASS (headless) | |
| Batch 16.1 mutation testing | `evidence/shell-native/scripts/mutate.py L16` (`L16/*`) | 8/8 fail | PASS | `evidence/composer-polish/mutation.log` |
| Before | after | demo screenshots, 1x and 2x, light and dark | `scripts/snap.sh`, `scripts/compare.py` | Screenshots present | PASS (offscreen) | `evidence/composer-polish/{before,after,compare}/` |
| Owner's real 1x display, VoiceOver reads the "New Thread" and Attach buttons | Manual | | **BLOCKED-USER** | |
| Real attachments (16.2) | | | **NOT DONE** (awaiting owner's choice of M2 or M3, contract 12) | |

## Headless UI acceptance checks: T13, T14, T15 (UI workstream, no overall status changed to PASS)

| Case | Status | Technique / reason | Evidence |
|---|---|---|---|
| T13 "Dừng rồi gửi" dialog | PASS headless (fixture + mock daemon) | `t13_enter_while_running_…`, `t13_stop_then_send_…`, `t13_nothing_is_asked_…`, `t13_only_a_safe_end_…`, `t13_a_question_that_went_moot_…`, `t13_after_confirming_…`, `t13_the_dialog_is_a_real_modal`, `t13_the_question_does_not_outlive_the_thread`, `tests_composer::t13_stop_then_send_over_the_daemon_…`, 11 mutations | `evidence/T13-acceptance/` |
| T13 NFC on send | PASS headless | `t13_the_sent_message_is_nfc` | |
| T13 first half of S4-4 (switch threads and return, keep draft) | PASS headless | `t13_the_draft_survives_…` (only proves the draft is not cleared, chat is one object) | |
| T13 second half of S4-4 (keep draft after restart) | **NOT DONE** | Drafts are not persisted to disk. A storage location must be decided. | |
| T13 S4-3 (drag and drop files, paste images, chips) | **NOT DONE** | Attachments are pending (disabled button shows a reason). | |
| T14 S3-7 UI portion | PASS headless | `t14_s3_7_…` (connection drops during streaming: banner, draft retained, offline note) | |
| T14 S3-8 | **BLOCKED** | Requires history/replay from the daemon (backend workstream, T16c) | |
| T14 S3-10 | PASS headless | `t14_s3_10_…`, `s1_1_…`, `s3_10_two_thousand_…` | |
| T14 S3-11 | Existing test PASS. VoiceOver **BLOCKED-USER**. | | |
| T14 S3-2 performance | **NOT RUN** | Requires native measurements (release, GPU, reference machine) | |
| T15 queued milestone, full output | **NOT DONE** | Requires a `queued` event (wire change). Full output is truncated at 64 KiB by design. | |
| T20-FIX-F01 | FIXED | `t20_fix_f01_the_dock_rule_uses_the_real_rail_width` | |

## Backend workstream (M2 run 1, 2026-12-02)

| Scenario | Command / test | Expected result | Result | Evidence |
|---|---|---|---|---|
| Provider grandchild process is killed on drop and timeout (T05-F01) | `cargo test -p emza-plugin-host --test descendants` | Pass, fails without `killpg` | PASS | `evidence/T05-F01-T08a/` |
| Peer with a different uid is disconnected, and daemon keeps serving (T08a) | `cargo test -p emza-transport --test uds a_peer_of_another_uid` | Pass, fails without the check | PASS macOS · Linux `SO_PEERCRED` **NOT RUN** | `evidence/T05-F01-T08a/` |
| Invalid event (`seq` 0, impossible time) stays off the wire (T02-F02) | `… an_event_that_fails_validation_is_never_sent` | Pass, fails without the fix | PASS | `evidence/T02-F02/` |
| DB 0600 / directory 0700 / wal-shm / symlink (T03-F01) | `cargo test -p emza-storage --test store private_files` | Pass, fails without the fix | PASS | `evidence/T03-F01/` |
| Migration v2: fresh install, upgrade from v1, rollback v2→v1, failing step preserves v1, backup/restore, legacy rows lack text | `cargo test -p emza-storage` | pass | PASS | `evidence/T16c-backend/` |
| `create_run` + message in one transaction. Stable order within the same ms and when the clock moves back, thread-scoped query, and EXPLAIN uses an index. | `cargo test -p emza-storage --test history` | pass | PASS | As above |
| Scan infers `lost` from the log, writes no event, and is idempotent. Lock allows one daemon per DB. | Storage `history` + `emza-server` (`wiring::tests::t16c`, `tests/db_lock.rs`) | Pass, second daemon exits 75, run on A unchanged | PASS | As above |
| `thread.history`: frame ≤ 64 KiB with 40 KiB text, concatenated pages are complete, limits 20/50/1, errors, and logs omit text | `cargo test -p emza-transport --test uds history` | pass | PASS | As above |
| `lost` run: replay all events, then receive an error reply, with no terminal event. Completed/caught-up runs stop polling. Transient errors preserve the subscription. | `… uds` (3 tests) | pass | PASS | As above |
| Client: error after ack → `RunLost`, also when subscribing during reconnect. Finished runs do not resubscribe. | `cargo test -p emza-client --test client` | pass | PASS | As above |
| Reopen UI: correct question + terminal status, `lost` never becomes completed, bounded replay, unique IDs, Retry disabled without text, debounce, reconnect adds only new runs, no looping on old/silent daemon, watchdog | `cargo test -p emza-desktop tests_t16c` | pass (14) | PASS | `counts.log`, `mutation.log` |
| Real daemon: close UI, reopen with a real daemon (usage, no_usage, slow) | `scripts/dev-desktop.sh --check` | exit 0 | PASS | `dev-desktop-check.log` |
| Real daemon: kill -9 mid-run → restart: run is `lost`, no terminal event, `thread.history` matches. SIGTERM → completed + all text and correct event count. | `scripts/e2e-slice.sh --real` | exit 0 | PASS | `e2e-slice.log` |
| Real macOS window: close/reopen app, VoiceOver reads status | Manual | | BLOCKED-USER | |

## `thread.list` pagination (finalized contract 9, 2026-12-02)

| Scenario | Command / test | Expected result | Result | Evidence |
|---|---|---|---|---|
| Concatenated pages match the unpaginated order exactly, with limits 1, 2, 3, 7, 50, 255, with and without group filtering | `cargo test -p emza-storage --test thread_page pages_concatenate_to_the_whole_order_for_every_limit` | pass | PASS | `test-paging.log` |
| Ties at each level: activity, roots before children, then ID | `… thread_page ties_are_ordered_activity_then_root_before_child_then_id` (limit 1..8) | pass | PASS | As above |
| A parent always precedes its child in order and is on the same or an earlier page | `… thread_page a_parent_is_never_after_its_child_in_the_order_or_on_a_later_page`. Daemon: `cargo test -p emza-server pages_of_any_size_concatenate_to_the_same_order_with_parents_first`. | pass | PASS | As above |
| `more` is correct at the page boundary. A new thread does not shift later pages. A thread that moves up during paging may be missed but never appears twice. | `… thread_page more_is_exact_at_the_page_boundary`, `a_new_thread_does_not_shift_the_pages_that_follow`, `a_thread_that_moves_while_paging_is_missed_at_worst_never_listed_twice` | pass | PASS | As above |
| More than 256 threads no longer causes an error. 300 threads produce 2 pages (default) and 3 pages (limit 100), without duplicates. | `cargo test -p emza-server more_than_256_threads_page_instead_of_failing`. Real daemon: `scripts/e2e-slice.sh --real` section `[paging]`. | Pass, exit 0 | PASS | `test-paging.log`, `e2e-slice.log` |
| Frame ≤ 64 KiB: titles contain 512 control characters (6 bytes each when escaped), 100 threads across multiple pages over the socket. Split by byte budget and set the cursor at the last retained thread. A single thread that cannot fit yields `internal` without truncating the title. | `cargo test -p emza-transport` (`server::paging::tests::*` (formerly `server::thread_list`, renamed in contract 10), `uds list_pages_follow_the_frame_budget_and_cover_every_thread_once`) | pass | PASS | As above |
| `limit`: default 256, minimum 1, maximum 256 | `cargo test -p emza-transport --test uds list_limit_defaults_to_the_old_ceiling_and_is_capped` | pass | PASS | As above |
| Compatibility: first-page frame byte-identical to the old client frame. Old client reads new ack and ignores `next_before`. New client reads old ack as one page. Old daemon returns an error reply above 256, without looping. | `cargo test -p emza-protocol --test fixtures paged_thread_list`. `cargo test -p emza-client` (`uds a_list_page_is_sent…`, `thread_pager`). | pass | PASS | As above |
| Cursor errors: malformed, noncanonical number, unknown kind, invalid ID, missing thread, wrong group, wrong root/child kind: **the same** `invalid_request` "invalid cursor" (byte comparison) | `cargo test -p emza-server every_bad_cursor_is_byte_identical`, `wiring::thread_cursor`. Storage `every_bad_cursor_is_the_same_error_with_the_same_message`. Transport `a_bad_cursor_is_an_invalid_request_and_the_connection_stays_up`. | pass | PASS | As above |
| `ThreadPager` prevents infinite loops: empty page with a cursor, repeated cursor, more than 100 pages | `cargo test -p emza-client --test thread_pager` | pass | PASS | As above |
| Mutations: all 20 mutations across protocol, storage, transport, server, and client fail (19 single-site changes and 1 two-site change removing both frame-budget checks) | `docs/delivery/runs/M2/evidence/thread-list-paging/mutation.sh` | killed=20 survived=0 | PASS | `mutation.log` |
| Query plan and single-page timing with 20 000 threads | `cargo test -p emza-storage --test thread_page --release -- --ignored --nocapture` | Record measurements, no threshold | MEASURED | `measure.log` |
| Real UI: desktop sidebar loads multiple pages | Pending (after merging `m2/threads`) | | NOT RUN | |


## Group feed (finalized contract 10, 2026-12-02)

| Scenario | Command / test | Expected result | Result | Evidence |
|---|---|---|---|---|
| Additive wire changes: old frames unchanged, old clients read new acks, new clients read old acks without `list_kind`, unknown `kind` becomes `Unknown` | `cargo test -p emza-protocol --test fixtures group_feed` | pass | PASS | `test-feed.log` |
| Groups sorted by activity then ID. Count root threads and show preview titles. Child activity moves its parent up. Groups without threads use creation time. | `cargo test -p emza-storage --test feed groups_are_listed…`, `a_childs_activity_lifts…` | pass | PASS | As above |
| Dev-7: concatenated group and feed pages match the unpaginated order with limits 1, 2, 3, 7, 50, 255. `more` is exact at the boundary. New threads/groups do not shift later pages. A group that moves up may be missed at worst. | `… feed group_pages_…`, `feed_pages_…`, `…more_is_exact…`, `a_group_that_moves…`, `a_new_thread_does_not_shift…`, `a_busy_group_pages…` | pass | PASS | As above |
| Feed: roots in the group / children of the parent, newest creation first, descending ID on ties. Stats include run count, child count, and latest run state. | `… feed roots_are_newest…`, `children_are_of_their_parent_only…`, `cards_carry_run_count…` | pass | PASS | As above |
| One message for every invalid scope and one for every invalid cursor (storage: `E_INVALID_SCOPE`/`E_INVALID_CURSOR`, daemon: byte comparison) | `… feed every_wrong_scope…`, `every_bad_feed_cursor…`, `a_bad_group_cursor…`. `cargo test -p emza-server feed every_wrong_scope…`, `every_bad_group_cursor…`. | pass | PASS | As above |
| `group.create`: valid ID, NFC title (NFD input), byte limit applied after NFC, same message for all rejections, duplicate titles allowed | `cargo test -p emza-server a_group_is_made…`, `every_refused_title…` | pass | PASS | As above |
| Invalid `thread.list` combinations (unknown kind, missing/extra ID, unknown group/parent, parent is a child, wrong group) return one byte-identical message. Invalid cursors return a different message. | `cargo test -p emza-transport --test uds every_wrong_thread_list_combination…` | pass | PASS | As above |
| Frame ≤ 64 KiB for `group.list` (~6 KiB per group) and feed (~3 KiB per thread) over a real socket. `limit` defaults 100 / 50, minimum 1, maximum 256. | `… uds group_list_pages_follow…`, `feed_pages_follow…`, `group_list_limit_defaults…`. `server::paging::tests::*`. | pass | PASS | As above |
| `group.create` malformed body versus unknown command: "malformed group command" differs from "unknown command type". An unsupported backend replies like an old daemon. | `… uds group_create_returns_the_group…`, `a_backend_that_does_not_serve_groups…` | pass | PASS | As above |
| Client: old daemon → `unsupported` (group.list, group.create, ack without `list_kind`, wrong ack kind). Content rejection keeps `invalid_request`. Queue is bounded and cleared on disconnect. | `cargo test -p emza-client --test groups` | pass | PASS | As above |
| `GroupPager`/`ThreadPager` prevent infinite loops | `cargo test -p emza-client --test thread_pager` | pass | PASS | As above |
| Real daemon: group.create NFC, paged group.list, two pages of roots, children, no duplicates | `scripts/e2e-slice.sh --real` section `[feed]` | exit 0 | PASS | `e2e-slice.log` |
| Thread titles also use NFC in the daemon (NFD in, NFC out, byte limit applied after NFC) | `cargo test -p emza-server a_thread_title_is_stored_in_nfc…` | pass | PASS | As above |
| Mutations: all 38 changes across protocol, storage, transport, server, and client fail (plus 20 from contract 9, with patterns updated for the new code, still 20/20) | `evidence/group-feed-wire/mutation.sh` | killed=38 survived=0 | PASS | `mutation.log` |
| Measurement with 20 000 threads: group.list, roots with 20 000 root threads, children with 5 000 child threads | `cargo test -p emza-storage --test feed --release -- --ignored --nocapture` | Record measurements, preset 10 ms threshold | MEASURED | `measure.log` |
| Real UI: feed/sidebar through group.list | UI workstream (m2-impl) | | NOT RUN (other workstream) | |

## Project (finalized contract 11, 2026-12-03)

| Scenario | Command / test | Expected result | Result | Evidence |
|---|---|---|---|---|
| Additive wire changes: old frames unchanged, old clients read new acks, old acks omit `project_id`, three distinct error messages | `cargo test -p emza-protocol --test fixtures project_wire` | pass | PASS | `test-project.log` |
| Migration runner: table rebuild runs with foreign keys disabled, and re-enables them after success, a failed step, and a step leaving orphaned rows (no commit). The same SQL fails without the flag. | `cargo test -p emza-storage --lib migrations` (6 tests) | pass | PASS | As above |
| Upgrade populated v3 to v4: groups move to the default project, times come from existing data, thread/child/message/run/trigger data stays, and `foreign_key_check` is empty. `grp.project_id` is NOT NULL with an enforced foreign key. An empty DB is stamped from the clock once. Roll back v4 → v3 → v4. | `cargo test -p emza-storage --test projects` (first 4 tests) | pass | PASS | As above |
| Projects sorted by activity then ID, group counts, activity follows all thread writes and group creation, property checked after 500 random operations, paging with limits 1, 2, 3, 6, 7, position-based cursor | `… projects projects_are_listed…`, `a_projects_activity_follows…`, `a_projects_stored_activity_equals…`, `project_pages_concatenate…` | pass | PASS | As above |
| Groups by project: separate lists, cursor only usable in its own project, unknown project is a scope error, and groups with no project specified use the default | `… projects groups_are_listed_per_project…`, `a_group_made_without_a_project…`. Daemon: `cargo test -p emza-server projects`. | pass | PASS | As above |
| `project.create`: ID `p-<32 hex>`, NFC, byte limit after NFC, one error message, duplicate titles allowed | `cargo test -p emza-server a_project_is_made…`, `every_refused_project_title…` | pass | PASS | As above |
| `project.rename`: rename the default project (NFC), preserve activity/order/group count, and persist to disk. Check the project before the title. Exactly two error messages. | Storage `… projects renaming_a_project…`, `a_rename_names_a_project_first…`. `cargo test -p emza-server projects` (`renaming_the_default_project…`, `every_refused_rename…`). `cargo test -p emza-transport --test uds project_rename…`. `cargo test -p emza-client --test projects rename`. `cargo test -p emza-protocol --test fixtures project_wire`. | pass | PASS | `test-project.log` |
| Daemon sees a DB created by a newer version (`user_version` 99): one fixed message (cause + resolution, no paths/code/SQL), exit 78, no socket bind, DB file unchanged byte for byte. Before the fix: `internal error`, exit 70 (measured). | `cargo test -p emza-server a_database_from_a_newer` (real `emza-server` binary + `open_locked` level) | pass | PASS | `test-project.log` |
| One message for an invalid project in each command, and one for every invalid cursor (byte comparison) | `cargo test -p emza-server a_project_that_is_not_one…` | pass | PASS | As above |
| Over a real socket: frame ≤ 64 KiB with 80 projects with large titles, limits 100/1/7/256, echo `project_id` in `group.list`/`group.create`, malformed `project.create` body versus unknown command | `cargo test -p emza-transport --test uds project_` , `group_calls_name_a_project…` | pass | PASS | As above |
| Client: old daemon → `unsupported` (project.*, ack missing or wrongly echoing the project, empty ack likewise, different project). Content rejection keeps `invalid_request`. Default form bypasses the check. Queue clears on disconnect. | `cargo test -p emza-client --test projects` | pass | PASS | As above |
| `ProjectPager` prevents infinite loops | `cargo test -p emza-client --test thread_pager project_` | pass | PASS | As above |
| Real daemon: default project, `project.create` and `project.rename` with NFC, groups by project, activity order, one error message | `scripts/e2e-slice.sh --real` section `[project]` | exit 0 | PASS | `e2e-slice.log` |
| Mutations (55 from contract 11, including 18 for `project.rename` and the newer DB; contract 10: 37, after combining two NFC mutations when `clean_title` was shared; contract 9: 20) | `evidence/project-wire/mutation.sh` (and the other two scripts, with patterns updated for the new code) | survived=0 | PASS (55/55, 37/37, 20/20 at `491411d`) | `mutation.log` |
| Feed uses partial indexes, with no `TEMP B-TREE`. The page after the cursor is an index range. | `cargo test -p emza-storage --test feed the_feeds_use_their_partial_indexes_and_never_sort_a_group` | pass | PASS | `test-project.log` |
| Measurements: `project.list`, `group.list` by project, and contract 10 query shape before and after two indexes (the 10 ms threshold was exceeded under load, so indexes were added) | `cargo test -p emza-storage --test projects --release -- --ignored --nocapture` (and `--test feed`) | Record measurements, preset 10 ms threshold | MEASURED: before, 26 to 31 ms per page under load, after, 0,21 ms | `measure.log`, `measure-contract-10-before-index.log`, `measure-contract-10.log` |
| Real UI: project switcher | UI workstream (Batch 14.2) | `scripts/dev-desktop.sh --check`: phase that creates a project and a group in it, then returns to the default project | PASS | `evidence/project-ui/dev-desktop-check.log` |

## Real attachments and the `demo` mock scenario (finalized contract 12 and Batch 17.2, 2026-12-03)

| Scenario | Command / test | Expected result | Result | Evidence |
|---|---|---|---|---|
| `demo`: three distinct turns then repeat, varied Markdown and tools. Six existing scenarios unchanged. `dev-desktop.sh` without `--check` uses `demo`. | `cargo test -p emza-providers-mock`. `scripts/e2e-slice.sh --real` section `[demo]`. | pass | PASS | `test-attachments.log`, `e2e-slice.log` |
| Attachment wire: five commands, `attachment_ids` (key omitted when empty), echo, history, tri-state capability, thirteen error messages, 32 KiB chunks fit the frame | `cargo test -p emza-protocol` (`attachments_wire`, `attachment::tests`) | pass | PASS | `test-attachments.log` |
| 16-file limit: worst-case ack, history page, and provider start line all fit within 64 KiB | `…fixtures the_worst_case…`. `-p emza-transport history`. `-p emza-plugin-host the_start_line…`. | pass | PASS (13 195 / 62 598 / 62 233 bytes) | `measure.log` |
| Transport alone rejects empty chunks, oversized chunks, and invalid base64 | `cargo test -p emza-transport --test uds the_transport_alone…`, `every_way_an_upload_can_be_wrong…` | pass | PASS | `test-attachments.log` |
| Client: 8-chunk window, incremental hashing, connection loss, dishonest daemon, cancellation, echo, old daemon → `unsupported` | `cargo test -p emza-client --test attachments` | pass | PASS (18) | As above |
| Shared send budget: ten files at once, slow daemon, connection stays up | `cargo test -p emza-tests-harness --test attachments_uds` | pass | PASS (peak 630 036 unacknowledged bytes) | `measure.log` |
| Schema v5, `CHECK`, rollback v5 → v4, attach in the same transaction as the run, age, expiration | `cargo test -p emza-storage --test attachments` | pass | PASS (7) | `test-attachments.log` |
| File store: offset, size, hash, rename, 0700/0600, deduplication, cleanup, chunked reads, names are not paths | `cargo test -p emza-storage --test blobs` | pass | PASS (10) | As above |
| Runtime: attach to the run, reject when provider says no, byte source | `cargo test -p emza-runtime` | pass | PASS | As above |
| Host serves only the message's files. Reads are capped at 32 KiB. A provider that says no is rejected. Reading 20 MiB does not require a lookup for every chunk. | `cargo test -p emza-plugin-host --test mock_provider attachments` | pass | PASS (0,89 to 0,92 seconds for 20 MiB) | `measure.log` |
| Mock reads in chunks, reports name/size/sha8, and reports mismatches and read failures | `cargo test -p emza-providers-mock` | pass | PASS | `test-attachments.log` |
| Daemon: limits, sanitized names (NFC, paths, bidi), type, exit 78 for invalid env, restart cleans up sessions and orphan blobs, expiration, one directory per DB, history | `cargo test -p emza-server attachments`. `--test db_lock`. | pass | PASS | As above |
| Real UDS with restart. Daemon logs contain no file contents or names. | `scripts/e2e-slice.sh --real` section `[attachments]` | exit 0 | PASS | `e2e-slice.log` |
| Mutations (65 new; 55, 37, 20 from the three previous contracts) | `evidence/attachments-wire/mutation.sh` (and the other three scripts) | survived=0 | PASS (65/65, 55/55, 37/37, 20/20 at `6016f55`) | `mutation.log` |
| Measurements: upload 20 MiB (103 to 111 frames at 60 Hz), ten simultaneous files, 20 MiB through the host and through the daemon | Commands in `measure.log` | Record measurements | MEASURED | `measure.log` |
| Real UI: Attach button, drag and drop, paste image, chips, Send waits for uploads to finish | UI workstream (Batch 18.2) | | NOT RUN (other workstream) | |

