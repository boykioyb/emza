# Rune kit gap audit (M2-T24, TL, 2026-12-02)

Scan of all of `apps/desktop/src` and `crates/design-system/src` (excluding test files) to find where we still draw by hand, where the kit is already used, and which kit components can replace them. Base rule: ADR-0017. Component reference: `docs/ui/rune-kit-catalog.md`. Kit pinned at rev `71add23`.

This file has two machine-readable blocks (`kit-gaps`, `kit-baseline`) used by `cargo xtask check-ui-kit`. Change those two blocks in the same diff as the code.

## 1. Overview

| Metric | Value | How it is counted |
|---|---|---|
| Fully hand-drawn components | **6** after T31 (T24: 23): #3, 4, 7, 11, 12, 18 | Table in section 3, "Current" column = Hand-drawn |
| Hybrid components (hand-built frame, kit controls inside) | **3** after T31 (T24: 8): #15, 34, 37 | "Current" column = Hybrid |
| Already kit (migrated or kit from the start) | **26** after T31 (T24: 4) | "Current" column = Kit |
| Kept as Rune core / other | #19 transcript (core), #6 (kept), #38 demo page | #35 toast is kit since T30 |
| Code lines caught by the guard | **0 lines (`kit-baseline` block empty)** after T31 (T30: 2 lines; T29: 3; T28: 4; T27: 8; T26: 10; T25: 13; T24: 26 lines / 12 files): `hand-role` 17 → 0, `abs-overlay` 4 → 0, `hand-modal` 3 → 0, `raw-text-input` 2 → 0, `hand-scrim` 0 | `cargo xtask check-ui-kit`, `kit-baseline` block in section 5 |
| Gaps the kit does not cover | **14** (`GAP-01` … `GAP-11` in T24, `GAP-12`, `GAP-13`, `GAP-14` in T25, awaiting TL approval) | Section 4 |

The guard only catches hand-built controls/overlays (interactive roles, modals, absolute overlays, raw inputs). Components that only draw text and frames (bubble, breadcrumb, status bar) have no pattern to grep, so they are tracked through the table in section 3 and review (checklist `docs/engineering/review-checklist.md`).

## 2. How to read the tables

- **Current:** Hand-drawn = built with `row/col/el/text` + manual styles; Hybrid = hand-built frame with kit controls inside; Kit = uses a kit component.
- **Effort:** S ≤ half a day, M 1–2 days, L > 2 days (including tests and evidence screenshots).
- **Risk** lists only the risks the brief asks to track: IME (T13), traffic lights (T20-fix, `shell/tests_lights.rs`), `live_source`, `safe_error`, keyboard shortcuts; plus specific risks where there are any.
- **Slice:** the migration slices are in `docs/delivery/runs/M2/plan.md`, section "T24 → migration plan".

## 3. Gap table

