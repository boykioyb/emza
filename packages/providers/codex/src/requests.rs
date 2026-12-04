//! Params of each request, spelled as the schema saved for 0.173.0 says
//! (`fixtures/schema/0.173.0/`; `tests/schema.rs` checks required members and unknown members
//! against it). Nothing here comes from memory of another version.

use serde_json::{Value, json};

/// Thread policy chosen by Emza and recorded in the evidence: the agent never asks for approval
/// (every approval request is also declined by the adapter) and runs in the read-only sandbox.
/// The values are members of the `AskForApproval` and `SandboxMode` enums in the schema.
pub const APPROVAL_POLICY: &str = "never";
pub const SANDBOX_MODE: &str = "read-only";

/// `initialize`: `clientInfo` is required; `experimentalApi` stays false.
pub fn initialize() -> Value {
    json!({
        "clientInfo": {"name": "emza", "title": null, "version": env!("CARGO_PKG_VERSION")},
        "capabilities": {"experimentalApi": false},
    })
}

/// `account/read`: never ask for a token refresh (that triggers the refresh flow).
pub fn account_read() -> Value {
    json!({"refreshToken": false})
}

/// `account/rateLimits/read`: skip the separate reset-credit lookup.
pub fn rate_limits_read() -> Value {
    json!({"excludeResetCreditDetails": true})
}

/// `model/list`: default page, or the next one.
pub fn model_list(cursor: Option<&str>) -> Value {
    match cursor {
        Some(c) => json!({"cursor": c}),
        None => json!({}),
    }
}

/// `modelProvider/capabilities/read`: the params object must be there, even empty (P03: without
/// it the CLI answers `-32600`, the same code as an authentication failure).
pub fn capabilities_read() -> Value {
    json!({})
}

/// `thread/start`: a persistent thread, explicit policy, optional model.
pub fn thread_start(model: Option<&str>) -> Value {
    json!({
        "model": model,
        "approvalPolicy": APPROVAL_POLICY,
        "sandbox": SANDBOX_MODE,
        "ephemeral": false,
    })
}

/// `thread/resume`: same policy as a fresh thread, so a resumed thread is never more permissive.
pub fn thread_resume(thread_id: &str, model: Option<&str>) -> Value {
    json!({
        "threadId": thread_id,
        "model": model,
        "approvalPolicy": APPROVAL_POLICY,
        "sandbox": SANDBOX_MODE,
    })
}

/// `turn/start` with one text input.
pub fn turn_start(thread_id: &str, text: &str, model: Option<&str>) -> Value {
    json!({
        "threadId": thread_id,
        "input": [{"type": "text", "text": text, "text_elements": []}],
        "model": model,
    })
}

/// `turn/interrupt`.
pub fn turn_interrupt(thread_id: &str, turn_id: &str) -> Value {
    json!({"threadId": thread_id, "turnId": turn_id})
}
