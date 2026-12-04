//! The English catalog of the components: the source (ADR-0033, decision 2 as amended 2026-12-04). Keys
//! are `ds.<component>.<what>`; a `{name}` is a hole the component fills ([`super::t_args`]).

use super::Entries;

pub(super) const COMPONENTS: Entries = &[
    // Attachment card
    ("ds.attachment.uploading", "Uploading {percent}%"),
    ("ds.attachment.remove", "Remove {name}"),
    // Composer frame and toolbar
    ("ds.composer.frame", "Compose message"),
    ("ds.composer.attach", "Attach"),
    ("ds.composer.attach_soon", "Not in this version yet"),
    // Connection banner
    (
        "ds.banner.reconnecting",
        "Lost the runtime connection. Retrying…",
    ),
    (
        "ds.banner.disconnected",
        "Cannot connect to the runtime. Running runs may still continue.",
    ),
    (
        "ds.banner.runtime_down",
        "The local runtime is not running.",
    ),
    ("ds.banner.restored", "Reconnected."),
    (
        "ds.banner.provider_error",
        "Provider {provider} has an auth/quota error",
    ),
    ("ds.banner.action.retry_now", "Retry now"),
    ("ds.banner.action.retry", "Retry"),
    ("ds.banner.action.start", "Start"),
    ("ds.banner.action.open_settings", "Open Settings"),
    // Message bubble
    ("ds.message.you", "You"),
    // Run footer
    ("ds.run_footer.tokens_observed", "{value} tokens (observed)"),
    (
        "ds.run_footer.tokens_estimated",
        "~{value} tokens (estimated)",
    ),
    ("ds.run_footer.tokens_unknown", "tokens: {unknown}"),
    ("ds.run_footer.steps", "{count} steps"),
    ("ds.run_footer.steps.one", "{count} step"),
    ("ds.run_footer.steps_unknown", "… steps"),
    ("ds.run_footer.details", "Run details: {summary}"),
    // Status bar
    ("ds.status.connected", "Connected"),
    ("ds.status.reconnecting", "Reconnecting"),
    ("ds.status.disconnected", "Disconnected"),
    ("ds.status.unknown", "Unknown"),
    // A number the provider may or may not report
    ("ds.unknown.observed", "{value} (observed)"),
    ("ds.unknown.estimated", "~{value} (estimated)"),
    ("ds.unknown.words", "unknown"),
];
