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

## 3. API cho app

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
- Reduced motion: kiểm headless qua `set_system_reduced_motion`; chưa bật/tắt cài đặt macOS trên cửa sổ thật.
- Chưa kiểm bằng screen reader (VoiceOver) và IME thật; chỉ kiểm cây a11y headless (role, label, focusable, thứ tự Tab).
- Ảnh app và gallery chụp qua `--snap` (render offscreen của Rune), không phải capture cửa sổ thật (máy dev chưa cấp Screen Recording).
- Màn fixture (không live, không có chat) vẫn hiện placeholder "Soạn tin sẽ có ở bước tiếp theo" ở khe composer; chế độ chat/live hiện composer thật.
- Vùng titlebar native (`TITLEBAR_H` = `PANEL_INSET` + `HEADER`) giữ cố định ở cả hai density vì titlebar native đặt lúc khởi động.
- T20: vị trí đèn giao thông trên cửa sổ thật chưa kiểm (headless inset = 0); ở chế độ rail (< 800) đèn đè lên góc trên trái viền panel.
- T21: popover dark (`surface_raised`) chỉ sáng hơn nền cửa sổ một chút, tách nền chủ yếu nhờ viền mảnh + shadow; chưa xem trên compositor thật.
- T21: `overlay_box` (palette ⌘K) còn số px có từ trước (`420`, `32`, `200`, `64` ở `apps/desktop/src/shell/view.rs`), chưa thành token.
- T22: màn Cài đặt (route, focus, lưu theme, layout) chỉ kiểm headless và ảnh `--snap` offscreen. Chưa mở trên cửa sổ macOS thật, chưa dùng bàn phím thật và VoiceOver.
- T22: chữ "Theo hệ thống" của lựa chọn chủ đề rút thành "Tự động" (tooltip "Theo giao diện của hệ thống") để control vừa ở bề rộng tối thiểu 420.
- T21: Ghost disabled nhìn giống Ghost đang bật (chỉ khác: không hover, không focus, tooltip lý do); cần Design xác nhận.

## Bổ sung T25 (TL, 2026-12-02): shell, sidebar, header trên kit
- `kit::frame(&Theme) -> Kit`: preset dùng để dựng `SplitView`. `bg_deep` = nền sidebar của Emza, `bg_base` = nền cửa sổ, `border_muted` = màu viền Emza, `radius.lg` = `radius::XL`. Viền thẻ vẫn 1 pt (kit vẽ cứng); HC giữ màu, mất độ dày 2 pt (T25-F04).
- Xoá `components::TabBar` và `size::TAB_INDICATOR`: tab header thread là `SegmentedControl::as_tabs` (khoá `segment{i}` giữ). Dòng 11 ở trên (T19/T20) phản ánh trạng thái trước T25; app nay dùng cả `kit::Sidebar` lẫn `SplitView` (ADR-0017 đảo quyết định "không dùng `kit::sidebar`" của T19: mô hình phím một Tab stop được chấp nhận, xem `review.md` mục T25).
- Dải toolbar của kit 48 pt (T20 là 44, `workspace.md` ghi "Header 44"): đã chốt 48 ở cuối T25 (quyết tạm 2026-12-02, chờ Design duyệt hình); `workspace.md` và `size::HEADER` đã sửa.

## Lô 13: chỉnh giao diện sau khi owner xem ở màn hình 1x (2026-12-03, TL, nhánh `m2/polish`)

Owner mở app ở theme sáng, màn 1920×1080 1x, thấy chữ và style "nhựa, thô". Chẩn đoán và việc ở file quyết định Lô 13; ảnh trước/sau ở `docs/delivery/runs/M2/evidence/ui-polish/`.

**Đảo quyết định cũ (owner duyệt):**
- **Nút chính khi tắt là accent nhạt, không còn là ô xám.** T21 (Send) và T23 (nút chính của dialog) đặt "muted, not a dimmed accent": ô xám `Theme::muted_control()` với chữ secondary. Cạnh "Hủy" chữ đen đậm, nút chính tắt trông yếu hơn nút phụ. Nay `kit::primary(theme, false)` dùng accent ở `kit::PRIMARY_DISABLED_ALPHA` (0,38), cùng chữ `accent_fg`, vẫn không sheen/bóng/hover/press, vẫn bị `disabled`. `Theme::muted_control()` bị xoá (không còn ai dùng). Áp cho mọi dialog và nút Gửi của composer (cùng `kit::primary`).
- **"Hủy" là nút phụ của kit (`ButtonVariant::Neutral`: nền và viền), không còn `Ghost` (chữ trơn).** `kit::dialog_button`.
- **Caption 11 → 12 pt, dòng 16** (`Fonts.caption`, `caption_medium`, `theme::CAPTION_SIZE`). Chỉ chữ của Emza; chữ nhỏ bên trong control kit vẫn theo kit.