### 3.1 Shell, sidebar, header (slice T25)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 1 | 3-column frame + sidebar/inspector resize handles | `apps/desktop/src/shell/view.rs:80-95`, `:619-649` (`handle()`, `role("button")`, `on_key`/`on_drag`) | Kit (T25): `SplitView` + `PaneState`; rail `GAP-12`, drawer and floating inspector `GAP-09` | `SplitView` + `PaneState` (px widths, clamped `range`, keyboard grip `grip_step`, labels `grip_labels`) | L | Traffic lights: `SplitView::titlebar_inset`, `SidebarToggle::past_lights` must keep the T20-fix position (`tests_lights.rs`). Inspector prefs of 320–480 px must map into `PaneState::range`. Fixed region labels "Sidebar"/"Inspector" (`GAP-07`). ⌘⇧I shortcut |
| 2 | Window drag area at the top | `shell/view.rs:69-75` (`.absolute` + `window_drag`) | Kit (T25): `SplitView`'s toolbar strip and titlebar row; margin around the card `GAP-13` | `SplitView::titlebar_inset` / `WindowTitlebar` | M | Traffic lights, double-click zoom (T20-fix) |
| 3 | Sidebar drawer (< 800 pt) | `shell/view.rs:108-113` (`.absolute` + `.modal`) | Hand-drawn (T25), `GAP-09` | `SplitView::sidebar_peek` only opens on hover; there is no click-to-open drawer (`GAP-09`) | M | Esc, focus returns to the drawer button, shortcuts |
| 4 | Floating inspector (< 1100 pt) | `shell/view.rs:178`, `:597-610` (`.absolute` + `.modal` + `focus_return`) | Hand-drawn (T25), `GAP-09` | `SplitView::inspector` has no floating mode (`GAP-09`); POC in T25 | M | Focus returns to `message-list`/the invoking button; ⌘⇧I shortcut |
| 5 | Panel header (breadcrumb + tabs + ⌘K/Inspector/Settings buttons) | `shell/view.rs:298-412`, `shell/header.rs` | Kit (T25): `Toolbar` + `SegmentedControl::as_tabs`; the DS `Breadcrumb` (`GAP-10`) | `Toolbar` (`leading`/`center`/`trailing`/`title`) + `TabStrip` or `SegmentedControl::as_tabs` | M | Traffic lights (header leaves `chrome_insets`); ⌘K, ⌘⇧I, ⌘, shortcuts in tooltips |
| 6 | DS `TabBar` (Chat/Tasks/… tabs) | `crates/design-system/src/components/tab_bar.rs:31`, `:58` (`role tablist/tab`) | Removed (T25): `TabBar` → `SegmentedControl::as_tabs` | `TabStrip` + `TabItem` or `SegmentedControl::as_tabs` | S | The `segment{i}` keys used by tests T19–T21 |
| 7 | DS `Breadcrumb` | `components/breadcrumb.rs` | Hand-drawn (kept in T25), `GAP-10`, placed in `Toolbar::leading` | The kit has no breadcrumb; use `Toolbar::title` (`GAP-10`) | S | None |
| 8 | Sidebar rows (Inbox/My Work/Calendar, Create group, New thread, groups, Settings) | `sidebar/view.rs:50-60`, `:65-87`, `:222-232`; `shell/view.rs:500-510` | Kit (T25): `Sidebar` + `SidebarRow` | `Sidebar` + `SidebarSection`/`SidebarHeader::on_toggle` + `SidebarRow::on_select` | M | Keyboard model: the kit is one Tab stop + arrows (`focus_follows`), S2-3 currently has many Tab stops. Design/BA-1 must settle S2-3 before the change |
| 9 | Sidebar search box | `sidebar/view.rs:89-113`, `:369-389` (raw `text_input` in a hand-drawn bordered frame) | Kit (T25): `TextInput` + `leading_icon` + `clear_button` | `TextInput::new(..).leading_icon(SEARCH).clear_button()` | S | Vietnamese IME in the search box (T13); Esc clears |
| 10 | DS `ThreadRow` | `components/thread_row.rs` (removed in T31) | Kit (T25); T31: the DS `ThreadRow` is removed, row data moved to `apps/desktop/src/sidebar/row.rs` | `SidebarRow` (`subtitle`, `badge`, `status` Unread/Busy/Attention, `avatar`) | S | Row height follows density |
| 11 | DS `Avatar` | `components/avatar.rs` | Hand-drawn (kept in T25), `GAP-03`, plugged into `SidebarRow::avatar` | None (`GAP-03`); plugged into `SidebarRow::avatar` | S | None |
| 12 | Loading skeleton | `shell/view.rs:437-449` | Hand-drawn (kept in T25), `GAP-10`, static (S1-6) | No skeleton (`GAP-10`); can be replaced by `Loader` + text | S | Reduced motion (S1-6) |
| 13 | Empty state | `shell/view.rs:513-530` | Kit (`Button`), the text part is plain text | Keep | – | None |

