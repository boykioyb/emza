//! The English catalog of the thread: head, rows, messages, composer, live state (`chat.*`).

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // Head of a thread: the line under its title and the opening event (chat.head)
    ("chat.head.child_of", "Child thread of {title}"),
    ("chat.head.in_group", "In {title}"),
    ("chat.head.no_messages", "no messages yet"),
    ("chat.head.messages", "{count} messages"),
    ("chat.head.messages.one", "{count} message"),
    ("chat.head.updated", "updated {when}"),
    ("chat.head.opening", "You created this thread"),
    ("chat.head.opening_when", "You created this thread {when}"),
    ("chat.head.leader", "{name} took this thread"),
    // Transcript (chat.view)
    ("chat.view.transcript_label", "Messages"),
    ("chat.view.jump_latest", "New messages"),
    (
        "chat.view.retry_unavailable",
        "Cannot reopen the sample data.",
    ),
    ("chat.view.fixture_note", "Simulated data"),
    ("chat.view.sent_files_label", "Attachments"),
    ("chat.view.reply_loading", "Loading content…"),
    (
        "chat.view.reply_unloaded",
        "The reply content is not loaded.",
    ),
    ("chat.view.reply_load", "Load content"),
    ("chat.view.copy_code", "Copy code"),
    (
        "chat.view.truncated",
        "The reply is longer than the display limit, so it was cut.",
    ),
    // Status of a run, said over its reply (chat.state.status)
    ("chat.state.status.starting", "Starting…"),
    ("chat.state.status.streaming", "Answering"),
    ("chat.state.status.tool_running", "Running a tool"),
    ("chat.state.status.interrupting", "Stopping…"),
    ("chat.state.status.stop_unconfirmed", "Stop not confirmed"),
    ("chat.state.status.interrupted", "Stopped"),
    ("chat.state.status.completed", "Completed"),
    ("chat.state.status.failed", "Error"),
    // Why a run's tokens are unknown: the tooltip of its footer (chat.state.usage)
    (
        "chat.state.usage.not_reported",
        "The provider has not reported usage",
    ),
    (
        "chat.state.usage.incomplete",
        "The provider did not report full usage",
    ),
    // Tool use folded under a reply (chat.tools)
    ("chat.tools.outcome.ok", "done"),
    ("chat.tools.outcome.failed", "failed"),
    ("chat.tools.outcome.running", "running"),
    ("chat.tools.outcome.unknown", "unknown result"),
    ("chat.tools.summary.running", "Using a tool · {name}"),
    ("chat.tools.summary.used", "Used {count} tools"),
    ("chat.tools.summary.used.one", "Used {count} tool"),
    ("chat.tools.detail", "{name} · {outcome}"),
    // The hover actions under a reply (chat.actions)
    ("chat.actions.label", "Reply actions"),
    ("chat.actions.copy", "Copy"),
    ("chat.actions.retry", "Retry"),
    ("chat.actions.inspect", "View run in Inspector"),
    // Composer: field, toolbar, the reasons Send is off (chat.composer)
    (
        "chat.composer.placeholder.first_in",
        "Send the first message to {title}…",
    ),
    ("chat.composer.placeholder.first", "Send the first message…"),
    ("chat.composer.placeholder.reply", "Reply in thread…"),
    (
        "chat.composer.help",
        "Enter to send · Shift+Enter for a new line",
    ),
    ("chat.composer.label", "Type a message"),
    (
        "chat.composer.context.reason",
        "This provider does not report context usage.",
    ),
    (
        "chat.composer.identity",
        "Provider, account, and model: {identity}",
    ),
    ("chat.composer.context.name", "Context"),
    (
        "chat.composer.offline",
        "Not connected to the runtime: you can still type, Send turns on when it reconnects.",
    ),
    ("chat.composer.send", "Send"),
    ("chat.composer.why.offline", "Not connected to the runtime"),
    ("chat.composer.why.running", "A reply is running"),
    ("chat.composer.why.empty", "Type something to send"),
    (
        "chat.composer.why.files_only",
        "Type a message to go with the files",
    ),
    ("chat.composer.stop", "Stop"),
    ("chat.composer.stopping", "Stopping…"),
    ("chat.composer.retry_stop", "Try stopping again"),
    (
        "chat.composer.no_stop",
        "The provider does not support stopping",
    ),
    ("chat.composer.running", "Running…"),
    // The "Stop and send?" dialog (chat.stop_send)
    ("chat.stop_send.title", "Stop and send?"),
    (
        "chat.stop_send.description",
        "The running reply will stop. The message in the composer is sent after it stops; what was received is kept. If the runtime does not confirm the stop, the message is not sent.",
    ),
    ("chat.stop_send.close", "Close"),
    ("chat.stop_send.cancel", "Cancel"),
    ("chat.stop_send.confirm", "Stop and send"),
    // The composer's error line: a message that was not sent says why (chat.error, chat.refuse)
    (
        "chat.error.too_long",
        "The message is too long to send through the runtime ({size} KB > {max} KB). Shorten it; nothing was cut.",
    ),
    (
        "chat.error.retry_needs_empty",
        "The composer has content: send or clear it, then retry the message with attachments.",
    ),
    (
        "chat.refuse.stop_unconfirmed",
        "The stop was not confirmed, so the message was not sent. The content is still in the composer.",
    ),
    (
        "chat.refuse.run_failed",
        "The reply ended with an error, so the message was not sent; press Send to send it. The content is still in the composer.",
    ),
    (
        "chat.refuse.draft_changed",
        "The composer changed after you confirmed, so the message was not sent. The content is still in the composer.",
    ),
    (
        "chat.refuse.not_connected",
        "Not connected to the runtime, so the message was not sent. The content is still in the composer.",
    ),
    // What the dialogs and the composers of the sidebar and the feed say when the runtime did not
    // take a request (chat.live); a refusal of the daemon's has its own sentence
    (
        "chat.live.old_daemon",
        "The runtime does not support groups yet. Update the runtime.",
    ),
    (
        "chat.live.old_daemon_projects",
        "The runtime does not support projects yet. Update the runtime.",
    ),
    (
        "chat.live.old_daemon_rename",
        "The runtime does not support renaming projects yet. Update the runtime.",
    ),
    (
        "chat.live.not_connected",
        "Not connected to the runtime. Try again once connected.",
    ),
    (
        "chat.live.link_dropped",
        "Lost the connection before the runtime answered. Check the feed before creating it again.",
    ),
    (
        "chat.live.no_answer",
        "The runtime has not answered. Check the feed before creating it again.",
    ),
    (
        "chat.live.group_title_invalid",
        "Invalid group name: it needs 1 to 512 bytes and no control characters.",
    ),
    (
        "chat.live.list_refused",
        "The runtime refused this way of opening the list. Update the runtime.",
    ),
    (
        "chat.live.cursor_stale",
        "This page of the list is no longer valid. Reopen it to reload.",
    ),
    (
        "chat.live.project_title_invalid",
        "Invalid project name: it needs 1 to 512 bytes and no control characters.",
    ),
    (
        "chat.live.project_gone",
        "This project no longer exists. Reopen the project list.",
    ),
];
