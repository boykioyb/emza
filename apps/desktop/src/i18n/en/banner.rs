//! The English catalog of the connection and provider banners (`banner.*`).

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // The "Details" button of a lost connection and the line it opens
    ("banner.details", "Details"),
    (
        "banner.details.text",
        "Loaded history can still be read. Sending will be available when the runtime reconnects.",
    ),
];
