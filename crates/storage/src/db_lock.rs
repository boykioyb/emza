//! One daemon per database (T16c). Two daemons on two sockets could share one file; the second
//! one's start-up scan would then mark the first one's live runs `lost`. The lock is an exclusive
//! advisory `flock` on a sidecar `<db>.lock`, held for as long as the value lives; the kernel drops
//! it when the process dies, so a crash leaves nothing to clean up. The sidecar is used instead of
//! the database file so SQLite's own locking is not involved. A local file system is assumed
//! (`persistence.md`: the database is never on a NAS).

use emza_application::ports::PortError;
use std::fs::{File, OpenOptions, TryLockError};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

/// Exclusive hold on a database path. Drop it only after the store is closed.
#[derive(Debug)]
pub struct DbLock {
    _file: File,
}

fn lock_path(db: &Path) -> PathBuf {
    let mut name = db.as_os_str().to_owned();
    name.push(".lock");
    PathBuf::from(name)
}

fn err(code: &'static str, message: &str) -> PortError {
    PortError {
        code,
        message: message.to_owned(),
        retryable: false,
    }
}

impl DbLock {
    /// `E_LOCKED` only when another holder has it; any other failure is `E_STORAGE`.
    pub fn acquire(db: &Path) -> Result<Self, PortError> {
        let path = lock_path(db);
        let storage = |_| err("E_STORAGE", "database lock is not usable");
        if std::fs::symlink_metadata(&path).is_ok_and(|m| !m.is_file()) {
            return Err(err("E_STORAGE", "database lock is not usable"));
        }
        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(&path)
            .map_err(storage)?;
        let mode = file.metadata().map_err(storage)?.permissions().mode();
        if mode & 0o077 != 0 {
            file.set_permissions(std::fs::Permissions::from_mode(0o600))
                .map_err(storage)?;
        }
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => {
                Err(err("E_LOCKED", "another daemon holds this database"))
            }
            Err(TryLockError::Error(_)) => Err(err("E_STORAGE", "database lock is not usable")),
        }
    }
}
