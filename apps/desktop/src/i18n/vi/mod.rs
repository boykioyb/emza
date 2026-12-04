//! The Vietnamese catalog: a translation of `en/` (ADR-0033, decision 2 as amended 2026-12-04). One file
//! per area of the app, mirroring `en/`; the components' own keys (`ds.*`) are in `emza-design-system`.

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
