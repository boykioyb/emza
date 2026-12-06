//! M2-T13 S4 composer (`docs/ui/slice-1-screens.md` §5): native Rune `text_input`, no web view.
//! Enter sends, Shift+Enter (and Option+Enter) inserts a newline, an IME composition never sends,
//! Send is locked while a run is in flight or the runtime is not connected (typing never is),
//! and Stop asks the source to interrupt. Attachments, @mention, quotes and per-thread draft
//! persistence are later slices: T19 shows the attach button disabled with that reason.
//! Send and Stop are design-system `IconButton`s (icon + tooltip + accessible name).

use emza_design_system::components::{
    ComposerFrame, ComposerToolbar, IconButton, IconButtonStyle, Reported, UnknownValue,
};
use emza_design_system::kit::{self, ButtonVariant, TextArea};
use emza_design_system::{Theme, icons, size, space};
use rune::{ClipboardContent, El, TextEdit, Tx, col, row, text};

use super::state::{Chat, Run, RunState};
use crate::attach::ui::{self, Target};
use crate::i18n::{t, t_args};
use crate::shell::state::{Connection, State};
use crate::slice_ui::{button, button_enabled};

pub(crate) const INPUT: &str = "composer-input";
/// Key of the Dừng button.
const STOP_RUN: &str = "stop-run";
/// Keyboard help, shown as the field's tooltip (T20: no longer in the placeholder). The catalog key
/// of the words: the field says them with `t`.
pub(crate) const KEY_HINT: &str = "chat.composer.help";
/// Two lines at rest (T20): the field reads as a writing area, the toolbar sits under it.
pub(super) const MIN_LINES: usize = 2;
const MAX_LINES: usize = 8;

fn draft(s: &mut State) -> &mut TextEdit {
    &mut s.chat.get_or_insert_with(Chat::live).draft
}

fn connected(s: &State) -> bool {
    s.connection == Some(Connection::Connected)
}

/// Enter in the field and the Gửi button. Re-checks every rule: the button may be stale and the
/// runtime already drops Enter while composing, this guard keeps that true for any other path.
pub(super) fn submit(s: &mut State, tx: &mut Tx) {
    let connected = connected(s);
    if let Some(chat) = &mut s.chat
        && chat.busy()
        && chat.ask_stop_and_send(connected)
    {
        // The safe choice first: a second Enter (or a key repeat) must not confirm.
        tx.focus_when_shown(STOP_SEND_CANCEL, true);
        return;
    }
    if let Some(chat) = &mut s.chat
        && chat.submit(connected, tx.clock())
    {
        tx.scroll_to_bottom_instant(super::view::TRANSCRIPT);
        tx.request_poll();
    }
}

/// Keys of the "Stop and send" dialog (T13).
const STOP_SEND: &str = "stop-send";
const STOP_SEND_CANCEL: &str = "stop-send-cancel";
const STOP_SEND_CONFIRM: &str = "stop-send-confirm";

/// The "Dừng rồi gửi / Hủy" dialog (S4 "Running"), pushed into the window's overlay layer by the
/// shell. Focus starts on "Cancel"; Esc, ✕ and a press outside cancel; the composer gets focus back.
pub(crate) fn overlays(s: &State, theme: &Theme, layer: &mut Vec<El>) {
    let Some(chat) = &s.chat else {
        return;
    };
    if !chat.confirm_stop_send || !super::shown(s) {
        return;
    }
    let cancel = |s: &mut State| {
        if let Some(chat) = &mut s.chat {
            chat.cancel_stop_and_send();
        }
    };
    kit::dialog(STOP_SEND, t("chat.stop_send.title"))
        .open(true)
        .description(t("chat.stop_send.description"))
        .close_label(t("chat.stop_send.close"))
        .on_close(cancel)
        .child(kit::dialog_actions(vec![
            kit::dialog_button(theme, t("chat.stop_send.cancel"), ButtonVariant::Neutral)
                .key(STOP_SEND_CANCEL)
                .on_press(cancel),
            kit::primary_button(theme, t("chat.stop_send.confirm"), true)
                .key(STOP_SEND_CONFIRM)
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    if let Some(chat) = &mut s.chat {
                        chat.confirm_stop_and_send(tx.clock());
                        tx.request_poll();
                    }
                }),
        ]))
        .build(&kit::overlay(theme), layer);
}

