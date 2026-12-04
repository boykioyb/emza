//! The English catalog: the fallback for a key the chosen language does not have (ADR-0033, decision 2).
//! It holds the Settings screen only until M3-T23; every other key is answered by the Vietnamese catalog
//! (`vi/`), the source, when English lacks it.

use emza_design_system::i18n::Entries;

const SETTINGS: Entries = &[
    // Settings (shell.settings)
    ("shell.settings.title", "Settings"),
    ("shell.settings.back", "Back"),
    ("shell.settings.section.appearance", "Appearance"),
    ("shell.settings.section.language", "Language"),
    ("shell.settings.section.motion", "Motion"),
    ("shell.settings.section.connection", "Connection"),
    ("shell.settings.row.theme", "Theme"),
    ("shell.settings.row.density", "Density"),
    ("shell.settings.row.contrast", "High contrast"),
    ("shell.settings.row.language", "Language"),
    ("shell.settings.row.motion", "Reduce motion"),
    ("shell.settings.row.runtime", "Runtime"),
    ("shell.settings.row.status", "Status"),
    ("shell.settings.theme.auto", "Auto"),
    ("shell.settings.theme.light", "Light"),
    ("shell.settings.theme.dark", "Dark"),
    (
        "shell.settings.theme.auto.help",
        "Follow the system appearance",
    ),
    ("shell.settings.density.comfortable", "Comfortable"),
    ("shell.settings.density.compact", "Compact"),
    ("shell.settings.language.auto", "Auto"),
    (
        "shell.settings.language.auto.help",
        "Follow the system language",
    ),
    ("shell.settings.motion.system", "Follows the system"),
    ("shell.settings.motion.system.on", "Follows the system · on"),
    ("shell.settings.runtime.local", "Local"),
    ("shell.settings.runtime.mock", "Simulated data"),
    ("shell.settings.link.connected", "Connected"),
    ("shell.settings.link.reconnecting", "Reconnecting"),
    ("shell.settings.link.disconnected", "Disconnected"),
];

pub(super) const CATALOG: &[Entries] = &[SETTINGS];
