//! Shared Rune components from `docs/ui/slice-1-screens.md` §10.
//!
//! Contract: each component is a plain data struct (`Copy`-free, owned `String`s) plus
//! `view(&self, &Theme) -> El`. No generics over app state and no callbacks inside: the caller
//! attaches `.on_press(..)`, `.key(..)` etc. on the returned `El`. Every component sets an
//! accessible `label`/`role`, and status is never color-only.

mod attachment_chip;
mod avatar;
mod breadcrumb;
mod composer_frame;
mod composer_toolbar;
mod connection_banner;
mod icon;
mod message_bubble;
mod run_footer;
mod spinner;
mod status_bar;
mod unknown;

pub use attachment_chip::{AttachmentChip, AttachmentState, CARD_HEIGHT, CARD_WIDTH};
pub use avatar::Avatar;
pub use breadcrumb::Breadcrumb;
pub use composer_frame::ComposerFrame;
pub use composer_toolbar::{ComposerToolbar, attach_soon};
pub use connection_banner::{BannerKind, ConnectionBanner};
pub use icon::{Icon, IconButton, IconButtonStyle};
pub use message_bubble::{MessageBubble, Sender};
pub use run_footer::RunFooter;
pub use spinner::Spinner;
pub use status_bar::{Health, StatusBar};
pub use unknown::{Reported, UnknownValue};

/// Minimum hit target in points (`S4-7`, desktop).
pub const MIN_TARGET: f32 = 28.0;

#[cfg(test)]
mod tests;
