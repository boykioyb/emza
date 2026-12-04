//! `emza-providers-claude-code`: first-party provider package for the Claude Code CLI (M3-T12).
//!
//! A process that speaks the Emza SDK over stdio (`emza-sdk`): a `Hello` line, then `ProviderEvent`
//! lines for the `HostCommand` lines it reads. Every turn spawns
//! `claude -p --output-format stream-json --verbose --include-partial-messages` (continued with
//! `--resume <session>`), maps its lines to events, and ends the run with exactly one terminal
//! event. It never runs a CLI that is not configured, never reads or passes a credential, and
//! never starts without an account profile directory (`CLAUDE_CONFIG_DIR`, injected by the host,
//! ADR-0031).
//!
//! What the CLI can do that the SDK has no word for stays `Unknown` or `Unsupported`: compaction,
//! quota and model discovery. Checking the sign-in state is M3-T10 (`claude auth status`), not this
//! package.

pub mod args;
pub mod config;
pub mod line;
pub mod mapper;
pub mod parser;
pub mod runner;

use config::Config;
use emza_sdk::{
    Capabilities, Hello, LoginState, ModelInfo, ProviderEvent, SDK_PROTOCOL_VERSION, Support,
};

/// `hello.provider`; equals `provider_name` of `emza.toml` (ADR-0021).
pub const PROVIDER_NAME: &str = "claude-code";

/// What this package declares.
///
/// - `interrupt` is `Supported`: SIGINT, then SIGKILL after a grace period, so a run always ends.
///   Seen only against a fake binary (the real CLI's response time is Unknown, plan M3 4.1).
/// - `resume` is `Unknown`: the success path was never seen (BLOCKED-USER), so the host must start
///   a new session until a real run says otherwise (M3-T16).
/// - `usage` is `Supported` with source `Estimate` (`total_cost_usd`).
/// - `steer` and `queue` are `Unsupported` (one process per turn); `attachments` is `Unsupported`.
pub const fn capabilities() -> Capabilities {
    Capabilities {
        interrupt: Support::Supported,
        steer: Support::Unsupported,
        queue: Support::Unsupported,
        resume: Support::Unknown,
        usage: Support::Supported,
        attachments: Support::Unsupported,
    }
}

pub fn hello() -> Hello {
    Hello {
        sdk: SDK_PROTOCOL_VERSION,
        provider: PROVIDER_NAME.to_owned(),
        capabilities: capabilities(),
    }
}

/// `ReadAccount`: this package does not check the sign-in state. That is M3-T10, which runs
/// `claude auth status` for the account's profile. `unsupported` and `unknown`, never `logged_in`.
pub fn account_status(request_id: &str, now_ms: u64) -> ProviderEvent {
    ProviderEvent::AccountStatus {
        request_id: request_id.to_owned(),
        at_ms: now_ms,
        support: Support::Unsupported,
        login: LoginState::Unknown,
        error: None,
    }
}

/// `ListModels`: the models the person configured, each with `entitlement: "unknown"`. No built-in
/// list. Nothing configured is `unknown` with an empty list.
pub fn model_list(config: &Config, request_id: &str, now_ms: u64) -> ProviderEvent {
    if config.models.is_empty() {
        return ProviderEvent::ModelList {
            request_id: request_id.to_owned(),
            at_ms: now_ms,
            support: Support::Unknown,
            source: None,
            fetched_at_ms: None,
            models: Vec::new(),
            error: None,
        };
    }
    ProviderEvent::ModelList {
        request_id: request_id.to_owned(),
        at_ms: now_ms,
        support: Support::Supported,
        source: Some("user_configured".to_owned()),
        fetched_at_ms: Some(now_ms),
        models: config
            .models
            .iter()
            .map(|id| ModelInfo {
                id: id.clone(),
                label: None,
                entitlement: Some("unknown".to_owned()),
                cost_note: None,
            })
            .collect(),
        error: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_names_the_provider_and_does_not_claim_what_is_unseen() {
        let h = hello();
        assert_eq!(h.provider, "claude-code");
        assert_eq!(h.capabilities.resume, Support::Unknown);
        assert_eq!(h.capabilities.steer, Support::Unsupported);
    }

    #[test]
    fn account_status_is_never_logged_in() {
        let ProviderEvent::AccountStatus { support, login, .. } = account_status("q", 1) else {
            panic!("not an account status");
        };
        assert_eq!(support, Support::Unsupported);
        assert_eq!(login, LoginState::Unknown);
    }

    #[test]
    fn no_configured_models_is_unknown_and_empty() {
        let ProviderEvent::ModelList {
            support, models, ..
        } = model_list(&Config::default(), "q", 1)
        else {
            panic!("not a model list");
        };
        assert_eq!(support, Support::Unknown);
        assert!(models.is_empty());
    }

    #[test]
    fn configured_models_carry_entitlement_unknown() {
        let config = Config {
            bin: None,
            models: vec!["opus".into(), "sonnet".into()],
        };
        let ProviderEvent::ModelList { models, source, .. } = model_list(&config, "q", 1) else {
            panic!("not a model list");
        };
        assert_eq!(source.as_deref(), Some("user_configured"));
        assert_eq!(models.len(), 2);
        assert!(
            models
                .iter()
                .all(|m| m.entitlement.as_deref() == Some("unknown"))
        );
    }
}
