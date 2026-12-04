//! The English catalog of the sidebar, the feed, cards, dialogs, projects, times (`workspace.*`).

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // Times: how long ago, the day's heading, when something was made (workspace.time)
    ("workspace.time.ago.now", "just now"),
    ("workspace.time.ago.minutes", "{count} minutes"),
    ("workspace.time.ago.minutes.one", "{count} minute"),
    ("workspace.time.ago.hours", "{count} hours"),
    ("workspace.time.ago.hours.one", "{count} hour"),
    ("workspace.time.ago.days", "{count} days"),
    ("workspace.time.ago.days.one", "{count} day"),
    ("workspace.time.ago_said.minutes", "{count} minutes ago"),
    ("workspace.time.ago_said.minutes.one", "{count} minute ago"),
    ("workspace.time.ago_said.hours", "{count} hours ago"),
    ("workspace.time.ago_said.hours.one", "{count} hour ago"),
    ("workspace.time.ago_said.days", "{count} days ago"),
    ("workspace.time.ago_said.days.one", "{count} day ago"),
    ("workspace.time.older", "Older"),
    ("workspace.time.yesterday", "Yesterday"),
    ("workspace.time.today", "Today"),
    ("workspace.time.made.today", "today at {clock}"),
    ("workspace.time.made.yesterday", "yesterday at {clock}"),
    ("workspace.time.made.date", "on {date} at {clock}"),
    // Titles (workspace.title)
    ("workspace.title.untitled", "(untitled)"),
    // Projects: the switcher of the sidebar (workspace.project)
    ("workspace.project.named", "Project {name}"),
    ("workspace.project.switch", "Switch project"),
    ("workspace.project.menu", "Projects"),
    ("workspace.project.group_count", "{count} groups"),
    ("workspace.project.group_count.one", "{count} group"),
    ("workspace.project.new", "New project"),
    ("workspace.project.rename", "Rename project"),
    // Sidebar (workspace.sidebar)
    ("workspace.sidebar.list_label", "Groups"),
    ("workspace.sidebar.settings", "Settings"),
    ("workspace.sidebar.find", "Find"),
    ("workspace.sidebar.find_label", "Find group (⌘K)"),
    ("workspace.sidebar.new_group", "New group"),
    ("workspace.sidebar.stale", "Stale data"),
    (
        "workspace.sidebar.load_failed",
        "Could not load the groups.",
    ),
    ("workspace.sidebar.empty", "No groups yet."),
    ("workspace.sidebar.loading", "Loading groups…"),
    ("workspace.sidebar.section", "GROUPS"),
    ("workspace.sidebar.section_name", "Groups"),
    ("workspace.sidebar.group.threads", "{count} threads"),
    ("workspace.sidebar.group.threads.one", "{count} thread"),
    ("workspace.sidebar.group.active", "active {when}"),
    ("workspace.sidebar.group.unread", "has new changes"),
    // Main pane when no group is open (workspace.main)
    ("workspace.main.empty_title", "No groups yet"),
    (
        "workspace.main.empty_hint",
        "A group gathers threads on one topic. Create your first group to start.",
    ),
    ("workspace.main.create_group", "Create group"),
    ("workspace.main.pick_group", "Pick a group in the sidebar."),
    ("workspace.main.loading", "Loading groups…"),
    // Feed of a group (workspace.feed)
    ("workspace.feed.refresh_failed", "Could not refresh: {note}"),
    ("workspace.feed.new_thread", "New thread"),
    ("workspace.feed.loading", "Loading threads…"),
    (
        "workspace.feed.empty",
        "No threads yet. Write a message below, or press New thread.",
    ),
    (
        "workspace.feed.list_label",
        "Threads of {title}, {count} threads",
    ),
    (
        "workspace.feed.list_label.one",
        "Threads of {title}, {count} thread",
    ),
    (
        "workspace.feed.composer.placeholder",
        "Start a thread in {title}…",
    ),
    ("workspace.feed.composer.label", "Start a thread in {title}"),
    (
        "workspace.feed.composer.help",
        "Enter to send · Shift+Enter for a new line",
    ),
    (
        "workspace.feed.composer.why.offline",
        "Not connected to the runtime",
    ),
    ("workspace.feed.composer.why.creating", "Creating thread"),
    (
        "workspace.feed.composer.why.empty",
        "Type something to start",
    ),
    (
        "workspace.feed.composer.why.files_only",
        "Type a message to go with the files to start",
    ),
    ("workspace.feed.composer.send", "Start thread"),
    (
        "workspace.feed.composer.offline",
        "Not connected to the runtime: you can still type, Send turns on when it reconnects.",
    ),
    // Cards: a thread's row and a child thread's line (workspace.card)
    ("workspace.card.reply_count", "{count} replies"),
    ("workspace.card.reply_count.one", "{count} reply"),
    ("workspace.card.created", "created {day}"),
    ("workspace.card.active", "active {when}"),
    ("workspace.card.answering", "answering"),
    ("workspace.card.chip.empty", "no messages yet"),
    ("workspace.card.chip.replies", "{count} replies"),
    ("workspace.card.chip.replies.one", "{count} reply"),
    (
        "workspace.card.chip.replies_last",
        "{count} replies · last {at}",
    ),
    (
        "workspace.card.chip.replies_last.one",
        "{count} reply · last {at}",
    ),
    ("workspace.card.chip.last", "last {at}"),
    ("workspace.card.open_thread", "View thread"),
    // Dialogs: new project, rename, new group, new thread (workspace.dialog)
    ("workspace.dialog.close", "Close"),
    ("workspace.dialog.cancel", "Cancel"),
    (
        "workspace.dialog.bad_title",
        "Enter a name of 1 to 200 characters (at most 512 bytes).",
    ),
    ("workspace.dialog.busy.rename", "Renaming…"),
    ("workspace.dialog.busy.create", "Creating…"),
    ("workspace.dialog.create_failed", "Could not create. {why}"),
    ("workspace.dialog.new_project.title", "New project"),
    (
        "workspace.dialog.new_project.description",
        "Each project has its own groups.",
    ),
    ("workspace.dialog.new_project.label", "Project name"),
    ("workspace.dialog.new_project.action", "Create project"),
    ("workspace.dialog.rename_project.title", "Rename project"),
    (
        "workspace.dialog.rename_project.description",
        "The new name shows in the sidebar and at the start of the breadcrumb.",
    ),
    ("workspace.dialog.rename_project.label", "Project name"),
    ("workspace.dialog.rename_project.action", "Rename"),
    ("workspace.dialog.new_group.title", "New group"),
    (
        "workspace.dialog.new_group.description",
        "Gather threads on one topic in one place, for example a working day. You can rename it.",
    ),
    ("workspace.dialog.new_group.label", "Group name"),
    ("workspace.dialog.new_group.action", "Create group"),
    ("workspace.dialog.new_thread.title", "New thread"),
    (
        "workspace.dialog.new_thread.description",
        "Each thread is one task. You can rename it.",
    ),
    ("workspace.dialog.new_thread.label", "Title"),
    ("workspace.dialog.new_thread.action", "Create thread"),
];
