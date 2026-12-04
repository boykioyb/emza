# rune-kit catalog (rev `71add23`)

Reference of `rune-kit` components for replacing hand-drawn UI in Emza. Lists only names that can be grepped in the source at the rev below.

| Item | Value |
|---|---|
| Repo / rev | `https://github.com/anomalyco/rune` @ `71add23e500d76f4fc62802b5b8203ed111c6c03` (pinned in the Emza workspace `Cargo.toml`, lines 60-62) |
| Crate | `rune-kit` 0.0.1, `license.workspace = true` → MIT (root `Cargo.toml`: `license = "MIT"`; `LICENSE`: "Copyright (c) 2026 Anomaly") |
| Description (Cargo.toml) | "Generic, themable components for Rune. Components read only semantic tokens (`Kit`); a theme crate supplies them." |
| Source | `~/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/crates/rune-kit/src/`. The **Source file** column is relative to this directory, `:N` is the declaration line |
| Demo | `demo/kit/*.png` (34 images). The `side-*` images are web \| Rune \| diff (rune-kit `README.md:688`). Other images: `demo/settings-{light,dark}.png`, `demo/opencode/` (8, whole-app screenshots), `demo/light/` (5, `rune-light`), `demo/text/` (21, text measurement) |
| Gallery | `examples/kit-gallery` (features `markdown`, `mermaid`; theme `rune-theme-opencode`): each scene has a Storybook story id (`ui-*`, `components-*`, `rune-*`); `--kit neutral` uses the neutral theme (rune-kit `README.md:16`) |
| Legend | Since T24 **every** name in the catalog is available through `emza_design_system::kit` (`pub use rune_kit::*`, ADR-0017). **[E]** = names that were already in the explicit re-export list before T24 (used by Emza or with a preset); names without [E] are not used anywhere in the app yet |

## 1. Common usage

- **Builder:** `X::new(..).opt(..).build(&kit) -> El`. Handlers attach through the builder (`.on_press(|s: &mut S| ..)`, `*_tx` variants take a `Tx`); disabled components drop their handlers (`lib.rs:1-14`).
- **Overlay:** `build(self, k, layer: &mut Vec<El>) -> El` returns the trigger in place and pushes the content into `layer` (`Popover`, `Tooltip`, `HoverCard`, `Menu`, `Select`, `Combobox`). `Dialog::build` and `PopupList::build` return nothing and only push into `layer`. The view mounts with `root(base, layer)` (`lib.rs:303`, key `kit-root`).
- **Toast:** `Toast::build(k) -> El`, `ToastRegion::build(k) -> El`; `ToastRegion` is mounted as an overlay through `root` (`overlays/toast/mod.rs:115-116`). No `layer` parameter.
- **Stateful builders:** `Table`, `Tree`, `DiffView` use `build(self, s: &S, k)`; `TreeItem::build(self, k, row, style)`; `Canvas::build(self, zoom, size)`; `Stage::build(self, zoom, k, size)`; `Preview::build(self, zoom, k, window, reduced_motion)`; `TabStrip::build_layered(self, k, layer)`; `PopupList::build_list(self, k) -> El`.
- **`State`** (`lib.rs:221`): `Rest` (default), `Hover`, `Pressed`, `Focus`, `Disabled`. A forced state, e.g. `SegmentedControl::segment_state`.
- **`ControlSize`** (`lib.rs:234`, `#[non_exhaustive]`): `Mini`, `Small`, `Regular` (default), `Large`, `ExtraLarge`. Đo theo AppKit, push button cao 16/20/24/28/36 pt.
- **Emza convention:** `apps/*` call the kit through `emza_design_system::kit`; only `emza-design-system` may depend on `rune-kit`. The `Kit` comes from `Theme::kit()` (`crates/design-system/src/theme.rs:174`) or a preset in `kit.rs`. Emza wrappers (`components::IconButton`, `Icon`, `Spinner`) take precedence over the raw kit where they exist.
- **Features in Emza:** `rune-kit` is declared with `default-features = false` (`Cargo.toml:62`), so `syntax`, `markdown`, `mermaid`, `math` are all off. APIs whose Feature column is anything other than "always" do not currently compile in Emza. The decision to enable each feature (and the `cargo deny` result) is in ADR-0017 section 5: `markdown` (pulls in `syntax`) enabled in slice T26, `mermaid` deferred, `math` awaiting security review.
- **Old Emza doc was wrong, fixed in T24:** the header doc of `kit.rs` used to say `Dialog` and `Toast` return the trigger in place and push the content into the layer; per the source, `Dialog::build` returns no `El`, and `Toast` does not use `layer` (see the lines above).

### Shared focus and keys (Rune core, `crates/rune/src/el/focus.rs`)

| Core API | Line | Behaviour (per source docs) |
|---|---|---|
| `El::focus_group` | 245 | Arrows move between focusable children; Tab enters only the current/selected item. Roles `menu`/`listbox`/`list`/`tree` use only Up/Down; other groups add Left/Right. Home/End jump to the start/end. `list`/`tree`/`grid` stop at the edges; menus, popups and segments wrap around (240-244) |
| `El::focus_follows` | 336 | Arrows and type-select also activate the focused item. Radio and tab items always behave this way (334-335) |
| `El::focus_selected` | 277 | Marks the selected item as the group's entry point |
| `El::focus_return` | 531 | Returns focus to the trigger when removed. With `Cx::focus_into_popovers`, non-modal dialogs take focus themselves |
| `El::modal` / `modal_trap` / `modal_click_outside` | 669 / 683 / 698 | Modal focus trap |
| `El::on_escape` | 694 | Escape without modifiers closes the topmost surface; does not fire while the IME is composing; focus returns to the trigger (687-693) |
| IME | `runtime/input/keys.rs:591` `ime`, `app/hooks.rs:105` `on_ime`, `el/layout/pointer.rs:63` `ime_cursor`, `:118` `ime_purpose` | IME is handled by Rune core and `rune-edit`; the kit does not implement it |

## 2. Components by group

