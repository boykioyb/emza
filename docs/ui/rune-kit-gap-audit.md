# Rune kit gap audit (M2-T24, TL, 2026-12-02)

Scanned all of `apps/desktop/src` and `crates/design-system/src` (excluding test files) to identify custom components, existing kit usage, and possible kit replacements. ADR-0017 sets the baseline policy. See `docs/ui/rune-kit-catalog.md` for component references. The kit is pinned to rev `71add23`.

`cargo xtask check-ui-kit` reads two machine-readable blocks in this file (`kit-gaps`, `kit-baseline`). Update them in the same diff as the code.

## 1. Overview

| Metric | Value | Counting method |
|---|---|---|
| Entirely custom components | **6** after T31 (T24: 23): #3, 4, 7, 11, 12, 18 | Section 3 table, "Current" column = Custom |
| Hybrid components (custom frame with kit controls inside) | **3** after T31 (T24: 8): #15, 34, 37 | "Current" column = Hybrid |
| Kit components (migrated or already using the kit) | **26** after T31 (T24: 4) | "Current" column = Kit |
| Core Rune retained / other | #19 transcript (core), #6 (retained), #38 demo page | #35 toast has used the kit since T30 |
| Lines flagged by the guard | **0 lines (empty `kit-baseline` block)** after T31 (T30: 2 lines, T29: 3, T28: 4, T27: 8, T26: 10, T25: 13, T24: 26 lines / 12 files): `hand-role` 17 → 0, `abs-overlay` 4 → 0, `hand-modal` 3 → 0, `raw-text-input` 2 → 0, `hand-scrim` 0 | `cargo xtask check-ui-kit`, `kit-baseline` block in section 5 |
| Gaps in kit coverage | **14** (`GAP-01` … `GAP-11` in T24, `GAP-12`, `GAP-13`, `GAP-14` in T25, pending TL approval) | Section 4 |

The guard detects only custom controls and overlays (interactive roles, modals, absolute overlays, and raw input fields). Components that only draw text and a frame (bubbles, breadcrumbs, status bars) have no grep pattern, so the table in section 3 and review track them (checklist `docs/engineering/review-checklist.md`).

## 2. How to read the tables

- **Current:** Custom = built with `row/col/el/text` and manual styles. Hybrid = custom frame with kit controls. Kit = already uses a kit component.
- **Effort:** S ≤ half a day, M 1–2 days, L > 2 days (including tests and screenshot evidence).
- **Risk** covers the risks the brief asks to track (IME (T13), traffic lights (T20-fix, `shell/tests_lights.rs`), `live_source`, `safe_error`, and keyboard shortcuts), plus any component-specific risks.
- **Slice:** Migration slice in the "T24 → migration plan" section of `docs/delivery/runs/M2/plan.md`.

## 3. Gap table