/// Poll hook (`shell::poll`): closes a "Stop and send" question that went moot (the run ended on its
/// own, or the chat is not the one shown), and after the user confirmed, sends the confirmed text
/// once its run has ended and sending is safe (see `Chat::take_send_after_stop`).
pub(crate) fn drive_send_after_stop(s: &mut State, tx: &mut Tx) -> bool {
    let connected = connected(s);
    let shown = super::shown(s);
    let Some(chat) = &mut s.chat else {
        return false;
    };
    if !shown {
        // The chat is not on screen (another thread, Settings keeps it): no question, no pending send.
        chat.cancel_stop_and_send();
        chat.send_after_stop = None;
        return false;
    }
    chat.close_moot_question();
    let Some(text) = chat.take_send_after_stop(connected) else {
        return false;
    };
    // The confirmed text is what the draft holds (`take_send_after_stop` checked); sending it
    // again goes through the same rules as Enter.
    debug_assert_eq!(chat.draft.text.trim(), text);
    if chat.submit(connected, tx.clock()) {
        tx.scroll_to_bottom_instant(super::view::TRANSCRIPT);
        tx.request_poll();
        return true;
    }
    false
}

/// Dừng goes away when its run can no longer be stopped (it ended on its own, or the provider turned
/// out to take no stop), and the focus it held would fall to the control before it in the toolbar: with
/// attachments (Lô 18) that is the paperclip, and Enter would open the file dialog instead of going on
/// in the field. Every poll of the chat on screen, so it holds however the button went away; a press
/// on Dừng hands the focus over at once (`stop`).
pub(super) fn hand_focus_back(chat: &Chat, tx: &mut Tx) {
    if tx.focused() == Some(STOP_RUN) && !chat.runs.last().is_some_and(Run::can_stop) {
        tx.focus(INPUT, tx.focus_visible());
    }
}

fn stop(s: &mut State, tx: &mut Tx, retry: bool) {
    if let Some(chat) = &mut s.chat {
        chat.stop(tx.clock(), retry);
        tx.request_poll();
    }
    // Dừng goes away when the run ends, and the focus it had would fall to the control before it in
    // the toolbar: with attachments that is the paperclip (a Tab stop since Lô 18), and Enter would
    // open the dialog instead of sending. The words the person goes on with are in the field.
    tx.focus(INPUT, tx.focus_visible());
}

