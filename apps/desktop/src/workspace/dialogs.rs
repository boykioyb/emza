//! "New project", "Rename project", "New group" and "New thread": the kit dialog with one title field.
//! A group starts with today's date selected (typing replaces it: a group per day stands in for a
//! thread per day, ADR-0027), a thread with an empty title. The UI makes no child threads. Enter makes it; with a daemon the dialog stays until the daemon answers ("Creating…") and
//! a refusal is a line under the field; Esc, ✕ and "Cancel" close it. Without a daemon (fixture mode)
//! it is made here at once.

use emza_design_system::Theme;
use emza_design_system::kit::{self, ButtonVariant, TextInput};
use rune::{El, Tx, text};

use super::state::Dialog;
use crate::i18n::{t, t_args};
use crate::shell::state::State;

/// Key of the title field.
pub const TITLE_INPUT: &str = "create-title";
/// The catalog key of "Close", the dialog's ✕.
const CLOSE: &str = "workspace.dialog.close";
/// The catalog key of the line for a title that is empty or too long.
const BAD_TITLE: &str = "workspace.dialog.bad_title";

/// Ring on the focus a close hands back when the keyboard closed it.
fn ring(tx: &Tx) -> bool {
    tx.focus_visible() || tx.by_keys()
}

/// Where focus goes when a dialog closes: the control that opened it.
fn opener(dialog: &Dialog) -> &'static str {
    match dialog {
        Dialog::NewProject | Dialog::RenameProject { .. } => "sidebar-project",
        Dialog::NewGroup => "new-group",
        Dialog::NewThread { .. } => "feed-new-thread",
    }
}

/// Enter or the primary button: queue the request; without a daemon make it here.
pub fn submit(s: &mut State, tx: &mut Tx) {
    let opened = s.ws.dialog.clone();
    if !s.ws.submit_dialog() {
        return;
    }
    if s.live.is_some() {
        tx.request_poll();
        return;
    }
    // Fixture mode: nothing goes to a daemon, so the dialog's request is carried out here.
    if let Some(request) = s.ws.take_request() {
        s.ws.make_locally(&request);
        s.ws.dialog_answered(request.ticket());
        if let Some(dialog) = opened {
            tx.return_focus(opener(&dialog), ring(tx));
        }
    }
}

fn close(s: &mut State, tx: &mut Tx) {
    if let Some(dialog) = s.ws.dialog.clone() {
        tx.return_focus(opener(&dialog), ring(tx));
    }
    s.ws.cancel_dialog();
}

fn field(s: &State, label: &str, theme: &Theme) -> El {
    let error = s.ws.title_error.then(|| t(BAD_TITLE));
    let mut input = TextInput::new(&s.ws.title_edit)
        .placeholder(label)
        .label(label)
        .width(None)
        .invalid(error.is_some())
        .on_edit(|s: &mut State| &mut s.ws.title_edit)
        .on_change(|s: &mut State, _| {
            s.ws.clamp_title();
            // The message was about the value just replaced.
            s.ws.title_error = false;
        })
        .on_submit(submit);
    if let Some(error) = error {
        input = input.description(error);
    }
    input.build(&theme.kit()).key(TITLE_INPUT)
}

fn note(message: &str, key: &str, theme: &Theme) -> El {
    text(message.to_owned())
        .key(key)
        .role("alert")
        .font(theme.fonts().caption)
        .color(theme.danger)
        .wrap()
        .w_full()
}

/// The open dialog, pushed into the window's overlay layer by the shell.
pub fn overlays(s: &State, theme: &Theme, layer: &mut Vec<El>) {
    let Some(dialog) = s.ws.dialog.clone() else {
        return;
    };
    let (heading, description, label, action) = match &dialog {
        Dialog::NewProject => (
            t("workspace.dialog.new_project.title"),
            t("workspace.dialog.new_project.description"),
            t("workspace.dialog.new_project.label"),
            t("workspace.dialog.new_project.action"),
        ),
        Dialog::RenameProject { .. } => (
            t("workspace.dialog.rename_project.title"),
            t("workspace.dialog.rename_project.description"),
            t("workspace.dialog.rename_project.label"),
            t("workspace.dialog.rename_project.action"),
        ),
        Dialog::NewGroup => (
            t("workspace.dialog.new_group.title"),
            t("workspace.dialog.new_group.description"),
            t("workspace.dialog.new_group.label"),
            t("workspace.dialog.new_group.action"),
        ),
        Dialog::NewThread { .. } => (
            t("workspace.dialog.new_thread.title"),
            t("workspace.dialog.new_thread.description"),
            t("workspace.dialog.new_thread.label"),
            t("workspace.dialog.new_thread.action"),
        ),
    };
    let creating = s.ws.creating();
    let busy = if matches!(dialog, Dialog::RenameProject { .. }) {
        t("workspace.dialog.busy.rename")
    } else {
        t("workspace.dialog.busy.create")
    };
    let mut fields = vec![field(s, label, theme)];
    if s.ws.title_error {
        fields.push(note(t(BAD_TITLE), "title-error", theme));
    }
    if let Some(why) = s.ws.create_error {
        fields.push(note(
            &t_args("workspace.dialog.create_failed", &[("why", t(why))]),
            "create-error",
            theme,
        ));
    }
    let back = opener(&dialog);
    kit::dialog("create", heading)
        .open(true)
        .description(description)
        .close_label(t(CLOSE))
        .on_close(|s: &mut State| s.ws.cancel_dialog())
        .child(kit::dialog_body(fields).focus_return(back))
        .child(kit::dialog_actions(vec![
            kit::dialog_button(theme, t("workspace.dialog.cancel"), ButtonVariant::Neutral)
                .key("create-cancel")
                .on_press_tx(close),
            kit::primary_button(
                theme,
                if creating { busy } else { action },
                s.ws.has_title() && !creating,
            )
            .key("create-save")
            .on_press_tx(submit),
        ]))
        .build(&kit::overlay(theme), layer);
}
