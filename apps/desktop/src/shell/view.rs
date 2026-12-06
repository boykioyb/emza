//! S1 render. Slots for later tasks are keyed: `sidebar-slot` (T12), `message-list` (T14),
//! `composer-slot` (T13), `inspector-slot` (T15). Colors, spacing and controls come from the
//! design system only (T19): the theme follows Appearance (scheme, contrast, density, reduced
//! motion), chrome actions are `IconButton`s, rows are kit `SidebarRow`s.
//!
//! T25: the window frame is the kit's `SplitView` (ADR-0017). The sidebar and the inspector are its
//! panes (`PaneState` in `State`), the main pane is its rounded card with the kit `Toolbar` at its
//! top (breadcrumb, ⌘K / Inspector / Settings), and the band above the sidebar clears the
//! traffic lights (`titlebar_inset`). Three compositions, by width:
//!
//! - docked (≥ 800, sidebar open): `SplitView` with the sidebar pane and, ≥ 1100, the inspector pane;
//! - rail (collapsed, or 560–800): a hand-drawn rail beside a `SplitView` without a sidebar
//!   (`GAP-12`: the kit has no rail); the lights are over the rail, `titlebar_inset(0)`;
//! - drawer (< 560): `SplitView` without a sidebar and with its toolbar band above the card on the
//!   window background, the lights centred in it; the sidebar opens as a hand-drawn drawer
//!   (`GAP-09`: the kit only peeks a closed sidebar on hover).
//!
//! Below 1100 the inspector floats over the main pane, hand-drawn too (`GAP-09`).
//!
//! The band is the kit's 48 pt (`TOOLBAR_HEIGHT`), so `TITLEBAR_H` is 56 and the lights sit 8 pt
//! plus half the band down (`TRAFFIC_LIGHTS`). Where the kit's frame meets T20-fix: the lights always
//! sit on the window background, never on the card (`tests_lights.rs`).

use emza_design_system::components::{Health, IconButton, MIN_TARGET, StatusBar};
use emza_design_system::kit;
use emza_design_system::kit::shell::{SidebarToggle, SplitView, TOOLBAR_HEIGHT, Toolbar};
use emza_design_system::{Theme, icons, size, space};
use rune::{ChromeInsets, Cx, El, Icon as RuneIcon, Tx, col, el, row, text};

use super::actions;
use super::header;
use super::layout::{self, InspectorMode, SidebarMode};
use super::settings;
use super::state::{Command, Connection, Phase, State};
use crate::i18n::{t, t_args};
use crate::slice_ui::button;
use crate::workspace::state::Route;

