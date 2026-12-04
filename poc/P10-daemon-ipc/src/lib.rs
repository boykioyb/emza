//! P10 POC: daemon IPC over UDS + mTLS loopback. Not product code.
pub mod client;
pub mod frame;
pub mod proto;
pub mod server;
pub mod tls;

/// Short temp dir (UDS path limit ~104 bytes on macOS). Removed on drop.
pub struct TempDir(pub std::path::PathBuf);
impl TempDir {
    pub fn new(tag: &str) -> Self {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();
        let p = std::path::PathBuf::from(format!("/tmp/p10-{}-{}-{n}", std::process::id(), tag));
        std::fs::create_dir_all(&p).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        TempDir(p)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
