//! The only way a byte reaches the CLI's stdin. [`Outbox`] is the one place that builds a line,
//! and it checks every method against the allowlist first. [`Line`] has no public constructor, so
//! code outside this module cannot write a request that skipped the check.
//!
//! The allowlist is the task's own (M3-T13, ADR-0002 decision 6, ADR-0030 decision 5): a method
//! that is not on it is refused, including `account/rateLimitResetCredit/consume` and
//! `account/sendAddCreditsNudgeEmail`, which have side effects on the account or on billing.
//! Names are checked against the schema saved for 0.173.0 by `tests/schema.rs`.

use serde_json::{Value, json};

/// Requests the adapter may send. Nothing else, whoever asks.
pub const ALLOWED_REQUESTS: [&str; 9] = [
    "initialize",
    "account/read",
    "account/rateLimits/read",
    "model/list",
    "modelProvider/capabilities/read",
    "thread/start",
    "turn/start",
    "turn/interrupt",
    "thread/resume",
];

/// Notifications the adapter may send: only the one that completes the handshake.
pub const ALLOWED_NOTIFICATIONS: [&str; 1] = ["initialized"];

/// Methods named by the task as side-effecting; each has a test that it is refused.
pub const SIDE_EFFECT_METHODS: [&str; 2] = [
    "account/rateLimitResetCredit/consume",
    "account/sendAddCreditsNudgeEmail",
];

/// A method that is not on the allowlist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Denied {
    pub method: String,
}

/// One JSON line for the CLI, without the newline. Only [`Outbox`] makes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line(String);

impl Line {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// `true` when `method` may be sent as a request.
pub fn request_allowed(method: &str) -> bool {
    ALLOWED_REQUESTS.contains(&method)
}

/// Builds the lines for the CLI and numbers the requests.
#[derive(Debug)]
pub struct Outbox {
    next_id: u64,
}

impl Default for Outbox {
    fn default() -> Self {
        Self::new()
    }
}

impl Outbox {
    pub fn new() -> Self {
        Self { next_id: 1 }
    }

    /// A request; returns its id and the line. A method off the allowlist is [`Denied`] and uses
    /// no id.
    pub fn request(&mut self, method: &str, params: Value) -> Result<(u64, Line), Denied> {
        if !request_allowed(method) {
            return Err(Denied {
                method: method.to_owned(),
            });
        }
        let id = self.next_id;
        self.next_id += 1;
        Ok((
            id,
            line(&json!({"id": id, "method": method, "params": params})),
        ))
    }

    /// A notification (no id, no reply).
    pub fn notify(&mut self, method: &str) -> Result<Line, Denied> {
        if !ALLOWED_NOTIFICATIONS.contains(&method) {
            return Err(Denied {
                method: method.to_owned(),
            });
        }
        Ok(line(&json!({"method": method})))
    }

    /// The reply to a request the CLI made of us: a result.
    pub fn reply_result(&mut self, id: &Value, result: Value) -> Line {
        line(&json!({"id": id, "result": result}))
    }

    /// The reply to a request the CLI made of us: a JSON-RPC error with a fixed message.
    pub fn reply_error(&mut self, id: &Value, code: i64) -> Line {
        line(&json!({"id": id, "error": {"code": code, "message": "declined by the host"}}))
    }
}

fn line(value: &Value) -> Line {
    // `Value` always serializes; the fallback keeps the function total without a panic path.
    Line(serde_json::to_string(value).unwrap_or_else(|_| "{}".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_allowed_request_goes_out_with_a_new_id() {
        let mut out = Outbox::new();
        for (i, method) in ALLOWED_REQUESTS.iter().enumerate() {
            let (id, line) = out.request(method, json!({})).expect("allowed");
            assert_eq!(id, i as u64 + 1);
            assert!(line.as_str().contains(method));
            assert!(!line.as_str().contains('\n'));
        }
    }

    #[test]
    fn the_two_side_effect_methods_are_refused_and_use_no_id() {
        let mut out = Outbox::new();
        for method in SIDE_EFFECT_METHODS {
            assert_eq!(
                out.request(method, json!({})),
                Err(Denied {
                    method: method.to_owned()
                })
            );
        }
        let (id, _) = out.request("initialize", json!({})).expect("allowed");
        assert_eq!(id, 1);
    }

    #[test]
    fn only_initialized_may_be_a_notification() {
        let mut out = Outbox::new();
        assert_eq!(
            out.notify("initialized").expect("allowed").as_str(),
            r#"{"method":"initialized"}"#
        );
        assert!(out.notify("account/read").is_err());
        assert!(out.notify("turn/interrupt").is_err());
    }

    #[test]
    fn spelling_must_match_exactly() {
        let mut out = Outbox::new();
        for method in [
            "Initialize",
            "account/read ",
            "thread/start/",
            "turn/steer",
            "",
        ] {
            assert!(out.request(method, json!({})).is_err(), "{method:?}");
        }
    }
}
