# rune-kit catalog (rev `71add23`)

Use this reference to replace custom-rendered Emza UI with `rune-kit` components. It lists only names found by searching the source at the revision below.

| Item | Value |
|---|---|
| Repo / rev | `https://github.com/anomalyco/rune` @ `71add23e500d76f4fc62802b5b8203ed111c6c03` (pinned in the Emza workspace `Cargo.toml`, lines 60-62) |
| Crate | `rune-kit` 0.0.1, `license.workspace = true` → MIT (upstream `Cargo.toml`: `license = "MIT"`, `LICENSE`: "Copyright (c) 2026 Anomaly") |
| Description (Cargo.toml) | "Generic, themable components for Rune. Components read only semantic tokens (`Kit`); a theme crate supplies them." |
| Source | `~/.cargo/git/checkouts/rune-c9b805e9ed8a3730/71add23/crates/rune-kit/src/`. The **Source file** column uses paths relative to this directory. `:N` is the declaration line |
| Demo | `demo/kit/*.png` (34 images). `side-*` images show web \| Rune \| differences (rune-kit `README.md:688`). Other images: `demo/settings-{light,dark}.png`, `demo/opencode/` (8, whole app), `demo/light/` (5, `rune-light`), `demo/text/` (21, text measurement) |
| Gallery | `examples/kit-gallery` (features `markdown`, `mermaid`, theme `rune-theme-opencode`). Each scene has a Storybook story ID (`ui-*`, `components-*`, `rune-*`). `--kit neutral` uses the neutral theme (rune-kit `README.md:16`) |
| Notation | Starting in T24, **every** name in the catalog is available through `emza_design_system::kit` (`pub use rune_kit::*`, ADR-0017). **[E]** marks names explicitly re-exported before T24 (Emza used them or had a preset). The app had no usages for unmarked names |

## 1. General usage

- **Builder:** `X::new(..).opt(..).build(&kit) -> El`. Attach handlers through the builder (`.on_press(|s: &mut S| ..)`, with `*_tx` variants taking `Tx`). Disabled components omit handlers (`lib.rs:1-14`).
- **Overlay:** `build(self, k, layer: &mut Vec<El>) -> El` returns the trigger in place and pushes the content to `layer` (`Popover`, `Tooltip`, `HoverCard`, `Menu`, `Select`, `Combobox`). `Dialog::build` and `PopupList::build` only push to `layer` and return nothing. The view mounts with `root(base, layer)` (`lib.rs:303`, key `kit-root`).
- **Toast:** `Toast::build(k) -> El`, `ToastRegion::build(k) -> El`. `ToastRegion` mounts as an overlay through `root` (`overlays/toast/mod.rs:115-116`). It takes no `layer` parameter.
- **Stateful builders:** `Table`, `Tree`, and `DiffView` use `build(self, s: &S, k)`. Other forms include `TreeItem::build(self, k, row, style)`, `Canvas::build(self, zoom, size)`, `Stage::build(self, zoom, k, size)`, `Preview::build(self, zoom, k, window, reduced_motion)`, `TabStrip::build_layered(self, k, layer)`, and `PopupList::build_list(self, k) -> El`.
- **`State`** (`lib.rs:221`): `Rest` (default), `Hover`, `Pressed`, `Focus`, `Disabled`. It forces a state, for example in `SegmentedControl::segment_state`.
- **`ControlSize`** (`lib.rs:234`, `#[non_exhaustive]`): `Mini`, `Small`, `Regular` (default), `Large`, `ExtraLarge`. Uses AppKit push button heights of 16/20/24/28/36 pt.
- **Emza convention:** `apps/*` accesses the kit through `emza_design_system::kit`. Only `emza-design-system` may depend on `rune-kit`. Get `Kit` from `Theme::kit()` (`crates/design-system/src/theme.rs:174`) or a preset in `kit.rs`. Prefer existing Emza wrappers (`components::IconButton`, `Icon`, `Spinner`) over the raw kit components.
- **Features in Emza:** `rune-kit` is declared with `default-features = false` (`Cargo.toml:62`), so `syntax`, `markdown`, `mermaid`, and `math` are all off. APIs with a Feature entry other than "Always" do not currently compile in Emza. Feature decisions and `cargo deny` results are in ADR-0017 section 5: `markdown` (which brings in `syntax`) is enabled in slice T26, `mermaid` is deferred, and `math` awaits security review.
- **Prior Emza documentation error, corrected in T24:** The opening docs in `kit.rs` previously said that `Dialog` and `Toast` return a trigger in place and push content to the layer. Per the source, `Dialog::build` returns no `El` and `Toast` takes no `layer` (see above).

### Shared focus and keyboard behavior (Rune core, `crates/rune/src/el/focus.rs`)

| Core API | Line | Behavior (per source docs) |
|---|---|---|
| `El::focus_group` | 245 | Arrow keys move between focusable children. Tab enters only the current or selected item. Roles `menu`/`listbox`/`list`/`tree` use Up/Down only. Other groups also use Left/Right. Home/End jump to the start/end. `list`/`tree`/`grid` stop at the boundaries. Menus, popups, and segments wrap (240-244) |
| `El::focus_follows` | 336 | Arrow keys and type-select also activate the focused item. Radio items and tabs always behave this way (334-335) |
| `El::focus_selected` | 277 | Marks the selected item as the entry point to the group |
| `El::focus_return` | 531 | Restores focus to the trigger when removed. With `Cx::focus_into_popovers`, a non-modal dialog takes focus automatically |
| `El::modal` / `modal_trap` / `modal_click_outside` | 669 / 683 / 698 | Traps focus within the modal |
| `El::on_escape` | 694 | Unmodified Escape closes the topmost surface. It is ignored during IME composition, and focus returns to the trigger on closing (687-693) |
| IME | `runtime/input/keys.rs:591` `ime`, `app/hooks.rs:105` `on_ime`, `el/layout/pointer.rs:63` `ime_cursor`, `:118` `ime_purpose` | Rune core and `rune-edit` handle IME for the kit |

## 2. Components by group