### 3.1 Shell, sidebar, header (T25 slice)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 1 | 3-column layout + resize handles for sidebar/inspector | `apps/desktop/src/shell/view.rs:80-95`, `:619-649` (`handle()`, `role("button")`, `on_key`/`on_drag`) | Kit (T25): `SplitView` + `PaneState`. Rail `GAP-12`, drawer and floating inspector `GAP-09`. | `SplitView` + `PaneState` (width in px, clamped to `range`, keyboard grip step `grip_step`, grip labels `grip_labels`) | L | Traffic lights: `SplitView::titlebar_inset` and `SidebarToggle::past_lights` must preserve the T20-fix position (`tests_lights.rs`). Map inspector prefs of 320–480 px to `PaneState::range`. Fixed region labels "Sidebar"/"Inspector" (`GAP-07`). Shortcut ⌘⇧I. |
| 2 | Top window drag region | `shell/view.rs:69-75` (`.absolute` + `window_drag`) | Kit (T25): `SplitView` toolbar strip and titlebar row. Margin around the card is `GAP-13`. | `SplitView::titlebar_inset` / `WindowTitlebar` | M | Traffic lights, double-click zoom (T20-fix) |
| 3 | Sidebar drawer (< 800 pt) | `shell/view.rs:108-113` (`.absolute` + `.modal`) | Custom (T25), `GAP-09` | `SplitView::sidebar_peek` opens only on hover. There is no click-to-open drawer (`GAP-09`). | M | Esc, focus returns to the drawer button, keyboard shortcuts |
| 4 | Floating inspector (< 1100 pt) | `shell/view.rs:178`, `:597-610` (`.absolute` + `.modal` + `focus_return`) | Custom (T25), `GAP-09` | `SplitView::inspector` has no floating mode (`GAP-09`). POC in T25. | M | Focus returns to `message-list`/the triggering button. Shortcut ⌘⇧I. |
| 5 | Panel header (breadcrumb + tabs + ⌘K/Inspector/Settings buttons) | `shell/view.rs:298-412`, `shell/header.rs` | Kit (T25): `Toolbar` + `SegmentedControl::as_tabs`. DS `Breadcrumb` (`GAP-10`). | `Toolbar` (`leading`/`center`/`trailing`/`title`) + `TabStrip` or `SegmentedControl::as_tabs` | M | Traffic lights (header leaves `chrome_insets` clear). Tooltips show ⌘K, ⌘⇧I, and ⌘,. |
| 6 | DS `TabBar` (Chat/Tasks/… tabs) | `crates/design-system/src/components/tab_bar.rs:31`, `:58` (`role tablist/tab`) | Removed (T25): `TabBar` → `SegmentedControl::as_tabs` | `TabStrip` + `TabItem` or `SegmentedControl::as_tabs` | S | Key `segment{i}` used by T19–T21 tests |
| 7 | DS `Breadcrumb` | `components/breadcrumb.rs` | Custom (retained in T25), `GAP-10`, placed in `Toolbar::leading` | Kit has no breadcrumb. Use `Toolbar::title` (`GAP-10`). | S | None |
| 8 | Sidebar rows (Inbox/My Work/Calendar, Create group, New thread, groups, Settings) | `sidebar/view.rs:50-60`, `:65-87`, `:222-232`; `shell/view.rs:500-510` | Kit (T25): `Sidebar` + `SidebarRow` | `Sidebar` + `SidebarSection`/`SidebarHeader::on_toggle` + `SidebarRow::on_select` | M | Keyboard model: the kit has one Tab stop plus arrow keys (`focus_follows`). S2-3 currently has multiple Tab stops. Design/BA-1 must confirm S2-3 again before it changes. |
| 9 | Sidebar search field | `sidebar/view.rs:89-113`, `:369-389` (raw `text_input` in a custom bordered frame) | Kit (T25): `TextInput` + `leading_icon` + `clear_button` | `TextInput::new(..).leading_icon(SEARCH).clear_button()` | S | Vietnamese IME in search (T13). Esc clears. |
| 10 | DS `ThreadRow` | `components/thread_row.rs` (removed in T31) | Kit (T25). T31 removed DS `ThreadRow` and moved row data to `apps/desktop/src/sidebar/row.rs`. | `SidebarRow` (`subtitle`, `badge`, `status` Unread/Busy/Attention, `avatar`) | S | Row height by density |
| 11 | DS `Avatar` | `components/avatar.rs` | Custom (retained in T25), `GAP-03`, inserted into `SidebarRow::avatar` | Unavailable (`GAP-03`). Slot into `SidebarRow::avatar`. | S | None |
| 12 | Loading skeleton | `shell/view.rs:437-449` | Custom (retained in T25), `GAP-10`, static (S1-6) | No skeleton (`GAP-10`). Can substitute `Loader` + text. | S | Reduced motion (S1-6) |
| 13 | Empty state | `shell/view.rs:513-530` | Kit (`Button`) with plain text | Retain | – | None |

