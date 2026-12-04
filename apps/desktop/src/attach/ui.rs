//! The attachments as the composers show and take them (Lô 18): the cards above the field, the
//! paperclip that opens the native multi-file dialog, files dropped on the screen, and an image or
//! files pasted into the field. The thread's composer and the group feed's are the same code, told
//! apart only by the [`Target`] their handlers go to.

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::Arc;

use emza_design_system::components::{ComposerToolbar, Icon};
use emza_design_system::{Theme, icons, space};
use rune::{ClipboardContent, El, FileDialogOptions, Tx, col, row, text};

use super::{Attach, PROVIDER_MAYBE, PROVIDER_NO, Support};
use crate::chat::Chat;
use crate::i18n::{t, t_args};
use crate::shell::state::State;

/// Which composer a handler works on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Target {
    /// The chat of the thread on screen.
    Thread,
    /// The composer of the feed of this group.
    Feed(String),
}

impl Target {
    /// The composer's list, told what the daemon said (the handlers run between two polls).
    fn attach<'a>(&self, s: &'a mut State) -> &'a mut Attach {
        let support = s.attach;
        let attach = match self {
            Self::Thread => &mut s.chat.get_or_insert_with(Chat::live).attach,
            Self::Feed(group) => &mut s.ws.feed_mut(group).attach,
        };
        attach.support = support;
        attach
    }

    /// Says why nothing was taken, in the composer's own error line. `why` is a catalog key, said in the
    /// language the screen has when it is drawn.
    fn say(&self, s: &mut State, why: Option<&'static str>) {
        match self {
            Self::Thread => {
                s.chat.get_or_insert_with(Chat::live).composer_error = why.map(Cow::Borrowed);
            }
            Self::Feed(group) => s.ws.feed_mut(group).composer_error = why,
        }
    }
}

/// Files chosen, dropped or pasted: each becomes a chip, or none does and the composer says why.
pub(crate) fn add_paths(s: &mut State, target: &Target, paths: Vec<PathBuf>, tx: &mut Tx) {
    match target.attach(s).add_paths(paths) {
        Ok(()) => {
            target.say(s, None);
            // The poll reads them and drives their uploads.
            tx.request_poll();
        }
        Err(why) => target.say(s, Some(why)),
    }
}

/// An image pasted: it has no path, only its PNG.
fn add_image(s: &mut State, target: &Target, png: &[u8], tx: &mut Tx) {
    let name = pasted_name((s.ws.now)());
    match target.attach(s).add_image(name, Arc::from(png)) {
        Ok(()) => {
            target.say(s, None);
            tx.request_poll();
        }
        Err(why) => target.say(s, Some(why)),
    }
}

/// "Pasted image 14.02.31.png": a pasted image is named by the time it was pasted, so two in one
/// message are told apart.
fn pasted_name(now: jiff::Timestamp) -> String {
    let at = now.to_zoned_datetime(jiff::tz::TimeZone::system());
    let time = format!("{:02}.{:02}.{:02}", at.hour(), at.minute(), at.second());
    t_args("attach.file.pasted_image", &[("time", &time)])
}

/// The paste hook of the field. Files take it (copied in the Finder: the clipboard also carries their
/// names as text, which must not be pasted), then an image with no text with it (a screenshot);
/// anything else is text, and the field pastes it as it always did.
pub(crate) fn paste(
    s: &mut State,
    target: &Target,
    content: &ClipboardContent,
    tx: &mut Tx,
) -> bool {
    if !content.files().is_empty() {
        add_paths(s, target, content.files().to_vec(), tx);
        return true;
    }
    if content.text().is_empty()
        && let Some(image) = content.image()
    {
        add_image(s, target, image.png(), tx);
        return true;
    }
    false
}

/// "Attach": the native dialog, several files at once.
fn pick(target: &Target, tx: &mut Tx) {
    let target = target.clone();
    let options = FileDialogOptions {
        title: t("attach.dialog.title").to_owned(),
        ..FileDialogOptions::default()
    };
    tx.open_files(options, move |s: &mut State, result, tx| match result {
        Ok(Some(paths)) => add_paths(s, &target, paths, tx),
        // Cancelled: nothing to say.
        Ok(None) => {}
        Err(_) => target.say(s, Some("attach.reason.dialog_failed")),
    });
}