### 2.1 Controls

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard support |
|---|---|---|---|---|---|
| **[E]** `Button`; `ButtonVariant` {`Neutral` (default), `Danger`, `Warning`, `Outline`, `Contrast`, `Submit`, `Ghost`, `GhostMuted`, `GhostFaint`, `Loading`}; `ButtonSize` (deprecated: `Small`, `Normal`, `Large`). Main methods: `variant`, `control_size`, `icon`, `rolling`, `label_with`, `expanded`, `pressed`, `help`, `shortcut`, `show_shortcut`, `on_press(_tx)`. Emza presets: `kit::primary_button`, `kit::dialog_button`, `kit::primary` | `controls/actions.rs:174` (variant :22, size :14) | `side-ui-button--all-states-{light,dark}.png` | Always | Text buttons in dialogs, Settings, and toolbars. Send uses `Submit` through `kit::primary` | Role `button` (:356). Focusable when interactive and outside the `Disabled` state (:122). `help` becomes the description and `shortcut` becomes the hint. Supports `expanded`/`pressed`. Tests `tests/a11y/controls.rs:25`, `:68`, `:87` |
| `IconButton`; `IconButtonVariant` {`Neutral`, `Contrast`, `Submit`, `Ghost`, `GhostMuted`}. Methods: `label`, `help`, `shortcut`, `expanded`, `pressed`, `control_size`, `on_press(_tx)` | `controls/actions.rs:407` (variant :393) | — | Always | Icon buttons in the title bar/composer. Use Emza's existing `components::IconButton` wrapper | Role `button` (:525). `label` is the accessible name. Tests `tests/a11y/controls.rs:25`, `:68` |
| **[E]** `Checkbox`: `new(checked)`, `label`, `hide_label`, `description`, `indeterminate`, `icon`, `on_toggle(_tx)` | `controls/checkbox.rs:8` | — | Always | On/off options in forms and multiple selection | Role `checkbox` (:94), focusable when enabled (:113). Test `tests/a11y/controls.rs:161` |
| **[E]** `Switch`: `new`, `label`, `hide_label`, `description`, `standard`, `web`, `flat`, `control_size`, `on_toggle(_tx)`. Emza presets: `kit::switch` | `controls/switch.rs:9` | — | Always | Settings toggle | Role `switch` (:111), focusable (:125). Space toggles it. Tests `tests/a11y/controls.rs:161`, `tests/integration/switch_snap.rs` |
| `RadioGroup` (`label`, `description`, `item`, `disabled`, `invalid`, `surface`); `RadioItem` (`new(label, checked)`, `surface`, `description`, `on_select(_tx)`); `RadioSurface` {`Base`, `Layer1`} | `controls/radio.rs:129` (item :19, surface :11) | — | Always | Choose one of several options with descriptions | `radiogroup` + `focus_group` (:170). Each item uses `radio` + `focus_selected` (:110). Test `tests/a11y/controls.rs:216` |
| **[E]** `SegmentedControl`: `new(labels, selected)`, `label`, `width`, `fit`, `segment_state`, `icon`, `icons`, `trailing`, `help`, `shortcut`, `description`, `controls`, `as_tabs`, `on_pick`, `labels_fit`. Emza presets: `kit::segmented` | `controls/segmented.rs:55` | — | Always | Switch between a small set of modes (light/dark/system appearance) or small inspector tabs (`as_tabs`) | `tablist` with `as_tabs`, otherwise `radiogroup`, both with `focus_group` (:361-362). Tests `tests/a11y/controls.rs:216`, `:589`, `tests/integration/segmented.rs` |
| `Slider`: `new(key, value)`, `range`, `step`, `label`, `hide_label`, `value_text`, `control_size`, `width`, `on_change(_tx)` | `controls/slider.rs:178` | `settings-{light,dark}.png` (`examples/settings` uses `Slider::new`) | Always | Continuous Settings values (font size, opacity) | Role `slider` (:346). Arrows move 1 step, PageUp/PageDown move 10 steps, Home/End go to the boundaries, RTL reverses direction, and Escape restores the previous value. AccessKit Increment/Decrement/SetValue (docs :156-158). Tests `tests/a11y/controls.rs:316`, `tests/a11y/web_mirror.rs:110` |
| **[E]** `Field`: `new`, `label`, `info`, `prefix`, `suffix`, `control` | `controls/field.rs:68` | — | Always | Wrap `TextInput`/`TextArea`/`Select` with a label and help in a dialog | Role `group` (:107). Names the inner editor and provides help/error descriptions. Tests `tests/a11y/controls.rs:369`, `:394` |
| **[E]** `TextInput`: `new`, `placeholder`, `label`, `large`, `description`, `text_style`, `height`, `width`, `leading_icon(_size)`, `plain`, `trailing`, `copy_button`, `clear_button`, `invalid`, `read_only`, `secure`, `revealed`, `spellcheck`, `auto_complete`, `active_descendant`, `on_edit`, `on_submit`, `on_action`, `on_change`, `on_key`. Rich-text forwarders (`spans`, `decorations`, `rich_style`, `line_fill(s)`, `pill_icon`, `pill_image`, `pill_style`, `pill_colors`, `pill_copy_text`, `caret_*`, `selection_*`, `input_mode`, `autofill`) and hooks (`on_blur`, `on_focus_change`, `field_menu`, `on_input_paste`, `on_input_copy`, `on_pill_press`) | `controls/text_input/mod.rs:463` (macro rich :112, hook :206) | `side-ui-text-input--states-{light,dark}.png`, `pills-styled.png` | Always | Thread search, renaming, and dialog fields | Role `textbox` (:749). Clear/copy buttons have role `button` (:101). `on_submit` commits IME composition first (:331). `read_only` blocks edits through IME (:651). Tests `tests/a11y/controls.rs:369`, `tests/a11y/auto_complete.rs:11`, `tests/integration/text_input_read_only.rs:18` |
| **[E]** `TextArea`: `new`, `placeholder`, `label`, `description`, `width`, `rows`, `auto_grow(min, max)`, `max_height`, `plain`, `trailing`, `scroll_bar(_styled)`, `wrap_anywhere`, `line_home_end`, `invalid`, `read_only`, `secure`, `spellcheck`, `on_edit`, `on_submit`, `on_key`, `on_change`, with the same rich-text forwarders/hooks as `TextInput` | `controls/text_input/area.rs:19` | `rich-editor.png`, `pills-styled.png` | Always | Chat composer: `plain` (no fill/border/focus outline, :165-166) + `auto_grow` + `on_submit` + `@` pill | Role `textbox` (:351, :357). `tests/integration/text_area_chrome.rs:58` tests IME commit into `TextArea::plain`. `tests/a11y/controls.rs:484` checks that the scroll bar is hidden from a11y |
| **[E]** `TextField` (legacy): `new`, `placeholder`, `hide_label`, `ghost`, `multiline`, `copyable`, `trailing`, `on_action`, `description`, `error`, `disabled`, `on_edit`, `on_submit` | `controls/text_input/field.rs:12` | — | Always | Maintain legacy code only. Prefer `TextInput`/`TextArea` | Role `textbox` (:180). Test `tests/a11y/controls.rs:369` |
| `NumberField`: `new`, `min`, `max`, `range`, `step`, `page_step`, `decimals`, `integer`, `fixed_decimals`, `allow_empty`, `placeholder`, `prefix`, `suffix`, `stepper`, `label`, `invalid`, `read_only`, `on_change(_tx)`, `on_commit(_tx)`, `on_key`; `NumberFieldState` (`value`, `as_i64`, `set_value`, `is_invalid`) | `controls/number_field/mod.rs:133` (state :25) | — | Always | Numeric settings (timeout, display limits) | Role `spinbutton` (:459), editor `textbox` (:529), and stepper `button` (:712). Up/Down/PageUp/PageDown change the value and Left/Right move the caret. Test `tests/integration/number_field.rs:270` |
| `ShortcutRecorder`: `new`, `label`, `on_change`, `error_message`, `allow_unmodified`, `width`, `disabled`; `ShortcutRecorderState` (`begin`, `cancel`, `is_recording`, `error`, `keycaps`); fn `shortcut_error_message` | `controls/shortcut_recorder.rs:299` (state :10, fn :183) | — | Always | Assign keyboard shortcuts in Settings | Role `button` (:260), with `alert` for errors (:285). Click/Enter/Space begins recording, Escape cancels, and Backspace clears (:114-115, :292). Test `tests/a11y/controls.rs:569` |
| `ColorPicker`: `new(Hsv)`, `label`, `size`, `swatches`, `disabled`, `on_change`, `hex_field`, `eyedropper`, `sync_hex`; `Hsv` | `controls/color_picker/mod.rs:58` (`Hsv`: `controls/color_picker/hsv.rs:24`) | — | Always | Unneeded for now. Reserve for accent color selection | `slider` (:193, :210), `group` (:229), swatch `radiogroup` + `focus_group` (:287) / `radio` (:298). Arrow keys and PageUp/PageDown (:415-420). No a11y tests found (only hex unit tests in `controls/color_picker/tests.rs`) |
| **[E]** `State` (re-export `KitState`) | `lib.rs:221` | — | Always | Force a segment/snapshot state | Not applicable |
| **[E]** `ControlSize` | `lib.rs:234` | — | Always | Match control size to Emza density | Not applicable |