/// Height the app draws under the window's own controls: the frame inset plus the kit's toolbar
/// band, so the traffic lights centre on the band of both the sidebar and the main card.
pub(crate) const TITLEBAR_H: f32 = size::PANEL_INSET + TOOLBAR_HEIGHT;
/// macOS close button's top-left (`Titlebar::traffic_lights`): the buttons are 14 pt tall, so
/// this centres them on the band (`PANEL_INSET + TOOLBAR_HEIGHT / 2`).
pub(crate) const TRAFFIC_LIGHTS: (f32, f32) = (
    space::LG,
    size::PANEL_INSET + (TOOLBAR_HEIGHT - MAC_LIGHT_H) / 2.0,
);
const MAC_LIGHT_H: f32 = 14.0;
/// Width of the card's border in the kit (`SplitView` draws it 1 pt wide, high contrast too).
const CARD_BORDER: f32 = 1.0;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    // The language of every converted string this frame (M3-T21): the choice in Settings, or the system's.
    crate::i18n::set_current(
        s.prefs
            .locale
            .resolve(crate::i18n::system_language(cx).as_deref()),
    );
    let theme = s.theme(cx.system_dark(), cx.is_reduced_motion());
    let p = &theme;
    let width = cx.window_layout("shell-root").map_or(1100.0, |r| r[2]);
    let insets = cx.chrome_insets();
    // A drag that closes a pane (below half its minimum) keeps the layout it started in until it
    // is released: swapping to the rail or dropping the inspector pane would unmount the grip under
    // the pointer and the kit would cancel the drag.
    let collapsed = s.sidebar_collapsed() && !s.sidebar_pane.is_resizing();
    let inspector_open = s.inspector_open() || s.inspector_pane.is_resizing();
    let lay = layout::compute_with(
        width,
        s.sidebar_pane.width(),
        collapsed,
        insets.leading,
        inspector_open,
        s.inspector_pane.width(),
    );
    let wide = width >= layout::BP_RAIL;
    let drawer = matches!(lay.sidebar, SidebarMode::Drawer);

    // Width of the card, for what depends on it (inline tabs, the floating inspector).
    let left = match lay.sidebar {
        SidebarMode::Docked(w) => w,
        SidebarMode::Rail => layout::rail_width(insets.leading) + size::PANEL_INSET,
        SidebarMode::Drawer => size::PANEL_INSET,
    };
    let docked_inspector = match (s.settings_open, lay.inspector) {
        (false, InspectorMode::Docked(w)) => Some(w),
        _ => None,
    };
    let right = docked_inspector.unwrap_or(size::PANEL_INSET);
    let panel_w = (width - left - right).max(0.0);

    // The window root's overlays (dialogs, the palette, the project switcher's menu...): the sidebar
    // below adds to it too, so it starts here.
    let mut layer = Vec::new();
    let mut split = SplitView::new(panel_main(s, p, cx, &lay, panel_w))
        .toolbar(toolbar(s, p, insets, drawer))
        .grip_tab_stop(true)
        .grip_step(KEY_STEP, KEY_STEP_COARSE)
        .grip_labels(t("shell.grip.sidebar"), t("shell.grip.inspector"))
        .reduced_motion(cx.is_reduced_motion());
    if docked_inspector.is_some() {
        // The pane holds the width (and the grip); `layout` only decided that it fits.
        split = split.inspector(
            &s.inspector_pane,
            |st: &mut State| &mut st.inspector_pane,
            inspector(s, p, None),
        );
    }
    split = match lay.sidebar {
        SidebarMode::Docked(_) => split
            .sidebar(
                &s.sidebar_pane,
                |st: &mut State| &mut st.sidebar_pane,
                crate::workspace::sidebar::view(s, theme, &mut layer),
            )
            .toolbar_in_panel()
            .titlebar_inset(insets.leading)
            // The sidebar's collapse button at the end of its title row, Vietnamese names and no
            // shortcut hint: ⇧⌘B is not wired (it would be a new shortcut).
            .sidebar_toggle(
                SidebarToggle::new()
                    .in_header()
                    .shortcut("")
                    .labels(t("shell.sidebar.open"), t("shell.sidebar.collapse")),
            ),
        SidebarMode::Rail => split
            .toolbar_in_panel()
            .hide_sidebar_toggle()
            .titlebar_inset(0.0),
        SidebarMode::Drawer => split.hide_sidebar_toggle().titlebar_inset(insets.leading),
    };
    let frame = split.build(&kit::frame(p));
    let shell = match lay.sidebar {
        SidebarMode::Docked(_) => frame,
        SidebarMode::Rail => {
            // Wide enough for the traffic lights over its top row (`rail_width`): the card's edge
            // and corner never pass under them (T20-fix).
            let rail_w = layout::rail_width(insets.leading);
            row()
                .key("shell-frame")
                .w_full()
                .h_full()
                .child(rail(s, p, rail_w, wide))
                .child(col().grow(1.0).min_w(0.0).h_full().child(frame))
        }
        SidebarMode::Drawer => col()
            .key("shell-frame")
            .w_full()
            .h_full()
            // The strip above the band: the band is the card's header row and sits `PANEL_INSET`
            // down so the lights centre in it as in every layout.
            .child(
                el().key("titlebar-strip")
                    .w_full()
                    .h(size::PANEL_INSET)
                    .window_drag()
                    .a11y_hidden(),
            )
            .child(col().grow(1.0).min_h(0.0).w_full().child(frame)),
    };
    let mut body = col()
        .key("shell-body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(p.sidebar)
        // The whole titlebar height is titlebar (T20-fix): the kit's bands drag the window, but the
        // margins around the card (the strip beside it, the gap past the rail) would not. First
        // child, so it lies under everything: rows and controls drawn over it keep their presses.
        // kit-gap: GAP-13 (SplitView drags only its bands, not the frame inset around the card)
        .child(
            el().key("titlebar-drag")
                .pin(Some(0.0), Some(0.0), Some(0.0), None)
                .h(TITLEBAR_H)
                .window_drag()
                .a11y_hidden(),
        )
        .child(shell);
    if matches!(lay.sidebar, SidebarMode::Drawer | SidebarMode::Rail) && s.drawer_open {
        let w = layout::SIDEBAR_DEFAULT.min(width);
        body = body.child(
            drawer_pane(s, p, w, insets, &mut layer)
                .pin(Some(0.0), Some(0.0), None, Some(0.0))
                // kit-gap: GAP-09 (drawer: the kit's sidebar only peeks on hover)
                .modal(true, |st: &mut State| st.drawer_open = false),
        );
    }
    // T23: the sidebar's dialogs and context menu are kit overlays, mounted above the shell at
    // the window root (scrim over the whole window, centred). T28: so is the ⌘K palette. The root
    // wraps the shell even when the layer is empty, so element paths stay the same whether a
    // dialog is open or not.
    crate::workspace::dialogs::overlays(s, p, &mut layer);
    super::palette::overlays(s, p, &mut layer);
    // T13: the "Stop and send" dialog of the composer.
    crate::chat::composer_overlays(s, p, &mut layer);
    // T30: the toast stack ("Copied"), bottom right.
    super::toast::overlay(s, p, &mut layer);
    // Full screen: the menu bar and titlebar macOS reveals at the top cover `insets.top`
    // (0 otherwise), so the shell moves below them instead of under them.
    kit::root(
        col()
            .key("shell-root")
            .w_full()
            .h_full()
            .pt(insets.top)
            .fill(p.sidebar)
            .child(body),
        layer,
    )
}

