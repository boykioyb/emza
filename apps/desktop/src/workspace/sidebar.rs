//! The sidebar (Lô 15, after the Rune opencode demo): the project, two navigation rows with an icon
//! ("Find" opens the ⌘K palette, which finds a group; "New group" makes one) and the groups, most
//! recently active first. A group is one line: a letter badge in a tint derived from its id, its
//! name, and a dot when something happened since the user looked. What the second line and the time
//! used to say (the newest thread, the thread count, the last activity) is in the row's accessible
//! name. (Inbox, My Work and Calendar went in Lô 13, the bordered search field in Lô 15.)
//!
//! The list is the kit's `Sidebar` with its virtualised rows: one Tab stop that lands on the open
//! group, ↑/↓ move through the rows without opening them (opening a group loads its feed, so
//! walking the list costs nothing), Enter/Space or a click opens one.

use emza_design_system::components::Avatar;
use emza_design_system::kit::shell::RowStatus;
use emza_design_system::kit::{self, SidebarRow};
use emza_design_system::{Theme, icons, space};
use rune::{El, Key, KeyEvent, Tx, col, el, row, text};

use super::nav;
use super::state::{GroupRow, Load};
use super::time;
use crate::i18n::{t, t_args};
use crate::shell::state::{Connection, Phase, State};
use crate::slice_ui::muted;

/// Project header (S2 top): avatar + name. One project until M3, so no switcher is drawn (a
/// dropdown with nothing in it would be a fake control).
fn project_header(name: &str, theme: &Theme) -> El {
    row()
        .key("sidebar-project")
        .role("heading")
        .label(t_args("workspace.project.named", &[("name", name)]))
        .w_full()
        .min_w(0.0)
        .h(theme.metrics().row_height)
        .px(space::SM)
        .gap(space::SM)
        .items_center()
        .child(Avatar::new(name).view(theme))
        .child(
            text(name.to_owned())
                .font(theme.fonts().ui_medium)
                .color(theme.text)
                .truncate()
                .min_w(0.0)
                .a11y_hidden(),
        )
}

/// Action row: kit row, icon + label, in the Tab order; Return presses it as a button does.
fn action_row(
    key: &str,
    name: &str,
    glyph: &'static rune::Icon,
    theme: &Theme,
    on_select: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    SidebarRow::new(name)
        .icon(glyph)
        .height(theme.metrics().row_height)
        .on_select(on_select)
        .build(&theme.kit())
        .key(key)
        .label(name)
        .press_on_return()
}

/// The whole sidebar for the current phase: project header, navigation rows and the groups when
/// ready, a skeleton while loading, and the Settings row at the foot always.
pub fn view(s: &State, theme: Theme, layer: &mut Vec<El>) -> El {
    let rows = theme.metrics().row_height;
    let mut sidebar = kit::sidebar(&theme)
        .label(t("workspace.sidebar.list_label"))
        .header_gap(space::XS)
        .row_height(rows);
    match s.phase {
        Phase::Ready => {
            sidebar = header(s, &theme, sidebar, layer);
            sidebar = list(s, &theme, sidebar);
        }
        Phase::Loading => sidebar = sidebar.child(skeleton_rows(&theme)),
        Phase::Empty | Phase::RuntimeDown => {}
    }
    // T22: selected while the Settings screen is shown.
    let settings = SidebarRow::new(t("workspace.sidebar.settings"))
        .icon(&icons::SETTINGS)
        .detail("⌘,")
        .height(rows)
        .selected(s.settings_open)
        .on_select(crate::shell::actions::open_settings_tx)
        .build(&theme.kit())
        .key("sidebar-settings")
        .label(t("workspace.sidebar.settings"))
        .press_on_return();
    sidebar.footer(settings).build(&theme.kit())
}