### 2.2 Overlays

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard support |
|---|---|---|---|---|---|
| **[E]** `Popover`: `new`, `trigger`, `padding`, `title`, `label`, `description`, `child`, `open`, `placement`, `gutter`, `backdrop_blur`, `surface_fill`, `on_close(_tx)`, `modal_wheel_outside`; **[E]** `Placement` {`Top`, `TopStart`, `TopEnd`, `Bottom`, `BottomStart`, `BottomEnd`, `Left`, `LeftStart`, `LeftEnd`, `Right`, `RightStart`, `RightEnd`} | `overlays/overlay.rs:230` (`Placement` :25) | — | Always | Button-anchored panel (run details, filters) | Content has role `dialog` and returns focus to the anchor via `focus_return` (:388-390). Escape uses `on_escape` when `k.popover_escape` is set (:423). Tests `tests/a11y/overlays.rs:235`, `:545`, `tests/integration/popover_escape.rs:35`, `popover_focus.rs:28` |
| **[E]** `Tooltip`: `new`, `trigger`, `text`, `label`, `child`, `appearance`, `open`, `placement`, `font`, `ink`, `build(k, layer)`, `render(&TooltipStyle, layer)`; `TooltipAppearance` {`Compact`, `Standard`, `Large`}; `TooltipStyle` (`from_kit`, `neutral`) | `overlays/overlay.rs:620` (appearance :454, style :465) | — | Always | Labels for icon buttons. The app controls `open(hovered)` | Role `tooltip` (:723), describes the trigger (:701). Test `tests/a11y/overlays.rs:235`. Opening on focus was not found in the source (the app controls `open`) |
| **[E]** `HoverCard`: `new`, `trigger`, `child`, `open`, `placement`, `gutter`, `min_width`, `max_width`, `width`, `on_hover(_tx)`, `role`, `label`, `backdrop_blur`, `surface_fill` | `overlays/hover_card.rs:11` | — | Always | Hover preview (link, file chip, mention) | Default role `group`, configurable through `role` (docs :138-139, :146). Tests `tests/a11y/overlays.rs:479`, `tests/integration/hover_card.rs` |
| **[E]** `Menu`: `new`, `label`, `trigger`, `item`, `separator(_keyed)`, `group_label`, `open`, `standard`, `placement`, `gutter`, `min_width`, `at`, `on_close(_tx)`, `modal_secondary_repost`, `modal_wheel_outside`, `from_popup_menu` (`overlays/popup_menu.rs:118`); **[E]** `MenuEntry` {`Item(Box<MenuItem>)`, `Separator`, `Label(String)`}; **[E]** `MenuItem`: `new`, `key`, `a11y_label`, `icon`, `lead`, `shortcut`, `badge`, `description`, `danger`, `checked`, `submenu(entries, open)`, `on_submenu`, `submenu_placement`, `submenu_min_width`, `on_select(_tx)` | `overlays/menu/mod.rs:130` (entry :108, item `overlays/menu/item.rs:16`) | `side-ui-menu--rich-{light,dark}.png` | Always | Thread/message "…" menu | Role `menu` + `focus_group` (:414). Items are focusable and use `focus_selected(checked)` (item.rs:393). Right/Enter/Space open a submenu and Left/Escape close it, with directions reversed in RTL (item.rs:327-333, :378, mod.rs:103-104). Tests `tests/a11y/overlays.rs:182`, `:646`, `tests/integration/menu_submenu_nav.rs:95`, `menu_submenu_keys.rs:250` |
| **[E]** `Select`: `new(key, options)`, `grouped`, `details`, `width`, `fill`, `menu_width`, `current`, `placeholder`, `label`, `open`, `step_closed`, `invalid`, `appearance`, `highlighted`, `placement`, `on_toggle(_tx)`, `on_close(_tx)`, `on_choose`, `trigger`, `modal_wheel_outside`; `SelectAppearance` {`Inline`, `Field`} | `overlays/select.rs:49` (appearance :22) | `side-ui-select--grouped-{light,dark}.png` | Always | Choose a provider/model/role from a short list (data from config) | Focusable `combobox` trigger (:421), popup `listbox` + `focus_group` + `focus_return` (:381), and `option` (:347). On the closed trigger, Up/Down change the selection when `step_closed` is set and open the list otherwise. Alt+Down/Space open it (docs :173-176). Tests `tests/a11y/overlays.rs:273`, `:308`, `:609`, `:806`, `tests/integration/select_keyboard.rs:25`, `:135` |
| `Combobox<S>`: `new(key, &state, &options, lens)`, `label`, `current`, `placeholder`, `search_placeholder`, `search_label`, `empty_message`, `width`, `max_height`, `placement`, `trigger`, `disabled`, `animate_filtering`, `on_choose`, `modal_wheel_outside`; `ComboboxOption`; `ComboboxState`; `ComboboxPhase` {`Closed`, `Open`}; `ComboboxEvent` {`Toggle`, `Close`, `Edited`, `Highlight`}; `ComboboxEffect` {`Reveal`} | `overlays/combobox.rs:387` (option :13, state :32, phase :38, event :45, effect :57) | `settings-{light,dark}.png` (`examples/settings` uses `Combobox::new`) | Always | Choose from a long list with search (model, language) | Arrow keys wrap. Ctrl-N/P are supported, Enter is safe during IME composition, and Escape closes (:2, :158, :250). The search field reports `AutoComplete::List`. Tests `tests/a11y/overlays.rs:345`, `:374`, `tests/a11y/auto_complete.rs:41`. IME: `tests/integration/combobox.rs:92` |
| `PopupList<S>`: `new(key, anchor)`, `anchor`, `anchored`, `placement`, `side`, `align`, `offset`, `gutter`, `open`, `width`, `max_height`, `padding`, `row_radius`, `items`, `item`, `active`, `empty_message`, `label`, `animate_filtering`, `on_active`, `on_choose`, `on_close`, `modal_wheel_outside`, `build_list`, `build`; `PopupItem`: `new(id, label)`, `label_with`, `description`, `leading`, `trailing`, `disabled` | `overlays/popup_list.rs:356` (item :16) | `popup-list.png` | Always | Composer popups for `@` mentions and `/` commands | The popup does not take focus. The app handles keys from the field (docs :351-355). `listbox` (:250), `option` (:310). Tests `tests/integration/popup_list.rs:187` (the active item updates a11y), `:266` (clicking padding keeps composer focus), `tests/a11y/overlays.rs:749` |
| **[E]** `Dialog`: `new(key, title)`, `open`, `description`, `child`, `width`, `fit`, `click_outside`, `close_label`, `close_disabled`, `close_button`, `on_close`, `build(k, layer)` (returns no `El`). Emza preset: `kit::dialog`, `kit::dialog_body`, `kit::dialog_actions`, kit `kit::overlay` | `overlays/dialog.rs:9` | — | Always | Confirm deletion, rename, and show short forms | Role `dialog`, with the title as its name and the description as its description. Modal behavior uses `.modal(true, f)` + `modal_click_outside`, or `modal_trap()` if there is no `on_close` or closing is disabled. Escape, the close button, and outside clicks call `on_close`. The scrim is `a11y_hidden`. Tests `tests/a11y/overlays.rs:34`, `:54`, `:133`, `tests/integration/dialog_select.rs:21` |
| **[E]** `Toast`: `new(key, title)`, `description`, `icon(k, i)`, `lead`, `action`, `on_close`, `closable`, `build(k) -> El` | `overlays/toast/mod.rs:9` | `side-ui-toast--all-examples-{light,dark}.png` | Always | Brief notifications (copied, send failed, reconnected) | Role `status`, with the title as its label (:98). The close `button` is focusable (:84-89). Test `tests/a11y/overlays.rs:458` |
| **[E]** `ToastRegion`: `new`, `toast`, `build(k) -> El` | `overlays/toast/mod.rs:117` | — | Always | Lower-right toast region (32 from the right, 48 from the bottom), mounted through `root` | Role `region`, with fixed label `"Notifications"` (:132-133) and no setter. Test `tests/a11y/overlays.rs:458` |
| **[E]** `ToastStack<O>`: `entries`, `entries_mut`, `front`, `stack`, `next_due`, `place`, `page`, `step`; **[E]** `ToastStackState` {`Collapsed`, `Expanded`, `Held`}; `ToastEntry`; `ToastTimer` {`Forever`, `Running`, `Paused`}; `ToastPage` {`Shown`, `Hidden`}; `ToastEvent` {`Shown`, `Dismissed`, `PointerOver`, `PointerLeft`, `Pressed`, `Released`, `Hotkey`, `Escape`, `Tick`, `Page`}; `ToastEffect` {`Pulse`, `Closed`, `WakeAt`}; `ToastPlacement`; module `toast_stack` (`GAP`, `PEEK`, `SHRINK`, `VISIBLE`, `MOVE_SECS`, `FADE_SECS`, `CONTENT_FADE_SECS`) | `overlays/toast/stack.rs:43` (entry :53, timer :62, page :74, state :83, event :98, effect :122, placement :133) | — | Always | Toast stack state machine (deduplication, timers, hover expansion). The app renders it with `Toast` | Does not render. The app maps keys to `ToastEvent::Hotkey` (Alt+T, following Sonner) and `ToastEvent::Escape` (:111-114). No tests found in the source |

### 2.3 Containers

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard support |
|---|---|---|---|---|---|
| `Accordion` (`new`, `item`, `width`); `AccordionItem` (`new`, `expanded`, `child`, `on_toggle(_tx)`) | `containers/accordion.rs:46` (item :9) | — | Always | Expandable groups in advanced Settings | `group` (:68), panel `region` (:107), trigger `button` + `expanded`. Test `tests/a11y/disclosure.rs:25` |
| `Collapsible`: `new(title, open)`, `ghost`, `arrow_always`, `arrow_end`, `arrow_size`, `trailing`, `child`, `on_toggle(_tx)` | `containers/collapsible.rs:13` | — | Always | Collapse a run's logs or tool output in a chat thread | `group` (:110), `region` (:112), and a focusable trigger `button` + `expanded` (:132-135). Tests `tests/a11y/disclosure.rs:25`, `tests/integration/collapsible.rs:34` |
| **[E]** `Card`: `new`, `accent`, `title(t, icon)`, `description`, `action`, `child` | `containers/card.rs:8` | `side-components-card--warning-{light,dark}.png` | Always | Inline warning or information cards. Emza's Settings cards use custom `kit::settings_card` without `Card` | Role `group` with the title as its name (:81). Test `tests/a11y/data.rs:117` |
| **[E]** `Badge`: `new`, `variant`, `standard`, `high_contrast`; **[E]** `BadgeVariant` {`Neutral`, `Accent`, `Subtle`} | `containers/badge.rs:15` (variant :8) | — | Always | Small labels (Beta, unread counts, status) | Role `status` announces changes politely (:56). Test `tests/a11y/controls.rs:263` |
| **[E]** `Divider`: `horizontal`, `vertical` | `containers/badge.rs:67` | — | Always | Separate groups in a panel | Role `separator` (:80). `tests/a11y/controls.rs:263` verifies that it does not become a `splitter` |
| **[E]** `Keybind`: `new(keys)`, `variant`, `keep_case`; `KeybindVariant` {`Neutral`, `Ghost`} | `containers/keybind.rs:16` (variant :10) | — | Always | Show keyboard shortcuts in menus and help | Role `group` (:69), read aloud as, for example, "Ctrl K". Tests `tests/a11y/controls.rs:263`, `tests/integration/keybind.rs:91` |
| `RollingText`: `new(key, text)`, `font`, `color`, `spring`, `stagger`, `from`, `value`, `trailing`; const `SPRING` | `containers/rolling_text.rs:98` (`SPRING` :112) | — | Always | Animated counters (elapsed run time, item counts) | Role `text` (:195), read aloud as a full string rather than glyph by glyph. Test `tests/a11y/controls.rs:263` |

