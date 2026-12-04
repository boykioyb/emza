//! `emza-providers-codex`: the first-party Codex provider package (M3-T13, publisher `emza`).
//! It speaks the Emza SDK over stdio to the host and JSON-RPC over stdio to
//! `codex app-server --strict-config --listen stdio://`.
//!
//! - [`outbox`]: the one place that writes to the CLI, with the method allowlist.
//! - [`frame`]: reading the CLI's lines into typed frames.
//! - [`requests`]: params of each request, from the schema saved for the CLI version in use.
//! - [`classify`]: CLI failures to `ProviderErrorKind`; no CLI text goes further.
//! - [`adapter`]: the state machine (no I/O); `main.rs` owns the processes.
//! - [`config`]: the binary path, the child's environment, the profile directory.
//!
//! Nothing here was run against a real account (`USER-accounts-spend`, M3-T49): replies and
//! notifications of `thread/*` and `turn/*` are Unknown and tested on schema-valid fixtures only.

pub mod adapter;
pub mod classify;
pub mod config;
pub mod frame;
pub mod outbox;
pub mod requests;

pub use adapter::{Action, Adapter, hello};
