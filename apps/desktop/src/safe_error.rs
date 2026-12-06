//! Safe run-error text shared by chat and inspector (T17). The wire `message` — and any code we
//! do not know — is free text from the runtime or provider with no credential boundary, so it is
//! never rendered or put in an accessibility label: known codes get a fixed message, the rest a
//! generic one. The raw error stays in state only.
//!
//! The messages are keys of the catalogs (`error.run.<code>`), answered in the current language
//! when the error is read; a view that keeps the code can ask again at every frame.

use crate::i18n::t;

/// `(code, message)` shown for a failed run. Unknown codes collapse to `unknown_error`.
pub fn safe_error(code: &str) -> (&'static str, &'static str) {
    use emza_protocol::error_code as wire;
    match code {
        wire::PROVIDER_FAILED => (wire::PROVIDER_FAILED, t("error.run.provider_failed")),
        wire::TIMEOUT => (wire::TIMEOUT, t("error.run.timeout")),
        wire::AUTH_REQUIRED => (wire::AUTH_REQUIRED, t("error.run.auth_required")),
        wire::PROVIDER_QUOTA => (wire::PROVIDER_QUOTA, t("error.run.provider_quota")),
        "session_not_found" => ("session_not_found", t("error.run.session_not_found")),
        "rate_limited" => ("rate_limited", t("error.run.rate_limited")),
        "billing" => ("billing", t("error.run.billing")),
        "network" => ("network", t("error.run.network")),
        "cli_unsupported_version" => (
            "cli_unsupported_version",
            t("error.run.cli_unsupported_version"),
        ),
        "cli_exited" => ("cli_exited", t("error.run.cli_exited")),
        "no_leader" => ("no_leader", t("error.run.no_leader")),
        wire::INTERRUPT_UNSUPPORTED => (
            wire::INTERRUPT_UNSUPPORTED,
            t("error.run.interrupt_unsupported"),
        ),
        wire::INVALID_REQUEST => (wire::INVALID_REQUEST, t("error.run.invalid_request")),
        // An old daemon that does not know the thing asked (a group, a child thread): Lô 12.
        wire::UNSUPPORTED => (wire::UNSUPPORTED, t("error.run.unsupported")),
        wire::QUEUE_FULL => (wire::QUEUE_FULL, t("error.run.queue_full")),
        wire::RUN_BUSY => (wire::RUN_BUSY, t("error.run.run_busy")),
        wire::INTERNAL => (wire::INTERNAL, t("error.run.internal")),
        wire::REPLAY_UNAVAILABLE => (wire::REPLAY_UNAVAILABLE, t("error.run.replay_unavailable")),
        // Raised by the desktop itself (`chat/live.rs`) when the link drops before an ack.
        "disconnected" => ("disconnected", t("error.run.disconnected")),
        "protocol" => ("protocol", t("error.run.protocol")),
        // Raised by the desktop for runs read from `thread.history` (T16c).
        "run_lost" => ("run_lost", t("error.run.run_lost")),
        "failed" => ("failed", t("error.run.failed")),
        "unknown_state" => ("unknown_state", t("error.run.unknown_state")),
        _ => ("unknown_error", t("error.run.unknown_error")),
    }
}
