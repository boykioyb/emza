//! The English catalog of the inspector (`inspector.*`).

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // The pane: title, tabs, state of the run (inspector.title, inspector.tab, inspector.status)
    ("inspector.title", "Inspector"),
    ("inspector.run.title", "Run {id}"),
    ("inspector.content_label", "Inspector content"),
    ("inspector.close", "Close inspector"),
    ("inspector.run.gone", "Run data is no longer available"),
    ("inspector.run.started", "Started {started}"),
    ("inspector.run.stale", "Data up to the lost connection"),
    ("inspector.tab.overview", "Overview"),
    ("inspector.tab.timeline", "Timeline"),
    ("inspector.tab.tools", "Tools"),
    ("inspector.tab.raw", "Raw"),
    ("inspector.tab.raw_help", "Raw Events"),
    ("inspector.status.loading", "Loading run…"),
    ("inspector.status.running", "◐ Running"),
    ("inspector.status.completed", "✓ Completed"),
    ("inspector.status.interrupted", "Stopped"),
    ("inspector.status.failed", "⚠ Run failed"),
    // The reply of the fixture run (inspector.fixture, inspector.reply)
    ("inspector.fixture.bot", "Simulated bot"),
    (
        "inspector.reply.truncated",
        "Showing at most 64 KiB of the reply; the rest is cut.",
    ),
    // Overview: the cards and their rows (inspector.overview, inspector.section, inspector.metric)
    ("inspector.overview.run_of", "{title} → Run {id}"),
    ("inspector.section.timing", "Performance"),
    ("inspector.section.usage", "Usage"),
    ("inspector.metric.provider_model", "Provider / Model"),
    ("inspector.metric.account", "Account"),
    ("inspector.metric.native_session", "Native session"),
    ("inspector.metric.resume", "Resume"),
    ("inspector.metric.queue_wait", "Queue wait"),
    ("inspector.metric.ttft", "TTFT"),
    ("inspector.metric.stream_time", "Stream time"),
    ("inspector.metric.total_time", "Total time"),
    ("inspector.metric.input_tokens", "Input tokens"),
    ("inspector.metric.output_tokens", "Output tokens"),
    ("inspector.metric.cost", "Cost"),
    ("inspector.metric.quota", "Quota"),
    // Why a number is unknown (the tooltip of the word "Unknown", inspector.reason)
    (
        "inspector.reason.provider_model",
        "No event has reported the provider and model yet",
    ),
    (
        "inspector.reason.account",
        "The account label is not loaded or the account was removed",
    ),
    (
        "inspector.reason.native_session",
        "The provider session handle is not exposed yet",
    ),
    (
        "inspector.reason.resume",
        "The provider has not reported whether this run resumed",
    ),
    (
        "inspector.reason.queue_wait",
        "The contract has no queued event yet",
    ),
    ("inspector.reason.no_timestamp", "Missing timestamp"),
    (
        "inspector.reason.usage",
        "The provider does not report numbers",
    ),
    ("inspector.reason.cost", "The provider does not report cost"),
    (
        "inspector.reason.quota",
        "The provider does not report quota",
    ),
    // Timeline and Raw (inspector.events, inspector.raw)
    (
        "inspector.events.dropped",
        "Dropped the {dropped} oldest events; only the {kept} most recent are kept.",
    ),
    ("inspector.events.none", "No events yet"),
    ("inspector.raw.all", "All events"),
    ("inspector.raw.gone", "The event has left the buffer"),
    ("inspector.raw.redacted", "Redacted {count} fields"),
    ("inspector.raw.redacted.one", "Redacted {count} field"),
    ("inspector.raw.copy_json", "Copy JSON"),
    // Tools (inspector.tool)
    ("inspector.tool.running", "Running"),
    ("inspector.tool.done", "Done"),
    ("inspector.tool.failed", "Failed"),
    ("inspector.tool.duration", "{ms} ms (observed)"),
    ("inspector.tool.collapse", "Collapse"),
    ("inspector.tool.expand", "Show details"),
    (
        "inspector.tool.hidden",
        "Tool content hidden · {bytes} bytes",
    ),
    ("inspector.tool.none", "No tool activity yet"),
];