### 3.2 Chat and composer (T26 slice)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 14 | Message composer | `apps/desktop/src/chat/composer.rs:56-70`, `:99` (core `text_input` + `auto_grow`) | Kit (T26): `TextArea::plain` + `auto_grow`. The frame is still DS `ComposerFrame` (#15). | `TextArea::new(&draft).plain().auto_grow(2, 8)` + `on_edit`/`on_submit`. The kit wraps `rune::text_input` + `auto_grow`. | M | **IME T13**: Enter must avoid sending while composing diacritics. The kit tests IME commit for `TextArea::plain` but lacks a preedit/candidate test. Keep key `chat/composer/composer-input` for focus and tests. |
| 15 | DS `ComposerFrame` | `components/composer_frame.rs` | Hybrid (T26): `ComposerFrame` still frames `TextArea::plain`. T31 retains it as an Emza frame (no guard hit). | `TextArea` frame (drop `plain`) + `trailing` for the toolbar | M | Focus ring, density |
| 16 | Custom Markdown | `chat/format.rs` (paragraph + table parser) | Kit (T26): `Markdown` (`markdown` feature). `chat/format.rs` was removed. | `Markdown` (`markdown` feature): `streaming`, `selectable`, `copy_source`, tables, code blocks | M | Links: `on_link` must route through the external-open policy. `rune-highlights` adds build cost (unmeasured). |
| 17 | DS `StreamText` | `components/stream_text.rs` (removed in T31) | Kit (T26): `Markdown::streaming`. T31 removed DS `StreamText`. | `Markdown::streaming(true)` | S | `live_source`: Preserve existing delta batching. |
| 18 | DS `MessageBubble` | `components/message_bubble.rs` | Custom | Unavailable (`GAP-01`). Uses `Markdown` inside. | S | None |
| 19 | Virtualized transcript that sticks to the bottom | `chat/view.rs:23-84` (`virtual_rows` + `ScrollSpec::stick_bottom`) | Core Rune | Unavailable in kit (`GAP-02`). Retain core. | – | `live_source` append-only |
| 20 | Expandable "Used N tools" row | `chat/view.rs:261-296` (`role("button")` + `expanded`) | Kit (T26): `Collapsible::ghost` | `Collapsible::new(title, open).ghost()` | S | Key `run-tools-{id}` in T20 tests |
| 21 | Run error panel | `chat/view.rs:176-195` (corner radius + danger border) | Kit (T26): `Card::accent(danger)`, with only the code and mapped message | `Card::new().accent(..)` or `Note` | S | **safe_error**: Display only the code and mapped message. Keep the payload private. |
| 22 | DS `RunFooter` | `components/run_footer.rs:27` (`role button`) | Kit (T26): `Button` (`GhostMuted`, Small), retaining "Unknown" | Kit `Button` (`GhostMuted`) wraps content, with `RollingText` for timing if needed | S | Keep "Unknown" when the provider does not report a value (project Unknown rule). |
| 23 | "Context: Unknown" chip | `chat/composer.rs:71-93`, DS `unknown.rs` | Kit (T26): `Badge` (Subtle) + a tooltip with the reason, `GAP-08` for the Unknown concept | No Unknown concept (`GAP-08`). Build on `Badge` (`Subtle`) + `Tooltip`. | S | Use only verified figures |
| 24 | Hover actions, New message button, Send/Stop | `chat/view.rs:314-360`, `:86-98`; `composer.rs:134-179` | Kit (`IconButton`, `Button`) | Retain | – | Enter/Esc keys |

### 3.3 Inspector (T27 slice)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 25 | Inspector tab bar | `apps/desktop/src/inspector/view.rs:144-170` (`role("tablist")`) + DS `InspectorTab` (`inspector_tab.rs:22`, `role tab`) | Kit (T27): `SegmentedControl::as_tabs`. DS `InspectorTab` was removed. | `SegmentedControl::as_tabs` or `TabStrip` | S | Tab order (T19), arrow keys |
| 26 | Timeline, raw events, tool details | `inspector/view.rs:242-345` (kit `Button` for each row, toggled by button) | Kit (T27): `Collapsible` for tool details. Timeline/raw rows retain kit `Button` (kit `List` is a searchable selection list and does not serve as a log). No `GAP`. | `List`/`ListItem` for selectable rows, `Collapsible` for details | M | **safe_error**/raw JSON: Show only filtered `SafeEvent`. Copy JSON unchanged. |
| 27 | Overview (metric, timing) | `inspector/view.rs:183-240` | Kit (T27): `Card` + `Divider`. Unknown value per `GAP-08`. | `Card`, `Divider`, `Badge`. Unknown per `GAP-08`. | S | Use only verified figures |