### 2.1 Controls

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard |
|---|---|---|---|---|---|
| **[E]** `Button`; `ButtonVariant` {`Neutral` (default), `Danger`, `Warning`, `Outline`, `Contrast`, `Submit`, `Ghost`, `GhostMuted`, `GhostFaint`, `Loading`}; `ButtonSize` (deprecated: `Small`, `Normal`, `Large`). Main methods: `variant`, `control_size`, `icon`, `rolling`, `label_with`, `expanded`, `pressed`, `help`, `shortcut`, `show_shortcut`, `on_press(_tx)`. Emza preset: `kit::primary_button`, `kit::dialog_button`, `kit::primary` | `controls/actions.rs:174` (variant :22, size :14) | `side-ui-button--all-states-{light,dark}.png` | always | Text buttons in dialogs, Settings, toolbars; Send uses `Submit` through `kit::primary` | Role `button` (:356); focusable when interactive and not `Disabled` (:122); `help` becomes the description, `shortcut` the hint, `expanded`/`pressed`. Test `tests/a11y/controls.rs:25`, `:68`, `:87` |
| `IconButton`; `IconButtonVariant` {`Neutral`, `Contrast`, `Submit`, `Ghost`, `GhostMuted`}. Method: `label`, `help`, `shortcut`, `expanded`, `pressed`, `control_size`, `on_press(_tx)` | `controls/actions.rs:407` (variant :393) | — | always | Icon buttons on the titlebar/composer; Emza has the `components::IconButton` wrapper, use the wrapper | Role `button` (:525), `label` is the accessible name. Test `tests/a11y/controls.rs:25`, `:68` |
| **[E]** `Checkbox`: `new(checked)`, `label`, `hide_label`, `description`, `indeterminate`, `icon`, `on_toggle(_tx)` | `controls/checkbox.rs:8` | — | always | On/off options in forms, multi-select | Role `checkbox` (:94), focusable when not disabled (:113). Test `tests/a11y/controls.rs:161` |
| **[E]** `Switch`: `new`, `label`, `hide_label`, `description`, `standard`, `web`, `flat`, `control_size`, `on_toggle(_tx)`. Emza preset: `kit::switch` | `controls/switch.rs:9` | — | always | Toggles in Settings | Role `switch` (:111), focusable (:125); Space toggles. Test `tests/a11y/controls.rs:161`, `tests/integration/switch_snap.rs` |
| `RadioGroup` (`label`, `description`, `item`, `disabled`, `invalid`, `surface`); `RadioItem` (`new(label, checked)`, `surface`, `description`, `on_select(_tx)`); `RadioSurface` {`Base`, `Layer1`} | `controls/radio.rs:129` (item :19, surface :11) | — | always | Pick one of a few described options | `radiogroup` + `focus_group` (:170); item `radio` + `focus_selected` (:110). Test `tests/a11y/controls.rs:216` |
| **[E]** `SegmentedControl`: `new(labels, selected)`, `label`, `width`, `fit`, `segment_state`, `icon`, `icons`, `trailing`, `help`, `shortcut`, `description`, `controls`, `as_tabs`, `on_pick`, `labels_fit`. Emza preset: `kit::segmented` | `controls/segmented.rs:55` | — | always | Short mode switches (light/dark/system appearance), small tabs in the inspector (`as_tabs`) | `tablist` with `as_tabs`, otherwise `radiogroup`, with `focus_group` (:361-362). Test `tests/a11y/controls.rs:216`, `:589`; `tests/integration/segmented.rs` |
| `Slider`: `new(key, value)`, `range`, `step`, `label`, `hide_label`, `value_text`, `control_size`, `width`, `on_change(_tx)` | `controls/slider.rs:178` | `settings-{light,dark}.png` (`examples/settings` uses `Slider::new`) | always | Continuous values in Settings (font size, opacity) | Role `slider` (:346). Arrows 1 step, PageUp/PageDown 10 steps, Home/End to the bounds, RTL reverses, Escape restores the old value; AccessKit Increment/Decrement/SetValue (doc :156-158). Test `tests/a11y/controls.rs:316`, `tests/a11y/web_mirror.rs:110` |
| **[E]** `Field`: `new`, `label`, `info`, `prefix`, `suffix`, `control` | `controls/field.rs:68` | — | always | Wraps a labelled `TextInput`/`TextArea`/`Select` with help in dialogs | Role `group` (:107); names the inner editor, describes help/errors. Test `tests/a11y/controls.rs:369`, `:394` |
| **[E]** `TextInput`: `new`, `placeholder`, `label`, `large`, `description`, `text_style`, `height`, `width`, `leading_icon(_size)`, `plain`, `trailing`, `copy_button`, `clear_button`, `invalid`, `read_only`, `secure`, `revealed`, `spellcheck`, `auto_complete`, `active_descendant`, `on_edit`, `on_submit`, `on_action`, `on_change`, `on_key`. Forwarder rich (`spans`, `decorations`, `rich_style`, `line_fill(s)`, `pill_icon`, `pill_image`, `pill_style`, `pill_colors`, `pill_copy_text`, `caret_*`, `selection_*`, `input_mode`, `autofill`) and hooks (`on_blur`, `on_focus_change`, `field_menu`, `on_input_paste`, `on_input_copy`, `on_pill_press`) | `controls/text_input/mod.rs:463` (macro rich :112, hook :206) | `side-ui-text-input--states-{light,dark}.png`, `pills-styled.png` | always | Thread search box, rename, dialog fields | Role `textbox` (:749); clear/copy buttons have role `button` (:101); `on_submit` commits the IME composition first (:331); `read_only` blocks edits through the IME (:651). Test `tests/a11y/controls.rs:369`, `tests/a11y/auto_complete.rs:11`, `tests/integration/text_input_read_only.rs:18` |
| **[E]** `TextArea`: `new`, `placeholder`, `label`, `description`, `width`, `rows`, `auto_grow(min, max)`, `max_height`, `plain`, `trailing`, `scroll_bar(_styled)`, `wrap_anywhere`, `line_home_end`, `invalid`, `read_only`, `secure`, `spellcheck`, `on_edit`, `on_submit`, `on_key`, `on_change`, the same rich/hook forwarders as `TextInput` | `controls/text_input/area.rs:19` | `rich-editor.png`, `pills-styled.png` | always | Chat composer: `plain` (no fill/border/focus outline, :165-166) + `auto_grow` + `on_submit` + pill `@` | Role `textbox` (:351, :357). IME commit into `TextArea::plain` is tested in `tests/integration/text_area_chrome.rs:58`; scroll bar hidden from a11y: `tests/a11y/controls.rs:484` |
| **[E]** `TextField` (legacy): `new`, `placeholder`, `hide_label`, `ghost`, `multiline`, `copyable`, `trailing`, `on_action`, `description`, `error`, `disabled`, `on_edit`, `on_submit` | `controls/text_input/field.rs:12` | — | always | Only when keeping old code; prefer `TextInput`/`TextArea` | Role `textbox` (:180). Test `tests/a11y/controls.rs:369` |
| `NumberField`: `new`, `min`, `max`, `range`, `step`, `page_step`, `decimals`, `integer`, `fixed_decimals`, `allow_empty`, `placeholder`, `prefix`, `suffix`, `stepper`, `label`, `invalid`, `read_only`, `on_change(_tx)`, `on_commit(_tx)`, `on_key`; `NumberFieldState` (`value`, `as_i64`, `set_value`, `is_invalid`) | `controls/number_field/mod.rs:133` (state :25) | — | always | Numbers in Settings (timeouts, display limits) | Role `spinbutton` (:459), editor `textbox` (:529), stepper `button` (:712). Up/Down/PageUp/PageDown change the value, Left/Right move the caret: `tests/integration/number_field.rs:270` |
| `ShortcutRecorder`: `new`, `label`, `on_change`, `error_message`, `allow_unmodified`, `width`, `disabled`; `ShortcutRecorderState` (`begin`, `cancel`, `is_recording`, `error`, `keycaps`); fn `shortcut_error_message` | `controls/shortcut_recorder.rs:299` (state :10, fn :183) | — | always | Assign shortcuts in Settings | Role `button` (:260), errors `alert` (:285). Click/Enter/Space starts recording, Escape cancels, Backspace clears (:114-115, :292). Test `tests/a11y/controls.rs:569` |
| `ColorPicker`: `new(Hsv)`, `label`, `size`, `swatches`, `disabled`, `on_change`, `hex_field`, `eyedropper`, `sync_hex`; `Hsv` | `controls/color_picker/mod.rs:58` (`Hsv`: `controls/color_picker/hsv.rs:24`) | — | always | Not needed yet; reserved for accent colour picking | `slider` (:193, :210), `group` (:229), swatch `radiogroup` + `focus_group` (:287) / `radio` (:298); arrows, PageUp/PageDown (:415-420). No a11y test found (only a hex unit test: `controls/color_picker/tests.rs`) |
| **[E]** `State` (re-export `KitState`) | `lib.rs:221` | — | always | Force segment/snapshot states | n/a |
| **[E]** `ControlSize` | `lib.rs:234` | — | always | Control sizes consistent with Emza density | n/a |

