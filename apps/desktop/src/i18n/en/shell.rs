//! The English catalog of the shell (`shell.*`): Settings, the header, the panes, the palette and the
//! toast.

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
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
    // Header: breadcrumb steps and the thread's tokens (shell.header)
    ("shell.header.go_to", "Go to {name}"),
    ("shell.header.inspector", "Inspector"),
    ("shell.header.tokens", "{count} tokens"),
    ("shell.header.tokens.one", "{count} token"),
    (
        "shell.header.tokens_total",
        "{tokens} tokens in this thread, observed",
    ),
    // Panes: grips, sidebar buttons, the rail (shell.grip, shell.sidebar, shell.rail)
    ("shell.grip.sidebar", "Resize sidebar"),
    ("shell.grip.inspector", "Resize inspector"),
    ("shell.sidebar.open", "Open sidebar"),
    ("shell.sidebar.collapse", "Collapse sidebar"),
    ("shell.sidebar.close", "Close sidebar"),
    ("shell.rail.new_thread", "New thread"),
    ("shell.rail.find", "Find"),
    ("shell.rail.settings", "Settings"),
    // The main pane before a thread is open (shell.empty, shell.main)
    ("shell.empty.title", "No project yet"),
    (
        "shell.empty.hint",
        "Create a project to start with a {bot} bot.",
    ),
    ("shell.empty.create", "Create project"),
    ("shell.main.connecting", "Connecting to runtime…"),
    ("shell.main.no_data", "No data to show."),
    ("shell.main.opening_thread", "Opening thread…"),
    // The ⌘K palette (shell.palette)
    ("shell.palette.title", "Command palette"),
    ("shell.palette.close", "Close"),
    ("shell.palette.new_thread", "New thread"),
    ("shell.palette.open_settings", "Open settings"),
    ("shell.palette.open_now", "Open now"),
    ("shell.palette.list_label", "Commands and threads"),
    ("shell.palette.empty", "No matching command or group"),
    ("shell.palette.placeholder", "Type a command or thread name"),
    ("shell.palette.filter_label", "Filter commands and threads"),
    // The toast of a copy (shell.toast)
    ("shell.toast.copied", "Copied"),
    ("shell.toast.copy_failed", "Could not copy"),
    ("shell.toast.region", "Notifications"),
];