### 2.4 Feedback

See 2.2 for Toast (module `overlays`).

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard support |
|---|---|---|---|---|---|
| `Spinner`: `new`, `size`, `color` | `feedback.rs:20` | — | Always | Running/loading indicator. Use Emza's existing `components::Spinner` wrapper | Role `progressbar`, label `Label::Loading` (:45). It stays static with reduced motion (docs :14-18). Test `tests/a11y/controls.rs:263` |
| `Loader`: `new`, `size`, `color` | `feedback.rs:79` | — | Always | Circular loading indicator (docs :76-78) | Role `progressbar` (:99). Reduced motion stops it at 12 o'clock (docs :77-78). Test `tests/a11y/controls.rs:263` |
| `Progress`: `new(Option<f32>)`, `label`, `show_value` | `feedback.rs:125` | — | Always | Upload/indexing progress. `None` means indeterminate | Role `progressbar` (:146), `range_value` + `%` value. An indeterminate indicator has no value. Test `tests/a11y/controls.rs:263` |
| `ProgressCircle`: `new(value)`, `size`, `label` | `feedback.rs:192` | — | Always | Small progress indicator beside a thread row or footer | Role `progressbar` (:213), value in `%`. Test `tests/a11y/controls.rs:263` |

### 2.5 Shell

Outside the crate root, the following are available only under `rune_kit::shell::*`: `PaneMotion`, `SidebarPeek`, `is_sidebar_toggle`, `SidebarToggle`, `RowStatus`, `INDENT`, `ROW_HEIGHT`, `TOOLBAR_HEIGHT`, `BAND_PAST`, the `Tab*` types (except `TabStrip`), `TearOutSpec` (`shell/mod.rs:19-26`), and the `SIDEBAR` and `INSPECTOR` icons (`:31`, `:37`).

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard support |
|---|---|---|---|---|---|
| `SplitView`: `new(main)`, `sidebar`, `inspector`, `toolbar`, `titlebar_inset`, `hide_sidebar_toggle`, `sidebar_toggle`, `frame_inset`, `flat_main`, `toolbar_in_panel`, `sidebar_padding`, `pane_motion`, `sidebar_peek`, `reduced_motion`, `grip_tab_stop`, `grip_step`, `grip_labels`; `shell::SidebarToggle` | `shell/split.rs:167` (toggle :53) | `shell-{light,dark}.png` | Always | Main window frame: thread sidebar, chat, inspector | `main` (:458), `region` for Sidebar/Inspector (:714), grip `separator` (:742). On the grip, Left/Right resize (Shift for a larger step, honoring RTL), Home resets, End maximizes, and Enter/Space reset (:539-565). Tests `tests/a11y/shell.rs:34`, `:88`, `:118`, `:220`, `tests/integration/shell_split.rs:368` |
| `PaneState`: `new`, `range`, `collapsed`, `with_width`, `width`, `is_open`, `set_width`, `set_open`, `toggle`, `peek`, `reset_width`, `drag_to`; const `MIN` 160, `MAX` 480; `shell::PaneMotion`, `shell::SidebarPeek`, `shell::is_sidebar_toggle` | `shell/pane.rs:15` (MIN/MAX :75-76, motion :265, peek :373, toggle fn :454) | `shell-peek.png` | Always | Save sidebar/inspector width and open state in preferences | `is_sidebar_toggle`: ⇧⌘B (Ctrl+Shift+B outside macOS), plus ⌃⌘S on macOS. The app calls it from `on_key` (:448-451). Tests `tests/integration/shell.rs:109`, `:186` |
| `Page`: `new`, `title`, `center`, `leading`, `trailing`, `toolbar`, `titlebar_inset`, `past_lights`, `frame_inset`, `flat_main`, `toolbar_in_panel` | `shell/split/page.rs:13` | `shell-page.png` | Always | Full-window screens (Settings, onboarding) that align pixel-for-pixel with `SplitView` | Names the toolbar. Tests `tests/a11y/shell.rs:97`, `tests/integration/shell.rs:602` |
| **[E]** `SplitPane`: `new(axis, ratio, first, second)`, `horizontal`, `vertical`, `key`, `handle_key`, `min_first`, `min_second`, `min_sizes`, `divider_width`, `handle_size`, `divider_color`, `active_color`, `label`, `tab_stop`, `step`, `on_change(_tx)`, `on_double_press(_tx)`; **[E]** `SplitAxis` {`Horizontal`, `Vertical`}. Emza preset: `kit::split_pane` | `shell/split_pane.rs:209` (axis :31) | — | Always | Split chat from the inspector/diff | `separator` + orientation (:471), with default label `"Resize panes"` (:26). With `tab_stop`: Left/Right (horizontal) or Up/Down (vertical), Home/End (:362-379), and Enter/Space for double-press (:402-404). Tests `tests/integration/shell_split_pane.rs:267`, `:404` |
| **[E]** `Sidebar`: `new`, `inset`, `header_gap`, `header_padding`, `row_gap`, `row_height`, `label`, `header`, `footer`, `section`, `child`, `virtual_rows`; `shell::ROW_HEIGHT` (28), `shell::INDENT` (16). Emza preset: `kit::sidebar` | `shell/sidebar.rs:34` (consts :15, :20) | `shell-{light,dark}.png` | Always | Thread/project list on the left | `list` + `focus_group` + `focus_follows` (:133): one Tab stop, with arrow keys and typing to change the selection. Tests `tests/a11y/shell.rs:34`, `tests/integration/shell.rs:190` |
| **[E]** `SidebarHeader`: `new`, `collapsed`, `count`, `action`, `on_toggle` | `shell/sidebar.rs:170` | — | Always | Group title with a count and action button | `button` + `expanded` if it toggles, otherwise `heading` (:238-240). Test `tests/a11y/shell.rs:34` |
| **[E]** `SidebarSection`: `new`, `key`, `collapsed`, `count`, `action`, `on_toggle`, `row`, `rows` | `shell/sidebar.rs:247` | — | Always | Thread groups (Pinned, Recent) | Role `group` + label (:293). Test `tests/a11y/shell.rs:34` |
| **[E]** `SidebarRow`: `new`, `icon`, `avatar(El)`, `subtitle`, `title_style`, `subtitle_style`, `subtitle_color`, `select_only`, `height`, `detail`, `badge`, `trailing`, `status`, `on_close`, `selected`, `depth`, `on_select`, `on_double_click`, `reorder(_tx)`, `renaming`; `shell::RowStatus` {`Busy`, `Attention`, `Unread`, `Other(El)`} | `shell/sidebar.rs:329` (status :302) | `shell-{light,dark}.png` | Always | Thread row with busy/unread state and inline renaming | `listitem` (:702). Escape cancels renaming (:553). Tests `tests/a11y/shell.rs:34`, `tests/integration/shell.rs:515`, `:570` |
| `Reorder`: `new`, `gap`, `landing`, `cancel_outside_x`, `dragging`, `target`, `offset`, `pitch`, `shift`; `ReorderLanding` {`Nearest`, `HalfRow`} | `shell/reorder.rs:35` (landing :23) | — | Always | Drag and drop to reorder pinned threads | Preserves the `listitem` role, position in the set, and navigation keys. Tests `tests/a11y/shell.rs:139`, `tests/integration/reorder.rs` |
| **[E]** `TabStrip`: `new(key, orientation)`, `tabs`, `lazy_tabs`, `breaks`, `active`, `viewport_width`, `overflow`, `gap`, `row_height`, `select_on_drag_start`, `tear_out`, `matched_prefix`, `reorder_spring`, `trailing_action`, `trailing_width`, `drag_state`, `fill`, `close_icon`, `hover_none`, `close_tab_stop`, `busy_indicator`, `words`, `label`, `on_select`, `on_close`, `on_double_click`, `on_hover`, `on_reorder`, `on_tear_out`, `on_tear_move`, `build_layered`; `shell::TabOrientation` {`Horizontal`, `Vertical`}, `shell::TabDensity` {`Full`, `Compact`, `IconOnly`}, `shell::TabOverflow` {`ShrinkThenScroll`, `Scroll`}, `shell::TabBreak`, `shell::TabWords`, `shell::TabSlot`, `shell::BAND_PAST` | `shell/tab_strip.rs:396` (orientation :26, density :36, overflow :49) | — | Always | Tabs for multiple open chats or inspector views | `tablist` + `focus_group` (`shell/tab_strip/layout.rs:364`, `:377`), default label `"Tabs"` (layout.rs:169), and `tab` (`shell/tab_strip/tab.rs:243`). Tests `shell/tab_strip/tests.rs:367` (arrow keys cross breaks), `:60` |
| **[E]** `TabItem`: `new`, `subtitle`, `avatar`, `icon`, `status`, `pinned`, `closable`, `marked`, `pulse`, `editor`, `window_drag`, `decorate`; **[E]** `TabItemStatus` {`Busy`, `Attention`, `Unread`, `Failed`} | `shell/tab_strip.rs:206` (status :101) | — | Always | A chat tab with status | Role `tab` (`shell/tab_strip/tab.rs:243`). Same tests as `TabStrip` |
| `shell::TabDragState`, `TabDragPhase` {`Idle`, `Pressed`, `Dragging`, `Dropping`}, `TabDragMode` {`Reorder`, `TearOut`}, `TearOutSpec`, `TabReorder`, `TabTearOut`, `TabTearMove` | `shell/tab_strip/drag.rs:18` (phase :59, mode :104, spec :126); `shell/tab_strip.rs:114`, `:122`, `:138` | — | Always | Drag a tab into a separate window (unneeded for now) | Releasing a drag leaves the next keypress intact: `shell/tab_strip/tests.rs:60` |
| **[E]** `WindowTitlebar`: `from_insets(ChromeInsets)`, `key`, `height`, `top_padding`, `leading_padding`, `trailing_padding`, `gap`, `fill`, `leading`, `tabs`, `trailing`, `direction`. Emza preset: `kit::titlebar` | `shell/titlebar.rs:18` | — | Always | Custom title bar with space for native window controls | Role `toolbar` (:121). No a11y tests found |
| **[E]** `Toolbar`: `new`, `leading`, `trailing`, `center`, `title`, `material`; `shell::TOOLBAR_HEIGHT` (48) | `shell/toolbar.rs:16` (const :9) | `shell-{light,dark}.png` | Always | Toolbar over the chat area (thread name, inspector button) | Role `toolbar` + window drag (:66). Tests `tests/a11y/shell.rs:34`, `:97` |