### 2.2 Overlays

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard |
|---|---|---|---|---|---|
| **[E]** `Popover`: `new`, `trigger`, `padding`, `title`, `label`, `description`, `child`, `open`, `placement`, `gutter`, `backdrop_blur`, `surface_fill`, `on_close(_tx)`, `modal_wheel_outside`; **[E]** `Placement` {`Top`, `TopStart`, `TopEnd`, `Bottom`, `BottomStart`, `BottomEnd`, `Left`, `LeftStart`, `LeftEnd`, `Right`, `RightStart`, `RightEnd`} | `overlays/overlay.rs:230` (`Placement` :25) | — | always | Panel anchored to a button (run details, filters) | Content role `dialog` + `focus_return` to the anchor (:388-390); Escape through `on_escape` when `k.popover_escape` (:423). Test `tests/a11y/overlays.rs:235`, `:545`; `tests/integration/popover_escape.rs:35`, `popover_focus.rs:28` |
| **[E]** `Tooltip`: `new`, `trigger`, `text`, `label`, `child`, `appearance`, `open`, `placement`, `font`, `ink`, `build(k, layer)`, `render(&TooltipStyle, layer)`; `TooltipAppearance` {`Compact`, `Standard`, `Large`}; `TooltipStyle` (`from_kit`, `neutral`) | `overlays/overlay.rs:620` (appearance :454, style :465) | — | always | Labels for icon buttons; the app decides `open(hovered)` | Role `tooltip` (:723), describes the trigger (:701). Test `tests/a11y/overlays.rs:235`. Opening on focus: not found in the source (the app controls `open`) |
| **[E]** `HoverCard`: `new`, `trigger`, `child`, `open`, `placement`, `gutter`, `min_width`, `max_width`, `width`, `on_hover(_tx)`, `role`, `label`, `backdrop_blur`, `surface_fill` | `overlays/hover_card.rs:11` | — | always | Hover previews (links, file chips, mentions) | Default role `group`, changed with `role` (doc :138-139, :146). Test `tests/a11y/overlays.rs:479`, `tests/integration/hover_card.rs` |
| **[E]** `Menu`: `new`, `label`, `trigger`, `item`, `separator(_keyed)`, `group_label`, `open`, `standard`, `placement`, `gutter`, `min_width`, `at`, `on_close(_tx)`, `modal_secondary_repost`, `modal_wheel_outside`, `from_popup_menu` (`overlays/popup_menu.rs:118`); **[E]** `MenuEntry` {`Item(Box<MenuItem>)`, `Separator`, `Label(String)`}; **[E]** `MenuItem`: `new`, `key`, `a11y_label`, `icon`, `lead`, `shortcut`, `badge`, `description`, `danger`, `checked`, `submenu(entries, open)`, `on_submenu`, `submenu_placement`, `submenu_min_width`, `on_select(_tx)` | `overlays/menu/mod.rs:130` (entry :108, item `overlays/menu/item.rs:16`) | `side-ui-menu--rich-{light,dark}.png` | always | The "…" menu of a thread/message | Role `menu` + `focus_group` (:414); focusable items, `focus_selected(checked)` (item.rs:393); submenus open with Right/Enter/Space, close with Left/Escape, RTL reverses (item.rs:327-333, :378; mod.rs:103-104). Test `tests/a11y/overlays.rs:182`, `:646`; `tests/integration/menu_submenu_nav.rs:95`, `menu_submenu_keys.rs:250` |
| **[E]** `Select`: `new(key, options)`, `grouped`, `details`, `width`, `fill`, `menu_width`, `current`, `placeholder`, `label`, `open`, `step_closed`, `invalid`, `appearance`, `highlighted`, `placement`, `on_toggle(_tx)`, `on_close(_tx)`, `on_choose`, `trigger`, `modal_wheel_outside`; `SelectAppearance` {`Inline`, `Field`} | `overlays/select.rs:49` (appearance :22) | `side-ui-select--grouped-{light,dark}.png` | always | Pick a provider/model/role from a short list (data from config) | Focusable `combobox` trigger (:421); popup `listbox` + `focus_group` + `focus_return` (:381); `option` (:347). Up/Down on a closed trigger: steps with `step_closed`, otherwise opens; Alt+Down/Space open (doc :173-176). Test `tests/a11y/overlays.rs:273`, `:308`, `:609`, `:806`; `tests/integration/select_keyboard.rs:25`, `:135` |
| `Combobox<S>`: `new(key, &state, &options, lens)`, `label`, `current`, `placeholder`, `search_placeholder`, `search_label`, `empty_message`, `width`, `max_height`, `placement`, `trigger`, `disabled`, `animate_filtering`, `on_choose`, `modal_wheel_outside`; `ComboboxOption`; `ComboboxState`; `ComboboxPhase` {`Closed`, `Open`}; `ComboboxEvent` {`Toggle`, `Close`, `Edited`, `Highlight`}; `ComboboxEffect` {`Reveal`} | `overlays/combobox.rs:387` (option :13, state :32, phase :38, event :45, effect :57) | `settings-{light,dark}.png` (`examples/settings` uses `Combobox::new`) | always | Pick from a long list with a search box (model, language) | Arrows wrap around, Ctrl-N/P, Enter is safe during IME composition, Escape closes (:2, :158, :250); the search box reports `AutoComplete::List`. Test `tests/a11y/overlays.rs:345`, `:374`; `tests/a11y/auto_complete.rs:41`; IME: `tests/integration/combobox.rs:92` |
| `PopupList<S>`: `new(key, anchor)`, `anchor`, `anchored`, `placement`, `side`, `align`, `offset`, `gutter`, `open`, `width`, `max_height`, `padding`, `row_radius`, `items`, `item`, `active`, `empty_message`, `label`, `animate_filtering`, `on_active`, `on_choose`, `on_close`, `modal_wheel_outside`, `build_list`, `build`; `PopupItem`: `new(id, label)`, `label_with`, `description`, `leading`, `trailing`, `disabled` | `overlays/popup_list.rs:356` (item :16) | `popup-list.png` | always | Composer `@` mention and `/` command popups | Does not take focus; keys are handled by the app from the field (doc :351-355). `listbox` (:250), `option` (:310). Test `tests/integration/popup_list.rs:187` (active updates a11y), `:266` (clicking the padding keeps composer focus); `tests/a11y/overlays.rs:749` |
| **[E]** `Dialog`: `new(key, title)`, `open`, `description`, `child`, `width`, `fit`, `click_outside`, `close_label`, `close_disabled`, `close_button`, `on_close`, `build(k, layer)` (returns no `El`). Preset Emza: `kit::dialog`, `kit::dialog_body`, `kit::dialog_actions`, kit `kit::overlay` | `overlays/dialog.rs:9` | — | always | Delete confirmation, rename, short forms | Role `dialog`, name = title, description = description; modal through `.modal(true, f)` + `modal_click_outside`, or `modal_trap()` when there is no `on_close`/close is disabled; Escape, the close button and outside clicks call `on_close`; scrim `a11y_hidden`. Test `tests/a11y/overlays.rs:34`, `:54`, `:133`; `tests/integration/dialog_select.rs:21` |
| **[E]** `Toast`: `new(key, title)`, `description`, `icon(k, i)`, `lead`, `action`, `on_close`, `closable`, `build(k) -> El` | `overlays/toast/mod.rs:9` | `side-ui-toast--all-examples-{light,dark}.png` | always | Short notifications (copied, send failed, reconnected) | Role `status`, label = title (:98); focusable close `button` (:84-89). Test `tests/a11y/overlays.rs:458` |
| **[E]** `ToastRegion`: `new`, `toast`, `build(k) -> El` | `overlays/toast/mod.rs:117` | — | always | Bottom-right toast container (32 from the right, 48 from the bottom), mounted through `root` | Role `region`, fixed label `"Notifications"` (:132-133), no setter. Test `tests/a11y/overlays.rs:458` |
| **[E]** `ToastStack<O>`: `entries`, `entries_mut`, `front`, `stack`, `next_due`, `place`, `page`, `step`; **[E]** `ToastStackState` {`Collapsed`, `Expanded`, `Held`}; `ToastEntry`; `ToastTimer` {`Forever`, `Running`, `Paused`}; `ToastPage` {`Shown`, `Hidden`}; `ToastEvent` {`Shown`, `Dismissed`, `PointerOver`, `PointerLeft`, `Pressed`, `Released`, `Hotkey`, `Escape`, `Tick`, `Page`}; `ToastEffect` {`Pulse`, `Closed`, `WakeAt`}; `ToastPlacement`; module `toast_stack` (`GAP`, `PEEK`, `SHRINK`, `VISIBLE`, `MOVE_SECS`, `FADE_SECS`, `CONTENT_FADE_SECS`) | `overlays/toast/stack.rs:43` (entry :53, timer :62, page :74, state :83, event :98, effect :122, placement :133) | — | always | Toast stack state machine (deduplication, timers, expand on hover); the app draws with `Toast` | Does not render. `ToastEvent::Hotkey` (Alt+T as in Sonner) and `ToastEvent::Escape` are mapped to keys by the app (:111-114). No test found in the source |

### 2.3 Containers

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard |
|---|---|---|---|---|---|
| `Accordion` (`new`, `item`, `width`); `AccordionItem` (`new`, `expanded`, `child`, `on_toggle(_tx)`) | `containers/accordion.rs:46` (item :9) | — | always | Collapsible item groups in advanced Settings | `group` (:68), panel `region` (:107), trigger `button` + `expanded`. Test `tests/a11y/disclosure.rs:25` |
| `Collapsible`: `new(title, open)`, `ghost`, `arrow_always`, `arrow_end`, `arrow_size`, `trailing`, `child`, `on_toggle(_tx)` | `containers/collapsible.rs:13` | — | always | Collapse a run's log/tool output in the chat stream | `group` (:110), `region` (:112), trigger `button` + `expanded` + focusable (:132-135). Test `tests/a11y/disclosure.rs:25`, `tests/integration/collapsible.rs:34` |
| **[E]** `Card`: `new`, `accent`, `title(t, icon)`, `description`, `action`, `child` | `containers/card.rs:8` | `side-components-card--warning-{light,dark}.png` | always | Inline warning/info cards. Emza's Settings card uses `kit::settings_card` (custom, not `Card`) | Role `group` named by the title (:81). Test `tests/a11y/data.rs:117` |
| **[E]** `Badge`: `new`, `variant`, `standard`, `high_contrast`; **[E]** `BadgeVariant` {`Neutral`, `Accent`, `Subtle`} | `containers/badge.rs:15` (variant :8) | — | always | Small labels (Beta, unread count, status) | Role `status`, announces changes politely (:56). Test `tests/a11y/controls.rs:263` |
| **[E]** `Divider`: `horizontal`, `vertical` | `containers/badge.rs:67` | — | always | Group separator in a panel | Role `separator` (:80); a test confirms it does not become a `splitter` (`tests/a11y/controls.rs:263`) |
| **[E]** `Keybind`: `new(keys)`, `variant`, `keep_case`; `KeybindVariant` {`Neutral`, `Ghost`} | `containers/keybind.rs:16` (variant :10) | — | always | Show shortcuts in menus, help | Role `group` (:69), read e.g. "Ctrl K". Test `tests/a11y/controls.rs:263`, `tests/integration/keybind.rs:91` |
| `RollingText`: `new(key, text)`, `font`, `color`, `spring`, `stagger`, `from`, `value`, `trailing`; const `SPRING` | `containers/rolling_text.rs:98` (`SPRING` :112) | — | always | Animated counters (run time, item counts) | Role `text` (:195), reads the whole string, not glyph by glyph. Test `tests/a11y/controls.rs:263` |

