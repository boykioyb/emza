//! Emza vault: ACL evaluation and the gateway use cases (ADR-0020).
//!
//! Pure: no IO, no SQL, no clock, no wire. Storage implements the ports in
//! `emza_application::vault`; the composition root builds the [`gateway::VaultGateway`] and the
//! `Principal` it passes in.

pub mod acl;
pub mod gateway;