/// ←/→ on a focused grip move the pane this far (Shift: the coarse step).
const KEY_STEP: f32 = 16.0;
const KEY_STEP_COARSE: f32 = 64.0;

/// What the main card holds under the kit toolbar: the banners, the main pane (or the Settings screen) with the floating inspector over it,
/// and the status footer.
fn panel_main(s: &State, p: &Theme, cx: &mut Cx<State>, lay: &layout::Layout, panel_w: f32) -> El {
    let mut panel_body = row().key("panel-body").w_full().grow(1.0).min_h(0.0);
    // T22: the Settings route replaces the main pane and hides the inspector (its open state
    // and width are kept for the way back).
    if s.settings_open {
        panel_body = panel_body.child(settings::screen(s, p));
    } else {
        panel_body = panel_body.child(main_pane(s, p, cx));
        if let InspectorMode::Overlay(w) = lay.inspector {
            let w = w.min(panel_w - 2.0 * CARD_BORDER).max(0.0);
            panel_body = panel_body.child(inspector(s, p, Some(w)).pin(
                None,
                Some(0.0),
                Some(0.0),
                Some(0.0),
            ));
        }
    }
    col()
        .key("panel")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        // Children sit inside the card's hairline: the kit draws the border over its contents,
        // so a filled pane (main, Settings) would hide the left and right edge (T20 HC snap).
        .px(CARD_BORDER)
        .pb(CARD_BORDER)
        .children(crate::banner::view(s, p))
        .children(crate::banner::details(s, p))
        .child(panel_body)
        .child(status_bar(s, p))
}

