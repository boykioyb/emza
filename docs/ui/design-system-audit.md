# Design system audit (M2-T18, Design, 2026-12-02)

Source of requirements: `docs/ui/workspace.md` section "Workspace and design system" (lines 19–20, 22, 24; referred to as `W:20` etc. in the table) and the owner's remark: "The interface still does not meet the UI design system requirements".
Owners: **Design** = `crates/design-system`, docs; **Dev-7/Dev-8** = `apps/desktop` (reusing the API in section "API for the app").
Screenshot evidence: `docs/delivery/runs/M2/evidence/T18-design-system/gallery-{dark,light,hc-dark,dark-compact}.png`; app after T19: `docs/delivery/runs/M2/evidence/T19-app-design-system/` (dark/light/HC × idle shell, answered chat, inspector open, ⌘K open).
T19 update (TL standing in for Dev-7, 2026-12-02): rows 5–9, 11–14 and sections 4, 5.
T24 update (2026-12-02): per ADR-0017, any component the Rune kit already has must use the kit; hand-drawn components in this file are debt, removed in slices T25–T31. The current list and status are in `docs/ui/rune-kit-gap-audit.md`; kit reference in `docs/ui/rune-kit-catalog.md`.

## 1. Requirements table

| # | Requirement (source) | Status | Evidence | Owner |
|---|---|---|---|---|
| 1 | Graphite/Emerald, dark + light (W:20) | **Done** (rev 2, see the decision in section 2) | `lib.rs` DARK/LIGHT; gallery-dark/light | Design |
| 2 | Status colours warning/danger/info/AI (W:20) | **Done**, adjusted to meet AA | test `all_text_tokens_meet_aa_on_all_layers` | Design |
| 3 | Typography Inter/JetBrains Mono, Vietnamese/Japanese fallback (W:20) | **Partial**: uses the Rune Kit fonts (`Theme::fonts()`), mono + CJK render correctly in the gallery; Inter not bundled yet (Lô 19: loads the OpenCode theme's InterVariable and IBM Plex Mono through `AppSpec`, ADR-0026) | gallery "Typography" | Design |
| 4 | 4 px spacing, radius 4/6/8/12 (W:20) | **Done** (`space`, `radius`) | gallery "Spacing, radius" | Design |
| 5 | Density modes (W:20) | **Done** compact/comfortable (row 28/34, gap 4/8, pad 12/16) applied to thread rows, bubbles, composer, inspector tabs, chips, banners, status bar. **T19:** Settings has `settings-density` (Comfortable/Compact), saved in device prefs (`compact=`) | test `compact_density_makes_thread_rows_shorter`; T19 `t19_settings_switch_contrast_and_density_and_save_them` (`apps/desktop/src/shell/tests_t19.rs`); gallery-dark-compact | Design (crate); TL for Dev-7 (app, done) |
| 6 | Lucide icons (W:20) | **Done**: 37 Lucide v0.468.0 icons (ISC, LICENSE included), `Icon`, `IconButton` requiring an accessible name + tooltip. **T19:** titlebar (⌘K, Inspector, Settings), rail, sidebar (Create group, New thread), composer (Attach, Send, Stop), inspector (Close, Copy), bot hover (Copy, Retry, Inspect) are all `IconButton`s; no ASCII/emoji text buttons remain in the shell. **T20:** ⌘K/Inspector/Settings moved into the content panel header; Create group/New thread became icon+label rows; Send (Primary) has an emerald background | `icons.rs`, tests `bundled_lucide_icons_*`; T19 `t19_titlebar_actions_are_named_icon_buttons`, `t19_sidebar_uses_kit_rows_and_icon_actions`, `t19_composer_toolbar_is_icon_buttons_with_names_and_focus_ring`, `t19_bot_hover_actions_copy_inspect_and_retry_only_when_failed`; screenshots `evidence/T19-app-design-system/` | Design; TL for Dev-7 (app, done) |
| 7 | Keyboard/a11y (W:20) | **Partial**: focus ring token (2 pt, 3 pt in HC), icon buttons with name + tooltip + hit area ≥28 pt, tab stops. **T19:** Tab order sidebar → header tabs → message list → composer → inspector checked headless; token focus ring on the composer, header tabs, sidebar rows, resize handle. A real screen reader and real IME are **not checked yet** | tests `icon_button_has_accessible_name…`, `focus_ring_has_non_text_contrast…`; T19 `t19_tab_order_reaches_header_tabs_between_sidebar_and_messages` | Design (crate); TL for Dev-7 (app); manual VoiceOver check outstanding |
| 8 | Reduced motion (W:20) | **Done** in the crate: `Appearance::reduce_motion` flag, static `Spinner`, `Theme::motion/animate`. **T19:** the app builds the theme from `cx.is_reduced_motion()`; Settings states it clearly. Toggling the macOS setting on a real window not done yet | test `spinner_loops_normally_and_is_static…`; T19 `t19_reduced_motion_follows_the_system` (headless `set_system_reduced_motion`) | Design; TL for Dev-7 (app, done headless) |
| 9 | High contrast (derived from a11y) | **Done**: `HC_DARK`/`HC_LIGHT` palettes, AAA ≥7:1 for text and borders, focus ≥3:1. **T19:** `settings-contrast` switch in Settings, saved in prefs (`high_contrast=`), recolours the shell immediately | test `high_contrast_is_aaa_and_focus_ring_is_visible_everywhere`; T19 `t19_settings_switch_contrast_and_density_and_save_them`; screenshots `hc-*.png` in `evidence/T19-app-design-system/` | Design; TL for Dev-7 (app, done) |
| 10 | Shared design-system gallery (W:20) | **Done**: `cargo run -p emza-design-system --example gallery [-- --snap f.png --theme dark\|light --size WxH]`, env `EMZA_GALLERY_CONTRAST/DENSITY/REDUCED`, in-page switches | test `gallery_renders_in_all_16_appearances…` | Design |
| 11 | Shared sidebar/titlebar/toolbar/tab/split/menu/dialog/toast/text input (W:22, W:24) | **Partial**. **T19 uses in the shell:** `kit::titlebar`, `SidebarRow`/`SidebarHeader` (Inbox/My Work/Calendar, Settings, group headers, palette rows), `SegmentedControl` as tabs (thread header, Settings), `Switch`, kit `Button` for text buttons. **Not used:** the `kit::sidebar` container (one Tab stop + `focus_follows` breaks S2-3, clashes with the `sidebar` key) and `kit::split_pane` (ratio-based, not measured on the first frame; the inspector needs exact saved px 320–480). Reasons in section 4. **T20:** `kit::titlebar` dropped (no titlebar strip any more, traffic lights sit over the sidebar); the thread header tabs use the design system's flat `TabBar` instead of `SegmentedControl::as_tabs`; the group `SidebarHeader` and the Personal/Groups labels dropped | `apps/desktop/src/shell/view.rs`, `shell/header.rs`, `sidebar/view.rs`; T19 tests in `apps/desktop/src/shell/tests_t19.rs` | Design (crate); TL for Dev-7 (app) |
| 12 | Sidebar rail, narrow single pane, breakpoints 1440/1100/800/560 (W:24) | **Done** since T11: `shell/layout.rs` (`BP_INSPECTOR_DOCK` 1100, `BP_RAIL` 800, `BP_SINGLE` 560), 48 px rail, drawer, floating inspector below 1100. T19 switched the rail buttons to `IconButton` | tests `inspector_overlays_below_1100`, … in `shell/layout.rs`, `shell/tests.rs` | Dev-7 (T11); TL (T19) |
| 13 | Command palette ⌘K, ⌘P, ⌘N, ⌘, (W:22) | **Partial**. **T19:** ⌘K opens the palette (New thread, Settings, jump to ≤6 threads), ⌘N creates a thread, ⌘, opens Settings, ⌘⇧I toggles the inspector. **⌘P not done**; the palette has no search/filter box yet | T19 `t19_palette_switches_thread_and_cmd_n_creates`, `t19_inspector_toggle_button_and_shortcut_agree`; screenshots `*-palette-open.png` | TL for Dev-7 |
| 14 | Tabs Chat/Tasks/Changes/Artifacts/Members, Personal Inbox/My Work/Calendar (W:22) | **Done at the frame level**. **T19:** thread header = `Breadcrumb` + a 5-tab list, only Chat enabled, the other 4 disabled with the tooltip "Not in this version yet"; the sidebar has Inbox/My Work/Calendar as disabled kit rows (not Tab stops). The content of the tabs other than Chat is a later slice | T19 `t19_thread_header_has_breadcrumb_and_chat_tab_only`, `t19_sidebar_uses_kit_rows_and_icon_actions` | TL for Dev-7 |
| 15 | Banners, unknown status, no invented numbers (W:22 + CLAUDE.md) | **Done** | gallery "Banners, status, unknown" | Design |

## 2. Decision: keep palette rev 2, do not revert to the original values

The original values in `workspace.md:20` (light) measured on white `#FFFFFF`: accent `#059669` **3.77:1**, danger `#EF4444` **3.76:1**, warning `#F59E0B` **2.15:1**, info `#60A5FA` **2.54:1**, AI `#A78BFA` **2.72:1**; on elevated `#F0F1F3` even lower (1.9–3.3). All below AA 4.5:1 when used as text. Dark: danger `#EF4444` 4.86 on window but 3.82 on elevated (fails). The two original dark background layers differ by 1.15:1, almost indistinguishable (the cause of the "flat" look).
Rev 2 keeps the Graphite/Emerald direction, meets AA 4.5:1 for all text on all 4 layers, and separates the layers more clearly. The original colours can still be used for **backgrounds/dots/large icons** (not text). This is a value adjustment, not a change of design direction; recorded here instead of a separate ADR. **If the owner wants the exact original hex values, an ADR accepting a WCAG AA exception is needed.**
Note: HC-light accent changed `#005A3C` → `#004D33` because `#005A3C` only reaches 6.66:1 on elevated (7:1 needed).

## 3. API for the app

Import only from `emza_design_system`. `apps/*` do not add `rune-kit` to Cargo.toml.

```rust
use emza_design_system::{Appearance, Contrast, Density, Theme, icons, kit};
use emza_design_system::components::{Icon, IconButton, IconButtonStyle, Spinner};

// 1. Build the theme from settings (dark from the OS/preference, the other flags from Settings).
let theme = Theme::from_appearance(
    Appearance::new(dark)                  // dark = s.dark(cx.system_dark()) as in the current shell
        .contrast(Contrast::High)            // Standard | High
        .density(Density::Compact)           // Comfortable | Compact
        .reduce_motion(cx.is_reduced_motion()),
);
// The old Theme::new(dark) still works (Standard, Comfortable, motion on).

// 2. Icon buttons: the accessible name is required (2nd argument), with an automatic "Name  ⌘K" tooltip.
IconButton::new(&icons::SETTINGS, "Settings").shortcut("⌘,").view(&theme)
IconButton::new(&icons::PAPERCLIP, "Attach").disabled("Not in this version yet").view(&theme)
IconButton::new(&icons::PANEL_RIGHT, "Inspector").pressed(open).view(&theme)
IconButton::new(&icons::ARROW_UP, "Send").style(IconButtonStyle::Primary).view(&theme)
Icon::new(&icons::TRIANGLE_ALERT).label("Warning").view(&theme)   // meaningful => has a label
Icon::new(&icons::SEARCH).view(&theme)                              // decorative => hidden from a11y
Spinner::new().view(&theme)                                         // static under reduced motion

// 3. rune-kit through `kit` (built with theme.kit()):
kit::titlebar(&theme, cx.chrome_insets()).leading(..).trailing(..)   // leaves room for the macOS window buttons
kit::sidebar(&theme)                                                 // SidebarRow/Section/Header
kit::split_pane(&theme, SplitAxis::Horizontal, 0.7, (main, inspector), "Inspector", (320.0, 280.0))
// Available: Toolbar, TabStrip/TabItem, SplitPane, Tooltip, Menu/MenuItem, Popover, Dialog,
//   Toast/ToastStack, TextInput/TextField/TextArea, Button, Badge, Switch, Select, SegmentedControl…
// Overlays (Tooltip/Menu/Popover/Dialog/Toast): return the trigger in place, push the content into a layer at the root (see the rune-kit docs).

// 4. Tokens instead of hardcoded numbers:
theme.metrics()       // row_height, gap, pad_x, msg_gap, header_height theo density
theme.focus_ring(el)  // 2 pt focus border (3 pt in HC), colour `Palette.focus` >= 3:1
theme.motion(ms)      // 0 khi reduced motion
```

Existing components **keep their signatures**. Added: `Theme.{contrast,density,reduce_motion,focus}`, `Palette.focus`, `icons::*`, `kit::*`. No breaking change for Dev-7/Dev-8.

## 4. Requirements from the app (Dev-7)

Status after T19 (TL standing in for Dev-7, 2026-12-02):

1. Replace icons/ASCII characters in the shell with `IconButton`/`Icon`; every icon-only button must have a `label`. **Done** (row 6). The status text "◐ Running" in the inspector is kept: it is a status label, not a button, and the existing tests assert it verbatim.
2. Build `Theme` with `Appearance` and wire `cx.is_reduced_motion()`; add Settings for density and high contrast (default Comfortable/Standard). **Done** (rows 5, 8, 9). Since T22, the theme choice (Auto/Light/Dark) is also saved in device prefs (`theme=` in `shell-prefs.txt`) together with density and contrast.
3. Use `kit::titlebar/sidebar/split_pane` instead of the hand-built layout. **Partial**: kit rows/switches are used; `kit::titlebar` used in T19, dropped in T20 (no titlebar strip any more, see the T20 addendum below). Two deliberate exceptions (row 11):
   - `kit::sidebar` container: the sidebar keeps its own container because it has virtualization + S2-3 keyboard navigation with many Tab stops; the kit container is a single Tab stop with `focus_follows` and clashes with the `sidebar` key.
   - `kit::split_pane`: the inspector keeps its own px handle (default 360, clamped 320–480, saved exactly in px, floating below 1100). `SplitPane` splits by ratio and has no measured size on the first frame, so it cannot keep the saved px width. Using the kit needs `SplitPane` to support a fixed px size for one pane (a request for Design/kit).
4. Check Tab order and focus ring on a real screen, take `--snap` for HC + compact. **Partial**: Tab order checked headless (`t19_tab_order_…`); dark/light/HC `--snap` screenshots in `evidence/T19-app-design-system/`. Not yet checked with a keyboard on a real window, compact not captured in the app.

Minimal changes in `crates/design-system` made by T19 (required for the app to work correctly; old signatures unchanged):

- `src/kit.rs:12` adds `pub use rune_kit::State as KitState;` so the app can mark tabs "disabled" for `SegmentedControl::segment_state` without depending on `rune-kit` directly.
- `src/components/icon.rs:138` `IconButton::view` calls `b.disabled(self.disabled.is_some())` before building. Previously a button with a disabled reason still rendered as enabled (only the tooltip differed); now the kit dims it (opacity 0.5) and removes it from the Tab order.

T20 addendum (TL, 2026-12-02, smoothing the UI after the opencode demo; minimal, old signatures unchanged):

- New tokens in `src/lib.rs` mod `size`: `USER_BUBBLE` 560 (max user bubble width), `TAB_INDICATOR` 2 (underline of the selected tab), `CAPTION_ICON` 12 (icons on caption rows: the "Used N tools" chevron, thread status marks), `PANEL_INSET` 8 (spacing from the window edge to the content panel). Font sizes keep `Fonts`: reading 14/22, ui 13/20, caption 11/16 (test `t20_type_scale_reading_ui_caption`).
- `components/tab_bar.rs` (new) `TabBar`: flat text tabs, accent underline on the selected tab, disabled tabs dimmed to 0.5 + reason tooltip, role `tablist`/`tab`, `segment{i}` keys kept as in T19. Replaces `kit::SegmentedControl::as_tabs` in the thread header (Settings still uses `SegmentedControl`).
- `components/breadcrumb.rs`: adds `crumb(&theme)` (only avatar + project / title, no note) to place in the panel header with tabs and buttons.
- `components/icon.rs`: `IconButtonStyle::Primary` fills with `theme.accent` (emerald), text `accent_fg`; closes the Primary colour question in section 5.
- `components/thread_row.rs`: meta (pin, reply count, done mark, time) hidden at rest, shown on hover or on the selected row (`hover_group` + `group_opacity`); the count `Badge` dropped; spinner, error mark and unread dot kept.
- `components/message_bubble.rs`: bubble user `max_w(USER_BUBBLE)`. `components/composer_frame.rs`: padding MD/SM thay LG.
- The app no longer uses `kit::titlebar`: T20 drops the titlebar strip, the macOS window buttons sit over the sidebar (`Titlebar::new(TITLEBAR_H).traffic_lights(..)`), the panel header leaves `cx.chrome_insets()` itself.

T21 addendum (TL, 2026-12-02, third control polish after the owner's screenshots and the Rune demo `opencode/session-bottom.png`, `settings-light.png`; minimal, old signatures unchanged):

- `theme.rs`: `Theme::field()` (input fill = `layer_01`, flat like the panel), `Theme::hairline()` (1 pt `border_base` border; HC keeps the `border` border with thickness `border_width()`), `Theme::muted_control()` (neutral `layer_02` fill + `text_secondary` ink for controls that cannot be used yet; **removed in Lô 13**, see the end of the file).
- `kit.rs`:
  - re-export `rune_kit::popover`.
  - `popover_surface(theme, content)` = `popover::raised(.., radius::LG)`, with an extra HC border. Used for Settings and ⌘K.
  - `segmented(theme)`: height 28, padding_x 12, radius `MD`, inset 2. Track/pill contrast follows the theme.
  - `switch(theme)`: flat (no sheen, no knob depth). The off track has a `border_strong` border. The knob is white in both themes, because the kit palette makes knob = text colour, which gives a black knob in light.
- `lib.rs` mod `size`: `POPOVER` 320 (width of a Settings-style popover anchored under a button).
- `components/composer_frame.rs`: `field()` fill, `hairline()` border (focus switches to the focus colour), radius `XXL` 16, no shadow.
- `components/unknown.rs`: `UnknownValue::caption_chip(theme, name)`. A one-line caption-size chip in the secondary colour ("Context: Unknown"), reason in a tooltip, the off-baseline ⓘ glyph dropped. (**Lô 15:** a dim text line with no background, "Context: unknown", see the end of the file.)
- `components/status_bar.rs`: `FOLDER` glyph (key `status-folder`) before the caption, offset from the edge by the panel padding.
- `components/icon.rs`:
  - `IconButtonStyle::Primary` when disabled uses `muted_control()`: no sheen, no shadow, no dimming. Emerald only when enabled. (**Reversed in Lô 13**: now a light accent.)
  - Ghost glyph = `text_secondary` instead of the kit's `icon_muted`.
  - Disabled Ghost is not dimmed 50% by the kit, hover/press overlays dropped. Still `El::disabled`, not focusable, reason tooltip.
  - Change from the T19 note "the kit dims disabled controls to 0.5": that now applies only to Neutral.
- `icons.rs` regenerated: stroke 1.5 (`scripts/gen-lucide-icons.py` `STROKE`), adds `FOLDER` (`assets/lucide/folder.svg`).

T22 addendum (TL, 2026-12-02, Settings becomes its own screen after the Rune demo `examples/settings`, `settings-light.png`; minimal, old signatures unchanged):

- `lib.rs` mod `size`: `SETTINGS_COLUMN` 640 (max content column of the Settings screen, centred), `SETTING_ROW` 44 / `SETTING_ROW_COMPACT` 36 (height of one setting row by density). `POPOVER` is kept for other anchored popovers; Settings no longer uses it.
- `theme.rs`: `Theme::grouped()` returns `(page, card)`. Light: `sidebar` page (grey) + `window` card (white), as in the demo. Dark and HC: `window` page + `surface` card. `Theme::setting_row_height()` follows density.
- `kit.rs`: `settings_card(theme, rows)` = card with radius `XL` 12, padding `XS`, the card fill from `grouped()`, `hairline()` border (HC: 2 pt `border` border). Light adds a very light 1 pt shadow (`CARD_SHADOW_ALPHA` 0.06, alpha of the kit's `black`). Rows are separated by hairlines inset by `MD` on both sides, key `sep{i}`, hidden from a11y.
- `icons.rs` regenerated, adds `CHEVRON_LEFT` (`assets/lucide/chevron-left.svg`, Lucide path `m15 18-6-6 6-6`) for the Back button.
- App: no new hex/px in views. `apps/desktop/src/shell/settings.rs` uses only `space`, `radius`, `size`, `Theme` and `kit`.

T23 addendum (TL, 2026-12-02, sidebar dialogs after the Rune kit `Dialog`/`Menu` presets; minimal, old signatures unchanged):

- `lib.rs` mod `size`:
  - `DIALOG` 400: max width of a form or confirmation dialog, following `dialog_fit` in the kit gallery.
  - `PALETTE` 420: width of the ⌘K palette, replacing the px number in `overlay_box` (closes T21-F01).
- `kit.rs`:
  - Re-exports `root`: mounts the overlay layer at the window root.
  - `overlay(theme)`: kit for dialogs and menus. `text_muted` = Emza's `text_secondary`. In HC, adds a 2 pt inset `border` ring to `elevation.overlay` and `elevation.floating`, because the kit only draws a shadow, so the panel loses its edge on the darkened background.
  - `dialog(key, title)`: `Dialog::new(..).width(size::DIALOG).fit()`.
  - `dialog_body(children)`: key `fields`, `px(LG)`, `gap(SM)`.
  - `dialog_actions(children)`: key `actions`, `padding(LG)`, `gap(SM)`, `justify_end`.
  - `primary(theme, enabled)`: kit Submit in the accent colour when enabled; when disabled a flat `muted_control` background with no sheen, shadow, hover or press (**Lô 13**: light accent `PRIMARY_DISABLED_ALPHA`, `muted_control` removed).
  - `primary_button(theme, label, enabled)`: `Button` Submit `Large` + focus ring. When enabled it has `press_on_return`; when disabled it is `disabled(true)` and leaves the Tab order.
  - `dialog_button(theme, label, variant)`: Ghost for Cancel, Danger for delete confirmation, same size.
- `components/icon.rs`: the Primary `IconButton` uses `kit::primary`, the same source as the dialog primary button. The Send button looks as before, T20/T21 tests green.
- App: no new hex/px in views. `apps/desktop/src/sidebar/view.rs` uses only `space`, `size`, `Theme` and the presets above.
  - The point (120, 444) exists only in the debug hook `EMZA_DEV_DIALOG=menu` (`slice_playback.rs`).
- Deliberate deviations from the T23 spec (review T23-F02, F03):
  - The dialog description uses the kit's description style (UI 13/20), not caption, because the kit does not allow changing the description font.
  - The title follows the kit default.

Open requests for Design (not blocking slice 1): an `AT_SIGN` icon if an `@` mention button is needed in the composer; px sizing for `SplitPane` (item 3); a decision on the `IconButton` Primary colour (section 5).

## 5. Not done / not verified

- Inter/JetBrains Mono not bundled yet (row 3).
- ~~`IconButtonStyle::Primary` is not emerald~~: T20 switched Primary to an `accent` (emerald) background at the PO's request.
- ⌘P not done; the ⌘K palette has no search/filter box yet and lists at most 6 threads.
- ~~Project switcher not drawn~~: **Lô 14.2** draws it when the daemon has projects (contract 11), see the end of the file; an old daemon still shows the project as a heading, with no fake dropdown.
- No `@` mention button in the composer yet (missing icon, outside slice 1). The Attach button exists but is disabled.
- The inspector does not use `kit::split_pane`, the sidebar does not use the `kit::sidebar` container (section 4, item 3).
- Reduced motion: checked headless through `set_system_reduced_motion`; toggling the macOS setting on a real window not done yet.
- Not checked with a screen reader (VoiceOver) or a real IME; only the headless a11y tree is checked (role, label, focusable, Tab order).
- App and gallery screenshots are taken through `--snap` (Rune's offscreen render), not a real window capture (the dev machine has not granted Screen Recording).
- The fixture screen (not live, no chat) still shows the placeholder "Composing arrives in the next step" in the composer slot; chat/live mode shows the real composer.
- The native titlebar area (`TITLEBAR_H` = `PANEL_INSET` + `HEADER`) stays fixed in both densities because the native titlebar is set at startup.
- T20: traffic-light placement on a real window not checked (headless inset = 0); in rail mode (< 800) the lights overlap the top-left corner of the panel border.
- T21: the dark popover (`surface_raised`) is only slightly lighter than the window background; it separates mainly through the thin border + shadow; not yet viewed on a real compositor.
- T21: `overlay_box` (⌘K palette) still has pre-existing px numbers (`420`, `32`, `200`, `64` in `apps/desktop/src/shell/view.rs`), not yet tokens.
- T22: the Settings screen (route, focus, saving the theme, layout) is checked only headless and with offscreen `--snap` screenshots. Not yet opened on a real macOS window, not yet used with a real keyboard and VoiceOver.
- T22: the theme choice label "Follow system" was shortened to "Auto" (tooltip "Follow the system appearance") so the control fits the minimum width of 420.
- T21: disabled Ghost looks like enabled Ghost (the only differences: no hover, no focus, reason tooltip); needs Design confirmation.

## T25 addendum (TL, 2026-12-02): shell, sidebar, header on the kit
- `kit::frame(&Theme) -> Kit`: preset used to build `SplitView`. `bg_deep` = Emza's sidebar background, `bg_base` = window background, `border_muted` = Emza's border colour, `radius.lg` = `radius::XL`. The card border is still 1 pt (hardcoded by the kit); HC keeps the colour but loses the 2 pt thickness (T25-F04).
- Removed `components::TabBar` and `size::TAB_INDICATOR`: the thread header tabs are `SegmentedControl::as_tabs` (`segment{i}` keys kept). Row 11 above (T19/T20) reflects the state before T25; the app now uses both `kit::Sidebar` and `SplitView` (ADR-0017 reverses T19's "do not use `kit::sidebar`" decision: the single-Tab-stop keyboard model is accepted, see `review.md` section T25).
- The kit toolbar strip is 48 pt (T20 used 44, `workspace.md` said "Header 44"): 48 was settled at the end of T25 (interim decision 2026-12-02, awaiting Design's visual approval); `workspace.md` and `size::HEADER` updated.

## Lô 13: UI adjustments after the owner viewed the app on a 1x screen (2026-12-03, TL, branch `m2/polish`)

The owner opened the app in the light theme on a 1920×1080 1x screen and found the text and styling "plasticky, rough". Diagnosis and work are in the Lô 13 decision file; before/after screenshots in `docs/delivery/runs/M2/evidence/ui-polish/`.

**Earlier decisions reversed (approved by the owner):**
- **A disabled primary button is a light accent, no longer a grey box.** T21 (Send) and T23 (dialog primary button) set "muted, not a dimmed accent": a grey `Theme::muted_control()` box with secondary text. Next to "Cancel" in bold black text, the disabled primary button looked weaker than the secondary one. Now `kit::primary(theme, false)` uses the accent at `kit::PRIMARY_DISABLED_ALPHA` (0.38), with the same `accent_fg` text, still no sheen/shadow/hover/press, still `disabled`. `Theme::muted_control()` is removed (no users left). Applies to every dialog and the composer Send button (same `kit::primary`).
- **"Cancel" is the kit's secondary button (`ButtonVariant::Neutral`: background and border), no longer `Ghost` (plain text).** `kit::dialog_button`.
- **Caption 11 → 12 pt, line 16** (`Fonts.caption`, `caption_medium`, `theme::CAPTION_SIZE`). Emza's text only; small text inside kit controls still follows the kit.

**New:**
- **Light scrim:** the kit uses 30 % black for every theme, turning the whole window into a grey sheet. `kit::overlay` sets `c.scrim`: 12 % in light, 30 % in dark, 45 % in high contrast (`kit::scrim_alpha`). Applies to dialogs, the ⌘K palette, the "Stop and send" question and toasts (same `kit::overlay`).
- **Light dialogs use the window's white** (the kit's `layer_01` is a blue-grey) and have a thin 1 pt `border` border (HC keeps the 2 pt ring); dark dialogs keep the kit's layer.
- **Footer (`StatusBar`):** when `left` is empty, the folder and name are not drawn; the connection status is a dot + text, no longer a grey-background `Badge`.
- **Inbox, My Work, Calendar removed** from the sidebar (placeholder entries in English with no feature behind them).

**Not done / noted:** 1x text is still softer than 2x because Rune renders like CoreText (no font change, no patch to the text renderer). The composer frame background in the light theme (the kit's `layer_01`) is still slightly blue; only the dialog background was adjusted.
- **The dialog border is really drawn:** `Kit::ring` (kit) repaints every non-blurred shadow with `border_base` at 10 %, so both the HC 2 pt ring (T23) and the new 1 pt border came out as `#0000001a`. `kit::overlay` sets `ring = None` (the kit still has its own blurred shadow); the `dialog-*` element tree in `ui-polish/after/` shows the real colour. The scrim alpha and the disabled primary button go through `Kit::alpha` (the window blends in linear light, re-solving the colour on the background).


## Lô 15: a "native" UI like Rune's opencode demo (2026-12-03, TL, branch `m2/shell-native`)

The owner compared the app with Rune's `demo/opencode` (`home.png`, `session-top.png`, `session-light.png`, `sidebar-status.png`) and found it not yet "native". Work and reasons are in the Lô 15 decision file; before | after | demo screenshots in `docs/delivery/runs/M2/evidence/shell-native/compare/`.

**Sidebar**
- The bordered search box is gone (`Workspace::search`, `visible_indices`, `focus_search` and the palette command "Find group…" removed). Two kit navigation rows with icons: **Find** (`sidebar-find`, ⌘K, opens the ⌘K palette, which already lists and filters groups, closes the drawer in narrow windows) and **New group**.
- A group is **one row**: letter badge (`Avatar::keyed(id)`), name, unread dot on the right. The folder icon, the second line (latest thread) and the time are dropped. The latest thread, thread count and activity are in the tooltip (`help`) and the row's accessible name.
- **Badge colours:** `Avatar` has a `key` (the group id, so renaming does not change the colour) and 5 colours: `accent_text`, `info`, `ai`, `warning` and a neutral (`text_secondary`); **no `danger`** (a red badge looks like an error) and **no `success`** (in this theme it is the accent itself, repeating the first colour). The tile background is that colour at `TILE_ALPHA` (30 %), **the letter uses the theme's text colour** (`theme.text`), not the tile colour: a letter in the same hue as the tile (first version) only reached 4.1–4.4:1. Tests: each colour ≥ 4.5:1 on window/sidebar/surface/elevated; the letter ≥ 4.5:1 on each colour's tile on all four backgrounds, light, dark and high contrast (WCAG luminance, sRGB blending as in the kit); the five colours really differ; colour follows the key, not the name.

**Header**
- One breadcrumb: `[badge] Project / Group / Thread [/ Child thread]`, a dim "/", the last step bold (`ui_medium`), earlier steps are muted ghost buttons. The accessible name still reads the whole path, project first ("Emza › Group › Thread"). Every step can shrink and is truncated with "…" (button labels use `label_with`), so ⌘K / Inspector / Settings are never pushed out of the header in a 420 pt window.
- **Tab bar removed**: Chat / Tasks / Changes / Artifacts / Members and its own row in a narrow panel (`header::TABS`, `tabs()`, `TABS_INLINE_MIN`, `on_thread`). Chat was the only working tab; the other four were placeholders. They come back with their own screens. Going back is still Esc, ⌘[ and the `nav-back` icon button.

**Feed and thread**
- A thread in the feed is one borderless row: medium-bold title, dim counts right after ("2 replies · 1 child thread", zeros hidden), "replying" when applicable, relative time on the right ("3 hours ago", "yesterday"; `workspace::time::ago`). The day label ("Today", "Yesterday", `dd-mm-yyyy`; `day_label`) is **its own virtual row** (`row-day-{id}`, fixed padding) above the first thread of each creation day, so thread rows keep their height when an older page is inserted at the top; order is unchanged (oldest on top, pinned to the bottom). The time on the right is the last activity (or the creation time if there is none). `shell::tick_times` rebuilds the view when the clock's minute changes (only while a screen with times is shown), and asks the poll to wake right after the next minute (no timer thread), so relative times do not freeze.
- A child thread inside the chat is a link row: `surface` background + thin border, "↳" (Lucide `corner-down-right`, new), title, dim counts, "›" chevron on the right; still one Tab stop, Enter/Space/click opens it.
- Bot messages: one dim line "Leader · 09:00" (caption, secondary), no avatar block any more; the group's accessible name is still "Leader, 09:00". "Used N tools" is dim, with an always-visible chevron (the kit only shows the arrow on hover). The run meta line aligns with the text (`FOOTER_OUTDENT`, compensating for the kit button padding) and is dim.
- **Wording:** "(observed)" was rendered in Vietnamese (`UnknownValue::display`, including the inspector); the "Context: Unknown" chip became a dim line "Context: unknown" (`UnknownValue::caption_chip` / `display_vi`, reason in a tooltip, no background, no number). **The Unknown rule still holds:** a missing value is text, never 0, "—" or a percentage. Outside the composer chip, the footer and inspector still say "Unknown" (from `UNKNOWN_TEXT`, see the risk in the review).

**Not done:** Home screen, model/mode picker, font change, patching rune-kit, changing theme rules. (The "no font change" non-goal was revised in Lô 19: Rune's OpenCode theme ships InterVariable and IBM Plex Mono, ADR-0026.)

## Lô 14.2: project switcher (2026-12-03, TL, branch `m2/shell-native`)

Contract 11 (ADR-0024): project → group → thread → child thread tree. The sidebar's first row becomes the **project switcher**; before | after | demo screenshots in `docs/delivery/runs/M2/evidence/project-ui/compare/` (the opencode demo has no project switcher: compared with the surrounding sidebar rows).

- **Button + menu** (`workspace/projects.rs`): `[badge] Project ▾` is a ghost `Button` (`label_with`: badge by id, name truncated with "…", chevron) that opens a `kit::Menu` in the window's root overlay layer: one row per project (badge, name, "N groups", ✓ on the open project), a divider, "New project" (+ icon). Enter on the button opens the menu with focus on the open project; ↓/↑ move, Enter selects, Esc closes and returns focus to the button (handled by the kit). Keys: `sidebar-project`, `project-menu`, `project-{id}`, `project-new`.
- **"New project"** is a `kit::Dialog` with one required name field (same frame as New group/New thread: `Dialog::NewProject`, `Request::Project`, `ticket`); once created it switches to the new, empty project ("No groups yet"); a rejected name gets its own sentence ("Invalid project name…") and keeps the typed text.
- **The sidebar lists only the open project's groups** (`list_groups_in`); "New group" creates in it (`create_group_in`); the breadcrumb starts with the project. The groups of the project just left are kept (`group_cache`) and shown immediately on return while the daemon lists them again; answers for a project already left are dropped.
- **Remembering the project:** `Prefs::last_project` (a `last_project=<id>` line only when the id is printable ASCII, no spaces, ≤ 128 bytes), checked against the list at startup (id gone: the most recently active project).
- **Old daemon** (does not know `project.*`): `project.list` is rejected, **no switcher**, the sidebar lists and creates groups as before, no `*_in` calls (ADR section 11: `create_group_in` on an old daemon really creates a group without a project).
- **Stale cursor** ("invalid cursor") on a later page of projects or groups: list again from the first page, once.
- Narrow window: the switcher is in the drawer, the menu opens over the drawer, choosing a project keeps the drawer open (the next step is choosing a group), Esc closes the menu before the drawer. The sidebar collapsed to a rail has no switcher (expand the sidebar to change projects).
- No global shortcut for the menu: the kit has no shortcut pattern for a `Menu` trigger (only Enter/Space on the button).
- Dev (`EMZA_DEV_PROJECT_MENU`, `EMZA_DEV_PROJECT=second`, `EMZA_DEV_DIALOG=project`): for screenshots only.

**Lô 14.3 (UI): "Rename project"** (T36, same day, at the parent session's request once `project.rename` was typed). The last item of the project menu (icon `square-pen`, key `project-rename`) opens the same `kit::Dialog` with the open project's name preselected (type to replace); Enter calls `Client::rename_project`; the reply renames it in the button, menu and breadcrumb (`last_activity_at` unchanged: renaming is not activity). An empty name is not sent; an unchanged name closes the dialog without sending. Rejections have their own sentences: invalid name, the project no longer exists ("This project no longer exists", the project list is listed again), the daemon cannot rename yet ("The runtime does not support renaming projects yet. Update the runtime."); the dialog keeps the typed text. Expiry works like the other creates. Fixture mode renames in place. Screenshot hook: `EMZA_DEV_DIALOG=rename-project`.

## Lô 16: the "New thread" button and the composer (2026-12-03, TL, branch `m2/composer-polish`)

The owner opened the app (integration build `96b091e`, the feed of an empty group, light background, 1x screen): "the new thread button is a bit rough, the composer is rather empty, missing attachments". Before | after | demo screenshots (`home.png`, `session-bottom.png`, `session-light.png`) in `docs/delivery/runs/M2/evidence/composer-polish/compare/`.

- **"New thread" is a light action** like the demo's "New session" (`slice_ui::action_button`, kit `Button` `GhostMuted` size Large): `SQUARE_PEN` icon + label, muted ink, no background, no border, no shadow; the background appears only on hover/press; 28 pt tall like `IconButton`; accessible name "New thread", tooltip "New thread  ⌘N", Emza's focus ring; still in its old place on the feed bar. "Child thread" on the thread bar uses the same style (+ icon). Previously it was a default kit `Button` `Neutral` (background and border), so it looked heavy.
- **One toolbar for both composers** (`components/composer_toolbar.rs`, `ComposerToolbar`): "Attach" (disabled, "Not in this version yet", out of the Tab order), the context line **only where there is a run** (the thread composer), a spacer, the action (Send, or Stop while a run is active). Fixed keys: `composer-toolbar`, `composer-attach`, `composer-send`. The feed composer used to have only a send button (keys `feed-composer-toolbar`/`feed-composer-send`, removed). There is **no** mode, model or thinking-level picker (M3, no hardcoded provider/model); a test checks that no such text exists.
- **The composer fill on a light background is the panel's white** (`Theme::field`: regular light → `window`; dark and high contrast keep `layer_01`): `layer_01` in the light theme is a blue-grey. The thin `hairline` border is unchanged.
- **The disabled Send (icon) button is a dim neutral tile with a dim arrow** as in `session-bottom.png` (`kit::quiet_primary`: an 8 % tile and an arrow at 60 % of the secondary ink, no sheen/shadow/hover/press), no longer a light accent. **Partly reverses the Lô 13 decision** ("the primary button is always accent, light when disabled"): only for the icon Send button; the dialog's text primary button stays a light accent (`kit::primary_button`) because it sits next to "Cancel". When enabled it is still accent.
- Padding and spacing: re-measured against the demo (placeholder ~22 pt from the top edge, toolbar ~17 pt from the bottom edge measured at the centre); they already match, unchanged.

## Lô 19: Rune's OpenCode theme as the base (spike, 2026-12-03, TL, branch `m2/composer-polish`)

Owner: "it really looks rough, doesn't it? have we used rune yet?". The root cause is not in the details but in the tokens: Emza's kit was built from three seed colours, while the demo uses the `rune-theme-opencode` theme crate. [ADR-0026](../adr/ADR-0026-opencode-theme-as-ui-base.md), before | after | demo screenshots in `docs/delivery/runs/M2/evidence/opencode-theme/compare/`.

- The standard `Theme::kit()` is `rune_theme_opencode::kit(dark)` (plus Emza's focus ring colour); high contrast is still built from the seeds.
- The standard `Palette` is derived from the theme (`opencode.rs`): `window`=`bg_base`, `sidebar`=`bg_deep`, `surface`=`layer_01`, `elevated`=`layer_02`, text and statuses from tokens; text that does not reach 4.5:1 on a layer falls back to the old Emza colour (`SEED_DARK`, `SEED_LIGHT`): warning and success on light backgrounds.
- `success` is its own token (the green "Connected" dot), because the theme's accent is blue.
- Fonts: InterVariable and IBM Plex Mono through `AppSpec` (`emza_design_system::{FONTS, FAMILIES}`).
- Letter badges from the theme's `avatar-*` tokens (6 tints). High contrast keeps the derived table.
- The 17.1 items that only change tokens (composer fill, Send button colour, bubble fill, composer shadow) are dropped: the theme decides. The layout part of 17.1 comes after the spike is approved.
- Lô 16 note update: the light composer background being the panel's white (`Theme::field`) still holds, but the light theme's `layer_01` is `#fafafa`, no longer blue-grey.