fn header(s: &State, theme: &Theme, sidebar: kit::Sidebar, layer: &mut Vec<El>) -> kit::Sidebar {
    // The project: the switcher when the daemon has projects, else the plain heading.
    let project = super::projects::switcher(s, theme, layer)
        .unwrap_or_else(|| project_header(s.project_name(), theme));
    let mut sidebar = sidebar
        .header(project)
        .header(
            // "Find" is the ⌘K palette, which lists the groups and filters them.
            SidebarRow::new(t("workspace.sidebar.find"))
                .icon(&icons::SEARCH)
                .detail("⌘K")
                .height(theme.metrics().row_height)
                .on_select(|s: &mut State, tx: &mut Tx| {
                    // From the drawer (a narrow window) the palette replaces it.
                    s.drawer_open = false;
                    crate::shell::actions::open_palette_tx(s, tx);
                })
                .build(&theme.kit())
                .key("sidebar-find")
                .label(t("workspace.sidebar.find_label"))
                .press_on_return(),
        )
        .header(action_row(
            "new-group",
            t("workspace.sidebar.new_group"),
            &icons::PLUS,
            theme,
            |s: &mut State, tx: &mut Tx| {
                if s.ws.begin_group() {
                    tx.focus_when_shown(
                        super::dialogs::TITLE_INPUT,
                        tx.focus_visible() || tx.by_keys(),
                    );
                }
            },
        ));
    if matches!(
        s.connection,
        Some(Connection::Disconnected | Connection::Reconnecting)
    ) {
        sidebar = sidebar.header(muted(t("workspace.sidebar.stale"), theme).role("status"));
    }
    sidebar
}

/// The body: the group rows, or what stands in for them (not loaded, refused, none, no match).
fn list(s: &State, theme: &Theme, sidebar: kit::Sidebar) -> kit::Sidebar {
    let ws = &s.ws;
    if let Load::Failed(why) = &ws.groups_load {
        return sidebar
            .child(muted(t("workspace.sidebar.load_failed"), theme).role("alert"))
            .child(muted(t(why), theme).wrap_anywhere());
    }

    if ws.groups.is_empty() {
        let message = match ws.groups_load {
            Load::Loaded => t("workspace.sidebar.empty"),
            _ => t("workspace.sidebar.loading"),
        };
        // Lined up with the rows (their badges start `SM` in from the edge) and with room above.
        return sidebar.child(
            col()
                .key("sidebar-empty")
                .w_full()
                .px(space::SM)
                .py(space::MD)
                .child(muted(message, theme).wrap_anywhere()),
        );
    }
    let theme = *theme;
    // The row the keyboard is on is worked out once per frame, not once per row.
    let current = ws.current_group();
    // Lô 21 (the mockup): the groups stand under the section label "GROUP", the kit's header row as
    // the first row of the virtualised list.
    sidebar.virtual_rows(
        ws.groups.len() + 1,
        |s: &State, index| match index.checked_sub(1) {
            None => "sidebar-section".into(),
            Some(group) => {
                s.ws.groups
                    .get(group)
                    .map_or("missing".into(), |row| format!("group-{}", row.id).into())
            }
        },
        move |s: &State, index| match index.checked_sub(1) {
            None => kit::SidebarHeader::new(t("workspace.sidebar.section"))
                .build(&theme.kit())
                .key("sidebar-section")
                .role("heading")
                .label(t("workspace.sidebar.section_name")),
            Some(group) => match s.ws.groups.get(group) {
                Some(row) => group_row(s, row, &theme, current.as_deref() == Some(row.id.as_str())),
                None => el(),
            },
        },
    )
}

/// Placeholder rows while the first `group.list` is in flight.
fn skeleton_rows(theme: &Theme) -> El {
    let mut c = col().key("skeleton").gap(space::SM).w_full();
    // Static on purpose: no shimmer, so S1-6 (reduced motion) holds without a switch.
    for _ in 0..5 {
        c = c.child(
            el().w_full()
                .h(emza_design_system::size::AVATAR_MD)
                .radius(emza_design_system::radius::SM)
                .fill(theme.surface),
        ); // one group row
    }
    c
}

/// The time the row shows: that of the group's newest activity.
fn stamp(row: &GroupRow, now: jiff::Timestamp) -> String {
    time::when(&row.last_activity_at, now).unwrap_or_default()
}

