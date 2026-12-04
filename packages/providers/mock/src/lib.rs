//! `emza-providers-mock`: dev/test provider. Replays recorded P02/P03 fixtures as `emza-sdk`
//! events over stdio, in six deterministic scenarios (`docs/ui/slice-1-screens.md` §10) plus `demo`, rich content for a
//! person looking at the app.
//! It is never selected silently as a production fallback (ADR-0015 #7): the binary refuses to
//! start unless `EMZA_CHANNEL` is `dev` or `test`.

pub mod demo;
pub mod engine;
pub mod fixture;
pub mod scenario;

pub use engine::{Engine, Output};
pub use scenario::Scenario;

use emza_sdk::{Hello, SDK_PROTOCOL_VERSION};

/// Environment variable naming the release channel; only these values enable the mock.
pub const CHANNEL_ENV: &str = "EMZA_CHANNEL";

/// `true` only for the dev and test channels.
pub fn channel_allows_mock(value: Option<&str>) -> bool {
    matches!(value, Some("dev" | "test"))
}

/// The first stdout line.
pub fn hello(scenario: Scenario) -> Hello {
    Hello {
        sdk: SDK_PROTOCOL_VERSION,
        provider: "mock".to_owned(),
        capabilities: scenario.capabilities(),
    }
}
