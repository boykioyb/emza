//! The project switcher (Lô 14.2): the top row of the sidebar. With projects (the daemon lists
//! them: contract 11) it is a button, "[badge] Project ▾", that opens the kit's `Menu`: the
//! projects with a ✓ on the one on screen, then "New project" (the kit dialog with one required
//! name; the new project opens, empty) and "Rename project" (the same dialog, the name of the project
//! on screen selected; a daemon that cannot rename says so). Without projects (a daemon that predates them) the row is
//! the plain heading it was, because a menu with one entry and no way to make another would be a
//! control that does nothing.
//!
//! The sidebar lists the groups of the project on screen only; "New group" makes one in it; the
//! breadcrumb starts with it; the next start opens the one the user had (`Prefs::last_project`).

use emza_design_system::components::{Avatar, Icon};
use emza_design_system::kit::{Button, ButtonVariant, ControlSize, Menu, MenuItem};
use emza_design_system::{Theme, icons, space};
use rune::{El, Tx, row, text};

use crate::i18n::{t, t_args};
use crate::shell::state::State;

/// Wide enough for a project title and its group count.
const MENU_MIN_W: f32 = 240.0;

/// Key of the button that opens the menu.
pub const TRIGGER: &str = "sidebar-project";
/// Key of the menu (its items are `project-{id}`, and `project-new`).
pub const MENU: &str = "project-menu";
/// Key of "New project" in the menu.
pub const NEW: &str = "project-new";
/// Key of "Rename project" in the menu.
pub const RENAME: &str = "project-rename";

/// Key of the menu row of project `id`.
pub fn item_key(id: &str) -> String {
    format!("project-{id}")
}

/// The switcher, or `None` while the sidebar has one project and no way to make another. The menu
/// is mounted in `layer` (the window root) when it is open.
pub fn switcher(s: &State, theme: &Theme, layer: &mut Vec<El>) -> Option<El> {
    if !s.ws.has_projects() {
        return None;
    }
    let name = s.project_name().to_owned();
    let id = s.ws.project.clone().unwrap_or_default();
    let k = theme.kit();
    let f = theme.fonts();
    let trigger = Button::new(t_args("workspace.project.named", &[("name", &name)]))
        .variant(ButtonVariant::GhostMuted)
        .control_size(ControlSize::Mini)
        .help(t("workspace.project.switch"))
        .label_with({
            let (name, id, theme) = (name.clone(), id.clone(), *theme);
            move |_, _| {
                row()
                    .w_full()
                    .min_w(0.0)
                    .gap(space::SM)
                    .items_center()
                    .child(Avatar::new(name.clone()).keyed(id).view(&theme))
                    .child(
                        text(name)
                            .font(f.ui_medium)
                            .color(theme.text)
                            .truncate()
                            .grow(1.0)
                            .shrink()
                            .min_w(0.0),
                    )
                    .child(Icon::new(&icons::CHEVRON_DOWN).size(14.0).view(&theme))
            }
        })
        .build(&k)
        .key(TRIGGER)
        .press_on_return()
        .w_full()
        .h(theme.metrics().row_height)
        .on_press_tx(|s: &mut State, _: &mut Tx| s.project_menu_open = !s.project_menu_open);
    let mut menu = Menu::new(MENU)
        .label(t("workspace.project.menu"))
        .trigger(trigger)
        .min_width(MENU_MIN_W)
        .open(s.project_menu_open)
        .on_close(|s: &mut State| s.project_menu_open = false);
    for project in &s.ws.projects {
        let selected = s.ws.project.as_deref() == Some(project.id.as_str());
        let pick = project.id.clone();
        menu = menu.item(
            MenuItem::new(project.title.clone())
                .key(item_key(&project.id))
                .lead(
                    Avatar::new(project.title.clone())
                        .keyed(project.id.clone())
                        .size(16.0)
                        .view(theme),
                )
                .description(t_args(
                    "workspace.project.group_count",
                    &[("count", &project.group_count.to_string())],
                ))
                .checked(selected)
                .on_select_tx(move |s: &mut State, tx: &mut Tx| {
                    crate::workspace::nav::pick_project(s, tx, &pick);
                }),
        );
    }
    menu = menu.separator().item(
        MenuItem::new(t("workspace.project.new"))
            .key(NEW)
            .icon(&icons::PLUS)
            .on_select_tx(|s: &mut State, tx: &mut Tx| {
                s.project_menu_open = false;
                if s.ws.begin_project() {
                    tx.focus_when_shown(
                        super::dialogs::TITLE_INPUT,
                        tx.focus_visible() || tx.by_keys(),
                    );
                }
            }),
    );
    menu = menu.item(
        MenuItem::new(t("workspace.project.rename"))
            .key(RENAME)
            .icon(&icons::SQUARE_PEN)
            .on_select_tx(|s: &mut State, tx: &mut Tx| {
                s.project_menu_open = false;
                if s.ws.begin_rename_project() {
                    tx.focus_when_shown(
                        super::dialogs::TITLE_INPUT,
                        tx.focus_visible() || tx.by_keys(),
                    );
                }
            }),
    );
    Some(menu.build(&k, layer))
}
