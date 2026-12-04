# Design system audit (M2-T18, Design, 2026-12-02)

Sources for the requirements include the "Workspace and design system" section of `docs/ui/workspace.md` (lines 19–20, 22, 24, cited as `W:20` and so on in the table) and the owner's feedback: "The interface still falls short of the UI design system requirements."
Owners: **Design** = `crates/design-system` and docs. **Dev-7/Dev-8** = `apps/desktop` (reuse the API in "App API").
Screenshot evidence: `docs/delivery/runs/M2/evidence/T18-design-system/gallery-{dark,light,hc-dark,dark-compact}.png`. App after T19: `docs/delivery/runs/M2/evidence/T19-app-design-system/` (dark/light/HC × idle shell, chat with a reply, inspector open, ⌘K open).
T19 update (TL covering for Dev-7, 2026-12-02): rows 5–9, 11–14 and sections 4, 5.
T24 update (2026-12-02): ADR-0017 requires using Rune Kit wherever it already provides the component. The custom-rendered components in this file are technical debt to remove in slices T25–T31. See `docs/ui/rune-kit-gap-audit.md` for the current list and status, and `docs/ui/rune-kit-catalog.md` for the kit reference.

## 1. Requirements table

| # | Requirement (source) | Status | Evidence | Owner |
|---|---|---|---|---|
| 1 | Graphite/Emerald, dark + light (W:20) | **Met** (rev 2, see the decision in section 2) | `lib.rs` DARK/LIGHT; gallery-dark/light | Design |
| 2 | Warning/danger/info/AI status colors (W:20) | **Met**, adjusted to meet AA | test `all_text_tokens_meet_aa_on_all_layers` | Design |
| 3 | Inter/JetBrains Mono typography, Vietnamese/Japanese fallback (W:20) | **Partial**. Uses Rune Kit fonts (`Theme::fonts()`), and mono + CJK render correctly in the gallery. Inter was not yet bundled (Batch 19 loads the OpenCode theme's InterVariable and IBM Plex Mono through `AppSpec`, ADR-0026) | gallery "Typography" | Design |
| 4 | Spacing 4 px, radius 4/6/8/12 (W:20) | **Met** (`space`, `radius`) | gallery "Spacing, radius" | Design |
| 5 | Density modes (W:20) | **Met**. Compact/comfortable (row 28/34, gap 4/8, pad 12/16) apply to the thread row, bubble, composer, inspector tab, chip, banner, and status bar. **T19:** Settings has `settings-density` (Comfortable/Compact), saved in device preferences (`compact=`) | test `compact_density_makes_thread_rows_shorter`; T19 `t19_settings_switch_contrast_and_density_and_save_them` (`apps/desktop/src/shell/tests_t19.rs`); gallery-dark-compact | Design (crate); TL covering for Dev-7 (app, done) |
| 6 | Lucide icons (W:20) | **Met**. 37 Lucide icons v0.468.0 (ISC, LICENSE included). `Icon` and `IconButton` require an accessible name and tooltip. **T19:** The title bar (⌘K, Inspector, Settings), rail, sidebar (Create group, New thread), composer (Attach, Send, Stop), inspector (Close, Copy), and bot hover actions (Copy, Retry, Inspect) all use `IconButton`. The shell no longer has ASCII or emoji text buttons. **T20:** ⌘K/Inspector/Settings move to the content panel header. Create group/New thread become rows with an icon and label. Send (Primary) has an emerald background | `icons.rs`, test `bundled_lucide_icons_*`; T19 `t19_titlebar_actions_are_named_icon_buttons`, `t19_sidebar_uses_kit_rows_and_icon_actions`, `t19_composer_toolbar_is_icon_buttons_with_names_and_focus_ring`, `t19_bot_hover_actions_copy_inspect_and_retry_only_when_failed`; screenshots in `evidence/T19-app-design-system/` | Design; TL covering for Dev-7 (app, done) |
| 7 | Keyboard/a11y (W:20) | **Partial**. Focus ring token (2 pt, 3 pt in HC), icon buttons with names, tooltips, touch targets ≥28 pt, and Tab stops. **T19:** The Tab order sidebar → tab header → message list → composer → inspector was checked headlessly. The composer, tab header, sidebar row, and resize handle use the focus ring token. Real screen reader and IME behavior **remain untested** | tests `icon_button_has_accessible_name…`, `focus_ring_has_non_text_contrast…`; T19 `t19_tab_order_reaches_header_tabs_between_sidebar_and_messages` | Design (crate); TL covering for Dev-7 (app); manual VoiceOver check pending |
| 8 | Reduced motion (W:20) | **Met** in the crate: `Appearance::reduce_motion` flag, static `Spinner`, `Theme::motion/animate`. **T19:** The app builds the theme from `cx.is_reduced_motion()`. Settings makes the state explicit. Toggling the macOS setting on a real window remains untested | test `spinner_loops_normally_and_is_static…`; T19 `t19_reduced_motion_follows_the_system` (headless `set_system_reduced_motion`) | Design; TL covering for Dev-7 (app, headless check complete) |
| 9 | High contrast (inferred from a11y) | **Met**. The `HC_DARK`/`HC_LIGHT` palettes meet AAA ≥7:1 for text and borders and ≥3:1 for focus. **T19:** The `settings-contrast` switch in Settings saves preferences (`high_contrast=`) and changes the shell colors immediately | test `high_contrast_is_aaa_and_focus_ring_is_visible_everywhere`; T19 `t19_settings_switch_contrast_and_density_and_save_them`; `hc-*.png` screenshots in `evidence/T19-app-design-system/` | Design; TL covering for Dev-7 (app, done) |
| 10 | Shared design-system gallery (W:20) | **Met**. `cargo run -p emza-design-system --example gallery [-- --snap f.png --theme dark\|light --size WxH]`, `EMZA_GALLERY_CONTRAST/DENSITY/REDUCED` environment variables, and switches on the page | test `gallery_renders_in_all_16_appearances…` | Design |
| 11 | Shared sidebar/titlebar/toolbar/tab/split/menu/dialog/toast/text input (W:22, W:24) | **Partial**. **T19 shell usage:** `kit::titlebar`, `SidebarRow`/`SidebarHeader` (Inbox/My Work/Calendar, Settings, group header, palette rows), `SegmentedControl` as tabs (thread header and Settings), `Switch`, and kit `Button` for text buttons. **Unused:** The `kit::sidebar` container (a single Tab stop + `focus_follows` breaks S2-3 and its `sidebar` key collides) and `kit::split_pane` (proportional and unmeasured on the first frame, while the inspector needs exact saved widths of 320–480 px). See section 4 for the rationale. **T20:** Removed `kit::titlebar` (the title bar strip is gone and the traffic lights are above the sidebar), replaced `SegmentedControl::as_tabs` with the design system's flat `TabBar` in the thread header, and removed the group `SidebarHeader` and Personal/Groups labels | `apps/desktop/src/shell/view.rs`, `shell/header.rs`, `sidebar/view.rs`; T19 tests in `apps/desktop/src/shell/tests_t19.rs` | Design (crate); TL covering for Dev-7 (app) |
| 12 | Sidebar rail, narrow single pane, breakpoints 1440/1100/800/560 (W:24) | **Met** since T11. `shell/layout.rs` (`BP_INSPECTOR_DOCK` 1100, `BP_RAIL` 800, `BP_SINGLE` 560), 48 px rail, drawer, and floating inspector below 1100. T19 switches the rail buttons to `IconButton` | tests `inspector_overlays_below_1100`, … in `shell/layout.rs`, `shell/tests.rs` | Dev-7 (T11); TL (T19) |
| 13 | Command palette ⌘K, ⌘P, ⌘N, ⌘, (W:22) | **Partial**. **T19:** ⌘K opens the palette (New thread, Settings, jump to ≤6 threads), ⌘N creates a thread, ⌘, opens Settings, and ⌘⇧I toggles the inspector. **⌘P remains unimplemented**. The palette has no search or filter field yet | T19 `t19_palette_switches_thread_and_cmd_n_creates`, `t19_inspector_toggle_button_and_shortcut_agree`; `*-palette-open.png` screenshots | TL covering for Dev-7 |
| 14 | Tabs Chat/Tasks/Changes/Artifacts/Members, Personal Inbox/My Work/Calendar (W:22) | **Shell only**. **T19:** The thread header has `Breadcrumb` and a list of 5 tabs. Chat is enabled and the other 4 are disabled with the tooltip "Not available in this version". The sidebar has disabled kit rows for Inbox/My Work/Calendar outside the Tab order. Content for the tabs beyond Chat is planned for a later slice | T19 `t19_thread_header_has_breadcrumb_and_chat_tab_only`, `t19_sidebar_uses_kit_rows_and_icon_actions` | TL covering for Dev-7 |
| 15 | Banners and explicit unknown states without fabricated numbers (W:22 + CLAUDE.md) | **Met** | gallery "Banners, status, unknown" | Design |

## 2. Decision: Retain the rev 2 palette

The original light values in `workspace.md:20` had the following contrast ratios on white (`#FFFFFF`): accent `#059669` **3.77:1**, danger `#EF4444` **3.76:1**, warning `#F59E0B` **2.15:1**, info `#60A5FA` **2.54:1**, and AI `#A78BFA` **2.72:1**. Ratios on elevated `#F0F1F3` were even lower (1.9–3.3). All fall below the AA threshold of 4.5:1 for text. In dark mode, danger `#EF4444` reaches 4.86 on the window background and fails at 3.82 on the elevated background. The original two dark background layers differ by 1.15:1, making them barely distinguishable and giving the interface a "flat" appearance.
Rev 2 keeps the Graphite/Emerald direction, meets AA 4.5:1 for all text on all 4 layers, and makes the layers easier to distinguish. The original colors remain suitable for **backgrounds/dots/large icons** only. The values changed within the existing design direction, so the decision is recorded here rather than in a separate ADR. **Reinstating the exact original hex values would require an ADR accepting an exception to WCAG AA.**
HC-light accent changed from `#005A3C` → `#004D33` because `#005A3C` reaches only 6.66:1 on the elevated layer (7:1 required).

## 3. App API

Import only from `emza_design_system`. Keep `rune-kit` out of the Cargo.toml files for `apps/*`.

```rust
use emza_design_system::{Appearance, Contrast, Density, Theme, icons, kit};
use emza_design_system::components::{Icon, IconButton, IconButtonStyle, Spinner};

// 1. Build the theme from settings (dark mode comes from the OS or a preference, and the other flags come from Settings).
let theme = Theme::from_appearance(
    Appearance::new(dark)                  // dark = s.dark(cx.system_dark()), as in the current shell
        .contrast(Contrast::High)            // Standard | High
        .density(Density::Compact)           // Comfortable | Compact
        .reduce_motion(cx.is_reduced_motion()),
);
// The existing Theme::new(dark) still works (Standard, Comfortable, motion enabled).

// 2. Icon button: an accessible name is required (argument 2) and generates a tooltip like "Name  ⌘K".
IconButton::new(&icons::SETTINGS, "Settings").shortcut("⌘,").view(&theme)
IconButton::new(&icons::PAPERCLIP, "Attach").disabled("Not available in this version").view(&theme)
IconButton::new(&icons::PANEL_RIGHT, "Inspector").pressed(open).view(&theme)
IconButton::new(&icons::ARROW_UP, "Send").style(IconButtonStyle::Primary).view(&theme)
Icon::new(&icons::TRIANGLE_ALERT).label("Warning").view(&theme)   // Meaningful icons need a label.
Icon::new(&icons::SEARCH).view(&theme)                              // Decorative icons are hidden from a11y.
Spinner::new().view(&theme)                                         // Static with reduced motion.

// 3. rune-kit through `kit` (built with theme.kit()):
kit::titlebar(&theme, cx.chrome_insets()).leading(..).trailing(..)   // Leave room for macOS window controls.
kit::sidebar(&theme)                                                 // SidebarRow/Section/Header
kit::split_pane(&theme, SplitAxis::Horizontal, 0.7, (main, inspector), "Inspector", (320.0, 280.0))
// Available: Toolbar, TabStrip/TabItem, SplitPane, Tooltip, Menu/MenuItem, Popover, Dialog,
//   Toast/ToastStack, TextInput/TextField/TextArea, Button, Badge, Switch, Select, SegmentedControl…
// Overlays (Tooltip/Menu/Popover/Dialog/Toast) return an inline trigger and push content to a root layer (see the rune-kit docs).

// 4. Use tokens in place of hard-coded values:
theme.metrics()       // row_height, gap, pad_x, msg_gap, header_height depend on density.
theme.focus_ring(el)  // Focus ring: 2 pt (3 pt in HC), `Palette.focus` color >= 3:1.
theme.motion(ms)      // 0 with reduced motion.
```

Existing components **retain their signatures**. Additions: `Theme.{contrast,density,reduce_motion,focus}`, `Palette.focus`, `icons::*`, `kit::*`. There are no breaking changes for Dev-7/Dev-8.

## 4. App requirements (Dev-7)

Status after T19 (TL covering for Dev-7, 2026-12-02):

1. Replace ASCII icons/characters in the shell with `IconButton`/`Icon`. Every icon-only button must have a `label`. **Done** (row 6). The inspector retains the status text "◐ Đang chạy". It is a status label, and the existing test asserts the literal text.
2. Build the `Theme` with `Appearance` and wire in `cx.is_reduced_motion()`. Add Settings controls for density and high contrast (defaults Comfortable/Standard). **Done** (rows 5, 8, 9). Since T22, the theme choice (Auto/Light/Dark) is also saved in device preferences (`theme=` in `shell-prefs.txt`) alongside density and contrast.
3. Replace custom layout with `kit::titlebar/sidebar/split_pane`. **Partial**. Kit rows and switches are in use. T19 used `kit::titlebar` and T20 removed it when the title bar strip went away (see the T20 update below). Two intentional exceptions (row 11):
   - `kit::sidebar` container: The sidebar keeps its own container because it already supports virtualization and S2-3 keyboard navigation with multiple Tab stops. The kit container has a single Tab stop with `focus_follows` and a conflicting `sidebar` key.
   - `kit::split_pane`: The inspector keeps its own pixel-based resize handle (defaults to 360, clamps to 320–480, saves the exact pixel width, and floats below 1100). `SplitPane` divides space proportionally and has no measured size on the first frame, so it cannot retain the saved pixel width. Adopting the kit requires `SplitPane` support for a fixed pixel size for one pane (a request for Design/Kit).
4. Check Tab order and the focus ring on a real display, and take `--snap` screenshots for HC + compact. **Partial**. Tab order was tested headlessly (`t19_tab_order_…`). The dark/light/HC `--snap` screenshots are in `evidence/T19-app-design-system/`. Keyboard testing in a real window and compact screenshots of the app are still pending.

Minimal changes in `crates/design-system` for T19 (required for the app to work correctly, with existing signatures preserved):

- `src/kit.rs:12` adds `pub use rune_kit::State as KitState;` so the app can set tabs to "disabled" through `SegmentedControl::segment_state` without depending on `rune-kit` directly.
- `src/components/icon.rs:138` `IconButton::view` calls `b.disabled(self.disabled.is_some())` before building. Previously, a button with a disabled reason still rendered as enabled and only the tooltip differed. The kit now dims it (opacity 0.5) and removes it from the Tab order.

T20 update (TL, 2026-12-02, UI refinements based on the opencode demo, with minimal changes and existing signatures preserved):

- New tokens in the `size` module of `src/lib.rs`: `USER_BUBBLE` 560 (maximum user bubble width), `TAB_INDICATOR` 2 (selected tab underline), `CAPTION_ICON` 12 (icons in caption rows: the "Used N tools" chevron and the thread status indicator), `PANEL_INSET` 8 (distance from the window edge to the content panel). The `Fonts` sizes stay the same: reading 14/22, UI 13/20, caption 11/16 (test `t20_type_scale_reading_ui_caption`).
- `components/tab_bar.rs` (new) `TabBar`: Flat text tabs with an accent underline on the selected tab, 0.5 opacity and a tooltip explaining why a tab is disabled, roles `tablist`/`tab`, and key `segment{i}` as in T19. Replaces `kit::SegmentedControl::as_tabs` in the thread header (Settings still uses `SegmentedControl`).
- `components/breadcrumb.rs`: Adds `crumb(&theme)` (only avatar + project / title, with the note omitted) for the panel header alongside tabs and buttons.
- `components/icon.rs`: `IconButtonStyle::Primary` uses `theme.accent` (emerald) for the background and `accent_fg` for text, resolving the Primary color question in section 5.
- `components/thread_row.rs`: Metadata (pin, reply count, completion indicator, time) is hidden at rest and visible on hover or when the row is selected (`hover_group` + `group_opacity`). Removes the count `Badge` and retains the spinner, error indicator, and unread dot.
- `components/message_bubble.rs`: User bubble `max_w(USER_BUBBLE)`. `components/composer_frame.rs`: Padding changes from LG to MD/SM.
- The app no longer uses `kit::titlebar`. T20 removes the title bar strip and places macOS window controls above the sidebar (`Titlebar::new(TITLEBAR_H).traffic_lights(..)`). The panel header reserves space based on `cx.chrome_insets()`.

T21 update (TL, 2026-12-02, control styling pass 3 based on the owner's screenshots and Rune demos `opencode/session-bottom.png` and `settings-light.png`, with minimal changes and existing signatures preserved):

- `theme.rs`: `Theme::field()` (input fill = `layer_01`, flat like the panel), `Theme::hairline()` (1 pt `border_base` border, with HC retaining a `border` border of thickness `border_width()`), `Theme::muted_control()` (neutral `layer_02` fill + `text_secondary` ink for unavailable controls, **removed in Batch 13**, see the end of this file).
- `kit.rs`:
  - re-export `rune_kit::popover`.
  - `popover_surface(theme, content)` = `popover::raised(.., radius::LG)` with an HC border. Used for Settings and ⌘K.
  - `segmented(theme)`: height 28, padding_x 12, radius `MD`, inset 2. Track/pill contrast follows the theme.
  - `switch(theme)`: Flat, with sheen and knob depth disabled. The off track has a `border_strong` border. The knob is white in both of the 2 themes because the kit palette uses the text color for the knob, making it black in light mode.
- `lib.rs` module `size`: `POPOVER` 320 (width of a Settings-style popover anchored below the button).
- `components/composer_frame.rs`: `field()` fill, `hairline()` border (uses the focus color when focused), radius `XXL` 16, no shadow.
- `components/unknown.rs`: `UnknownValue::caption_chip(theme, name)`. Chip occupying 1 line in secondary caption text ("Context: Unknown") with the reason in a tooltip. Removes the ⓘ glyph that was misaligned with the baseline. (**Batch 15:** Muted Vietnamese text meaning "Context: unknown", with no background. See the end of this file.)
- `components/status_bar.rs`: Draws the `FOLDER` glyph (key `status-folder`) before the caption, inset by the panel padding.
- `components/icon.rs`:
  - Disabled `IconButtonStyle::Primary` uses `muted_control()` with no sheen, shadow, or dimming. Emerald applies only when enabled. (**Reversed in Batch 13**: now uses a subdued accent.)
  - Ghost glyph uses `text_secondary` in place of the kit's `icon_muted`.
  - Disabled Ghost skips the kit's 50% dimming and suppresses hover/press overlays. It retains `El::disabled`, stays out of the focus order, and shows the reason in a tooltip.
  - T19's note that the "kit dims disabled controls to 0.5" now applies only to Neutral.
- Regenerates `icons.rs` with stroke 1.5 (`scripts/gen-lucide-icons.py` `STROKE`) and adds `FOLDER` (`assets/lucide/folder.svg`).

T22 update (TL, 2026-12-02, Settings becomes its own screen based on the Rune demo `examples/settings` and `settings-light.png`, with minimal changes and existing signatures preserved):

- `lib.rs` module `size`: `SETTINGS_COLUMN` 640 (maximum width of the centered Settings content column), `SETTING_ROW` 44 / `SETTING_ROW_COMPACT` 36 (setting row height by density). `POPOVER` remains available for other anchored popovers. Settings no longer uses it.
- `theme.rs`: `Theme::grouped()` returns `(page, card)`. Light uses a `sidebar` (gray) page and `window` (white) cards, as in the demo. Dark and HC use a `window` page and `surface` cards. `Theme::setting_row_height()` follows density.
- `kit.rs`: `settings_card(theme, rows)` uses card radius `XL` 12, `XS` padding, the card fill from `grouped()`, and a `hairline()` border (HC: `border` at 2 pt). Light adds a subtle 1 pt shadow (`CARD_SHADOW_ALPHA` 0.06, alpha of `black` in the kit). A hairline between rows is inset by `MD` on both sides, uses key `sep{i}`, and is hidden from a11y.
- Regenerates `icons.rs` and adds `CHEVRON_LEFT` (`assets/lucide/chevron-left.svg`, Lucide path `m15 18-6-6 6-6`) for the Back button.
- App: No new hex or pixel values in the view. `apps/desktop/src/shell/settings.rs` uses only `space`, `radius`, `size`, `Theme`, and `kit`.

T23 update (TL, 2026-12-02, sidebar dialogs follow Rune Kit `Dialog`/`Menu` presets, with minimal changes and existing signatures preserved):

- `lib.rs` module `size`:
  - `DIALOG` 400: Maximum width for forms and confirmation dialogs, based on `dialog_fit` in the kit gallery.
  - `PALETTE` 420: Width of the ⌘K palette, replacing the pixel value in `overlay_box` (closes T21-F01).
- `kit.rs`:
  - Re-export `root` to mount the overlay layer at the window root.
  - `overlay(theme)`: Kit for dialogs and menus. `text_muted` uses Emza's `text_secondary`. In HC, adds a 2 pt inset `border` ring to `elevation.overlay` and `elevation.floating` because the kit only draws a shadow and the panel edges disappear against the dimmed background.
  - `dialog(key, title)`: `Dialog::new(..).width(size::DIALOG).fit()`.
  - `dialog_body(children)`: key `fields`, `px(LG)`, `gap(SM)`.
  - `dialog_actions(children)`: key `actions`, `padding(LG)`, `gap(SM)`, `justify_end`.
  - `primary(theme, enabled)`: Kit Submit uses the accent color when enabled. Disabled uses a flat `muted_control` background with no sheen, shadow, hover, or press effect (**Batch 13** uses a subdued accent `PRIMARY_DISABLED_ALPHA` and removes `muted_control`).
  - `primary_button(theme, label, enabled)`: `Button` Submit `Large` + focus ring. When enabled it uses `press_on_return`. When disabled, `disabled(true)` takes it out of the Tab order.
  - `dialog_button(theme, label, variant)`: Ghost for Cancel, Danger for delete confirmation, both the same size.
- `components/icon.rs`: Primary `IconButton` uses `kit::primary`, shared with the dialog's primary button. Send looks the same as before, and T20/T21 tests pass.
- App: No new hex or pixel values in the view. `apps/desktop/src/sidebar/view.rs` uses only `space`, `size`, `Theme`, and the presets above.
  - Point (120, 444) appears only in the `EMZA_DEV_DIALOG=menu` debug hook (`slice_playback.rs`).
- Intentional deviations from the T23 spec (review T23-F02, F03):
  - Dialog descriptions use the kit's description style (UI 13/20), since the kit does not allow changing the description font to caption.
  - The title follows the kit default.

Open requests for Design (slice 1 can proceed): `AT_SIGN` icon if the composer needs an `@` mention button, pixel sizing for `SplitPane` (item 3), and the Primary color decision for `IconButton` (section 5).

## 5. Pending implementation or verification

- Inter/JetBrains Mono had yet to be bundled (row 3).
- ~~`IconButtonStyle::Primary` does not use emerald~~: T20 changed the Primary background to `accent` (emerald) at the PO's request.
- ⌘P is unimplemented. The ⌘K palette has no search/filter field and lists up to 6 threads.
- ~~Project switcher yet to be rendered~~: **Batch 14.2** renders it when the daemon supports projects (contract 11), see the end of this file. Older daemons still show the project as a heading, with no placeholder dropdown.
- The composer has no `@` mention button yet (missing icon, outside slice 1 scope). The Attach button is present but disabled.
- The inspector has yet to adopt `kit::split_pane`, and the sidebar has yet to adopt the `kit::sidebar` container (section 4, item 3).
- Reduced motion was tested headlessly via `set_system_reduced_motion`. Toggling the macOS setting in a real window remains untested.
- Screen reader (VoiceOver) and real IME checks are still pending. Only the headless a11y tree was checked (role, label, focusability, and Tab order).
- App and gallery screenshots use `--snap` (Rune's offscreen renderer). The dev machine lacked Screen Recording permission for actual window captures.
- The fixture screen (offline, with no chat) still shows "Message composition will be available in the next step" in the composer slot. Chat/live mode shows the working composer.
- The native title bar area (`TITLEBAR_H` = `PANEL_INSET` + `HEADER`) stays fixed at both densities because the native title bar is set at startup.
- T20: The traffic light position remains untested in a real window (headless inset = 0). In rail mode (< 800) the traffic lights overlap the upper left corner of the panel border.
- T21: The dark popover (`surface_raised`) is only slightly lighter than the window background and is set apart primarily by its thin border + shadow. It has yet to be viewed in a real compositor.
- T21: `overlay_box` (⌘K palette) still has existing pixel values (`420`, `32`, `200`, `64` in `apps/desktop/src/shell/view.rs`) that have yet to become tokens.
- T22: The Settings screen (route, focus, theme persistence, layout) was checked only headlessly and with offscreen `--snap` screenshots. Testing in a real macOS window, with a physical keyboard and with VoiceOver, remains pending.
- T22: The theme option label was shortened from "Follow system" to "Auto" (tooltip "Follow the system appearance") so the control fits at the minimum width of 420.
- T21: Disabled Ghost looks like enabled Ghost at rest. It has no hover or focus behavior, and its tooltip explains why it is disabled. Design confirmation is pending.

## T25 update (TL, 2026-12-02): Shell, sidebar, and header use the kit
- `kit::frame(&Theme) -> Kit`: Preset for building `SplitView`. `bg_deep` = Emza's sidebar background, `bg_base` = the window background, `border_muted` = the Emza border color, `radius.lg` = `radius::XL`. The card border remains 1 pt (hard-coded in the kit). HC retains its color and loses the 2 pt thickness (T25-F04).
- Removes `components::TabBar` and `size::TAB_INDICATOR`. The thread header tabs use `SegmentedControl::as_tabs` (key `segment{i}` retained). Row 11 above (T19/T20) reflects the state before T25. The app now uses `kit::Sidebar` and `SplitView` (ADR-0017 reverses T19's decision to omit `kit::sidebar` and accepts the one-Tab-stop keyboard model, see T25 in `review.md`).
- The kit toolbar is 48 pt (T20 used 44, and `workspace.md` said "Header 44"). T25 settled on 48 (provisional decision on 2026-12-02, pending Design review of the screenshots). `workspace.md` and `size::HEADER` were updated.

## Batch 13: UI revisions after the owner reviewed the app on a 1x display (2026-12-03, TL, branch `m2/polish`)

The owner opened the light theme on a 1920×1080 1x display and described the text and styling as "plasticky and rough". The Batch 13 decision file records the diagnosis and changes. Before/after screenshots are in `docs/delivery/runs/M2/evidence/ui-polish/`.

**Reversed decisions (owner approved):**
- **Disabled primary buttons now use a subdued accent background in place of gray.** T21 (Send) and T23 (primary dialog button) specified "muted, not a dimmed accent": a gray `Theme::muted_control()` background with secondary text. Beside the bold black "Cancel" label, the disabled primary button looked weaker than the secondary button. `kit::primary(theme, false)` now uses the accent at `kit::PRIMARY_DISABLED_ALPHA` (0,38), with the same `accent_fg` text. Sheen, shadow, hover, and press effects remain off, and the button stays `disabled`. `Theme::muted_control()` was removed because it had no callers. The change applies to every dialog and the composer Send button (both use `kit::primary`).
- **"Cancel" now uses the kit's secondary button (`ButtonVariant::Neutral`, with a background and border) in place of `Ghost` (plain text).** `kit::dialog_button`.
- **Caption 11 → 12 pt, line height 16** (`Fonts.caption`, `caption_medium`, `theme::CAPTION_SIZE`). Only Emza text changes. Small text inside kit controls still follows the kit.

**New changes:**
- **Lighter scrim:** The kit applies 30 % black to every theme, making the entire window gray. `kit::overlay` sets `c.scrim` to 12 % in light, 30 % in dark, and 45 % in high contrast (`kit::scrim_alpha`). Applies to dialogs, the ⌘K palette, the "Stop and send" prompt, and toasts (all share `kit::overlay`).
- **Light dialogs use the white window background** (the kit's `layer_01` is blue-gray) and a thin 1 pt `border` (HC retains the 2 pt ring). Dark dialogs retain the kit layer.
- **Footer (`StatusBar`):** When `left` is empty, the folder and name are omitted. The connection status uses a dot and text in place of the gray `Badge`.
- **Removes Inbox, My Work, and Calendar** from the sidebar (English placeholders with no functionality behind them).

**Pending work and observations:** Text at 1x is still softer than at 2x because Rune renders it like CoreText. The font and text renderer were left unchanged. The light composer frame background (kit `layer_01`) still has a slight blue tint. Only the dialog background changed.
- **Dialog borders now render with their intended color:** `Kit::ring` (kit) recolors every unblurred shadow to `border_base` at 10 %, so the HC 2 pt ring (T23) and the new 1 pt border both rendered as `#0000001a`. `kit::overlay` sets `ring = None` (the kit retains its separate blurred shadow). The `dialog-*` element tree in `ui-polish/after/` shows the actual color. Scrim and disabled primary alpha values go through `Kit::alpha` (the window blends in linear light and recomputes the color against the background).


## Batch 15: A "native" interface like Rune's opencode demo (2026-12-03, TL, branch `m2/shell-native`)

The owner compared the app with Rune's `demo/opencode` (`home.png`, `session-top.png`, `session-light.png`, `sidebar-status.png`) and found it did not feel "native" yet. See the Batch 15 decision file for the changes and reasoning, and `docs/delivery/runs/M2/evidence/shell-native/compare/` for the before | after | demo screenshots.

**Sidebar**
- Removes the bordered search field and its `Workspace::search`, `visible_indices`, `focus_search`, and "Find group…" palette command. The kit provides two navigation rows with icons: **Find** (`sidebar-find`, ⌘K, opens the ⌘K palette, which already lists and filters groups, and closes the drawer in a narrow window) and **New group**.
- Each group occupies **one row** with an initial badge (`Avatar::keyed(id)`), name, and unread dot on the right. Removes the folder icon, secondary line (most recent thread), and timestamp. The most recent thread, thread count, and activity are in the row's tooltip (`help`) and accessible name.
- **Badge colors:** `Avatar` has a `key` (the group ID, so renaming leaves the color unchanged) and 5 colors: `accent_text`, `info`, `ai`, `warning`, and a neutral color (`text_secondary`). It **excludes `danger`** because red badges look like errors and **excludes `success`** because it matches the first color, accent, in this theme. The tile uses the badge color at `TILE_ALPHA` (30 %), and **the initial uses the theme text color** (`theme.text`). Using the tile hue for the initial (the first version) reached only 4,1–4,4:1. Tests verify each color reaches ≥ 4,5:1 on window/sidebar/surface/elevated, initial text reaches ≥ 4,5:1 on every tile across all four backgrounds in light, dark, and high contrast (WCAG luminance with sRGB blending as in the kit), the five colors are distinct, and the color follows the key independently of the name.

**Header**
- One breadcrumb: `[badge] Project / Group / Thread [/ Subthread]`, with subdued "/" separators, a bold final step (`ui_medium`), and earlier steps as muted ghost buttons. The accessible name still reads the entire path, starting with the project ("Emza › Group › Thread"). Every step can shrink and truncate with "…" (button labels use `label_with`), keeping ⌘K / Inspector / Settings in the header at a window width of 420 pt.
- **Removes the Chat / Tasks / Changes / Artifacts / Members tab bar** and its separate row in narrow panels (`header::TABS`, `tabs()`, `TABS_INLINE_MIN`, `on_thread`). Chat was the only working tab. The other four were placeholders. They will return with their corresponding screens. Esc, ⌘[, and the `nav-back` icon button still navigate back.

**Feed and thread**
- Each feed thread is one borderless row: a medium-weight title, subdued counts immediately after it ("2 replies · 1 subthread", hiding counts of 0), "replying" when applicable, and a relative timestamp on the right ("3 hours ago", "yesterday", `workspace::time::ago`). A date label ("Today", "Yesterday", `dd-mm-yyyy`, `day_label`) is **a separate virtual row** (`row-day-{id}`, fixed padding) above the first thread created on each day. Thread row heights stay the same when an older page is inserted at the top. The order remains oldest at the top, anchored to the bottom. The timestamp on the right is the last activity time, falling back to creation time. `shell::tick_times` rebuilds the view when the clock minute changes (only when a view with timestamps is visible) and requests a poll wake-up just after the next minute starts (no timer thread) to keep relative times current.
- Subthreads inline in chat are link rows: `surface` background + thin border, "↳" (new Lucide `corner-down-right`), title, subdued counts, and a "›" chevron on the right. Each remains one Tab stop and opens with Enter, Space, or a click.
- Bot messages use a subdued "Leader · 09:00" line (caption, secondary) without an avatar block. The group's accessible name remains "Leader, 09:00". "Used N tools" is subdued, and its chevron is always visible (the kit shows the arrow only on hover). Run metadata aligns with the text (`FOOTER_OUTDENT` compensates for kit button padding) and is subdued.
- **Copy:** "(observed)" → the Vietnamese equivalent of "(measured)" (`UnknownValue::display`, including in the inspector). The "Context: Unknown" chip becomes subdued Vietnamese text meaning "Context: unknown" (`UnknownValue::caption_chip` / `display_vi`, with the reason in a tooltip and no background or number). **The Unknown rule still holds:** Missing values use text and are never represented by 0, "—", or a percentage. Outside the composer chip, the footer and inspector still say "Unknown" (from `UNKNOWN_TEXT`, see the risk in the review).

**Out of scope:** Home screen, model/mode selector, font changes, rune-kit patches, and theme rule changes. (Batch 19 revised the font non-goal: Rune's OpenCode theme supplies InterVariable and IBM Plex Mono, ADR-0026.)

## Batch 14.2: Project switcher (2026-12-03, TL, branch `m2/shell-native`)

Contract 11 (ADR-0024): project → group → thread → subthread hierarchy. The first sidebar row becomes the **project switcher**. Before | after | demo screenshots are in `docs/delivery/runs/M2/evidence/project-ui/compare/` (opencode has no project switcher, so the comparison uses the surrounding sidebar rows).

- **Button + menu** (`workspace/projects.rs`): `[badge] Project ▾` is a ghost `Button` (`label_with`: badge by ID, name truncated with "…", chevron) that opens a `kit::Menu` in the window's root overlay. There is one row per project (badge, name, "N groups", ✓ for the open project), a divider, and "New project" (+ icon). Enter on the button opens the menu and focuses the open project. ↓/↑ move, Enter selects, and Esc closes the menu and returns focus to the button (handled by the kit). Keys: `sidebar-project`, `project-menu`, `project-{id}`, `project-new`.
- **"New project"** is a `kit::Dialog` with one required name field (same framework as New group/New thread: `Dialog::NewProject`, `Request::Project`, `ticket`). Creation switches to the new, empty project ("No groups yet"). If the name is rejected, the dialog shows a dedicated message ("Invalid project name…") and keeps the entered text.
- **The sidebar lists groups only for the open project** (`list_groups_in`). "New group" creates a group there (`create_group_in`), and the breadcrumb starts with the project. Groups from the project just left stay in `group_cache` and reappear immediately upon returning while the daemon refreshes the list. Replies for a project that is no longer open are discarded.
- **Remember the project:** `Prefs::last_project` (one `last_project=<id>` line, only if the ID is printable ASCII with no spaces and ≤ 128 bytes). Validated against the list at startup, falling back to the most recently active project if the ID is gone.
- **Older daemons** (without `project.*` support): `project.list` is rejected. **The switcher is absent**, and the sidebar lists and creates groups as before without calling `*_in` (ADR section 11: `create_group_in` on an older daemon actually creates a group without a project).
- **Stale cursor** ("invalid cursor") on a later project or group page: relist from the first page once.
- In narrow windows the switcher sits inside the drawer and the menu opens above the drawer. Selecting a project leaves the drawer open so a group can be selected next. Esc closes the menu before the drawer. The collapsed sidebar rail has no switcher. Expand the sidebar to change projects.
- No global menu shortcut was added. The kit has no shortcut pattern for a `Menu` trigger beyond Enter/Space on the button.
- Dev settings (`EMZA_DEV_PROJECT_MENU`, `EMZA_DEV_PROJECT=second`, `EMZA_DEV_DIALOG=project`) are for screenshots only.

**Batch 14.3 (UI): "Rename project"** (T36, same day, at the parent session's request once `project.rename` was typed). The last item in the project menu (icon `square-pen`, key `project-rename`) opens the same `kit::Dialog` with the current name selected so typing replaces it. Enter calls `Client::rename_project`. The reply updates the name in the button, menu, and breadcrumb (`last_activity_at` stays unchanged because a rename does not count as activity). A blank name is not submitted. An unchanged name closes the dialog without submitting. Rejections have separate messages: invalid name, project gone ("This project no longer exists", and the project list refreshes), or daemon without rename support ("The runtime does not support renaming projects yet. Update the runtime."). The dialog keeps the entered text. Timeouts work as for creation. Fixture mode renames in place. Screenshot hook: `EMZA_DEV_DIALOG=rename-project`.

## Batch 16: "New thread" button and composer (2026-12-03, TL, branch `m2/composer-polish`)

The owner opened the app (integrated build `96b091e`, empty group feed, light theme, 1x display): "The new thread button looks a little rough, and the composer feels empty without attachment controls." Before | after | demo screenshots (`home.png`, `session-bottom.png`, `session-light.png`) are in `docs/delivery/runs/M2/evidence/composer-polish/compare/`.

- **"New thread" is a lightweight action** like "New session" in the demo (`slice_ui::action_button`, Large kit `Button` with `GhostMuted`). It has a `SQUARE_PEN` icon + label, muted ink, no border or shadow, and a background only on hover or press. It is 28 pt high like `IconButton`, has the accessible name "New thread", the tooltip "New thread  ⌘N", and the Emza focus ring. It stays in the same place on the feed toolbar. The thread toolbar's "Subthread" uses the same style (+ icon). The default kit `Button` with `Neutral` previously used a background and border that made it look heavy.
- **One toolbar for both composers** (`components/composer_toolbar.rs`, `ComposerToolbar`): "Attach" (disabled, "Not available in this version", outside the Tab order), a context line **only where runs are supported** (the thread composer), a spacer, and an action (Send, or Stop during a run). Stable keys: `composer-toolbar`, `composer-attach`, `composer-send`. The feed composer previously had only a send button (keys `feed-composer-toolbar`/`feed-composer-send`, since removed). It has **no** mode, model, or reasoning-level picker (M3, no hard-coded provider/model). The test checks for the absence of that copy.
- **The light composer uses the panel's white fill** (`Theme::field`: standard light → `window`, dark and high contrast retain `layer_01`). The light theme's `layer_01` is blue-gray. The thin `hairline` border stays the same.
- **The disabled Send icon button is a subdued neutral tile with a subdued arrow** like `session-bottom.png` (`kit::quiet_primary`: tile at 8 % and arrow at 60 % of the secondary ink, with no sheen/shadow/hover/press). **Partially reverses the Batch 13 decision** ("primary buttons always use the accent, subdued when disabled") only for the Send icon button. The dialog's text primary button retains a subdued accent (`kit::primary_button`) because it sits next to "Cancel". Enabled Send still uses the accent.
- Padding and spacing were measured against the demo again (placeholder ~22 pt from the top edge, toolbar ~17 pt from the bottom edge measured to its center). They already matched and stayed the same.

## Batch 19: Rune's OpenCode theme as the foundation (spike, 2026-12-03, TL, branch `m2/composer-polish`)

The owner asked, "It really does look rough, doesn't it? Are we using Rune yet?" The cause was in the tokens: Emza built its kit from three seed colors, while the demo used the `rune-theme-opencode` theme crate. See [ADR-0026](../adr/ADR-0026-opencode-theme-as-ui-base.md) and before | after | demo screenshots in `docs/delivery/runs/M2/evidence/opencode-theme/compare/`.

- The standard `Theme::kit()` comes from `rune_theme_opencode::kit(dark)` with Emza's focus ring color. High contrast is still built from seed colors.
- The standard `Palette` is derived from the theme (`opencode.rs`): `window`=`bg_base`, `sidebar`=`bg_deep`, `surface`=`layer_01`, `elevated`=`layer_02`, with text and status colors coming from tokens. When text falls short of 4.5:1 on any layer, use the old Emza color (`SEED_DARK`, `SEED_LIGHT`). This applies to warning and success on light backgrounds.
- `success` is a separate token (the "Connected" dot is green) because the theme accent is blue.
- Font: InterVariable and IBM Plex Mono through `AppSpec` (`emza_design_system::{FONTS, FAMILIES}`).
- Initial badges use the theme's `avatar-*` tokens (6 tints). High contrast keeps the derived palette.
- The token-only changes in 17.1 (composer fill, Send button color, bubble fill, composer shadow) were dropped so the theme determines them. The layout portion of 17.1 follows spike approval.
- Batch 16 note update: The light composer still uses the panel's white background (`Theme::field`), but the light theme's `layer_01` is now `#fafafa` instead of blue-gray.