### 2.6 Tree / List

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard support |
|---|---|---|---|---|---|
| `List`: `new`, `item`, `search(edit, placeholder)`, `on_search_edit`, `active`, `divider`, `active_icon`, `empty_message`, `add_row`; `ListItem`: `new`, `group`, `selected`, `on_select` | `containers/list.rs:33` (item :8) | — | Always | Searchable choice list in a panel (for example, skills/integrations from the registry) | `list`. With row actions: `listbox` + `focus_group`, `option`, one Tab stop, and arrow keys. Groups use `group`. Tests `tests/a11y/data.rs:27`, `tests/integration/list_keyboard.rs:34`, `:59` |
| `Table<S>`: `new(get, get_mut, len, id)`, `column`, `cell`, `row`, `on_sort`, `on_select`, `on_open`, `on_header_secondary_press`, `on_column_fit`, `zebra`, `stick_bottom`, `cursor_outline`, `scroll_wide`, `virtual_columns`, `frozen_columns`, `virtual_overscan`, `style`, `name`, `on_reorder`, `visible_columns`, `header`; `TableColumn`, `TableState`, `TableStyle`, `Cell`, `SortDir` {`Ascending`, `Descending`} | `containers/table/view.rs:378` (column `containers/table.rs:86`, cell :270, state :319, style :682, sort :56) | `table-{light,dark}.png` | Always | Usage/cost tables, run history, provider lists | `grid` (view.rs:323). Row/gridcell/columnheader with sorting state. One focus stop, with Up/Down, Home/End, PageUp/PageDown, and Return to open. With `multi_select`: Shift extends selection, Cmd-click and Cmd-A are supported. Tests `tests/a11y/data.rs:73`, `tests/a11y/web_mirror.rs:110`, `tests/integration/table.rs:215` |
| `Tree<S, T>`: `new`, `row`, `on_select`, `on_open`, `on_toggle`, `on_menu`, `scroll_bar(_styled)`, `style`, `name`, `right_to_left`; `TreeModel<T>`: `new`, `key`, `multi_select`, `insert`, `insert_branch`, `set_expanded`, `toggle`, `expand_all`, `collapse_all`, `expand_to`, `select`, `reveal`, `filter`, `handle_key`; `TreeRow`; `TreeKey` {`Ignored`, `Handled`, `Open(String)`}; `TreeStyle` | `tree/view.rs:472` (model `tree.rs:76`, row :269, key :64, style `tree/view.rs:201`) | `tree-{light,dark}.png` | Always | Workspace file tree, artifact tree | `tree` and focusable (view.rs:456). Up/Down, Right expands or moves to a child, Left collapses or moves to the parent, Home/End, PageUp/PageDown, Return opens, type-ahead, Shift extends selection, Cmd-A (`tree.rs` docs :5-10). Tests `tests/a11y/disclosure.rs:82`, `:136`, `:186`, `tests/integration/tree.rs:149` |
| `TreeItem`: `new`, `file`, `icon`, `icon_color`, `label_color`, `highlight`, `changes`, `dot`, `badge`, `trailing`, `build(k, row, style)` | `tree/view.rs:13` | `tree-{light,dark}.png` | Always | Custom row in `Tree` (change badge, status dot) | `treeitem` (:91). Test `tests/a11y/disclosure.rs:82` |
| `FileTree`: `new`, `compact_folders`, `dirs_first`, `key`, `build(files) -> TreeModel<FileNode<D>>`; `FileNode` (`label`, `icon`); fn `file_icon`, `natural_cmp` | `tree/file_tree.rs:52` (node :9, `file_icon` :34, `natural_cmp` :149) | `tree-{light,dark}.png` | Always | Build a `TreeModel` from a list of paths | Same as `Tree`. Tests `tests/a11y/disclosure.rs:82`, `tests/integration/tree.rs:42`, `:69`, `:77` |

### 2.7 Text / Content

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard support |
|---|---|---|---|---|---|
| `Markdown`: `new`, `highlights`, `highlight_key`, `autolink`, `block_keys`, `style`, `reveal`, `streaming`, `on_task(_tx)`, `tasks_read_only`, `selectable`, `copy_source`, `dir_tentative`, `scroll_wide`, `wrap_anywhere`, `hard_breaks`, `diagram_frame`, `code_frame`, `diff_frame`, `wrap_code`, `code_wrap`, `quote_frame`, `highlight`, `highlighter`, `trailing_on_last_line`, `render`; link: `on_link(_tx)`, `link_menu`, `on_link_secondary`, `on_link_hover`, `link_style`, `link_ring`, `link_help`, `code_link`; image: `images`, `image_frame`; task: `task_checkbox`, `task_active`; `emoji`; `table_*` (`markdown/table.rs:178-326`); `MarkdownStyle` (`from_kit`, `neutral`) | `markdown.rs:280` (style `markdown/style.rs:12`; link `markdown/links.rs:20-152`, image `markdown/image.rs:41`, `:61`, task `markdown/task.rs:86`, `:96`, emoji `markdown/emoji.rs:38`) | `markdown-code-{light,dark}.png`, `scroll-x.png` | markdown | Message content: `streaming` while receiving, `hard_breaks` for user-entered text (:489), and `trailing_on_last_line` for the send time (:623) | Roles blockquote, list/listitem, heading, code, note, table/row, and image. Task checkboxes are focusable when interactive. Active tasks are announced as mixed. Tests `tests/a11y/docs.rs:52`, `:62`, `:106` |
| `CodeFrame`, `QuoteFrame`, `DiffFrame`, `DiagramFrame`, `ImageFrame` | `markdown.rs:205`, `:197`, `:255`, `:268`; `markdown/image.rs:16` | `markdown-code-{light,dark}.png` | markdown (`DiagramFrame`: mermaid) | Customize frames for code blocks (copy, language name), quotes, diffs, and images in messages | None found in the source (follows `Markdown`) |
| Module `markdown`: `Highlight`, `HighlightItem`, `Case` {`Insensitive`, `Sensitive`, `Folded(Fold)`}, `TableShrink` {`Proportional`, `WidestFirst`}, `TaskActiveMark` {`Dot`, `Dash`, `Ring`}, fn `find`, `parse`, `parse_cached`, `Rendered`, `Style`, `Inline`, `Block`, `Table` | `markdown.rs:95-110` (re-export), `markdown/highlight.rs:12`, `markdown/find.rs:15`, `markdown/table.rs:34`, `markdown/task.rs:33`, `markdown.rs:127-173` | — | markdown | Find and highlight thread results, shrink tables, and mark active tasks | Not applicable (data) |
| `Note` (`notes::Note`: `new`, `key`, `gap`, `build`); fn `notes::render_note` | `notes.rs:51` (fn :78) | — | markdown | Fact/step/callout notes | list/listitem/group/code/note (:326-556). Test `tests/a11y/docs.rs:234` |
| Module `syntax`: `Syntax` (17 kinds), `Paint` {`Kind`, `Color`}, type `Highlight`, `Highlighter` (`builtin`, `new`, `key`, `highlight`, `is_builtin`), `SyntaxTheme` (`from_kit`, `neutral`, `color`), fn `highlight`, `known`, `builtin`, `kind`, `lang_for_path` | `syntax.rs:64` (paint :110, type :128, fn :140/:156/:195/:546, `Highlighter` :564, `SyntaxTheme` :683; `syntax/paths.rs:8`) | — | Always; built-in highlighting and `kind` require `syntax` (default) | Highlight code/diffs. With `syntax` disabled in Emza, `known` returns `false` and `builtin` returns empty (:136-170). Supply a custom `Highlighter` | Not applicable |
| Module `diff`: `DiffView<S>` (`new`, `key`, `fold_row`, `labels`, `annotation`, `file_header`, `header_actions`, `on_select`, `on_comment`, `comment_filter`, `on_visible_file`, `scroll_bar(_styled)`, `build(s, k)`), `DiffState` (`key(ev, tx)`), `DiffMode` {`Unified`, `Split`}, `FileDiff` (`from_texts`), fn `parse`, `DiffOptions`, `FileStatus`, `Hunk`, `Line`, `LineKind`, `Side`, `SplitRow`, `Annotation`, `DiffLine`, `EXPAND_STEP`, `Expand` {`Up`, `Down`, `All`}, `LineRange`, `LineRef`, `DiffLabel`, `FoldRow` | `diff/view.rs:203` (`diff/mod.rs:16-19`, state `diff/state.rs:165`, `from_texts` `diff/model.rs:306`) | `diff-unified-{light,dark}.png`, `diff-split-{light,dark}.png`, `diff-unified-scrolled.png` | Always (syntax coloring requires `syntax`) | Inspect file changes and review patches | list/listitem/button/note/heading/group. The app calls `DiffState::key` from `on_key`. `j`/`k` navigate hunks, `]`/`[` navigate files, Escape deselects the line, and Cmd-C copies (`diff/state/nav.rs:96-99`). Tests `tests/a11y/data.rs:134`, `:193`, `:267`, `:300`, `:353` |
| Module `math`: `Client`, fn `collect`, `version`, `is_math_fence`, `may_have_math_fence`, `may_have_math`, `eval_wire_for_proof` | `math/mod.rs:111` (fn :174, :192, :252, :258, :270, :417) | — | math | LaTeX equations in messages (`latex`/`math` fences) | Role `img` (:387). Documented limits: 16 KiB input, 40M fuel, 16 MiB memory, 250 ms (:9-10). Emza has not verified them |
| Module `mermaid`: fn `prepare`, `try_prepare`, `render`, `try_render`, `svg`, `try_svg`, `svg_bare`, `try_svg_bare`, `drawing`, `try_drawing`; re-exports from `rune_mermaid` (`DiagramStyle`, `Drawing`, `DrawingModel`, `MermaidError`, `supported`, ...) | `mermaid.rs:32-87` | — | mermaid | Mermaid diagrams in messages | Role `figure`, with the diagram type as its label and the source as its description (:54). Test `tests/a11y/docs.rs:258` |
| Module `search`: `Fold` (`for_language`, `find`, `contains`) | `search.rs:21` | — | Always | Accent- and case-insensitive search (accent folding) within a thread | Not applicable |