### 3.4 Command palette ⌘K (T28 slice)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 28 | Palette frame | `apps/desktop/src/shell/view.rs` (before T28: `role("dialog")` + `.absolute` + `.modal`, surface `kit::popover_surface`. Now `shell/palette.rs`.) | Kit (T28). Code is now in `shell/palette.rs` and was removed from `shell/view.rs`. | `kit::dialog` (Dialog) mounted through `kit::root`, with `TextInput` + `PopupList::build_list` for the body (no dedicated kit palette component, `GAP-05`) | M | ⌘K/Esc/arrow/Enter keys, focus return |
| 29 | Title + close button | `shell/view.rs` (before T28, now `Dialog` in `shell/palette.rs`) | Kit (T28). Code is now in `shell/palette.rs` and was removed from `shell/view.rs`. | Title and close button built into `Dialog` | S | Esc |
| 30 | Command row | `shell/view.rs` (before T28: kit `SidebarRow` + `role("button")`. Now `PopupItem` in `shell/palette.rs`.) | Kit (T28). Code is now in `shell/palette.rs` and was removed from `shell/view.rs`. | `PopupItem` (`leading` icon, `trailing` = `Keybind`) | S | Displayed shortcuts must match the actual bindings (⌘N, ⌘,). |

### 3.5 Settings (T29 slice)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 31 | Settings screen (header, section, card, SegmentedControl, Switch) | `apps/desktop/src/shell/settings.rs` | Kit (`SegmentedControl`, `Switch`, `kit::settings_card`, `IconButton`) | `Page`/`grouped` reviewed in T29. Already uses the kit and stays as is. The header is kit `Toolbar` (T25). | S | Traffic lights (header leaves space for insets) |
| 32 | "High Contrast" row | `shell/settings.rs` `contrast_row` (before T29: `role("switch")` on the row, kit toggle knob hidden from a11y) | Kit (T29): `Switch::new(..).label(..)` for the full row, preset `kit::switch_row`. Return via `press_on_return`. | `Switch::new(..).label(..)` for the full row (omit `.description` because the kit places it beside the switch and leaves the space below the label empty) | S | Space/Enter toggle |

### 3.6 Banner, feedback (T30 slice)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 33 | DS `ConnectionBanner` + Retry button | `components/connection_banner.rs` (before T30: custom `role button`), `apps/desktop/src/banner/mod.rs` | Kit (T30): `Card::accent` (status-color rule) + kit `Button`. Emza still places it at the top of the panel (`GAP-04`). | No banner (`GAP-04`). Build the frame on `Card::accent` and use kit `Button`. | S | `live_source`: Use the real connection source for status. Show "Connected" only when the source reports it. |
| 34 | DS `StatusBar` | `components/status_bar.rs`, `shell/view.rs:240-261` | Hybrid (T30): Status text uses kit `Badge`. Emza still draws the frame and color dot (`GAP-11`). | No status bar (`GAP-11`). Build on `Badge`/`Keybind`/`ProgressCircle`. | S | Use only verified figures |
| 35 | Brief feedback (copied, send error) | `chat/view.rs` (code, replies) and `inspector/view.rs` (JSON event): before T30 `tx.copy` provided no feedback. Now via `shell/toast.rs`. | Kit (T30): `Toast` + `ToastRegion` in a `layer` (`shell/toast.rs`). The region was relabeled "Thông báo" ("Notifications" in Vietnamese, `GAP-07`). | `Toast` + `ToastRegion` (mounted through `kit::root`) | S | Fixed ToastRegion label "Notifications" (`GAP-07`) |
| 36 | DS `Spinner`, `Icon`/`IconButton` | `components/spinner.rs`, `components/icon.rs` | Kit (wrapped) | Retain | – | Reduced motion |