### 2.4 Feedback

Toast is in 2.2 (module `overlays`).

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard |
|---|---|---|---|---|---|
| `Spinner`: `new`, `size`, `color` | `feedback.rs:20` | — | always | Running/loading; Emza has the `components::Spinner` wrapper, use the wrapper | Role `progressbar`, label `Label::Loading` (:45); reduced motion keeps a static shape (doc :14-18). Test `tests/a11y/controls.rs:263` |
| `Loader`: `new`, `size`, `color` | `feedback.rs:79` | — | always | Circular loading indicator (doc :76-78) | Role `progressbar` (:99); reduced motion stops at 12 o'clock (doc :77-78). Test `tests/a11y/controls.rs:263` |
| `Progress`: `new(Option<f32>)`, `label`, `show_value` | `feedback.rs:125` | — | always | Upload/index progress; `None` = indeterminate | Role `progressbar` (:146), `range_value` + a `%` value; indeterminate has no value. Test `tests/a11y/controls.rs:263` |
| `ProgressCircle`: `new(value)`, `size`, `label` | `feedback.rs:192` | — | always | Small progress next to a thread row or in the footer | Role `progressbar` (:213), value `%`. Test `tests/a11y/controls.rs:263` |

### 2.5 Shell

Outside the root, the following types exist only in `rune_kit::shell::*`: `PaneMotion`, `SidebarPeek`, `is_sidebar_toggle`, `SidebarToggle`, `RowStatus`, `INDENT`, `ROW_HEIGHT`, `TOOLBAR_HEIGHT`, `BAND_PAST`, the `Tab*` types (except `TabStrip`), `TearOutSpec` (`shell/mod.rs:19-26`) and the icons `SIDEBAR`, `INSPECTOR` (`:31`, `:37`).

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard |
|---|---|---|---|---|---|
| `SplitView`: `new(main)`, `sidebar`, `inspector`, `toolbar`, `titlebar_inset`, `hide_sidebar_toggle`, `sidebar_toggle`, `frame_inset`, `flat_main`, `toolbar_in_panel`, `sidebar_padding`, `pane_motion`, `sidebar_peek`, `reduced_motion`, `grip_tab_stop`, `grip_step`, `grip_labels`; `shell::SidebarToggle` | `shell/split.rs:167` (toggle :53) | `shell-{light,dark}.png` | always | Main window frame: thread sidebar, chat, inspector | `main` (:458), `region` for Sidebar/Inspector (:714), grip `separator` (:742). Grip: Left/Right (Shift for large steps, RTL-aware), Home reset, End max, Enter/Space reset (:539-565). Test `tests/a11y/shell.rs:34`, `:88`, `:118`, `:220`; `tests/integration/shell_split.rs:368` |
| `PaneState`: `new`, `range`, `collapsed`, `with_width`, `width`, `is_open`, `set_width`, `set_open`, `toggle`, `peek`, `reset_width`, `drag_to`; const `MIN` 160, `MAX` 480; `shell::PaneMotion`, `shell::SidebarPeek`, `shell::is_sidebar_toggle` | `shell/pane.rs:15` (MIN/MAX :75-76, motion :265, peek :373, toggle fn :454) | `shell-peek.png` | always | Save the sidebar/inspector width and open state to prefs | `is_sidebar_toggle`: ⇧⌘B (Ctrl+Shift+B outside macOS), plus ⌃⌘S on macOS; the app calls it from `on_key` (:448-451). Test `tests/integration/shell.rs:109`, `:186` |
| `Page`: `new`, `title`, `center`, `leading`, `trailing`, `toolbar`, `titlebar_inset`, `past_lights`, `frame_inset`, `flat_main`, `toolbar_in_panel` | `shell/split/page.rs:13` | `shell-page.png` | always | Full-window screens (Settings, onboarding) pixel-matched with `SplitView` | Names the toolbar. Test `tests/a11y/shell.rs:97`, `tests/integration/shell.rs:602` |
| **[E]** `SplitPane`: `new(axis, ratio, first, second)`, `horizontal`, `vertical`, `key`, `handle_key`, `min_first`, `min_second`, `min_sizes`, `divider_width`, `handle_size`, `divider_color`, `active_color`, `label`, `tab_stop`, `step`, `on_change(_tx)`, `on_double_press(_tx)`; **[E]** `SplitAxis` {`Horizontal`, `Vertical`}. Preset Emza: `kit::split_pane` | `shell/split_pane.rs:209` (axis :31) | — | always | Split chat and inspector/diff | `separator` + orientation (:471), default label `"Resize panes"` (:26). With `tab_stop`: Left/Right (horizontal) or Up/Down (vertical), Home/End (:362-379), Enter/Space = double-press (:402-404). Test `tests/integration/shell_split_pane.rs:267`, `:404` |
| **[E]** `Sidebar`: `new`, `inset`, `header_gap`, `header_padding`, `row_gap`, `row_height`, `label`, `header`, `footer`, `section`, `child`, `virtual_rows`; `shell::ROW_HEIGHT` (28), `shell::INDENT` (16). Preset Emza: `kit::sidebar` | `shell/sidebar.rs:34` (consts :15, :20) | `shell-{light,dark}.png` | always | Thread/project list on the left | `list` + `focus_group` + `focus_follows` (:133): one tab stop, arrows and typing change the selection. Test `tests/a11y/shell.rs:34`, `tests/integration/shell.rs:190` |
| **[E]** `SidebarHeader`: `new`, `collapsed`, `count`, `action`, `on_toggle` | `shell/sidebar.rs:170` | — | always | Group headers with counts and action buttons | `button` + `expanded` when it has a toggle, otherwise `heading` (:238-240). Test `tests/a11y/shell.rs:34` |
| **[E]** `SidebarSection`: `new`, `key`, `collapsed`, `count`, `action`, `on_toggle`, `row`, `rows` | `shell/sidebar.rs:247` | — | always | Thread groups (Pinned, Recent) | Role `group` + label (:293). Test `tests/a11y/shell.rs:34` |
| **[E]** `SidebarRow`: `new`, `icon`, `avatar(El)`, `subtitle`, `title_style`, `subtitle_style`, `subtitle_color`, `select_only`, `height`, `detail`, `badge`, `trailing`, `status`, `on_close`, `selected`, `depth`, `on_select`, `on_double_click`, `reorder(_tx)`, `renaming`; `shell::RowStatus` {`Busy`, `Attention`, `Unread`, `Other(El)`} | `shell/sidebar.rs:329` (status :302) | `shell-{light,dark}.png` | always | One thread row: busy/unread status, inline rename | `listitem` (:702); Escape cancels rename (:553). Test `tests/a11y/shell.rs:34`; `tests/integration/shell.rs:515`, `:570` |
| `Reorder`: `new`, `gap`, `landing`, `cancel_outside_x`, `dragging`, `target`, `offset`, `pitch`, `shift`; `ReorderLanding` {`Nearest`, `HalfRow`} | `shell/reorder.rs:35` (landing :23) | — | always | Drag-and-drop reordering of pinned threads | Keeps role `listitem`, position in set and navigation keys. Test `tests/a11y/shell.rs:139`, `tests/integration/reorder.rs` |
| **[E]** `TabStrip`: `new(key, orientation)`, `tabs`, `lazy_tabs`, `breaks`, `active`, `viewport_width`, `overflow`, `gap`, `row_height`, `select_on_drag_start`, `tear_out`, `matched_prefix`, `reorder_spring`, `trailing_action`, `trailing_width`, `drag_state`, `fill`, `close_icon`, `hover_none`, `close_tab_stop`, `busy_indicator`, `words`, `label`, `on_select`, `on_close`, `on_double_click`, `on_hover`, `on_reorder`, `on_tear_out`, `on_tear_move`, `build_layered`; `shell::TabOrientation` {`Horizontal`, `Vertical`}, `shell::TabDensity` {`Full`, `Compact`, `IconOnly`}, `shell::TabOverflow` {`ShrinkThenScroll`, `Scroll`}, `shell::TabBreak`, `shell::TabWords`, `shell::TabSlot`, `shell::BAND_PAST` | `shell/tab_strip.rs:396` (orientation :26, density :36, overflow :49) | — | always | Tabs for several open chats, inspector tabs | `tablist` + `focus_group` (`shell/tab_strip/layout.rs:364`, `:377`), default label `"Tabs"` (layout.rs:169); `tab` (`shell/tab_strip/tab.rs:243`). Test `shell/tab_strip/tests.rs:367` (arrows across breaks), `:60` |
| **[E]** `TabItem`: `new`, `subtitle`, `avatar`, `icon`, `status`, `pinned`, `closable`, `marked`, `pulse`, `editor`, `window_drag`, `decorate`; **[E]** `TabItemStatus` {`Busy`, `Attention`, `Unread`, `Failed`} | `shell/tab_strip.rs:206` (status :101) | — | always | A chat tab with status | Role `tab` (`shell/tab_strip/tab.rs:243`). Tests as for `TabStrip` |
| `shell::TabDragState`, `TabDragPhase` {`Idle`, `Pressed`, `Dragging`, `Dropping`}, `TabDragMode` {`Reorder`, `TearOut`}, `TearOutSpec`, `TabReorder`, `TabTearOut`, `TabTearMove` | `shell/tab_strip/drag.rs:18` (phase :59, mode :104, spec :126); `shell/tab_strip.rs:114`, `:122`, `:138` | — | always | Drag a tab out into its own window (not needed yet) | Dropping a drag does not swallow the next key: `shell/tab_strip/tests.rs:60` |
| **[E]** `WindowTitlebar`: `from_insets(ChromeInsets)`, `key`, `height`, `top_padding`, `leading_padding`, `trailing_padding`, `gap`, `fill`, `leading`, `tabs`, `trailing`, `direction`. Preset Emza: `kit::titlebar` | `shell/titlebar.rs:18` | — | always | Custom titlebar leaving room for native window buttons | Role `toolbar` (:121). No a11y test found |
| **[E]** `Toolbar`: `new`, `leading`, `trailing`, `center`, `title`, `material`; `shell::TOOLBAR_HEIGHT` (48) | `shell/toolbar.rs:16` (const :9) | `shell-{light,dark}.png` | always | Bar above the chat area (thread name, inspector button) | Role `toolbar` + window drag (:66). Test `tests/a11y/shell.rs:34`, `:97` |

