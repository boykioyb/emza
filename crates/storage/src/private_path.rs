//! Private on-disk layout for the database (T03-F01). The file holds chat content, so the crate
//! itself makes sure it is not readable by group/other, whoever calls `open`: a new file is
//! created `0600`, a new parent directory `0700`, a looser existing file is tightened, and
//! something that is not a regular file (a symlink, a directory) is refused. SQLite gives the
//! `-wal` and `-shm` files the mode of the main file, so they follow. An existing parent
//! directory is not touched: it may be shared (`/tmp`), and a daemon wanting a private one
//! checks it itself.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

pub(crate) const DIR_MODE: u32 = 0o700;
pub(crate) const FILE_MODE: u32 = 0o600;

pub(crate) fn prepare(path: &Path) -> io::Result<()> {
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
    if let Some(parent) = parent.filter(|p| !p.exists()) {
        DirBuilder::new()
            .recursive(true)
            .mode(DIR_MODE)
            .create(parent)?;
    }
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => {
            if meta.permissions().mode() & 0o077 != 0 {
                fs::set_permissions(path, fs::Permissions::from_mode(FILE_MODE))?;
            }
            Ok(())
        }
        Ok(_) => Err(io::Error::other("database path is not a regular file")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(FILE_MODE)
                .open(path)
            {
                Ok(_) => Ok(()),
                // Lost a race with another opener: the file now exists, check it again.
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => prepare(path),
                Err(e) => Err(e),
            }
        }
        Err(e) => Err(e),
    }
}