### 2.8 Canvas

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard support |
|---|---|---|---|---|---|
| `Canvas<S>` (`new`, `scaled`, `key`, `label`, `padding`, `min_scale`, `max_scale`, `grows`, `build(zoom, size)`); `ZoomPan` (`new`, `scale`, `fitted`, `panning`, `content_rect`, `to_content`, `to_viewport`, `fit`, `zoom_at`, `zoom_by`, `pan_by`) | `zoom_pan/canvas.rs:32`, `zoom_pan/mod.rs:87` | — | Always | Zoom and pan a large diagram or run graph | Focusable `group` with `on_key` (canvas.rs:133-153). Keys `+`/`=`, `-`/`_`, and `0` with or without ⌘/Ctrl (mod.rs:266-283). Test `tests/integration/zoom_pan.rs` (pan/zoom, no keyboard tests found) |
| `Preview<S>` (`new`, `controls_transition`, `on_close`, `on_key`, `icons`, `labels`, `format_level`, `pan_cursors`, `build(zoom, k, window, reduced_motion)`); `ImageZoom` (`new`, `view`, `level`, `zoomed`, `owns_escape`, `poll`, `reset`, `zoom_in`, `zoom_out`, `fit`); `image_zoom::CLOSE_KEY`, `image_zoom::KEY`; module `image_zoom::gesture`, `image_zoom::math` | `image_zoom/mod.rs:469` (ImageZoom :60, consts :50, :52) | — | Always | View an attached image across the entire window | ⌘+/⌘−/⌘0/0. Escape first fits the image, then closes it (docs :225-226). Tests `tests/integration/image_zoom.rs:40`, `:67` |
| `Stage<S>` (`new`, `grows`, `icons`, `labels`, `build(zoom, k, size)`); `StageZoom` | `image_zoom/stage.rs:374` (StageZoom :88) | — | Always | Zoomable image within a frame (not full-window) | Control `group` (:355). Test `image_zoom/stage_tests.rs` |

### 2.9 Tokens / Metrics / Glyphs

See section 3 for field details.

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard support |
|---|---|---|---|---|---|
| **[E]** `Kit` | `tokens/kit.rs:359` | `index-{light,dark}.png` | Always | Every `build`. Obtain through `Theme::kit()` or a preset | `ring` and `forced` affect the focus ring and forced colors |
| `Palette` | `tokens/kit.rs:23` | — | Always | Override colors in Emza presets | Not applicable |
| `StateColors` | `tokens/kit.rs:9` | — | Always | `success`/`warning`/`danger`/`info` colors | Not applicable |
| `Type` | `tokens/kit.rs:170` | — | Always | Source of Emza's `Fonts` (`theme.rs` `fonts()`) | Not applicable |
| `Radius` | `tokens/kit.rs:203` | — | Always | Match the kit's corner radii | Not applicable |
| `Elevation` | `tokens/kit.rs:114` | — | Always | Overlay/button shadows. Emza adds high-contrast borders | Not applicable |
| `Motion` | `tokens/kit.rs:305` | — | Always | Springs for controls, overlays, and disclosure widgets | Not applicable |
| `Glyphs`; module `glyphs` (32 `static Icon`, `glyphs::DEFAULT`) | `tokens/kit.rs:148`; `tokens/glyphs.rs:9-192` | `glyphs.png` | Always | Small icons (check, chevron, close, `MIC`, `PLUS`, `FILE_*`) | Not applicable |
| `Metrics`, `BySize`, `ButtonMetrics`, `IconButtonMetrics`, `SwitchMetrics`, `SwitchLook`, `FieldMetrics`, `TextAreaMetrics`, `CheckboxColors`, `SegmentedMetrics`, `ProgressMetrics`, `KeybindMetrics`, `StandardSwitchMetrics`, `DialogMetrics`, `PopupRowMetrics`, `SelectMetrics`, `PopoverMetrics`, `MenuMetrics`, `PopupBackdrop` | `tokens/metrics.rs:615` (BySize :20 … PopupBackdrop :533) | — | Always | Adjust sizing by density (Emza: `segmented`, `switch_look`) | Not applicable |
| `PaletteSeed`, `PaletteFocus` {`Blue` (default), `Accent`, `Ink`, `Custom(Color)`} | `tokens/palette.rs:10`, `:23` | — | Always | Seed the kit from the Emza palette (`Theme::kit()`) | `PaletteFocus` determines the focus ring color |
| Module `css` (fn `box_shadows`) | `tokens/css.rs:7` | — | Always | Parse CSS box shadows from theme data | Not applicable |
| Module `kit` (`tokens::kit`) | `lib.rs:174` | — | Always | Module path for token types | Not applicable |

### 2.10 Helpers