### 2.6 Tree / List

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard |
|---|---|---|---|---|---|
| `List`: `new`, `item`, `search(edit, placeholder)`, `on_search_edit`, `active`, `divider`, `active_icon`, `empty_message`, `add_row`; `ListItem`: `new`, `group`, `selected`, `on_select` | `containers/list.rs:33` (item :8) | — | always | Selection list with a search box in a panel (e.g. skill/integration lists from the registry) | `list`; when rows have actions: `listbox` + `focus_group`, `option`, one tab stop and arrows; groups are `group`. Test `tests/a11y/data.rs:27`; `tests/integration/list_keyboard.rs:34`, `:59` |
| `Table<S>`: `new(get, get_mut, len, id)`, `column`, `cell`, `row`, `on_sort`, `on_select`, `on_open`, `on_header_secondary_press`, `on_column_fit`, `zebra`, `stick_bottom`, `cursor_outline`, `scroll_wide`, `virtual_columns`, `frozen_columns`, `virtual_overscan`, `style`, `name`, `on_reorder`, `visible_columns`, `header`; `TableColumn`, `TableState`, `TableStyle`, `Cell`, `SortDir` {`Ascending`, `Descending`} | `containers/table/view.rs:378` (column `containers/table.rs:86`, cell :270, state :319, style :682, sort :56) | `table-{light,dark}.png` | always | Usage/cost tables, run history, provider list | `grid` (view.rs:323); row/gridcell/columnheader with sorted. One focus stop, Up/Down, Home/End, PageUp/PageDown, Return opens; `multi_select`: Shift extends, Cmd-click, Cmd-A. Test `tests/a11y/data.rs:73`, `tests/a11y/web_mirror.rs:110`, `tests/integration/table.rs:215` |
| `Tree<S, T>`: `new`, `row`, `on_select`, `on_open`, `on_toggle`, `on_menu`, `scroll_bar(_styled)`, `style`, `name`, `right_to_left`; `TreeModel<T>`: `new`, `key`, `multi_select`, `insert`, `insert_branch`, `set_expanded`, `toggle`, `expand_all`, `collapse_all`, `expand_to`, `select`, `reveal`, `filter`, `handle_key`; `TreeRow`; `TreeKey` {`Ignored`, `Handled`, `Open(String)`}; `TreeStyle` | `tree/view.rs:472` (model `tree.rs:76`, row :269, key :64, style `tree/view.rs:201`) | `tree-{light,dark}.png` | always | Workspace file tree, artifact tree | `tree` + focusable (view.rs:456). Up/Down, Right expands or enters a child, Left collapses or goes to the parent, Home/End, PageUp/PageDown, Return opens, type-ahead, Shift extends, Cmd-A (`tree.rs` doc :5-10). Test `tests/a11y/disclosure.rs:82`, `:136`, `:186`; `tests/integration/tree.rs:149` |
| `TreeItem`: `new`, `file`, `icon`, `icon_color`, `label_color`, `highlight`, `changes`, `dot`, `badge`, `trailing`, `build(k, row, style)` | `tree/view.rs:13` | `tree-{light,dark}.png` | always | Custom rows in a `Tree` (change badges, status dots) | `treeitem` (:91). Test `tests/a11y/disclosure.rs:82` |
| `FileTree`: `new`, `compact_folders`, `dirs_first`, `key`, `build(files) -> TreeModel<FileNode<D>>`; `FileNode` (`label`, `icon`); fn `file_icon`, `natural_cmp` | `tree/file_tree.rs:52` (node :9, `file_icon` :34, `natural_cmp` :149) | `tree-{light,dark}.png` | always | Build a `TreeModel` from a list of paths | Like `Tree`. Test `tests/a11y/disclosure.rs:82`; `tests/integration/tree.rs:42`, `:69`, `:77` |

### 2.7 Text / Content

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard |
|---|---|---|---|---|---|
| `Markdown`: `new`, `highlights`, `highlight_key`, `autolink`, `block_keys`, `style`, `reveal`, `streaming`, `on_task(_tx)`, `tasks_read_only`, `selectable`, `copy_source`, `dir_tentative`, `scroll_wide`, `wrap_anywhere`, `hard_breaks`, `diagram_frame`, `code_frame`, `diff_frame`, `wrap_code`, `code_wrap`, `quote_frame`, `highlight`, `highlighter`, `trailing_on_last_line`, `render`; links: `on_link(_tx)`, `link_menu`, `on_link_secondary`, `on_link_hover`, `link_style`, `link_ring`, `link_help`, `code_link`; images: `images`, `image_frame`; task: `task_checkbox`, `task_active`; `emoji`; `table_*` (`markdown/table.rs:178-326`); `MarkdownStyle` (`from_kit`, `neutral`) | `markdown.rs:280` (style `markdown/style.rs:12`; links `markdown/links.rs:20-152`, images `markdown/image.rs:41`, `:61`, task `markdown/task.rs:86`, `:96`, emoji `markdown/emoji.rs:38`) | `markdown-code-{light,dark}.png`, `scroll-x.png` | markdown | Message content: `streaming` while receiving, `hard_breaks` for user-typed text (:489), `trailing_on_last_line` for the send time (:623) | Roles blockquote, list/listitem, heading, code, note, table/row, image; task checkboxes focusable when interactive; a running task reads as mixed. Test `tests/a11y/docs.rs:52`, `:62`, `:106` |
| `CodeFrame`, `QuoteFrame`, `DiffFrame`, `DiagramFrame`, `ImageFrame` | `markdown.rs:205`, `:197`, `:255`, `:268`; `markdown/image.rs:16` | `markdown-code-{light,dark}.png` | markdown (`DiagramFrame`: mermaid) | Customise code block frames (copy, language name), quotes, diffs, images in messages | not found in the source (follows `Markdown`) |
| Module `markdown`: `Highlight`, `HighlightItem`, `Case` {`Insensitive`, `Sensitive`, `Folded(Fold)`}, `TableShrink` {`Proportional`, `WidestFirst`}, `TaskActiveMark` {`Dot`, `Dash`, `Ring`}, fn `find`, `parse`, `parse_cached`, `Rendered`, `Style`, `Inline`, `Block`, `Table` | `markdown.rs:95-110` (re-export), `markdown/highlight.rs:12`, `markdown/find.rs:15`, `markdown/table.rs:34`, `markdown/task.rs:33`, `markdown.rs:127-173` | — | markdown | Find and highlight results in a thread, shrink tables, mark running tasks | n/a (data) |
| `Note` (`notes::Note`: `new`, `key`, `gap`, `build`); fn `notes::render_note` | `notes.rs:51` (fn :78) | — | markdown | Fact/step/callout notes | list/listitem/group/code/note (:326-556). Test `tests/a11y/docs.rs:234` |
| Module `syntax`: `Syntax` (17 kinds), `Paint` {`Kind`, `Color`}, type `Highlight`, `Highlighter` (`builtin`, `new`, `key`, `highlight`, `is_builtin`), `SyntaxTheme` (`from_kit`, `neutral`, `color`), fn `highlight`, `known`, `builtin`, `kind`, `lang_for_path` | `syntax.rs:64` (paint :110, type :128, fn :140/:156/:195/:546, `Highlighter` :564, `SyntaxTheme` :683; `syntax/paths.rs:8`) | — | always; built-in highlighting and `kind` need `syntax` (default) | Colour code/diffs. Emza disables `syntax`: `known` returns `false`, `builtin` returns empty (:136-170), a custom `Highlighter` is needed | n/a |
| Module `diff`: `DiffView<S>` (`new`, `key`, `fold_row`, `labels`, `annotation`, `file_header`, `header_actions`, `on_select`, `on_comment`, `comment_filter`, `on_visible_file`, `scroll_bar(_styled)`, `build(s, k)`), `DiffState` (`key(ev, tx)`), `DiffMode` {`Unified`, `Split`}, `FileDiff` (`from_texts`), fn `parse`, `DiffOptions`, `FileStatus`, `Hunk`, `Line`, `LineKind`, `Side`, `SplitRow`, `Annotation`, `DiffLine`, `EXPAND_STEP`, `Expand` {`Up`, `Down`, `All`}, `LineRange`, `LineRef`, `DiffLabel`, `FoldRow` | `diff/view.rs:203` (`diff/mod.rs:16-19`, state `diff/state.rs:165`, `from_texts` `diff/model.rs:306`) | `diff-unified-{light,dark}.png`, `diff-split-{light,dark}.png`, `diff-unified-scrolled.png` | always (syntax colours need `syntax`) | View file changes in the inspector, review patches | list/listitem/button/note/heading/group. Keys through `DiffState::key`, called by the app from `on_key`: `j`/`k` hunk, `]`/`[` file, Escape clears the line selection, Cmd-C copy (`diff/state/nav.rs:96-99`). Test `tests/a11y/data.rs:134`, `:193`, `:267`, `:300`, `:353` |
| Module `math`: `Client`, fn `collect`, `version`, `is_math_fence`, `may_have_math_fence`, `may_have_math`, `eval_wire_for_proof` | `math/mod.rs:111` (fn :174, :192, :252, :258, :270, :417) | — | math | LaTeX formulas in messages (`latex`/`math` fences) | Role `img` (:387). Limits stated in the docs: 16 KiB input, 40M fuel, 16 MiB memory, 250 ms (:9-10); not verified by Emza |
| Module `mermaid`: fn `prepare`, `try_prepare`, `render`, `try_render`, `svg`, `try_svg`, `svg_bare`, `try_svg_bare`, `drawing`, `try_drawing`; re-exports from `rune_mermaid` (`DiagramStyle`, `Drawing`, `DrawingModel`, `MermaidError`, `supported`, ...) | `mermaid.rs:32-87` | — | mermaid | Mermaid diagrams in messages | Role `figure`, label = diagram type, description = source (:54). Test `tests/a11y/docs.rs:258` |
| Module `search`: `Fold` (`for_language`, `find`, `contains`) | `search.rs:21` | — | always | Accent- and case-insensitive search (accent folding) in a thread | n/a |