**Mới:**
- **Scrim nhẹ:** kit đặt 30 % đen cho mọi theme, cả cửa sổ thành một tấm xám. `kit::overlay` đặt `c.scrim`: 12 % ở sáng, 30 % ở tối, 45 % ở tương phản cao (`kit::scrim_alpha`). Áp cho dialog, palette ⌘K, câu hỏi "Dừng rồi gửi", toast (cùng `kit::overlay`).
- **Dialog sáng là màu trắng của cửa sổ** (`layer_01` của kit là xám xanh) và có viền mảnh 1 pt `border` (HC giữ vòng 2 pt); dialog tối giữ lớp của kit.
- **Footer (`StatusBar`):** `left` rỗng thì không vẽ thư mục và tên; trạng thái kết nối là chấm + chữ, không còn `Badge` nền xám.
- **Bỏ Inbox, My Work, Calendar** khỏi sidebar (mục giả bằng tiếng Anh, không có tính năng sau chúng).

**Chưa làm / ghi nhận:** chữ 1x vẫn mềm hơn 2x vì Rune vẽ như CoreText (không đổi font, không vá bộ vẽ chữ). Nền khung soạn thảo ở theme sáng (`layer_01` của kit) còn hơi xanh; chỉ nền dialog được chỉnh.
- **Viền của dialog thật sự được vẽ:** `Kit::ring` (kit) tô lại mọi bóng không mờ bằng `border_base` ở 10 %, nên vòng 2 pt của HC (T23) và viền 1 pt mới đều ra `#0000001a`. `kit::overlay` đặt `ring = None` (kit vẫn có bóng mờ riêng); cây phần tử `dialog-*` trong `ui-polish/after/` cho thấy màu thật. Alpha của scrim và nút chính tắt đi qua `Kit::alpha` (cửa sổ pha trộn trong ánh sáng tuyến tính giải lại màu trên nền).


## Lô 15: giao diện "native" như demo opencode của Rune (2026-12-03, TL, nhánh `m2/shell-native`)

Owner so app với `demo/opencode` của Rune (`home.png`, `session-top.png`, `session-light.png`, `sidebar-status.png`) và thấy chưa "native". Việc và lý do ở file quyết định Lô 15; ảnh trước | sau | demo ở `docs/delivery/runs/M2/evidence/shell-native/compare/`.

**Sidebar**
- Không còn ô tìm có viền (`Workspace::search`, `visible_indices`, `focus_search`, lệnh palette "Tìm group…" bị xoá). Hai hàng điều hướng kit có icon: **Tìm** (`sidebar-find`, ⌘K, mở palette ⌘K, vốn đã liệt kê và lọc group, đóng drawer ở cửa sổ hẹp) và **Group mới**.
- Một group là **một dòng**: huy hiệu chữ cái (`Avatar::keyed(id)`), tên, chấm chưa đọc bên phải. Bỏ icon thư mục, bỏ dòng thứ hai (thread mới nhất), bỏ giờ. Thread mới nhất, số thread và hoạt động nằm ở tooltip (`help`) và tên truy cập của hàng.
- **Màu huy hiệu:** `Avatar` có `key` (id của group, đổi tên không đổi màu) và 5 màu: `accent_text`, `info`, `ai`, `warning` và một màu trung tính (`text_secondary`); **không dùng `danger`** (huy hiệu đỏ giống lỗi) và **không dùng `success`** (trong theme này nó chính là accent, nên lặp màu đầu). Ô nền là màu đó ở `TILE_ALPHA` (30 %), **chữ cái là màu chữ của theme** (`theme.text`), không phải màu của ô: chữ cùng sắc với ô (bản đầu) chỉ đạt 4,1–4,4:1. Test: mỗi màu ≥ 4,5:1 trên window/sidebar/surface/elevated; chữ ≥ 4,5:1 trên ô của từng màu trên cả bốn nền, sáng, tối và tương phản cao (độ chói WCAG, pha màu sRGB như kit); năm màu khác nhau thật; màu theo key chứ không theo tên.

