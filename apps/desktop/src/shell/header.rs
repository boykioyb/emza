//! The toolbar's leading side (Lô 15, after the Rune opencode demo; Lô 21, the owner-approved mockup:
//! no back button, the group's badge, and the thread's title left to the page's heading): one breadcrumb "[badge] Project / Group / Thread [/ Thread
//! con]": the project with its badge, then a step per level, the last one bolder. Every step but the
//! last is a button that goes there. There are no view tabs: Chat was the only one that worked, and
//! the others (Tasks, Changes, Artifacts, Members) were disabled stand-ins; they come back with
//! their screens. Back is also Esc and ⌘[.

use emza_design_system::components::Avatar;
use emza_design_system::kit::{Button, ButtonMetrics, ButtonVariant, ControlSize};
use emza_design_system::{Theme, space};
use rune::{El, Tx, row, text};

use super::state::{Phase, State};
use crate::i18n::t_args;
use crate::workspace::state::{Crumb, Route};

/// Whether the toolbar has a breadcrumb to show (a group or a thread is open).
pub(crate) fn has_crumb(s: &State) -> bool {
    s.phase == Phase::Ready && s.ws.route.is_some()
}

/// What a crumb reads as to assistive tech: the whole path, project first.
fn path_label(project: &str, crumbs: &[Crumb]) -> String {
    std::iter::once(project)
        .chain(crumbs.iter().map(|c| c.label.as_str()))
        .collect::<Vec<_>>()
        .join(" › ")
}

/// The slash between two steps: faint, not read out (the path label says it).
fn slash(theme: &Theme) -> El {
    text("/")
        .font(theme.fonts().ui)
        .color(theme.kit().alpha(theme.text_secondary, 0.55))
        .a11y_hidden()
}

/// The breadcrumb of the screen (Lô 21, as the owner-approved mockup): "[badge] Project / [badge]
/// Group". The thread's own title is the page's heading under the toolbar, so the path stops at what
/// holds the thread (its group, or its parent thread); every step is a button, and the last one of a
/// thread's screen is the way back. On a group's screen its last step is the screen itself.
pub(crate) fn crumb(s: &State, theme: &Theme) -> Option<El> {
    if !has_crumb(s) {
        return None;
    }
    let all = s.ws.crumbs();
    if all.is_empty() {
        return None;
    }
    let on_thread = matches!(s.ws.route, Some(Route::Thread(_)));
    let mut steps = all.clone();
    if on_thread {
        steps.pop();
    }
    let project = s.project_name();
    let f = theme.fonts();
    // The steps are buttons with their own side padding (the kit's, read from it): the text next
    // to a slash keeps the same distance on both sides of it.
    let pad = ButtonMetrics::kit(&theme.kit()).large.padding_x;
    let badge = |step: &Crumb| match &step.route {
        // A group's colour is its id's, the same here as in the sidebar.
        Route::Feed(group) => Some(
            Avatar::new(step.label.clone())
                .keyed(group.clone())
                .size(16.0)
                .view(theme),
        ),
        Route::Thread(_) => None,
    };
    let mut bar = row()
        .key("thread-header")
        .role("heading")
        .label(path_label(project, &all))
        .items_center()
        .min_w(0.0)
        .shrink()
        // The project: its badge and name. Not a button yet (there is one project until Lô 14.2).
        .child(
            row()
                .key("crumb-project")
                // Every step can give width back (the last one least): a long name is cut with an
                // ellipsis, the header's buttons stay in view.
                .shrink()
                .min_w(0.0)
                .gap(space::XS)
                .pr(pad)
                .items_center()
                .child(
                    // The colour of the project's badge is the same here, in the switcher and in
                    // its menu: it comes from the id.
                    Avatar::new(project)
                        .keyed(s.ws.project.clone().unwrap_or_else(|| project.to_owned()))
                        .size(16.0)
                        .view(theme),
                )
                .child(
                    text(project.to_owned())
                        .font(f.ui)
                        .color(theme.text_secondary)
                        .truncate()
                        .shrink()
                        .min_w(0.0)
                        .a11y_hidden(),
                ),
        );
    let last = steps.len().saturating_sub(1);
    for (i, step) in steps.iter().enumerate() {
        bar = bar.child(slash(theme));
        if i == last && !on_thread {
            let mut here = row()
                .key("crumb-here-row")
                .items_center()
                .min_w(0.0)
                .shrink()
                .pl(pad)
                .gap(space::XS);
            here = here.children(badge(step)).child(
                text(step.label.clone())
                    .key("crumb-here")
                    .font(f.ui_medium)
                    .color(theme.text)
                    .truncate()
                    .min_w(0.0),
            );
            bar = bar.child(here);
        } else {
            let route = step.route.clone();
            let name = step.label.clone();
            let mark = badge(step);
            bar = bar.child(
                Button::new(step.label.clone())
                    // The label is cut with an ellipsis when the header is narrow (the kit's own
                    // label never is); a group's has its badge before the name.
                    .label_with({
                        let mut mark = mark;
                        move |font, ink| {
                            row()
                                .items_center()
                                .gap(space::XS)
                                .min_w(0.0)
                                .shrink()
                                .children(mark.take())
                                .child(
                                    text(name.clone())
                                        .font(font)
                                        .color(ink)
                                        .truncate()
                                        .shrink()
                                        .min_w(0.0),
                                )
                        }
                    })
                    .variant(ButtonVariant::GhostMuted)
                    .control_size(ControlSize::Large)
                    .build(&theme.kit())
                    .key(format!("crumb-{i}"))
                    .shrink()
                    .min_w(0.0)
                    .label(t_args("shell.header.go_to", &[("name", &step.label)]))
                    .press_on_return()
                    .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                        crate::workspace::nav::go_to(s, tx, &route);
                    }),
            );
        }
    }
    Some(bar)
}