### 2.8 Canvas

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard |
|---|---|---|---|---|---|
| `Canvas<S>` (`new`, `scaled`, `key`, `label`, `padding`, `min_scale`, `max_scale`, `grows`, `build(zoom, size)`); `ZoomPan` (`new`, `scale`, `fitted`, `panning`, `content_rect`, `to_content`, `to_viewport`, `fit`, `zoom_at`, `zoom_by`, `pan_by`) | `zoom_pan/canvas.rs:32`, `zoom_pan/mod.rs:87` | — | always | Zoom/pan canvas for diagrams or large run graphs | `group` + focusable + `on_key` (canvas.rs:133-153); keys `+`/`=`, `-`/`_`, `0`, with or without ⌘/Ctrl (mod.rs:266-283). Test `tests/integration/zoom_pan.rs` (pan/zoom; no key test found) |
| `Preview<S>` (`new`, `controls_transition`, `on_close`, `on_key`, `icons`, `labels`, `format_level`, `pan_cursors`, `build(zoom, k, window, reduced_motion)`); `ImageZoom` (`new`, `view`, `level`, `zoomed`, `owns_escape`, `poll`, `reset`, `zoom_in`, `zoom_out`, `fit`); `image_zoom::CLOSE_KEY`, `image_zoom::KEY`; module `image_zoom::gesture`, `image_zoom::math` | `image_zoom/mod.rs:469` (ImageZoom :60, consts :50, :52) | — | always | View attached images full-window | ⌘+/⌘−/⌘0/0; Escape fits first, then closes (doc :225-226). Test `tests/integration/image_zoom.rs:40`, `:67` |
| `Stage<S>` (`new`, `grows`, `icons`, `labels`, `build(zoom, k, size)`); `StageZoom` | `image_zoom/stage.rs:374` (StageZoom :88) | — | always | Zoomable image in a frame (not full-window) | Control `group` (:355). Test `image_zoom/stage_tests.rs` |

### 2.9 Tokens / Metrics / Glyphs

Field details in section 3.

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard |
|---|---|---|---|---|---|
| **[E]** `Kit` | `tokens/kit.rs:359` | `index-{light,dark}.png` | always | Every `build`; obtained through `Theme::kit()` or a preset | `ring`, `forced` affect the focus ring/forced colours |
| `Palette` | `tokens/kit.rs:23` | — | always | Colour overrides in Emza presets | n/a |
| `StateColors` | `tokens/kit.rs:9` | — | always | `success`/`warning`/`danger`/`info` colours | n/a |
| `Type` | `tokens/kit.rs:170` | — | always | Source of Emza's `Fonts` (`theme.rs` `fonts()`) | n/a |
| `Radius` | `tokens/kit.rs:203` | — | always | Corner radii consistent with the kit | n/a |
| `Elevation` | `tokens/kit.rs:114` | — | always | Overlay/button shadows; Emza adds a high-contrast border | n/a |
| `Motion` | `tokens/kit.rs:305` | — | always | Spring control/overlay/disclosure | n/a |
| `Glyphs`; module `glyphs` (32 `static Icon`, `glyphs::DEFAULT`) | `tokens/kit.rs:148`; `tokens/glyphs.rs:9-192` | `glyphs.png` | always | Small icons (check, chevron, close, `MIC`, `PLUS`, `FILE_*`) | n/a |
| `Metrics`, `BySize`, `ButtonMetrics`, `IconButtonMetrics`, `SwitchMetrics`, `SwitchLook`, `FieldMetrics`, `TextAreaMetrics`, `CheckboxColors`, `SegmentedMetrics`, `ProgressMetrics`, `KeybindMetrics`, `StandardSwitchMetrics`, `DialogMetrics`, `PopupRowMetrics`, `SelectMetrics`, `PopoverMetrics`, `MenuMetrics`, `PopupBackdrop` | `tokens/metrics.rs:615` (BySize :20 … PopupBackdrop :533) | — | always | Resize by density (Emza: `segmented`, `switch_look`) | n/a |
| `PaletteSeed`, `PaletteFocus` {`Blue` (default), `Accent`, `Ink`, `Custom(Color)`} | `tokens/palette.rs:10`, `:23` | — | always | Kit seeds from the Emza palette (`Theme::kit()`) | `PaletteFocus` decides the focus ring colour |
| Module `css` (fn `box_shadows`) | `tokens/css.rs:7` | — | always | Parse CSS box-shadow from theme data | n/a |
| Module `kit` (`tokens::kit`) | `lib.rs:174` | — | always | Module paths of the token types | n/a |

