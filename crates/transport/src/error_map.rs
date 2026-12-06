//! Table mapping application/runtime/storage error codes to the wire `error_code` set (T07-F02).
//! Unknown codes never leak their message: they become a fixed `internal` error.

use emza_application::ports::PortError;
use emza_protocol::{ErrorBody, error_code as c};

/// `(source code, wire code, retryable override)`; `None` keeps the source's `retryable`.
pub const TABLE: &[(&str, &str, Option<bool>)] = &[
    ("invalid_request", c::INVALID_REQUEST, Some(false)),
    ("invalid_input", c::INVALID_REQUEST, Some(false)),
    ("E_INVALID_INPUT", c::INVALID_REQUEST, Some(false)),
    ("E_NOT_FOUND", c::INVALID_REQUEST, Some(false)),
    ("E_ALREADY_EXISTS", c::INVALID_REQUEST, Some(false)),
    // ADR-0022: unknown, non-root or other-group parent, one code and one message.
    ("E_INVALID_PARENT", c::INVALID_REQUEST, Some(false)),
    // Contract 9: a `thread.list` cursor that names no listable place.
    ("E_INVALID_CURSOR", c::INVALID_REQUEST, Some(false)),
    // Contract 10: a feed scope that names nothing listable.
    ("E_INVALID_SCOPE", c::INVALID_REQUEST, Some(false)),
    // Contract 11: a group made in a project that does not exist.
    ("E_INVALID_PROJECT", c::INVALID_REQUEST, Some(false)),
    ("queue_full", c::QUEUE_FULL, Some(true)),
    ("run_busy", c::RUN_BUSY, Some(true)),
    (
        "interrupt_unsupported",
        c::INTERRUPT_UNSUPPORTED,
        Some(false),
    ),
    ("timeout", c::TIMEOUT, None),
    ("E_TIMEOUT", c::TIMEOUT, None),
    ("auth_required", c::AUTH_REQUIRED, Some(false)),
    ("E_AUTH_REQUIRED", c::AUTH_REQUIRED, Some(false)),
    ("provider_quota", c::PROVIDER_QUOTA, Some(false)),
    // ADR-0030 typed provider failures. These codes are additive wire data rather than
    // members of the original `error_code` constant set; messages remain fixed in runtime.
    ("session_not_found", "session_not_found", Some(false)),
    ("rate_limited", "rate_limited", None),
    ("billing", "billing", Some(false)),
    ("network", "network", None),
    (
        "cli_unsupported_version",
        "cli_unsupported_version",
        Some(false),
    ),
    ("cli_exited", "cli_exited", Some(false)),
    ("provider_failed", c::PROVIDER_FAILED, None),
    ("provider_disabled", c::PROVIDER_FAILED, Some(false)),
    ("invalid_provider_event", c::PROVIDER_FAILED, Some(false)),
    ("replay_unavailable", c::REPLAY_UNAVAILABLE, Some(false)),
    ("internal", c::INTERNAL, None),
    ("invalid_state", c::INTERNAL, Some(false)),
];

/// Maps a port error to a wire error; the message is kept only for codes in [`TABLE`].
pub fn port_to_wire(error: &PortError) -> ErrorBody {
    match TABLE.iter().find(|(from, _, _)| *from == error.code) {
        Some((_, to, retry)) => ErrorBody {
            code: (*to).to_owned(),
            message: error.message.clone(),
            retryable: retry.unwrap_or(error.retryable),
        },
        None => ErrorBody {
            code: c::INTERNAL.to_owned(),
            message: "internal error".to_owned(),
            retryable: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pe(code: &'static str, retryable: bool) -> PortError {
        PortError {
            code,
            message: "m".to_owned(),
            retryable,
        }
    }

    #[test]
    fn every_mapped_code_lands_in_the_protocol_set() {
        let known = [
            c::PROVIDER_FAILED,
            c::TIMEOUT,
            c::AUTH_REQUIRED,
            c::INTERRUPT_UNSUPPORTED,
            c::INVALID_REQUEST,
            c::REPLAY_UNAVAILABLE,
            c::INTERNAL,
            c::QUEUE_FULL,
            c::RUN_BUSY,
            c::PROVIDER_QUOTA,
            "session_not_found",
            "rate_limited",
            "billing",
            "network",
            "cli_unsupported_version",
            "cli_exited",
        ];
        for (from, to, _) in TABLE {
            assert!(
                known.contains(to),
                "{from} -> {to} is outside the protocol set"
            );
        }
    }

    #[test]
    fn runtime_and_storage_codes_map_as_documented() {
        assert_eq!(
            port_to_wire(&pe("E_ALREADY_EXISTS", false)).code,
            "invalid_request"
        );
        let q = port_to_wire(&pe("queue_full", false));
        assert_eq!((q.code.as_str(), q.retryable), ("queue_full", true));
        assert_eq!(port_to_wire(&pe("run_busy", false)).code, "run_busy");
        assert_eq!(
            port_to_wire(&pe("invalid_provider_event", true)).code,
            "provider_failed"
        );
        assert!(!port_to_wire(&pe("invalid_provider_event", true)).retryable);
        assert_eq!(
            port_to_wire(&pe("invalid_input", false)).code,
            "invalid_request"
        );
    }

    #[test]
    fn unknown_code_becomes_internal_without_leaking_the_message() {
        let e = port_to_wire(&PortError {
            code: "E_SQLITE_BUSY",
            message: "/Users/x/.emza/db: locked".to_owned(),
            retryable: true,
        });
        assert_eq!(
            (e.code.as_str(), e.message.as_str(), e.retryable),
            ("internal", "internal error", false)
        );
    }
}