### 3.7 Remaining design-system components (T31 slice)

| # | Emza component | File | Current | Kit replacement | Effort | Risk |
|---|---|---|---|---|---|---|
| 37 | DS `AttachmentChip` (no app uses it yet) | `components/attachment_chip.rs` (✕ button before T31: custom `role button`) | Hybrid (T31): The ✕ button is DS `IconButton` (kit). Emza still draws the chip frame (`GAP-06`). | Pill in `TextArea` for attachments. The standalone chip is `GAP-06`. | S | None |
| 38 | Design-system gallery | `crates/design-system/src/gallery.rs` | Demo page (excluded from count) | Add scenes for new kit presets and remove scenes for deleted components. | S | None |

Count after T31, from the "Current" column above. Custom = #3, 4, 7, 11, 12, 18 → 6. Hybrid = #15, 34, 37 → 3. Kit = #1, 2, 5, 8, 9, 10, 13, 14, 16, 17, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 35, 36 → 26. Core retained = #19. #6 is retained, and #38 is a demo page outside the count. The guard does not flag the remaining "Custom" entries because they draw only text and frames, without interactive roles or overlays.

## 4. Gaps in kit coverage

The ID is used in the `// kit-gap: GAP-NN` marker (ADR-0017, "Exceptions"). A code line is exempt from the guard only if it uses a gap declared below.

```kit-gaps
GAP-01 message bubble / message row: the kit has only Markdown and Card
GAP-02 virtualized transcript that sticks to the bottom: the kit has only Table::stick_bottom and Sidebar::virtual_rows
GAP-03 standalone avatar: the kit has only an avatar(El) slot on SidebarRow and TabItem
GAP-04 connection banner anchored to the top of the panel: the kit has Card accent and Toast
GAP-05 command palette: combine Dialog + TextInput + PopupList::build_list
GAP-06 standalone attachment chip: the pill exists only within TextInput/TextArea
GAP-07 fixed English a11y labels: ToastRegion "Notifications", SplitView "Sidebar"/"Inspector" (M3-T22: routed through key and label overrides, `shell.toast.region` and `grip_labels(t(..), t(..))`. No known English-only kit labels remain.)
GAP-08 display an Unknown value: the kit has no Unknown concept, so build it on Badge + Tooltip
GAP-09 click-to-open sidebar drawer and floating inspector below breakpoints: SplitView has only hover-based sidebar_peek
GAP-10 breadcrumb and loading skeleton: the kit has neither
GAP-11 status bar at the bottom of the window: the kit has none
GAP-12 collapsed sidebar rail: SplitView only opens or closes the sidebar (closed = fully hidden, with peek on hover)
GAP-13 window drag region in the margin around the main card: SplitView supports dragging only in the toolbar strip, sidebar titlebar row, and strip above the card
GAP-14 Sidebar group header rows cannot receive keyboard focus: SidebarHeader is focusable(false), and the list lets only the current row retain focus (Batch 12, `m2/feed`: the sidebar no longer has group header rows, so the app no longer uses this gap. The entry is retained for history. The group list follows the kit's "current row retains focus" rule using a separate `Workspace.group_cursor`. `GAP-15`/`GAP-16` from `m2/threads` (Tree) are absent from this branch.)
```

Propose changes to upstream Rune for gaps that require upstream work (`GAP-07`, `GAP-09`, `GAP-12`, `GAP-13`, `GAP-14`) and leave vendored source alone (ADR-0017). `GAP-12`, `GAP-13`, and `GAP-14` were declared in T25 and **await TL approval** (ADR-0017, "Approved exceptions").

## 5. Guard baseline

Each line has the form `file rule count slice`. Counts may only decrease. When a slice removes a pattern, lower the count (or delete the line when it reaches 0) in the same diff. Otherwise, `check-ui-kit` reports `STALE`. A new pattern without a valid gap marker triggers `NEW`.

```kit-baseline
# file                                                   rule            count  slice
```