/// A group (Lô 15): one line, a letter badge (tint from its id), the name and the dot when there is
/// news. The newest thread, the thread count and the time are in the tooltip and the accessible
/// name, not on the row.
fn group_row(s: &State, row: &GroupRow, theme: &Theme, current: bool) -> El {
    let open = !s.settings_open && s.ws.open_group_id() == Some(row.id.as_str());
    let id = row.id.clone();
    let key_id = row.id.clone();
    let when = stamp(row, (s.ws.now)());
    let mut r = SidebarRow::new(row.title.clone())
        .avatar(
            Avatar::new(row.title.clone())
                .keyed(row.id.clone())
                .size(16.0)
                .view(theme),
        )
        .height(theme.metrics().row_height)
        .selected(open)
        .on_select(move |s: &mut State, tx: &mut Tx| {
            // The kit's list presses a row as ↑/↓ reach it (`focus_follows`): that only moves the
            // list's cursor, it must not open the group (that would load its feed for every row
            // walked over). A click, Enter or Space is the full "open this group".
            if tx.by_keys() {
                s.ws.group_cursor = Some(id.clone());
            } else {
                nav::pick_group(s, &id);
            }
        });
    let unread = row.unread() && !open;
    if unread {
        r = r.status(RowStatus::Unread);
    }
    let mut more: Vec<String> = row.preview.clone().into_iter().collect();
    more.push(t_args(
        "workspace.sidebar.group.threads",
        &[("count", &row.thread_count.to_string())],
    ));
    if !when.is_empty() {
        more.push(t_args("workspace.sidebar.group.active", &[("when", &when)]));
    }
    let mut said = vec![row.title.clone()];
    said.extend(more.iter().cloned());
    if unread {
        said.push(t("workspace.sidebar.group.unread").to_owned());
    }
    r.build(&theme.kit())
        .key(format!("group-{key_id}"))
        .label(said.join(", "))
        .help(more.join(" · "))
        .focus_selected(current)
        .on_key(move |s: &mut State, ev: &KeyEvent, _: &mut Tx| {
            let space = matches!(&ev.key, Key::Text(t) if t == " ");
            if matches!(ev.key, Key::Enter) || space {
                nav::pick_group(s, &key_id);
                return true;
            }
            false
        })
}

/// What the main pane says when no group is open (no groups yet, or none picked).
pub fn empty_main(s: &State, theme: &Theme) -> El {
    let c = col()
        .key("main-empty")
        .w_full()
        .grow(1.0)
        .center()
        .gap(space::MD);
    // Lô 13: nothing here yet is a screen of its own: what a group is, and the one thing to do.
    if s.ws.groups_load == Load::Loaded && s.ws.groups.is_empty() {
        let f = theme.fonts();
        return c
            .child(
                text(t("workspace.main.empty_title"))
                    .key("empty-title")
                    .role("heading")
                    .font(f.ui_medium)
                    .color(theme.text),
            )
            .child(
                col().max_w(320.0).child(
                    text(t("workspace.main.empty_hint"))
                        .key("empty-hint")
                        .role("status")
                        .font(f.ui)
                        .color(theme.text_secondary)
                        .wrap()
                        .align(rune::Align::Center),
                ),
            )
            .child(
                kit::primary_button(theme, t("workspace.main.create_group"), true)
                    .key("empty-new-group")
                    .on_press_tx(|s: &mut State, tx: &mut Tx| {
                        if s.ws.begin_group() {
                            tx.focus_when_shown(
                                super::dialogs::TITLE_INPUT,
                                tx.focus_visible() || tx.by_keys(),
                            );
                        }
                    }),
            );
    }
    let message = match &s.ws.groups_load {
        Load::Failed(why) => t(why).to_owned(),
        Load::Loaded => t("workspace.main.pick_group").to_owned(),
        _ => t("workspace.main.loading").to_owned(),
    };
    c.child(muted(message, theme).role("status").wrap())
}
