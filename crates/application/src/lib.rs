//! Emza application layer: use cases and the ports adapters implement.
//!
//! Ports here are the only way storage, transport, runtime and plugin-host reach each other
//! (`dependency-graph.md` F3/F4). No Tokio, SQL, Rune or wire types in this crate.

pub mod account;
pub mod attachments;
pub mod audit;
pub mod goal;
pub mod leader;
pub mod package;
pub mod ports;
pub mod provider;
pub mod session;
pub mod settings;
pub mod vault;