/// Design's footer (`docs/ui/workspace.md`), as the panel's last line since T20: context left (empty
/// since Lô 13: the desktop has no workspace path yet, and the project name is in the sidebar),
/// "Simulated data" when the chat shows fixtures, link health right. No link state yet is `Unknown`, its own word, never connected.
fn status_bar(s: &State, p: &Theme) -> El {
    let health = match s.connection {
        Some(Connection::Connected) => Health::Connected,
        Some(Connection::Reconnecting) => Health::Reconnecting,
        Some(Connection::Disconnected) => Health::Disconnected,
        None => Health::Unknown,
    };
    let fixture = s.phase == Phase::Ready
        && crate::chat::shown(s)
        && s.chat.as_ref().is_some_and(|c| c.is_fixture());
    let middle = fixture.then(|| {
        text(t(crate::chat::view::FIXTURE_NOTE))
            .key("fixture-note")
            .font(p.fonts().caption)
            .color(p.text_secondary)
    });
    StatusBar {
        // Lô 13: the project is named in the sidebar; the footer does not repeat it.
        left: String::new(),
        health,
    }
    .view(p, middle)
}

fn muted(words: impl Into<String>, p: &Theme) -> El {
    text(words.into())
        .font(p.fonts().ui)
        .color(p.text_secondary)
}

/// Icon-only chrome action: accessible name and tooltip from `label` (+ `shortcut`).
fn icon_button(
    p: &Theme,
    key: &str,
    glyph: &'static RuneIcon,
    label: &str,
    shortcut: Option<&str>,
) -> El {
    let mut b = IconButton::new(glyph, label);
    if let Some(sc) = shortcut {
        b = b.shortcut(sc);
    }
    b.view(p).key(key)
}

/// Inspector toggle shared by the header button and ⌘⇧I (`actions::on_key`).
fn toggle_inspector(s: &mut State, tx: &mut Tx) {
    if s.inspector_open() {
        crate::inspector::view::close(s, tx);
    } else {
        crate::inspector::view::open_latest(s, tx);
    }
}

/// The kit toolbar (T25): back button and breadcrumb leading, ⌘K / Inspector / Settings trailing; on
/// the Settings screen a back button and the title. The band moves the window (kit) and keeps
/// clear of the lights (`SplitView::titlebar_inset`) and of the Windows caption buttons
/// (`insets.trailing`, zero headless).
fn toolbar(s: &State, p: &Theme, insets: ChromeInsets, drawer: bool) -> Toolbar {
    let mut bar = Toolbar::new();
    if drawer {
        bar = bar.leading(drawer_toggle(p));
    }
    if s.settings_open {
        bar = settings::toolbar(p, bar);
    } else if let Some(crumb) = header::crumb(s, p) {
        // Lô 21: no back button (the way back is the last step of the path, ⌘[ and Esc).
        bar = bar.leading(crumb);
    }
    bar = bar.trailing(header_actions(s, p));
    let trail = (insets.trailing - space::MD).max(0.0);
    if trail > 0.0 {
        bar = bar.trailing(el().key("chrome-trailing").w(trail).h_full());
    }
    bar
}

fn drawer_toggle(p: &Theme) -> El {
    icon_button(
        p,
        "drawer-toggle",
        &icons::PANEL_LEFT,
        t("shell.sidebar.open"),
        None,
    )
    .on_press(|st: &mut State| {
        st.drawer_open = !st.drawer_open;
        // A menu left open on a sidebar that is not there would pop up with the drawer.
        st.project_menu_open = false;
    })
}

/// The Inspector button at the header's trailing edge. Lô 17: the ⌘K and Settings buttons are gone
/// from here (the sidebar has "Tìm ⌘K" and "Cài đặt ⌘,", the rail has both as icons, and the keys
/// work everywhere), as in the Rune opencode demo, whose header holds only the run's numbers. On the
/// Settings screen (T22) the Inspector button goes back to the thread with its inspector shown.
fn header_actions(s: &State, p: &Theme) -> El {
    let inspector = IconButton::new(&icons::PANEL_RIGHT, t("shell.header.inspector"))
        .shortcut("⌘⇧I")
        .pressed(s.inspector_open() && !s.settings_open)
        .view(p)
        .key("inspector-toggle")
        .on_press_tx(|st: &mut State, tx: &mut Tx| {
            if st.settings_open {
                actions::close_settings(st, tx);
                if !st.inspector_open() {
                    crate::inspector::view::open_latest(st, tx);
                }
            } else {
                toggle_inspector(st, tx);
            }
        });
    // Lô 17, as the demo's header shows the run's numbers: the tokens the thread has used, only when
    // every run measured them (`Chat::measured_tokens`); no cost, there is no cost to report.
    let tokens = (!s.settings_open && crate::chat::shown(s))
        .then(|| s.chat.as_ref().and_then(crate::chat::Chat::measured_tokens))
        .flatten()
        .map(|tokens| {
            text(t_args(
                "shell.header.tokens",
                &[("count", &crate::chat::compact_count(tokens))],
            ))
            .key("header-tokens")
            .font(p.fonts().ui)
            .color(p.text_secondary)
            .label(t_args(
                "shell.header.tokens_total",
                &[("tokens", &tokens.to_string())],
            ))
            .pr(space::SM)
        });
    row()
        .key("header-actions")
        .gap(space::XS)
        .items_center()
        .children(tokens)
        .child(inspector)
}

