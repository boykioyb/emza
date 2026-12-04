//! P11 POC: control plane + node processes (1 machine), mTLS loopback. PROVISIONAL, not product code.
pub mod cp;
pub mod node;
pub mod pki;
pub mod proto;

pub use p10_daemon_ipc::TempDir;
