//! Sorting what the CLI reports into [`ProviderErrorKind`] (ADR-0030 section 2). Only the kind
//! leaves this module: no CLI text is forwarded, so nothing the CLI said can reach a client.
//!
//! Evidence, per rule below. "Observed" means a real CLI said it and a note in `docs/poc/results`
//! has it; first seen on 0.167.0 (P03), seen again on the pin 0.173.0 for the logged-out RPCs
//! (docs/delivery/runs/M3/evidence/codex-pin-0.173.0).

use emza_sdk::ProviderErrorKind;
use serde_json::Value;

/// JSON-RPC error code for the authentication failure seen in P03. Alone it is a generic error
/// (invalid request), so it only counts together with the message.
pub const AUTH_CODE: i64 = -32600;

/// Exact message seen for `account/rateLimits/read` while logged out (P03 on 0.167.0, byte for
/// byte the same on 0.173.0, observed).
pub const AUTH_MESSAGE_OBSERVED: &str = "codex account authentication required to read rate limits";

/// Kind for an RPC error reply.
///
/// `auth_required`: the pair `-32600` plus a message with "authentication required". The exact
/// message is observed for one method (0.167.0 and 0.173.0); matching the phrase for the other
/// methods is a generalization that nothing has confirmed (Unknown). On 0.173.0 a missing
/// `params` also answers `-32600` ("Invalid request: missing field `params`"), so the code alone
/// is not auth (observed). Everything else is `unknown`, the safe
/// default: no endless retry and no guess that the account is signed in.
pub fn rpc_error(code: i64, message: &str) -> ProviderErrorKind {
    if code == AUTH_CODE
        && message
            .to_ascii_lowercase()
            .contains("authentication required")
    {
        ProviderErrorKind::AuthRequired
    } else {
        ProviderErrorKind::Unknown
    }
}

/// Kind for a failed `thread/resume`. A "not found" wording is `session_not_found`; the wording is
/// a guess from nothing observed (docs-only), so a reply that says something else stays `unknown`.
pub fn resume_error(code: i64, message: &str) -> ProviderErrorKind {
    match rpc_error(code, message) {
        ProviderErrorKind::Unknown if message.to_ascii_lowercase().contains("not found") => {
            ProviderErrorKind::SessionNotFound
        }
        kind => kind,
    }
}

/// Kind for the `codexErrorInfo` of a turn error or an `error` notification. The names are the
/// members of `CodexErrorInfo` in the saved schema; the mapping is Emza's reading of them, never
/// seen from a real run (docs-only).
pub fn codex_error_info(info: &Value) -> ProviderErrorKind {
    let name = match info {
        Value::String(s) => s.as_str(),
        Value::Object(map) if map.len() == 1 => map.keys().next().map_or("", String::as_str),
        _ => return ProviderErrorKind::Unknown,
    };
    match name {
        "unauthorized" => ProviderErrorKind::AuthRequired,
        "usageLimitExceeded" | "rateLimitExceeded" | "sessionBudgetExceeded" => {
            ProviderErrorKind::RateLimited
        }
        "apiKeySpendLimitExceeded"
        | "projectSpendLimitExceeded"
        | "organizationSpendLimitExceeded" => ProviderErrorKind::Billing,
        "httpConnectionFailed"
        | "responseStreamConnectionFailed"
        | "responseStreamDisconnected"
        | "responseTooManyFailedAttempts"
        | "serverOverloaded" => ProviderErrorKind::Network,
        _ => ProviderErrorKind::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn auth_needs_the_pair_not_the_code_alone() {
        assert_eq!(
            rpc_error(AUTH_CODE, AUTH_MESSAGE_OBSERVED),
            ProviderErrorKind::AuthRequired
        );
        assert_eq!(
            rpc_error(AUTH_CODE, "Invalid request: missing field params"),
            ProviderErrorKind::Unknown
        );
        assert_eq!(
            rpc_error(-32601, AUTH_MESSAGE_OBSERVED),
            ProviderErrorKind::Unknown
        );
    }

    #[test]
    fn resume_failures_keep_auth_and_only_guess_not_found_from_a_not_found_wording() {
        assert_eq!(
            resume_error(AUTH_CODE, AUTH_MESSAGE_OBSERVED),
            ProviderErrorKind::AuthRequired
        );
        assert_eq!(
            resume_error(-32600, "thread not found: x"),
            ProviderErrorKind::SessionNotFound
        );
        assert_eq!(
            resume_error(-32603, "disk full"),
            ProviderErrorKind::Unknown
        );
    }

    #[test]
    fn codex_error_info_names_map_and_strangers_are_unknown() {
        for (info, kind) in [
            (json!("unauthorized"), ProviderErrorKind::AuthRequired),
            (json!("usageLimitExceeded"), ProviderErrorKind::RateLimited),
            (
                json!("projectSpendLimitExceeded"),
                ProviderErrorKind::Billing,
            ),
            (
                json!({"httpConnectionFailed": {"httpStatusCode": 502}}),
                ProviderErrorKind::Network,
            ),
            (json!("contextWindowExceeded"), ProviderErrorKind::Unknown),
            (json!("somethingNew"), ProviderErrorKind::Unknown),
            (json!({"a": 1, "b": 2}), ProviderErrorKind::Unknown),
            (json!(7), ProviderErrorKind::Unknown),
            (Value::Null, ProviderErrorKind::Unknown),
        ] {
            assert_eq!(codex_error_info(&info), kind, "{info}");
        }
    }
}