/// The rail (`GAP-12`, the kit has no rail): 48 pt, wider under the traffic lights
/// (`layout::rail_width`). `wide`: it is there because the user collapsed the sidebar, so its
/// button expands it instead of opening a drawer.
fn rail(s: &State, p: &Theme, w: f32, wide: bool) -> El {
    let expand = wide && s.sidebar_collapsed();
    // Rail keeps only the actions that do not need room for text, below the traffic lights.
    col()
        .key("sidebar")
        .w(w)
        .h_full()
        .min_w(0.0)
        .pt(size::PANEL_INSET)
        .px(space::SM)
        .pb(space::SM)
        .gap(space::SM)
        .fill(p.sidebar)
        .items_center()
        .child(
            el().key("rail-top")
                .w_full()
                .h(TOOLBAR_HEIGHT)
                .window_drag(),
        )
        .child(
            icon_button(
                p,
                "rail-sidebar",
                &icons::PANEL_LEFT,
                t("shell.sidebar.open"),
                None,
            )
            .on_press(move |st: &mut State| {
                if expand {
                    st.set_sidebar_collapsed(false);
                    st.save_prefs();
                } else {
                    st.drawer_open = !st.drawer_open;
                }
            }),
        )
        .child(
            icon_button(
                p,
                "rail-new",
                &icons::SQUARE_PEN,
                t("shell.rail.new_thread"),
                Some("⌘N"),
            )
            .on_press_tx(actions::new_thread),
        )
        .child(
            icon_button(
                p,
                "rail-find",
                &icons::SEARCH,
                t("shell.rail.find"),
                Some("⌘K"),
            )
            .on_press_tx(actions::open_palette_tx),
        )
        .child(el().grow(1.0))
        .child(
            IconButton::new(&icons::SETTINGS, t("shell.rail.settings"))
                .shortcut("⌘,")
                .pressed(s.settings_open)
                .view(p)
                .key("rail-settings")
                .on_press_tx(actions::open_settings_tx),
        )
}

/// The drawer (`GAP-09`): the sidebar over the main pane, its top row clear of the traffic lights
/// (kept clear by `insets`) with the close button.
fn drawer_pane(s: &State, p: &Theme, w: f32, insets: ChromeInsets, layer: &mut Vec<El>) -> El {
    let lead = (insets.leading - space::SM).max(0.0);
    col()
        .key("sidebar-drawer")
        .w(w)
        .h_full()
        .min_w(0.0)
        .pt(size::PANEL_INSET)
        .fill(p.sidebar)
        .child(
            row()
                .key("sidebar-top")
                .w_full()
                .h(TOOLBAR_HEIGHT)
                .items_center()
                .window_drag()
                .child(el().w(lead).h_full())
                .child(el().grow(1.0))
                .child(
                    icon_button(
                        p,
                        "sidebar-collapse",
                        &icons::PANEL_LEFT,
                        t("shell.sidebar.close"),
                        None,
                    )
                    .on_press(|st: &mut State| st.drawer_open = false),
                ),
        )
        .child(
            col()
                .grow(1.0)
                .min_h(0.0)
                .w_full()
                .child(crate::workspace::sidebar::view(s, *p, layer)),
        )
}