| API | Source file | Demo | Feature | When to use in Emza | Built-in a11y/keyboard support |
|---|---|---|---|---|---|
| **[E]** `root(base, overlays) -> El` | `lib.rs:303` | — | Always | Mount the overlay layer (dialog, menu, toast) at the view root | Not applicable. Key `kit-root` |
| `scrim(key, close)`, `scrim_tx(key, close)` | `overlays/overlay.rs:112`, `:129` | — | Always | Background that captures outside clicks for custom overlays | Role `none` (:132) |
| `body_text(k, s)`, `overlay_text(k, s)` | `overlays/overlay.rs:444`, `:449` | — | Always | Overlay body text using the appropriate tokens | None found in the source |
| `context_menu(key, trigger, point: Option<PointerPress>) -> Menu` | `overlays/menu/mod.rs:25` | — | Always | Right-click menu on a thread/message | Same as `Menu`. Test `tests/integration/context_menu.rs` |
| **[E]** Module `popover`: `anchored(k, content, anchor_key, placement, gap)`, `raised(k, el, radius)`, `fit_scroll(rows)`, `anchor_rect(trigger, size, placement, gap, window)` | `overlays/popover.rs:27`, `:59`, `:84`, `:117` | — | Always | Custom floating surfaces (Emza's `kit::popover_surface`) | None found in the source (geometry/surface only) |
| `ScrollBar` (trait: `scroll_bar`, `scroll_bar_styled`), fn `scroll_bar(k, area, key, viewport)`, `ScrollBarStyle` (`from_kit`, `scroll_view`, `native`, `menu_scroll`, `inside`, `horizontal`, `hover_target`, `track_offset`, `strip`, `neutral`, `thumb`, `thumb_hover`, `track`, `track_hover`, `always_visible`, `track_inset`, `width`, `hover_width`, `webkit_parts`, `min_thumb`, `device_pixels`); `Kit::scroll_bar` | `scroll_bar.rs:52`, `:227`; `scroll_bar/style.rs:49` | — | Always | Overlay scroll bar for the chat feed and sidebar | The scroll bar is `a11y_hidden` (:253). Tests `tests/a11y/controls.rs:484`, `tests/a11y/data.rs:353`, `tests/integration/scroll_bar_fade.rs` |
| Module `line_selection`: `LinePoint` (trait), `Lines`, `Column`, `LineSelection` (`selected`, `tracking`, `step`), `LineEvent`, `LineEffect` | `line_selection.rs:14`, `:29`, `:43`, `:51`, `:75`, `:89` | — | Always | Select a line range in the gutter to comment on a diff or code | None found in the source (state machine) |
| `list_nav` (internal: `mod list_nav`, `NavPolicy`/`NavStep` are `pub(crate)`) | `list_nav.rs` | — | Always | Emza cannot call it directly. Behavior is exposed through `Combobox`, `PopupList`, `List`, and `Select` | Up/Down, PageUp/PageDown, Home/End, Enter, Escape, Ctrl-N/P (`list_nav.rs`) |

## 3. Theme and tokens

### 3.1 `Kit` (`tokens/kit.rs:359`)

| Field | Type | Notes |
|---|---|---|
| `dark` | `bool` | Dark appearance |
| `c` | `Palette` | Semantic colors (3.2) |
| `elevation` | `Elevation` | `raised`, `floating`, `overlay`, `button_neutral`, `button_contrast`, `elements`, `switch_off`, `switch_on`, `md`, `knob` (all `Vec<Shadow>`); `with_input`, `input` (:135, :141) |
| `glyph` | `Glyphs` | `check`, `check_small`, `chevron_down`, `chevron_up`, `caret_right`, `triangle_down`, `triangle_right`, `close`, `clear`, `copy`, `search`, `lock`, `eye`, `eye_off`, `circle_x`, `dash` (`&'static Icon`) |
| `ty` | `Type` | `ui`, `ui_medium`, `ui_compact`, `small`, `small_medium`, `body`, `body_medium`, `text_small`, `text_small_medium`, `text_xsmall`, `text_xsmall_medium`, `mono` (`TextStyle`); `caption` (:197) |
| `radius` | `Radius` | `xs`, `sm`, `md`, `lg`, `xl` (`f32`) |
| `motion` | `Motion` | `control`, `overlay`, `disclosure` (`Spring`); `hover`, `press` (`Option<(Anim, Anim)>`); `hover_motion`, `press_motion` (:336, :342) |
| `blend_over` | `Option<Color>` | Background for blending forced states |
| `ring` | `Option<fn(&Palette) -> Color>` | Focus ring color |
| `invalid_text` | `bool` | Error text |
| `segments_fit_labels` | `bool` | Segments size to fit their labels |
| `popover_escape` | `bool` | The popover closes automatically on Escape (overlay.rs:423) |
| `forced` | `Option<Color>` | Forced colors |
| `metrics` | `Metrics` | Component dimensions (3.3) |

**Constructors:** `Kit::neutral(dark)` (`tokens/neutral.rs:17`), `Kit::from_palette(seed)` (`tokens/palette.rs:110`), `Kit::from_palette_focus(seed, focus)` (`:123`). The OpenCode theme provides `rune_theme_opencode::kit(dark)` (`themes/opencode/src/lib.rs:90`), which Emza does not use.

**`pub` methods:** `interactive`, `interactive_with`, `elevate`, `alpha`, `selection`, `on`, `shadow_layers`, `light_on`, `light`, `dark_a`, `scroll_bar` (`tokens/kit.rs:402-567`). `focus_ring`, `disabled_dim`, and metrics accessors (`button_metrics`, `dialog_metrics`, ...) are `pub(crate)`, so Emza cannot call them. Emza uses its own `Theme::focus_ring`.

### 3.2 `Palette` (`tokens/kit.rs:23`, 68 fields, `Color` unless noted)

| Group | Field |
|---|---|
| Background/layers | `page`, `bg_base`, `bg_deep`, `layer_01`, `layer_02`, `layer_03`, `layer_04`, `bg_inverse`, `bg_contrast`, `bg_button_neutral`, `bg_icon_button_contrast`, `bg_accent` |
| Submit | `submit_highlight`, `submit_hover`, `submit_fg`, `submit_icon` |
| Text | `text_base`, `text_muted`, `text_faint`, `text_inverse`, `text_contrast`, `text_accent`, `text_strong`, `text_weak`, `text_invert_strong` |
| Icon | `icon_base`, `icon_muted`, `icon_faint`, `icon_inverse`, `icon_contrast`, `icon_accent`, `icon_weaker` |
| Border | `border_muted`, `border_base`, `border_strong`, `border_focus`, `border_weak`, `border_hover`, `border_active`, `border_disabled` |
| Interaction | `hover`, `pressed`, `contrast_hover`, `contrast_pressed`, `scrim` |
| Depth/knob | `depth_top`, `depth_bottom`, `white`, `black`, `knob`, `knob_on` |
| Status (`StateColors`: `bg`, `fg`, `border`, `icon`) | `success`, `warning`, `danger`, `info` |
| Surface | `surface_base`, `surface_weak`, `surface_hover`, `surface_raised`, `surface_raised_base`, `surface_raised_hover`, `surface_float`, `surface_disabled` |
| Standard | `std_border`, `std_icon`, `std_icon_invert`, `std_icon_strong`, `std_text` |

### 3.3 `Metrics` (`tokens/metrics.rs:615`, all fields are `Option`, `None` = kit default)

`button: BySize<ButtonMetrics>`, `icon_button: BySize<IconButtonMetrics>`, `switch: BySize<SwitchMetrics>`, `switch_look: SwitchLook`, `field: FieldMetrics`, `text_area: TextAreaMetrics`, `checkbox: CheckboxColors`, `segmented: SegmentedMetrics`, `disclosure_header_height: f32`, `progress: ProgressMetrics`, `divider_thickness: f32`, `keybind: KeybindMetrics`, `text_area_min_height: f32`, `standard_switch: StandardSwitchMetrics`, `dialog: DialogMetrics`, `popup_row: PopupRowMetrics`, `select: SelectMetrics`, `popover: PopoverMetrics`, `menu: MenuMetrics`, `popup_backdrop: PopupBackdrop`.

Example fields: `SegmentedMetrics` {`height`, `padding_x`, `radius`, `inset`, `gap`}; `SwitchLook` {`sheen`, `knob_depth`, `track_border`, `track_border_off`, `track_border_on`} (`flat` :164); `DialogMetrics` {`radius`, `padding`, `title`}; `PopupBackdrop` {`sigma`, `fill_alpha`, `fill`} (`NONE` :548, `frosted` :557, `tinted` :562). Most structs have a `kit()` constructor.

### 3.4 `PaletteSeed` / `PaletteFocus` (`tokens/palette.rs`)

| API | Field/variant |
|---|---|
| `PaletteSeed` (:10) | `bg`, `fg`, `accent` (`Color` opaque) |
| `PaletteFocus` (:23) | `Blue` (default), `Accent`, `Ink`, `Custom(Color)` |

### 3.5 Fields Emza overrides

| Location (`crates/design-system/src/`) | Field | Value |
|---|---|---|
| `theme.rs:174` `Theme::kit()` | seed | `Kit::from_palette_focus(PaletteSeed { bg: p.window, fg: p.text, accent: p.accent }, PaletteFocus::Custom(p.focus))`, cached by dark × contrast |
| `kit.rs:35` `overlay` | `c.text_muted`; `elevation.overlay`, `elevation.floating` | `theme.text_secondary`; high contrast adds an inset ring of width `border_width()` and color `border` |
| `kit.rs:89` `primary` (enabled) | `c.bg_icon_button_contrast`, `c.submit_icon`, `c.submit_fg`, `c.submit_hover` | accent; `accent_fg`; `accent_fg`; `accent_fg` alpha 0.12 |
| `kit.rs:89` `primary` (disabled) | `c.bg_icon_button_contrast`, `c.submit_icon`, `c.submit_fg`; `c.submit_highlight`, `c.submit_hover`, `c.contrast_pressed`; `elevation.button_contrast` | subdued accent (`PRIMARY_DISABLED_ALPHA`, Batch 13, previously `muted_control()`); `TRANSPARENT`; empty |
| `kit.rs:190` `segmented` | `metrics.segmented`; `c.layer_01`, `c.bg_base` | {28, 12, `radius::MD`, 2, 0}; track and pill follow dark/light appearance |
| `kit.rs:212` `switch` | `metrics.switch_look`; `c.knob`, `c.knob_on` | {`sheen: false`, `knob_depth: false`, `track_border: 1`, off `border_strong`, on `TRANSPARENT`}; `c.white` |
| `components/icon.rs:158` | `c.icon_muted` | `theme.text_secondary` |

## 4. UI-related crates outside rune-kit

Crates in `.../71add23/crates/` and `themes/`. The `workspace` license is MIT. The Emza column follows Emza's `Cargo.lock`.

| Crate | Package | Purpose (per `description`) | License | Used by Emza? |
|---|---|---|---|---|
| `crates/procwatch` | `procwatch` | Monitor the app's memory and CPU from within the process, with a loopback JSON endpoint | MIT (`publish = false`) | No |
| `crates/rune` | `rune` | GPU UI framework (wgpu, winit): keyed element tree, Taffy layout, springs, headless tooling | MIT | Directly (`Cargo.toml:60`) |
| `crates/rune-cli` | `rune-cli` | CLI to create, check, and run Rune apps, with hot reload | MIT (`publish = false`) | No |
| `crates/rune-core` | `rune-core` | Non-GPU primitives: color, tokens, themes, shapes, state machines, clocks, tasks, preferences | MIT | Indirectly (through `rune`) |
| `crates/rune-edit` | `rune-edit` | Plain and rich text editing, undo, IME composition, HTML import/export, key events | MIT | Indirectly (through `rune`) |
| `crates/rune-fx` | `rune-fx` | Effects: glow, pulse, electricity, fire, motion blur, distortion | MIT | No |
| `crates/rune-gpu` | `rune-gpu` | GPU adapter selection, Metal backend, GPU springs | MIT | Indirectly (through `rune`) |
| `crates/rune-highlights` | `rune-highlights` | Pierre's Highlights highlighter translated from WebAssembly to Rust at build time, 80 languages | MIT AND Apache-2.0 (`vendor/LICENSE.md` listed separately) | No (`syntax` feature disabled) |
| `crates/rune-i18n` | `rune-i18n` | Message catalog with compile-time key checks, CLDR plurals, numbers, lists, and system language | MIT (`publish = false`) | No |
| `crates/rune-image` | `rune-image` | Image decoding, mips, atlases, SVG/AVIF, app icon rasterization | MIT | Indirectly (through `rune`, `rune-text`) |
| `crates/rune-kit` | `rune-kit` | Themeable components that read only `Kit` tokens | MIT | Directly, only `emza-design-system` (`Cargo.toml:62`, `default-features = false`) |
| `crates/rune-knobs` | `rune-knobs` | Live tuning values and the ⌘⇧K panel | MIT | No |
| `crates/rune-light` | `rune-light` | Real-time lighting: SDF soft shadows, bevels, god rays, GI | MIT | No |
| `crates/rune-luau` | `rune-luau` | Sandboxed Luau scripting for UI, with hot reload | MIT | No |
| `crates/rune-mac` | `rune-mac` | macOS helpers: window frame persistence, full screen, relaunch, notifications | MIT | No |
| `crates/rune-media` | `rune-media` | Video/audio playback, zero-copy native surfaces, audio recording | MIT | Indirectly (through `rune`) |
| `crates/rune-mermaid` | `rune-mermaid` | Native Mermaid diagrams (flowchart, sequence, state) | MIT | No (`mermaid` feature disabled) |
| `crates/rune-motion` | `rune-motion` | Animation runtime: springs, tracks, presence, layout/matched geometry | MIT (`publish = false`) | Indirectly (required dependency of `rune-kit`, `rune`, `rune-core`) |
| `crates/rune-notify` | `rune-notify` | System notifications for macOS/Windows/Linux | MIT | No |
| `crates/rune-perf` | `rune-perf` | Bounded local performance recording | MIT | No |
| `crates/rune-ref` | `rune-ref` | CPU reference renderer for the instance stream | MIT | No |
| `crates/rune-register` | `rune-register` | One-line automatic registration of stories/scenes/knob groups | MIT (`publish = false`) | No |
| `crates/rune-spell` | `rune-spell` | Platform spellchecking (ISpellChecker, NSSpellChecker, Hunspell) | MIT | Indirectly (through `rune`) |
| `crates/rune-staging` | `rune-staging` | Per-frame GPU uploads through reusable staging memory | MIT (`publish = false`) | Indirectly (through `rune`, `rune-gpu`, `rune-media`) |
| `crates/rune-taffy` | `rune-taffy` | Retained layout store that runs Taffy's Flexbox/Grid/Block layouts | MIT | Indirectly (through `rune`) |
| `crates/rune-text` | `rune-text` | Shaping, text layout, font discovery, glyph rasterization, icons | MIT | Indirectly (through `rune`, `rune-edit`) |
| `themes/opencode` | `rune-theme-opencode` | OpenCode design language (`@opencode/ui` tokens, fonts, icons) as a rune-kit theme | MIT; fonts in `assets/fonts` have separate licenses (`Inter-LICENSE.txt`, `IBMPlexMono-LICENSE.txt`) | No |

`Cargo.lock` also includes `rune-tiny-skia-path` 0.11.4 (source `vendor/tiny-skia-path`, outside `crates/`), indirectly through `rune-text`. The rune-kit `math` feature includes KaTeX fonts under SIL OFL 1.1 (`THIRD_PARTY_NOTICES.md:9-12`).

## 5. Summary

| Metric | Value |
|---|---|
| `pub use` in `lib.rs` | 159 = 145 types/traits + 9 functions + 5 modules |
| Direct declarations in `lib.rs` | 2 enums (`State`, `ControlSize`), 1 function (`root`), 11 `pub mod` |
| Crate root totals | 147 types/traits, 10 functions, and 16 modules. 12 re-exports require a feature (11 `markdown`, 1 `mermaid`) |
| Catalog groups | 10 |
| Table rows by group | Controls 16, Overlays 11, Containers 7, Feedback 4, Shell 14, Tree/List 5, Text/Content 9, Canvas 3, Tokens 12, Helpers 8 (total 89) |
| Demo images | `demo/kit` 34 (all mapped in the Demo column, with `index-*` for the gallery index pages), plus `settings-*` 2, `demo/opencode` 8, `demo/light` 5, `demo/text` 21 |

### Gaps in kit coverage for desktop chat

| Need | Source findings | Approach |
|---|---|---|
| Chat bubble / message row | No such type. Searching for `bubble` or `Message` finds no component. Available options include `Markdown` (`streaming`, `hard_breaks` :489, `trailing_on_last_line` :623), `Card`, and `Collapsible` | Keep Emza's `components/message_bubble.rs` and use `Markdown` inside it when the feature is enabled |
| IME in the composer | Rune core/`rune-edit` handles IME for the kit. An IME commit into `TextArea::plain` is tested (`tests/integration/text_area_chrome.rs:58`). `on_submit` commits composition (`text_input/mod.rs:331`), and Enter in Combobox is safe during composition. No `TextArea` tests were found for preedit (marked text) or candidate window position | Composer Telex/VNI behavior: UNKNOWN pending a dedicated POC |
| Avatar | No `Avatar` type. Only the `avatar(El)` slot on `SidebarRow` (`shell/sidebar.rs:380`) and `TabItem` (`shell/tab_strip.rs:219`) | Use Emza's `components::Avatar` (`crates/design-system/src/components/avatar.rs`) and pass its `El` to the slot |
| Connection status banner | No `Banner` (a search for `banner` returns only Markdown tests) | Keep `components/connection_banner.rs`. It can be composed with `Card` (accent) or `Toast` |
| Command palette | No dedicated component (a search for `CommandPalette` returns no results, and `ScrollBarStyle::menu_scroll` only mentions it in the docs at :263-264). `Combobox` is a trigger-based select with a search field. `PopupList` lets the app own the field, and `build_list` can be embedded in a separate panel (rune-kit `README.md:107-113`) | Combine `Dialog` + `TextInput` + `PopupList::build_list` |
| Virtualized, bottom-anchored message list | No chat log list. Only `Table::stick_bottom` and `Sidebar::virtual_rows` are available | Build it on Rune core scrolling + `ScrollBar` |
| Standalone attachment chip | Only pills inside `TextInput`/`TextArea` (`pill_*`) | Keep `components/attachment_chip.rs` |
| Localized a11y labels | `ToastRegion` has the fixed label `"Notifications"` (`overlays/toast/mod.rs:133`). `SplitView` regions have the fixed labels `"Sidebar"`/`"Inspector"` (`shell/split.rs:714`). No setters are available | Wrap the regions or propose a change upstream. Other labels (`SplitPane::label`, `TabStrip::label`, `Dialog::close_label`) can be changed |

The official gap list (with IDs the guard can read) is in the `kit-gaps` block of [`rune-kit-gap-audit.md`](rune-kit-gap-audit.md), section 4. The table above reports the source findings.
