//! The Vietnamese catalog: the source (ADR-0033, decision 2). One file per area of the app, so the areas
//! can be converted one by one; the components' own keys (`ds.*`) are in `emza-design-system`.
//! Add a key here first, then to `en.rs`, then to `ja.rs`.

use emza_design_system::i18n::Entries;

mod attach;
mod banner;
mod chat;
mod errors;
mod inspector;
mod shell;
mod workspace;

pub(super) const CATALOG: &[Entries] = &[
    shell::KEYS,
    chat::KEYS,
    workspace::KEYS,
    inspector::KEYS,
    attach::KEYS,
    errors::KEYS,
    banner::KEYS,
];