### 3.2 Chat and composer (slice T26)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 14 | Message composer input | `apps/desktop/src/chat/composer.rs:56-70`, `:99` (core `text_input` + `auto_grow`) | Kit (T26): `TextArea::plain` + `auto_grow`; the frame is still the DS `ComposerFrame` (#15) | `TextArea::new(&draft).plain().auto_grow(2, 8)` + `on_edit`/`on_submit`; the kit wraps exactly `rune::text_input` + `auto_grow` | M | **IME T13**: Enter while composing diacritics must not send. The kit has an IME commit test for `TextArea::plain` but no preedit/candidate test. Keep the `chat/composer/composer-input` key for focus and tests |
| 15 | DS `ComposerFrame` | `components/composer_frame.rs` | Hybrid (T26): `ComposerFrame` is still the frame of `TextArea::plain`; T31 keeps it as Emza's frame (no hit guard) | The `TextArea` frame (without `plain`) + `trailing` for the toolbar | M | Focus ring, density |
| 16 | Hand-written Markdown | `chat/format.rs` (paragraph + table parser) | Kit (T26): `Markdown` (feature `markdown`); `chat/format.rs` removed | `Markdown` (feature `markdown`): `streaming`, `selectable`, `copy_source`, tables, code blocks | M | Links: `on_link` must go through the open-external policy, never open by itself. `rune-highlights` adds build cost (not measured) |
| 17 | DS `StreamText` | `components/stream_text.rs` (removed in T31) | Kit (T26): `Markdown::streaming`; T31: the DS `StreamText` is removed | `Markdown::streaming(true)` | S | `live_source`: stream deltas must keep the same batching |
| 18 | DS `MessageBubble` | `components/message_bubble.rs` | Hand-drawn | None (`GAP-01`); uses `Markdown` inside | S | None |
| 19 | Virtualised, bottom-pinned transcript | `chat/view.rs:23-84` (`virtual_rows` + `ScrollSpec::stick_bottom`) | Rune core | Not in the kit (`GAP-02`); keep core | – | `live_source` append-only |
| 20 | Expandable "Used N tools" row | `chat/view.rs:261-296` (`role("button")` + `expanded`) | Kit (T26): `Collapsible::ghost` | `Collapsible::new(title, open).ghost()` | S | The `run-tools-{id}` key in test T20 |
| 21 | Run error frame | `chat/view.rs:176-195` (radius + danger border) | Kit (T26): `Card::accent(danger)`, only the code and the mapped sentence | `Card::new().accent(..)` or `Note` | S | **safe_error**: show only the code + mapped sentence, never the payload |
| 22 | DS `RunFooter` | `components/run_footer.rs:27` (`role button`) | Kit (T26): `Button` (`GhostMuted`, Small), keeps "Unknown" | Kit `Button` (`GhostMuted`) wrapping the content, `RollingText` for time if needed | S | Must keep "Unknown" when the provider does not report (the project's Unknown rule) |
| 23 | "Context: Unknown" chip | `chat/composer.rs:71-93`, DS `unknown.rs` | Kit (T26): `Badge` (Subtle) + reason tooltip, `GAP-08` for the Unknown concept | No Unknown concept (`GAP-08`); built on `Badge` (`Subtle`) + `Tooltip` | S | Never invent numbers |
| 24 | Hover actions, New messages button, Send/Stop | `chat/view.rs:314-360`, `:86-98`; `composer.rs:134-179` | Kit (`IconButton`, `Button`) | Keep | – | Enter/Esc keys |

### 3.3 Inspector (slice T27)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 25 | Inspector tab bar | `apps/desktop/src/inspector/view.rs:144-170` (`role("tablist")`) + DS `InspectorTab` (`inspector_tab.rs:22`, `role tab`) | Kit (T27): `SegmentedControl::as_tabs`; DS `InspectorTab` removed | `SegmentedControl::as_tabs` or `TabStrip` | S | Tab order (T19), arrow keys |
| 26 | Timeline, raw events, tool details | `inspector/view.rs:242-345` (a kit `Button` per row, expanded/collapsed by button) | Kit (T27): `Collapsible` for tool details; timeline/raw rows keep the kit `Button` (the kit `List` is a selection list with a search box, not a log); `GAP`: none | `List`/`ListItem` for selectable rows, `Collapsible` for details | M | **safe_error**/raw JSON: show only the filtered `SafeEvent`; JSON copy stays verbatim |
| 27 | Overview (metrics, timing) | `inspector/view.rs:183-240` | Kit (T27): `Card` + `Divider`; Unknown values per `GAP-08` | `Card`, `Divider`, `Badge`; Unknown per `GAP-08` | S | Never invent numbers |

### 3.4 Command palette ⌘K (slice T28)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 28 | Palette frame | `apps/desktop/src/shell/view.rs` (before T28: `role("dialog")` + `.absolute` + `.modal`, surface `kit::popover_surface`; now `shell/palette.rs`) | Kit (T28; code now in `shell/palette.rs`, removed from `shell/view.rs`) | `kit::dialog` (Dialog) mounted through `kit::root`, body is `TextInput` + `PopupList::build_list` (`GAP-05`: the kit has no dedicated palette component) | M | ⌘K/Esc/arrow/Enter keys; focus return |
| 29 | Title + close button | `shell/view.rs` (before T28; now `Dialog` in `shell/palette.rs`) | Kit (T28; code now in `shell/palette.rs`, removed from `shell/view.rs`) | Title and close button built into `Dialog` | S | Esc |
| 30 | Command rows | `shell/view.rs` (before T28: kit `SidebarRow` + `role("button")`; now `PopupItem` in `shell/palette.rs`) | Kit (T28; code now in `shell/palette.rs`, removed from `shell/view.rs`) | `PopupItem` (`leading` icon, `trailing` = `Keybind`) | S | Shortcuts shown on the row must match the real keys (⌘N, ⌘,) |

### 3.5 Settings (slice T29)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 31 | Settings screen (header, sections, cards, SegmentedControl, Switch) | `apps/desktop/src/shell/settings.rs` | Kit (`SegmentedControl`, `Switch`, `kit::settings_card`, `IconButton`) | `Page`/`grouped` reviewed in T29: already kit, unchanged; the header is the kit `Toolbar` (T25) | S | Traffic lights (header leaves insets) |
| 32 | "High contrast" row | `shell/settings.rs` `contrast_row` (before T29: `role("switch")` on the row, kit knob hidden from a11y) | Kit (T29): `Switch::new(..).label(..)` across the row, preset `kit::switch_row`; Return through `press_on_return` | `Switch::new(..).label(..)` across the row (no `.description`: the kit draws it beside the toggle, not under the label) | S | Space/Enter toggles |

### 3.6 Banner, feedback (slice T30)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 33 | DS `ConnectionBanner` + Retry button | `components/connection_banner.rs` (before T30: hand-drawn `role button`), `apps/desktop/src/banner/mod.rs` | Kit (T30): `Card::accent` (status colour rule) + kit `Button`; the sticky placement at the top of the panel is still Emza's (`GAP-04`) | No banner (`GAP-04`); frame built on `Card::accent`, the button is a kit `Button` | S | `live_source`: connection status comes from the real source, never a fake "Connected" |
| 34 | DS `StatusBar` | `components/status_bar.rs`, `shell/view.rs:240-261` | Hybrid (T30): the status text is a kit `Badge`; the frame and colour dot are still Emza's (`GAP-11`) | No status bar (`GAP-11`); built on `Badge`/`Keybind`/`ProgressCircle` | S | Never invent numbers |
| 35 | Short feedback (copied, send failed) | `chat/view.rs` (code, replies) and `inspector/view.rs` (event JSON): before T30 `tx.copy` gave no feedback; now through `shell/toast.rs` | Kit (T30): `Toast` + `ToastRegion` in `layer` (`shell/toast.rs`); region renamed "Notifications" (`GAP-07`) | `Toast` + `ToastRegion` (mounted through `kit::root`) | S | Fixed ToastRegion label "Notifications" (`GAP-07`) |
| 36 | DS `Spinner`, `Icon`/`IconButton` | `components/spinner.rs`, `components/icon.rs` | Kit (wrapped) | Keep | – | Reduced motion |

### 3.7 Remaining in the design system (slice T31)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 37 | DS `AttachmentChip` (not used by any app yet) | `components/attachment_chip.rs` (✕ button before T31: hand-built `role button`) | Hybrid (T31): the ✕ button is the DS `IconButton` (kit); the chip frame is still Emza's (`GAP-06`) | A pill inside `TextArea` when attachments are built; a standalone chip is `GAP-06` | S | None |
| 38 | Design-system gallery | `crates/design-system/src/gallery.rs` | Demo page (not counted) | Add scenes for new kit presets; drop scenes of removed components | S | None |

Count (after T31, from the "Current" column of the tables above): Hand-drawn = #3, 4, 7, 11, 12, 18 → 6. Hybrid = #15, 34, 37 → 3. Kit = #1, 2, 5, 8, 9, 10, 13, 14, 16, 17, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 35, 36 → 26. Core kept as is = #19; #6 kept; #38 is the demo page, not counted. The remaining "Hand-drawn" items are not caught by the guard (they only draw text and frames, with no interactive role or overlay).

## 4. Gaps: not in the kit

IDs used in `// kit-gap: GAP-NN` markers (ADR-0017, section "Exceptions"). A code line is exempt from the guard only when its gap is declared in the block below.

```kit-gaps
GAP-01 message bubble / message row: the kit only has Markdown, Card
GAP-02 virtualised bottom-pinned transcript: the kit only has Table::stick_bottom, Sidebar::virtual_rows
GAP-03 standalone avatar: the kit only has an avatar(El) slot on SidebarRow, TabItem
GAP-04 connection banner pinned to the top of the panel: the kit has Card accent, Toast
GAP-05 command palette: composed from Dialog + TextInput + PopupList::build_list
GAP-06 standalone attachment chip: pills exist only inside TextInput/TextArea
GAP-07 fixed English a11y labels: ToastRegion "Notifications", SplitView "Sidebar"/"Inspector" (M3-T22: now wrapped through keys, `shell.toast.region` and `grip_labels(t(..), t(..))`; no known English kit label remains)
GAP-08 displaying Unknown values: the kit has no such concept, built on Badge + Tooltip
GAP-09 click-to-open sidebar drawer and floating inspector below the breakpoint: SplitView only has hover-based sidebar_peek
GAP-10 breadcrumb, loading skeleton: not in the kit
GAP-11 window status bar: not in the kit
GAP-12 collapsed sidebar rail: SplitView only opens/closes the sidebar (closed = fully hidden, peek on hover)
GAP-13 window drag area in the margin around the main card: SplitView only drags in the toolbar strip, the sidebar titlebar row and the strip above the card
GAP-14 Sidebar group header rows do not take keyboard focus: SidebarHeader is focusable(false), the list lets only the current row hold focus (Lô 12, `m2/feed`: the sidebar no longer has group header rows, so the app no longer hits this gap; the declaration is kept for history. The group list follows the kit's "current row holds focus" rule with its own cursor `Workspace.group_cursor`. `GAP-15`/`GAP-16` from `m2/threads` (Tree) do not exist on this branch)
```

Gaps that become upstream changes (`GAP-07`, `GAP-09`, `GAP-12`, `GAP-13`, `GAP-14`) are written up as proposals for Rune; vendored source is not modified (ADR-0017). `GAP-12`, `GAP-13` and `GAP-14` were declared in T25 and are **awaiting TL approval** (ADR-0017, section "Approved exceptions").

## 5. Guard baseline

Each line: `file rule count slice`. Counts may only go down. A slice that removes a pattern lowers the count (or deletes the line when it reaches 0) in the same diff, otherwise `check-ui-kit` reports `STALE`. Adding a new pattern without a valid gap marker reports `NEW`.

```kit-baseline
# file                                                   rule            count  slice
```