**Header**
- Một breadcrumb: `[huy hiệu] Dự án / Group / Thread [/ Thread con]`, dấu "/" mờ, bước cuối đậm (`ui_medium`), các bước trước là nút ghost muted. Tên truy cập vẫn đọc cả đường đi, dự án đầu tiên ("Emza › Group › Thread"). Mọi bước co được và bị cắt bằng "…" (nhãn nút dùng `label_with`), không đẩy ⌘K / Inspector / Cài đặt ra khỏi header ở cửa sổ 420 pt.
- **Bỏ thanh tab** Chat / Tasks / Changes / Artifacts / Members và hàng riêng của nó ở panel hẹp (`header::TABS`, `tabs()`, `TABS_INLINE_MIN`, `on_thread`). Chat là tab duy nhất chạy; bốn tab kia là mục giả. Chúng quay lại cùng màn của chúng. Quay lại vẫn là Esc, ⌘[ và nút icon `nav-back`.

**Feed và thread**
- Thread trong feed là một dòng không viền: tiêu đề đậm vừa, số liệu mờ ngay sau ("2 reply · 1 thread con", ẩn số 0), "đang trả lời" khi có, giờ tương đối bên phải ("3 giờ trước", "hôm qua"; `workspace::time::ago`). Nhãn ngày ("Hôm nay", "Hôm qua", `dd-mm-yyyy`; `day_label`) là **một hàng ảo riêng** (`row-day-{id}`, padding cố định) trên thread đầu tiên của mỗi ngày tạo, để hàng thread không đổi cao khi một trang cũ chèn lên đầu; thứ tự giữ nguyên (cũ ở trên, dính đáy). Giờ ở bên phải là hoạt động cuối (không có thì giờ tạo). `shell::tick_times` dựng lại view khi phút của đồng hồ đổi (chỉ khi một màn có giờ đang hiện), và xin poll thức dậy ngay sau phút kế (không timer thread), để giờ tương đối không đứng yên.
- Thread con xen trong chat là dòng liên kết: nền `surface` + viền mảnh, "↳" (Lucide `corner-down-right`, mới), tiêu đề, số liệu mờ, chevron "›" bên phải; vẫn là một điểm Tab, Enter/Space/bấm mở.
- Tin của bot: một dòng mờ "Leader · 09:00" (caption, secondary), không còn khối avatar; tên truy cập của nhóm vẫn "Leader, 09:00". "Đã dùng N công cụ" mờ, có chevron luôn hiện (kit chỉ hiện mũi tên khi rê chuột). Dòng meta của run thẳng lề với chữ (`FOOTER_OUTDENT`, bù padding của nút kit) và mờ.
- **Câu chữ:** "(observed)" → "(đo được)" (`UnknownValue::display`, cả inspector); chip "Context: Unknown" → dòng mờ "Ngữ cảnh: chưa rõ" (`UnknownValue::caption_chip` / `display_vi`, lý do ở tooltip, không nền, không số). **Luật Unknown vẫn giữ:** giá trị chưa có là chữ, không bao giờ 0, "—" hay phần trăm. Ngoài chip composer, footer và inspector vẫn viết "Unknown" (từ `UNKNOWN_TEXT`, xem rủi ro trong review).

**Không làm:** màn Home, bộ chọn model/mode, đổi font, vá rune-kit, đổi luật theme. (Non-goal "không đổi font" được sửa ở Lô 19: theme OpenCode của Rune mang InterVariable và IBM Plex Mono, ADR-0026.)

## Lô 14.2: bộ chuyển dự án (2026-12-03, TL, nhánh `m2/shell-native`)

Hợp đồng 11 (ADR-0024): cây dự án → group → thread → thread con. Hàng đầu của sidebar thành **bộ chuyển dự án**; ảnh trước | sau | demo ở `docs/delivery/runs/M2/evidence/project-ui/compare/` (demo opencode không có bộ chuyển dự án: so với hàng sidebar xung quanh).

- **Nút + menu** (`workspace/projects.rs`): `[huy hiệu] Dự án ▾` là một `Button` ghost (`label_with`: huy hiệu theo id, tên cắt "…", chevron), mở `kit::Menu` ở lớp phủ gốc của cửa sổ: mỗi dự án một hàng (huy hiệu, tên, "N group", ✓ ở dự án đang mở), vạch ngăn, "Dự án mới" (icon +). Menu mở bằng Enter trên nút và dừng focus ở dự án đang mở; ↓/↑ đi, Enter chọn, Esc đóng và trả focus về nút (kit lo). Khoá: `sidebar-project`, `project-menu`, `project-{id}`, `project-new`.
- **"Dự án mới"** là `kit::Dialog` một ô tên bắt buộc (cùng khung với Group mới/Thread mới: `Dialog::NewProject`, `Request::Project`, vé `ticket`); tạo xong tự chuyển sang dự án mới, trống ("Chưa có group"); từ chối tên là một câu riêng ("Tên dự án không hợp lệ…") và giữ chữ đã gõ.
- **Sidebar chỉ liệt kê group của dự án đang mở** (`list_groups_in`); "Group mới" tạo trong đó (`create_group_in`); breadcrumb bắt đầu bằng dự án. Group của dự án vừa rời được giữ (`group_cache`) và hiện ngay khi quay lại trong lúc daemon liệt kê lại; câu trả lời cho dự án đã rời bị bỏ.
- **Nhớ dự án:** `Prefs::last_project` (một dòng `last_project=<id>` chỉ khi id là ASCII in được, không dấu cách, ≤ 128 byte), kiểm với danh sách khi khởi động (id không còn: dự án hoạt động gần nhất).
- **Daemon cũ** (không biết `project.*`): `project.list` bị từ chối, **không có bộ chuyển**, sidebar liệt kê và tạo group như trước, không gọi `*_in` (ADR mục 11: `create_group_in` trên daemon cũ thật sự tạo group không dự án).
- **Con trỏ cũ** ("invalid cursor") ở trang sau của dự án hay group: liệt kê lại từ trang đầu, một lần.
- Cửa sổ hẹp: bộ chuyển nằm trong drawer, menu mở trên drawer, chọn dự án giữ drawer mở (việc tiếp theo là chọn group), Esc đóng menu trước drawer. Sidebar thu về rail không có bộ chuyển (mở rộng sidebar để đổi dự án).
- Không thêm phím tắt toàn cục cho menu: kit không có mẫu phím tắt cho trigger của `Menu` (chỉ Enter/Space trên nút).
- Dev (`EMZA_DEV_PROJECT_MENU`, `EMZA_DEV_PROJECT=second`, `EMZA_DEV_DIALOG=project`): chỉ để chụp ảnh.

**Lô 14.3 (UI): "Đổi tên dự án"** (T36, cùng ngày, theo yêu cầu của session cha khi `project.rename` có kiểu). Mục cuối của menu dự án (icon `square-pen`, khoá `project-rename`) mở cùng `kit::Dialog` với tên dự án đang mở được chọn sẵn (gõ để thay); Enter gọi `Client::rename_project`; câu trả lời đổi tên ở nút, menu và breadcrumb (`last_activity_at` giữ nguyên: đổi tên không phải hoạt động). Tên trống không gửi; tên giữ nguyên thì đóng dialog, không gửi. Từ chối có câu riêng: tên không hợp lệ, dự án không còn nữa ("Dự án này không còn nữa", danh sách dự án được liệt kê lại), daemon chưa đổi tên được ("Runtime chưa hỗ trợ đổi tên dự án. Hãy cập nhật runtime."); dialog giữ chữ đã gõ. Hết hạn như các lần tạo khác. Chế độ fixture đổi tên tại chỗ. Hook chụp ảnh: `EMZA_DEV_DIALOG=rename-project`.

## Lô 16: nút "Thread mới" và composer (2026-12-03, TL, nhánh `m2/composer-polish`)

Owner mở app (bản tích hợp `96b091e`, feed của một group trống, nền sáng, màn 1x): "nút thread mới hơi thô, composer khá là trống thiếu các attachment". Ảnh trước | sau | demo (`home.png`, `session-bottom.png`, `session-light.png`) ở `docs/delivery/runs/M2/evidence/composer-polish/compare/`.

- **"Thread mới" là hành động nhẹ** như "New session" của demo (`slice_ui::action_button`, kit `Button` `GhostMuted` cỡ Large): icon `SQUARE_PEN` + nhãn, mực muted, không nền, không viền, không bóng; nền chỉ hiện khi hover/nhấn; cao 28 pt như `IconButton`; tên truy cập "Thread mới", tooltip "Thread mới  ⌘N", vòng focus của Emza; vẫn ở chỗ cũ trên thanh feed. "Thread con" của thanh thread dùng cùng kiểu (icon +). Trước đây là kit `Button` `Neutral` mặc định (nền và viền), nên nặng.
- **Một toolbar cho hai composer** (`components/composer_toolbar.rs`, `ComposerToolbar`): "Đính kèm" (disabled, "Chưa có trong bản này", ra khỏi thứ tự Tab), dòng ngữ cảnh **chỉ ở nơi có run** (composer của thread), khoảng trống, hành động (Gửi, hoặc Dừng khi có run chạy). Khoá cố định: `composer-toolbar`, `composer-attach`, `composer-send`. Composer của feed trước đây chỉ có nút gửi (khoá `feed-composer-toolbar`/`feed-composer-send`, đã bỏ). **Không** có bộ chọn mode, model hay mức suy nghĩ (M3, không hardcode provider/model); test kiểm không có chữ nào như thế.
- **Fill composer ở nền sáng là trắng của panel** (`Theme::field`: sáng thường → `window`; tối và tương phản cao giữ `layer_01`): `layer_01` ở theme sáng là xám xanh. Viền mảnh `hairline` giữ nguyên.
- **Nút Gửi (icon) lúc disabled là một ô trung tính mờ với mũi tên mờ** như `session-bottom.png` (`kit::quiet_primary`: ô 8 % và mũi tên 60 % của mực secondary, không sheen/bóng/hover/press), không còn là accent nhạt. **Đảo một phần quyết định Lô 13** ("nút chính luôn accent, nhạt khi tắt"): chỉ cho nút Gửi dạng icon; nút chính dạng chữ của dialog vẫn là accent nhạt (`kit::primary_button`) vì nó đứng cạnh "Hủy". Bật lên vẫn là accent.
- Padding và khoảng cách: đo lại theo demo (placeholder cách mép trên ~22 pt, toolbar cách mép dưới ~17 pt tính tâm), đã khớp, không đổi.

## Lô 19: theme OpenCode của Rune làm nền (spike, 2026-12-03, TL, nhánh `m2/composer-polish`)

Owner: "nhìn nó thô thật mà? đã sử dụng rune chưa?". Gốc không nằm ở chi tiết mà ở token: kit của Emza dựng từ ba màu hạt giống, còn demo dùng crate theme `rune-theme-opencode`. [ADR-0026](../adr/ADR-0026-opencode-theme-as-ui-base.md), ảnh trước | sau | demo ở `docs/delivery/runs/M2/evidence/opencode-theme/compare/`.

- `Theme::kit()` chuẩn là `rune_theme_opencode::kit(dark)` (kèm màu vòng focus của Emza); high contrast vẫn dựng từ hạt giống.
- `Palette` chuẩn tính từ theme (`opencode.rs`): `window`=`bg_base`, `sidebar`=`bg_deep`, `surface`=`layer_01`, `elevated`=`layer_02`, chữ và trạng thái từ token; chữ không đạt 4.5:1 trên một lớp thì dùng màu Emza cũ (`SEED_DARK`, `SEED_LIGHT`): cảnh báo và thành công ở nền sáng.
- `success` là token riêng (chấm "Đã kết nối" xanh lá), vì accent của theme là xanh dương.
- Font: InterVariable và IBM Plex Mono qua `AppSpec` (`emza_design_system::{FONTS, FAMILIES}`).
- Huy hiệu chữ từ token `avatar-*` của theme (6 tint). High contrast giữ bảng dẫn xuất.
- Các mục 17.1 chỉ đổi token (fill composer, màu nút Gửi, fill bong bóng, bóng composer) bỏ: theme quyết. Phần bố cục của 17.1 làm sau khi spike được duyệt.
- Cập nhật ghi chú Lô 16: nền composer sáng là trắng của panel (`Theme::field`) vẫn đúng, nhưng `layer_01` của theme sáng là `#fafafa` chứ không còn xanh xám.