fn empty_state(s: &State, p: &Theme) -> El {
    if s.live.is_some() {
        return super::onboarding::screen(s, p);
    }
    col()
        .key("empty-state")
        .w_full()
        .grow(1.0)
        .center()
        .gap(space::MD)
        .child(
            text(t("shell.empty.title"))
                .font(p.fonts().ui_medium)
                .color(p.text),
        )
        .child(muted(
            t_args("shell.empty.hint", &[("bot", s.bot_name())]),
            p,
        ))
        .child(
            button("create-project", t("shell.empty.create"), p)
                .on_press(|st: &mut State| st.outbox.push(Command::CreateProject)),
        )
}

fn main_pane(s: &State, p: &Theme, cx: &mut Cx<State>) -> El {
    let c = col()
        .key("main")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(p.window);
    match s.phase {
        Phase::Empty => c.child(empty_state(s, p)),
        Phase::Loading => c.child(
            col()
                .key("main-loading")
                .w_full()
                .grow(1.0)
                .center()
                .child(muted(t("shell.main.connecting"), p).key("loading-text")),
        ),
        Phase::RuntimeDown => c.child(
            col()
                .w_full()
                .grow(1.0)
                .center()
                .child(muted(t("shell.main.no_data"), p)),
        ),
        Phase::Ready => match &s.ws.route {
            Some(Route::Feed(group)) => c.child(crate::workspace::feed::view(s, p, group)),
            Some(Route::Thread(_)) => {
                if let Some(chat) = &s.chat
                    && crate::chat::shown(s)
                {
                    let width = cx.layout_size("main").map_or(400.0, |size| size[0]);
                    let connected =
                        s.connection == Some(crate::shell::state::Connection::Connected);
                    return c.child(crate::chat::view::view(s, chat, *p, width, connected));
                }
                // Fixture playback without a chat: the recorded reply, as the inspector has it.
                if let Some(message) = crate::inspector::view::fixture_message(s, p) {
                    return c.child(
                        col()
                            .key("fixture-thread")
                            .w_full()
                            .grow(1.0)
                            .min_h(0.0)
                            .padding(space::LG)
                            .child(message),
                    );
                }
                c.child(
                    col()
                        .key("main-loading")
                        .w_full()
                        .grow(1.0)
                        .center()
                        .child(muted(t("shell.main.opening_thread"), p).key("loading-text")),
                )
            }
            None => {
                // A bare state with a chat (the headless chat tests; no workspace): the chat.
                if let Some(chat) = &s.chat
                    && crate::chat::shown(s)
                {
                    let width = cx.layout_size("main").map_or(400.0, |size| size[0]);
                    let connected =
                        s.connection == Some(crate::shell::state::Connection::Connected);
                    return c.child(crate::chat::view::view(s, chat, *p, width, connected));
                }
                c.child(crate::workspace::sidebar::empty_main(s, p))
            }
        },
    }
}

/// The inspector's content. Docked (`overlay` `None`) it fills the kit pane beside the card, its
/// title row level with the toolbar band; floating (`Some(w)`, below 1100) it is hand-drawn
/// (`GAP-09`) over the main pane, `w` wide, closing on a press outside and returning focus.
fn inspector(s: &State, p: &Theme, overlay: Option<f32>) -> El {
    let c = col()
        .key("inspector")
        .role("complementary")
        .label(t("shell.header.inspector"))
        .h_full()
        .min_w(0.0)
        .gap(space::SM);
    let c = match overlay {
        Some(w) => c
            .w(w)
            .padding(space::MD)
            .fill(p.surface)
            .border_sides([0.0, 0.0, 0.0, p.border_width()], p.border)
            // kit-gap: GAP-09 (floating inspector below 1100: the kit's inspector only docks)
            .modal(true, |st: &mut State| {
                st.set_inspector_open(false);
                st.save_prefs();
            })
            .focus_return(
                s.inspector
                    .return_focus
                    .as_deref()
                    .unwrap_or("message-list"),
            ),
        None => c
            .w_full()
            .pt(size::PANEL_INSET + (TOOLBAR_HEIGHT - MIN_TARGET) / 2.0)
            .pb(size::PANEL_INSET)
            .px(space::MD),
    };
    c.child(crate::inspector::view::view(s, p))
}