/// The paperclip: off with the reason when the daemon did not say it takes files (or the provider
/// said it takes none), else the dialog. `provider` is `capabilities.attachments`.
pub(crate) fn button(
    support: Support,
    provider: Option<bool>,
    target: &Target,
    theme: &Theme,
) -> El {
    let off = support
        .reason_off()
        .or_else(|| (provider == Some(false)).then_some(PROVIDER_NO));
    let button = ComposerToolbar::attach_button(theme, off.map(t));
    if off.is_some() {
        return button;
    }
    let target = target.clone();
    button.on_press_tx(move |_: &mut State, tx: &mut Tx| pick(&target, tx))
}

/// Key of the row of cards.
pub(crate) const CARDS: &str = "attach-chips";
/// Key of the column that holds the cards and, when it is owed, the provider's line.
pub(crate) const CARDS_BLOCK: &str = "attach-chips-block";
/// Key of the line "The provider may not be able to read attachments".
pub(crate) const PROVIDER_NOTE: &str = "attach-provider-note";
/// Space between the cards' last row and the provider's line: the frame's 8 less the line's own 2
/// of leading (the owner's mockup, screen 3).
const NOTE_GAP: f32 = 6.0;

/// The cards above the field, a horizontal row wrapping onto lines with 8 pt between them each way
/// (Lô 18.1), and under them, once, the provider's line while it never said it reads attachments;
/// `None` when there are no files.
pub(crate) fn chips(
    attach: &Attach,
    provider: Option<bool>,
    target: &Target,
    theme: &Theme,
) -> Option<El> {
    if attach.is_empty() {
        return None;
    }
    let mut cards = row()
        .key(CARDS)
        .role("list")
        .label(t("attach.composer.cards_label"))
        .w_full()
        .gap(space::SM)
        .flex_wrap();
    for (key, chip) in attach.chips(provider) {
        let target = target.clone();
        cards = cards.child(
            chip.view_removable::<State>(theme, move |s, _| target.attach(s).remove(key))
                .key(format!("attach-chip-{key}")),
        );
    }
    // Always the same column, so the cards keep their place in the tree when the line comes or goes
    // (a card re-parented would exit and enter again, and flicker).
    let mut block = col().key(CARDS_BLOCK).w_full().gap(NOTE_GAP).child(cards);
    if attach.provider_may_not_read(provider) {
        block = block.child(provider_note(theme));
    }
    Some(block)
}

/// One line of 12 pt in the warning colour with the warning icon (13 pt): the files can still be sent.
fn provider_note(theme: &Theme) -> El {
    row()
        .key(PROVIDER_NOTE)
        .role("status")
        .label(t(PROVIDER_MAYBE))
        .w_full()
        .gap(6.0)
        .items_center()
        .child(
            Icon::new(&icons::TRIANGLE_ALERT)
                .size(13.0)
                .color(theme.warning)
                .view(theme),
        )
        .child(
            text(t(PROVIDER_MAYBE))
                .font(theme.fonts().caption)
                .color(theme.warning)
                .a11y_hidden(),
        )
}

/// The line under the field while a drag with files is over the composer.
pub(crate) fn drop_hint(theme: &Theme) -> El {
    text(t("attach.composer.drop_hint"))
        .key("attach-drop-hint")
        .role("status")
        .font(theme.fonts().caption)
        .color(theme.text_secondary)
}

/// Makes `pane` take files dropped on it, and says when a drag is over it.
pub(crate) fn drop_target(pane: El, target: &Target) -> El {
    let on_drop = target.clone();
    let on_hover = target.clone();
    pane.on_drop_files(move |s: &mut State, paths: &[PathBuf], tx: &mut Tx| {
        on_drop.attach(s).dropping = false;
        add_paths(s, &on_drop, paths.to_vec(), tx);
    })
    .on_drop_hover(move |s: &mut State, over, _| on_hover.attach(s).dropping = over)
}