### 2.10 Helpers

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard |
|---|---|---|---|---|---|
| **[E]** `root(base, overlays) -> El` | `lib.rs:303` | — | always | Mount the overlay layer (dialogs, menus, toasts) at the view root | n/a; key `kit-root` |
| `scrim(key, close)`, `scrim_tx(key, close)` | `overlays/overlay.rs:112`, `:129` | — | always | Backdrop catching outside clicks for custom overlays | Role `none` (:132) |
| `body_text(k, s)`, `overlay_text(k, s)` | `overlays/overlay.rs:444`, `:449` | — | always | Overlay body text with the right tokens | not found in the source |
| `context_menu(key, trigger, point: Option<PointerPress>) -> Menu` | `overlays/menu/mod.rs:25` | — | always | Right-click menu on a thread/message | Like `Menu`. Test `tests/integration/context_menu.rs` |
| **[E]** Module `popover`: `anchored(k, content, anchor_key, placement, gap)`, `raised(k, el, radius)`, `fit_scroll(rows)`, `anchor_rect(trigger, size, placement, gap, window)` | `overlays/popover.rs:27`, `:59`, `:84`, `:117` | — | always | Custom raised surface (Emza `kit::popover_surface`) | not found in the source (geometry/surface only) |
| `ScrollBar` (trait: `scroll_bar`, `scroll_bar_styled`), fn `scroll_bar(k, area, key, viewport)`, `ScrollBarStyle` (`from_kit`, `scroll_view`, `native`, `menu_scroll`, `inside`, `horizontal`, `hover_target`, `track_offset`, `strip`, `neutral`, `thumb`, `thumb_hover`, `track`, `track_hover`, `always_visible`, `track_inset`, `width`, `hover_width`, `webkit_parts`, `min_thumb`, `device_pixels`); `Kit::scroll_bar` | `scroll_bar.rs:52`, `:227`; `scroll_bar/style.rs:49` | — | always | Overlay scroll bars for the chat stream, sidebar | Thanh `a11y_hidden` (:253). Test `tests/a11y/controls.rs:484`, `tests/a11y/data.rs:353`; `tests/integration/scroll_bar_fade.rs` |
| Module `line_selection`: `LinePoint` (trait), `Lines`, `Column`, `LineSelection` (`selected`, `tracking`, `step`), `LineEvent`, `LineEffect` | `line_selection.rs:14`, `:29`, `:43`, `:51`, `:75`, `:89` | — | always | Select a line range in the gutter to comment on diffs/code | not found in the source (state machine) |
| `list_nav` (internal: `mod list_nav`, `NavPolicy`/`NavStep` are `pub(crate)`) | `list_nav.rs` | — | always | Not callable from Emza; the behaviour is exposed through `Combobox`, `PopupList`, `List`, `Select` | Up/Down, PageUp/PageDown, Home/End, Enter, Escape, Ctrl-N/P (`list_nav.rs`) |

## 3. Theme and tokens

### 3.1 `Kit` (`tokens/kit.rs:359`)

| Field | Type | Notes |
|---|---|---|
| `dark` | `bool` | Dark appearance |
| `c` | `Palette` | Semantic colours (3.2) |
| `elevation` | `Elevation` | `raised`, `floating`, `overlay`, `button_neutral`, `button_contrast`, `elements`, `switch_off`, `switch_on`, `md`, `knob` (all `Vec<Shadow>`); `with_input`, `input` (:135, :141) |
| `glyph` | `Glyphs` | `check`, `check_small`, `chevron_down`, `chevron_up`, `caret_right`, `triangle_down`, `triangle_right`, `close`, `clear`, `copy`, `search`, `lock`, `eye`, `eye_off`, `circle_x`, `dash` (`&'static Icon`) |
| `ty` | `Type` | `ui`, `ui_medium`, `ui_compact`, `small`, `small_medium`, `body`, `body_medium`, `text_small`, `text_small_medium`, `text_xsmall`, `text_xsmall_medium`, `mono` (`TextStyle`); `caption` (:197) |
| `radius` | `Radius` | `xs`, `sm`, `md`, `lg`, `xl` (`f32`) |
| `motion` | `Motion` | `control`, `overlay`, `disclosure` (`Spring`); `hover`, `press` (`Option<(Anim, Anim)>`); `hover_motion`, `press_motion` (:336, :342) |
| `blend_over` | `Option<Color>` | Background used to blend forced states |
| `ring` | `Option<fn(&Palette) -> Color>` | Focus ring colour |
| `invalid_text` | `bool` | Error text |
| `segments_fit_labels` | `bool` | Segments sized to their labels |
| `popover_escape` | `bool` | Popover closes itself on Escape (overlay.rs:423) |
| `forced` | `Option<Color>` | Forced colors |
| `metrics` | `Metrics` | Component sizes (3.3) |

**Constructors:** `Kit::neutral(dark)` (`tokens/neutral.rs:17`), `Kit::from_palette(seed)` (`tokens/palette.rs:110`), `Kit::from_palette_focus(seed, focus)` (`:123`). The OpenCode theme has `rune_theme_opencode::kit(dark)` (`themes/opencode/src/lib.rs:90`), not used by Emza.

**Method `pub`:** `interactive`, `interactive_with`, `elevate`, `alpha`, `selection`, `on`, `shadow_layers`, `light_on`, `light`, `dark_a`, `scroll_bar` (`tokens/kit.rs:402-567`). `focus_ring`, `disabled_dim` and the metrics accessors (`button_metrics`, `dialog_metrics`, ...) are `pub(crate)` and not callable by Emza; Emza uses its own `Theme::focus_ring`.

### 3.2 `Palette` (`tokens/kit.rs:23`, 68 field, `Color` unless noted otherwise)

| Group | Field |
|---|---|
| Backgrounds/layers | `page`, `bg_base`, `bg_deep`, `layer_01`, `layer_02`, `layer_03`, `layer_04`, `bg_inverse`, `bg_contrast`, `bg_button_neutral`, `bg_icon_button_contrast`, `bg_accent` |
| Submit | `submit_highlight`, `submit_hover`, `submit_fg`, `submit_icon` |
| Text | `text_base`, `text_muted`, `text_faint`, `text_inverse`, `text_contrast`, `text_accent`, `text_strong`, `text_weak`, `text_invert_strong` |
| Icon | `icon_base`, `icon_muted`, `icon_faint`, `icon_inverse`, `icon_contrast`, `icon_accent`, `icon_weaker` |
| Border | `border_muted`, `border_base`, `border_strong`, `border_focus`, `border_weak`, `border_hover`, `border_active`, `border_disabled` |
| Interaction | `hover`, `pressed`, `contrast_hover`, `contrast_pressed`, `scrim` |
| Depth/knob | `depth_top`, `depth_bottom`, `white`, `black`, `knob`, `knob_on` |
| States (`StateColors`: `bg`, `fg`, `border`, `icon`) | `success`, `warning`, `danger`, `info` |
| Surface | `surface_base`, `surface_weak`, `surface_hover`, `surface_raised`, `surface_raised_base`, `surface_raised_hover`, `surface_float`, `surface_disabled` |
| Standard | `std_border`, `std_icon`, `std_icon_invert`, `std_icon_strong`, `std_text` |

### 3.3 `Metrics` (`tokens/metrics.rs:615`, every field is an `Option`, `None` = kit default)

`button: BySize<ButtonMetrics>`, `icon_button: BySize<IconButtonMetrics>`, `switch: BySize<SwitchMetrics>`, `switch_look: SwitchLook`, `field: FieldMetrics`, `text_area: TextAreaMetrics`, `checkbox: CheckboxColors`, `segmented: SegmentedMetrics`, `disclosure_header_height: f32`, `progress: ProgressMetrics`, `divider_thickness: f32`, `keybind: KeybindMetrics`, `text_area_min_height: f32`, `standard_switch: StandardSwitchMetrics`, `dialog: DialogMetrics`, `popup_row: PopupRowMetrics`, `select: SelectMetrics`, `popover: PopoverMetrics`, `menu: MenuMetrics`, `popup_backdrop: PopupBackdrop`.

Example fields: `SegmentedMetrics` {`height`, `padding_x`, `radius`, `inset`, `gap`}; `SwitchLook` {`sheen`, `knob_depth`, `track_border`, `track_border_off`, `track_border_on`} (`flat` :164); `DialogMetrics` {`radius`, `padding`, `title`}; `PopupBackdrop` {`sigma`, `fill_alpha`, `fill`} (`NONE` :548, `frosted` :557, `tinted` :562). Most structs have a `kit()` constructor.

### 3.4 `PaletteSeed` / `PaletteFocus` (`tokens/palette.rs`)

| API | Field/variant |
|---|---|
| `PaletteSeed` (:10) | `bg`, `fg`, `accent` (`Color` opaque) |
| `PaletteFocus` (:23) | `Blue` (default), `Accent`, `Ink`, `Custom(Color)` |

### 3.5 Fields overridden by Emza

| Location (`crates/design-system/src/`) | Field | Value |
|---|---|---|
| `theme.rs:174` `Theme::kit()` | seed | `Kit::from_palette_focus(PaletteSeed { bg: p.window, fg: p.text, accent: p.accent }, PaletteFocus::Custom(p.focus))`, cache theo dark × contrast |
| `kit.rs:35` `overlay` | `c.text_muted`; `elevation.overlay`, `elevation.floating` | `theme.text_secondary`; high contrast adds an inset ring of `border_width()` in `border` |
| `kit.rs:89` `primary` (enabled) | `c.bg_icon_button_contrast`, `c.submit_icon`, `c.submit_fg`, `c.submit_hover` | accent; `accent_fg`; `accent_fg`; `accent_fg` alpha 0.12 |
| `kit.rs:89` `primary` (disabled) | `c.bg_icon_button_contrast`, `c.submit_icon`, `c.submit_fg`; `c.submit_highlight`, `c.submit_hover`, `c.contrast_pressed`; `elevation.button_contrast` | light accent (`PRIMARY_DISABLED_ALPHA`, Lô 13; previously `muted_control()`); `TRANSPARENT`; empty |
| `kit.rs:190` `segmented` | `metrics.segmented`; `c.layer_01`, `c.bg_base` | {28, 12, `radius::MD`, 2, 0}; track and pill follow dark/light |
| `kit.rs:212` `switch` | `metrics.switch_look`; `c.knob`, `c.knob_on` | {`sheen: false`, `knob_depth: false`, `track_border: 1`, off `border_strong`, on `TRANSPARENT`}; `c.white` |
| `components/icon.rs:158` | `c.icon_muted` | `theme.text_secondary` |