/// `placeholder`: what the empty field says (Lô 21: "Send the first message to <thread>…" in a thread with
/// no message, "Reply in thread…" once it has some).
pub(super) fn view(
    chat: &Chat,
    theme: &Theme,
    connected: bool,
    placeholder: &str,
    identity: Option<&str>,
) -> El {
    // T26: the kit's `TextArea::plain` (it wraps the same core `text_input` and `auto_grow`), inside
    // the composer frame. Short placeholder (T20); the key help is the field's tooltip. The outer
    // element carries `INPUT`; focus and the IME live on the editor inside it (keyed `input`).
    let field = TextArea::new(&chat.draft)
        .plain()
        .placeholder(placeholder)
        .label(t("chat.composer.label"))
        .width(None)
        .auto_grow(MIN_LINES, MAX_LINES)
        .on_edit(draft)
        .on_submit(submit)
        // Files and a pasted image become chips; text pastes as it always did.
        .on_input_paste(|s: &mut State, content: &ClipboardContent, tx: &mut Tx| {
            ui::paste(s, &Target::Thread, content, tx)
        })
        .build(&theme.kit())
        .key(INPUT)
        .help(t(KEY_HINT));
    let context = UnknownValue::new(Reported::unknown(t("chat.composer.context.reason")));
    // The toolbar is the feed composer's too (`ComposerToolbar`): attach, the context line (a thread
    // is where runs are), the action. T21 (b), Lô 15: the context is one dim caption line "Ngữ cảnh:
    // chưa rõ" (secondary colour, reason as tooltip): still in words, never a number or a guess.
    let provider = chat.provider_attachments();
    let toolbar = ComposerToolbar::view_with_attach(
        ui::button(chat.attach.support, provider, &Target::Thread, theme),
        Some(
            col()
                .key("composer-context-column")
                .gap(2.0)
                .children(identity.map(|identity| {
                    text(identity.to_owned())
                        .key("composer-identity")
                        .label(t_args("chat.composer.identity", &[("identity", identity)]))
                        .font(theme.fonts().caption)
                        .color(theme.text_secondary)
                        .truncate()
                }))
                .child(
                    context
                        .caption_chip(theme, t("chat.composer.context.name"))
                        .key("composer-context"),
                ),
        ),
        action(chat, theme, connected),
    );
    // Lô 18: the files of the message are the chips above the field; a drag over the screen lights
    // the frame.
    let chips = ui::chips(&chat.attach, provider, &Target::Thread, theme);
    let mut frame = ComposerFrame {
        focused: chat.attach.dropping,
    }
    .view(theme, chips, field, toolbar);
    if chat.attach.dropping {
        frame = frame.child(ui::drop_hint(theme));
    }
    if let Some(error) = chat.composer_error_text() {
        frame = frame.child(
            text(error)
                .key("composer-error")
                .role("alert")
                .font(theme.fonts().caption)
                .color(theme.danger)
                .wrap(),
        );
    }
    if !connected {
        frame = frame.child(
            text(t("chat.composer.offline"))
                .key("composer-offline")
                .role("status")
                .font(theme.fonts().caption)
                .color(theme.text_secondary)
                .wrap(),
        );
    }
    // Keyed so the field's path stays `chat/composer/...` while rows above it (jump-latest,
    // alerts) come and go. Centred in the transcript's reading column (T20, 640 wide since Lô 21).
    col()
        .key("composer")
        .w_full()
        .items_center()
        .px(space::LG)
        .pt(space::XS)
        .pb(space::LG)
        .child(frame.max_w(size::THREAD_COLUMN))
}

fn send_button(chat: &Chat, theme: &Theme, connected: bool) -> El {
    let why = if chat.can_send(connected) {
        None
    } else if !connected {
        Some("chat.composer.why.offline")
    } else if chat.busy() {
        Some("chat.composer.why.running")
    } else if let Some(why) = chat.attach.reason_waiting() {
        Some(why)
    } else if !chat.files_allow_send() {
        Some(crate::attach::PROVIDER_NO)
    } else if chat.attach.is_empty() {
        Some("chat.composer.why.empty")
    } else {
        // A message with only files is refused by the daemon ("message is empty").
        Some("chat.composer.why.files_only")
    };
    // Every reason is a catalog key (the attachments' are too): said here, in the current language.
    ComposerToolbar::send(theme, t("chat.composer.send"), why.map(t)).on_press_tx(submit)
}

/// Gửi when idle; Stop / pending / retry-stop while the last run is in flight (S4 "Running").
fn action(chat: &Chat, theme: &Theme, connected: bool) -> El {
    let Some(run) = chat.runs.last().filter(|run| !run.state.terminal()) else {
        return send_button(chat, theme, connected);
    };
    if run.can_stop() {
        return IconButton::new(&icons::SQUARE, t("chat.composer.stop"))
            .style(IconButtonStyle::Neutral)
            .view(theme)
            .key(STOP_RUN)
            .on_press_tx(|s, tx| stop(s, tx, false));
    }
    match run.state {
        RunState::Interrupting => {
            button_enabled("stop-pending", t("chat.composer.stopping"), false, theme).disabled(true)
        }
        // Unconfirmed stop: retry the stop, or send (the runtime refuses if still busy).
        RunState::StopUnconfirmed => row()
            .gap(space::SM)
            .child(
                button("retry-stop", t("chat.composer.retry_stop"), theme)
                    .on_press_tx(|s, tx| stop(s, tx, true)),
            )
            .child(send_button(chat, theme, connected)),
        _ if run.capabilities_known => {
            button_enabled("composer-busy", t("chat.composer.no_stop"), false, theme).disabled(true)
        }
        _ => {
            button_enabled("composer-busy", t("chat.composer.running"), false, theme).disabled(true)
        }
    }
}
