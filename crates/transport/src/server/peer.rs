//! Peer credential check for the daemon socket (M2-T08a): a connection from another uid is
//! closed before any byte is read. Uses `nix` safe wrappers (`unsafe_code` stays forbidden).
//! macOS/BSD read `LOCAL_PEERCRED`; Linux reads `SO_PEERCRED`. Any other target, or a failed
//! lookup, refuses the peer (fail closed).

use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::Path;

/// The uid admitted by default: the owner of the socket file the daemon has just created, which
/// is the daemon's own effective uid (no `geteuid`, so nix needs no `user` feature).
pub(super) fn socket_owner(path: &Path) -> std::io::Result<u32> {
    Ok(std::fs::metadata(path)?.uid())
}

/// The uid of the process on the other end, or `None` when the system cannot say.
pub(super) fn uid_of(stream: &UnixStream) -> Option<u32> {
    peer_uid(stream)
}

pub(super) fn is_allowed(stream: &UnixStream, allowed: u32) -> bool {
    peer_uid(stream) == Some(allowed)
}

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "dragonfly"
))]
fn peer_uid(stream: &UnixStream) -> Option<u32> {
    use nix::sys::socket::{getsockopt, sockopt::LocalPeerCred};
    getsockopt(stream, LocalPeerCred)
        .ok()
        .map(|cred| cred.uid())
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn peer_uid(stream: &UnixStream) -> Option<u32> {
    use nix::sys::socket::{getsockopt, sockopt::PeerCredentials};
    getsockopt(stream, PeerCredentials)
        .ok()
        .map(|cred| cred.uid())
}

#[cfg(not(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "dragonfly",
    target_os = "linux",
    target_os = "android"
)))]
fn peer_uid(_stream: &UnixStream) -> Option<u32> {
    None
}