## 4. Outside rune-kit but UI-related

Crates in `.../71add23/crates/` and `themes/`. Licence `workspace` = MIT. The Emza column follows Emza's `Cargo.lock`.

| Crate | Package | Purpose (per `description`) | License | Used by Emza? |
|---|---|---|---|---|
| `crates/procwatch` | `procwatch` | In-app memory/CPU monitoring, loopback JSON endpoint | MIT (`publish = false`) | None |
| `crates/rune` | `rune` | UI framework GPU (wgpu, winit): keyed element tree, Taffy layout, springs, headless tooling | MIT | Direct (`Cargo.toml:60`) |
| `crates/rune-cli` | `rune-cli` | CLI to create/check/run Rune apps, hot reload | MIT (`publish = false`) | None |
| `crates/rune-core` | `rune-core` | Non-GPU primitives: colours, tokens, themes, shapes, state machines, clock, tasks, preferences | MIT | Indirect (through `rune`) |
| `crates/rune-edit` | `rune-edit` | Plain/rich text editing, undo, IME composition, HTML import/export, key events | MIT | Indirect (through `rune`) |
| `crates/rune-fx` | `rune-fx` | Effects: glow, pulse, electricity, fire, motion blur, distortion | MIT | None |
| `crates/rune-gpu` | `rune-gpu` | GPU adapter selection, Metal backend, springs on the GPU | MIT | Indirect (through `rune`) |
| `crates/rune-highlights` | `rune-highlights` | Pierre's Highlights highlighter translated from WebAssembly to Rust at build time, 80 languages | MIT AND Apache-2.0 (separate `vendor/LICENSE.md`) | No (feature `syntax` off) |
| `crates/rune-i18n` | `rune-i18n` | Message catalog with compile-time key checks, CLDR plurals, numbers, lists, system language | MIT (`publish = false`) | None |
| `crates/rune-image` | `rune-image` | Image decoding, mips, atlas, SVG/AVIF, app icon rasterisation | MIT | Indirect (through `rune`, `rune-text`) |
| `crates/rune-kit` | `rune-kit` | Themable components that read only `Kit` tokens | MIT | Direct, only `emza-design-system` (`Cargo.toml:62`, `default-features = false`) |
| `crates/rune-knobs` | `rune-knobs` | Live tweak values and the ⌘⇧K panel | MIT | None |
| `crates/rune-light` | `rune-light` | Real-time lighting: SDF soft shadows, bevel, god rays, GI | MIT | None |
| `crates/rune-luau` | `rune-luau` | Sandboxed Luau scripting for UI, hot reload | MIT | None |
| `crates/rune-mac` | `rune-mac` | macOS helpers: remember the window frame, full screen, relaunch, notifications | MIT | None |
| `crates/rune-media` | `rune-media` | Video/audio playback, zero-copy native surfaces, audio recording | MIT | Indirect (through `rune`) |
| `crates/rune-mermaid` | `rune-mermaid` | Native Mermaid diagrams (flowchart, sequence, state) | MIT | No (feature `mermaid` off) |
| `crates/rune-motion` | `rune-motion` | Runtime animation: spring, track, presence, layout/matched-geometry | MIT (`publish = false`) | Indirect (required dependency of `rune-kit`, `rune`, `rune-core`) |
| `crates/rune-notify` | `rune-notify` | macOS/Windows/Linux system notifications | MIT | None |
| `crates/rune-perf` | `rune-perf` | Bounded local performance recording | MIT | None |
| `crates/rune-ref` | `rune-ref` | CPU reference renderer for the instance stream | MIT | None |
| `crates/rune-register` | `rune-register` | One-line self-registration of stories/scenes/knob groups | MIT (`publish = false`) | None |
| `crates/rune-spell` | `rune-spell` | Platform spell checking (ISpellChecker, NSSpellChecker, Hunspell) | MIT | Indirect (through `rune`) |
| `crates/rune-staging` | `rune-staging` | Per-frame GPU upload through reused staging memory | MIT (`publish = false`) | Indirect (through `rune`, `rune-gpu`, `rune-media`) |
| `crates/rune-taffy` | `rune-taffy` | Retained layout store running Taffy's Flexbox/Grid/Block | MIT | Indirect (through `rune`) |
| `crates/rune-text` | `rune-text` | Shaping, text layout, font lookup, glyph rasterisation, icons | MIT | Indirect (through `rune`, `rune-edit`) |
| `themes/opencode` | `rune-theme-opencode` | The OpenCode design language (`@opencode/ui` tokens, fonts, icons) as a rune-kit theme | MIT; the `assets/fonts` fonts have their own licences (`Inter-LICENSE.txt`, `IBMPlexMono-LICENSE.txt`) | None |

Note: `Cargo.lock` also has `rune-tiny-skia-path` 0.11.4 (source `vendor/tiny-skia-path`, outside `crates/`), indirectly through `rune-text`. The rune-kit `math` feature ships KaTeX fonts under SIL OFL 1.1 (`THIRD_PARTY_NOTICES.md:9-12`).

## 5. Summary

| Metric | Value |
|---|---|
| `pub use` trong `lib.rs` | 159 = 145 type/trait + 9 fn + 5 module |
| Declared directly in `lib.rs` | 2 enum (`State`, `ControlSize`), 1 fn (`root`), 11 `pub mod` |
| Total at the crate root | 147 types/traits, 10 fns, 16 modules; 12 re-exports need a feature (11 `markdown`, 1 `mermaid`) |
| Groups in the catalog | 10 |
| Table rows per group | Controls 16, Overlays 11, Containers 7, Feedback 4, Shell 14, Tree/List 5, Text/Content 9, Canvas 3, Tokens 12, Helpers 8 (89 total) |
| Ảnh demo | `demo/kit` 34 (all assigned in the Demo column; `index-*` are gallery index pages); additionally `settings-*` 2, `demo/opencode` 8, `demo/light` 5, `demo/text` 21 |

### Gap: what a desktop chat needs but the kit lacks

| Need | Source lookup result | Approach |
|---|---|---|
| Chat bubble / message row | No type; grepping `bubble`, `Message` finds no component. There are `Markdown` (`streaming`, `hard_breaks` :489, `trailing_on_last_line` :623), `Card`, `Collapsible` | Keep Emza's `components/message_bubble.rs`, using `Markdown` inside once the feature is enabled |
| IME in the composer | The kit does not implement IME; Rune core/`rune-edit` handle it. IME commit is tested into `TextArea::plain` (`tests/integration/text_area_chrome.rs:58`), `on_submit` commits the composition (`text_input/mod.rs:331`), Combobox Enter is safe while composing. No test found for preedit (marked text) or candidate window placement for `TextArea` | Telex/VNI behaviour in the composer: UNKNOWN until a dedicated POC |
| Avatar | No `Avatar` type; only an `avatar(El)` slot on `SidebarRow` (`shell/sidebar.rs:380`) and `TabItem` (`shell/tab_strip.rs:219`) | Use Emza's `components::Avatar` (`crates/design-system/src/components/avatar.rs`), plug the `El` into the slot |
| Connection status banner | No `Banner` (grepping `banner` finds only markdown tests) | Keep `components/connection_banner.rs`; can be composed from `Card` (accent) or `Toast` |
| Command palette | No dedicated component (grepping `CommandPalette` finds nothing; `ScrollBarStyle::menu_scroll` only mentions the name in docs :263-264). `Combobox` is a trigger-attached select with a search box; `PopupList` lets the app keep its own field, `build_list` can be embedded in its own panel (rune-kit `README.md:107-113`) | Compose `Dialog` + `TextInput` + `PopupList::build_list` |
| Virtualised, bottom-pinned message list | No chat log list; only `Table::stick_bottom`, `Sidebar::virtual_rows` | Custom-built on Rune core scrolling + `ScrollBar` |
| Standalone attachment chip | Only pills inside `TextInput`/`TextArea` (`pill_*`) | Keep `components/attachment_chip.rs` |
| Localised a11y labels | `ToastRegion` has a fixed label `"Notifications"` (`overlays/toast/mod.rs:133`); the `SplitView` regions are fixed as `"Sidebar"`/`"Inspector"` (`shell/split.rs:714`); no setter | Wrap the region or propose upstream; other labels (`SplitPane::label`, `TabStrip::label`, `Dialog::close_label`) can be changed |

The official gap list (with IDs, readable by the guard) is in the `kit-gaps` block of [`rune-kit-gap-audit.md`](rune-kit-gap-audit.md) section 4; the table above is only the source lookup result.
