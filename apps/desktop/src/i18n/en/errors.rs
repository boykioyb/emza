//! The English catalog of the sentences of `safe_error` (`error.*`).

use emza_design_system::i18n::Entries;

pub(super) const KEYS: Entries = &[
    // Run errors (`safe_error`, `error.run.<code>`)
    (
        "error.run.provider_failed",
        "The provider exited with an error.",
    ),
    ("error.run.timeout", "The run timed out."),
    (
        "error.run.auth_required",
        "The provider needs to sign in again.",
    ),
    (
        "error.run.provider_quota",
        "The provider reports its quota is used up.",
    ),
    (
        "error.run.session_not_found",
        "The provider has no session to resume.",
    ),
    (
        "error.run.rate_limited",
        "The provider is rate limited. Retry time is unknown.",
    ),
    (
        "error.run.billing",
        "The provider reported a billing problem.",
    ),
    (
        "error.run.network",
        "The provider could not reach its service.",
    ),
    (
        "error.run.cli_unsupported_version",
        "The provider CLI version is not supported.",
    ),
    ("error.run.cli_exited", "The provider CLI exited."),
    (
        "error.run.no_leader",
        "This project has no configured assistant.",
    ),
    (
        "error.run.interrupt_unsupported",
        "The provider does not support stopping.",
    ),
    (
        "error.run.invalid_request",
        "The runtime refused this request.",
    ),
    (
        "error.run.unsupported",
        "The runtime does not support this action yet. Update the runtime.",
    ),
    (
        "error.run.queue_full",
        "The runtime's queue is full. Try again later.",
    ),
    (
        "error.run.run_busy",
        "The runtime is busy. Try again later.",
    ),
    ("error.run.internal", "The runtime hit an internal error."),
    (
        "error.run.replay_unavailable",
        "The runtime no longer keeps this part of the history.",
    ),
    (
        "error.run.disconnected",
        "Lost the runtime connection before the run was confirmed.",
    ),
    (
        "error.run.protocol",
        "The runtime answered with a protocol error.",
    ),
    (
        "error.run.run_lost",
        "The daemon stopped while the run was going; its final state is unknown.",
    ),
    ("error.run.failed", "The run ended with an error."),
    ("error.run.unknown_state", "Unrecognized run state."),
    ("error.run.unknown_error", "The run hit an error."),
    (
        "error.bot.not_found",
        "The project or assistant no longer exists.",
    ),
    (
        "error.bot.invalid",
        "The assistant configuration is invalid.",
    ),
    (
        "error.bot.account_required",
        "This provider requires an account.",
    ),
    (
        "error.bot.conflict",
        "The assistant changed. Refresh and try again.",
    ),
    (
        "error.bot.unavailable",
        "Assistant settings are unavailable right now.",
    ),
    (
        "error.bot.missing",
        "This project has no configured assistant.",
    ),
    ("error.account.not_found", "The account no longer exists."),
    ("error.account.invalid", "The account request is invalid."),
    (
        "error.account.in_use",
        "This account is still used by the configured bot.",
    ),
    (
        "error.account.conflict",
        "The account changed. Refresh and try again.",
    ),
    (
        "error.account.unavailable",
        "Accounts are unavailable right now.",
    ),
    ("error.action.sign_in_again", "Sign in again"),
    ("error.action.start_new_session", "Start a new session"),
    ("error.action.configure_assistant", "Configure assistant"),
];
