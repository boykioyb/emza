//! The files of attachments (contract 12, ADR-0025): uploads in progress and stored blobs.
//!
//! Layout under one private root (every directory `0700`, every file `0600`):
//!
//! ```text
//! uploads/<upload id>.part     one open upload; the file grows chunk by chunk
//! blobs/<aa>/<sha256>          a stored file, named by the SHA-256 of its bytes
//! ```
//!
//! No name a client gave is ever part of a path: the only path pieces are an id (its characters
//! are `[A-Za-z0-9_-]`) and a SHA-256 this crate computed itself (`0-9a-f`). A file reaches
//! `blobs/` only by `rename` from a finished part file, after its size and hash were checked, so a
//! reader never sees half a file; a part file that outlives its daemon is removed when the next
//! one opens the store. The same content stored twice is one blob.

use emza_application::attachments::{AttachmentRef, AttachmentSource};
use emza_application::ports::PortError;
use emza_domain::ids::UploadId;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn err(code: &'static str, message: &str) -> PortError {
    PortError {
        code,
        message: message.to_owned(),
        retryable: false,
    }
}

/// A file system failure, without the path or the OS message (they can name private places).
fn io(_: std::io::Error) -> PortError {
    err("E_STORAGE", "attachment storage failed")
}

fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    out
}

struct OpenUpload {
    part: PathBuf,
    file: File,
    name: String,
    media_type: Option<String>,
    declared: u64,
    received: u64,
    hasher: Sha256,
    last_activity: Instant,
}

/// What a finished upload turned into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinishedBlob {
    pub name: String,
    pub media_type: Option<String>,
    pub size: u64,
    /// SHA-256 of the bytes, lowercase hex, computed here.
    pub sha256: String,
}

/// Reads stored files: what a provider is served from (it is `Send + Sync` and holds nothing but
/// a directory, so it can live beside the store that writes).
#[derive(Debug, Clone)]
pub struct BlobReader {
    blobs: PathBuf,
}

impl BlobReader {
    /// Up to `max` bytes of the stored file `sha256` from `offset`; empty at or past the end.
    /// `E_NOT_FOUND` when the file is gone or is not `size` bytes: the caller learns nothing more.
    pub fn read(
        &self,
        sha256: &str,
        size: u64,
        offset: u64,
        max: usize,
    ) -> Result<Vec<u8>, PortError> {
        let not_found = || err("E_NOT_FOUND", "attachment not found");
        let path = is_sha256_hex(sha256)
            .then(|| self.blobs.join(&sha256[..2]).join(sha256))
            .ok_or_else(not_found)?;
        let mut file = File::open(path).map_err(|_| not_found())?;
        if file.metadata().map_err(|_| not_found())?.len() != size {
            return Err(not_found());
        }
        if offset >= size {
            return Ok(Vec::new());
        }
        file.seek(SeekFrom::Start(offset)).map_err(io)?;
        let want = usize::try_from(size - offset).map_or(max, |left| left.min(max));
        let mut bytes = vec![0u8; want];
        file.read_exact(&mut bytes).map_err(io)?;
        Ok(bytes)
    }
}

impl AttachmentSource for BlobReader {
    fn read(
        &self,
        attachment: &AttachmentRef,
        offset: u64,
        max: usize,
    ) -> Result<Vec<u8>, PortError> {
        BlobReader::read(self, &attachment.sha256, attachment.size, offset, max)
    }
}

/// Uploads in progress and stored files; see the module documentation.
pub struct BlobStore {
    uploads: PathBuf,
    blobs: PathBuf,
    open: BTreeMap<String, OpenUpload>,
    max_open: usize,
    swept: usize,
}

impl std::fmt::Debug for BlobStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BlobStore")
            .field("open_uploads", &self.open.len())
            .finish_non_exhaustive()
    }
}

fn private_dir(path: &Path) -> Result<(), PortError> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
        .map_err(io)?;
    // A directory that already existed keeps its mode through `create`: tighten it.
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).map_err(io)
}

impl BlobStore {
    /// Opens (creating if needed) the store under `root`, and removes every upload a previous
    /// daemon left open: its client is gone and the bytes are useless. At most `max_open`
    /// uploads can be open at once.
    pub fn open(root: &Path, max_open: usize) -> Result<Self, PortError> {
        private_dir(root)?;
        let uploads = root.join("uploads");
        let blobs = root.join("blobs");
        private_dir(&uploads)?;
        private_dir(&blobs)?;
        let mut swept = 0;
        for entry in fs::read_dir(&uploads).map_err(io)? {
            let entry = entry.map_err(io)?;
            if fs::remove_file(entry.path()).is_ok() {
                swept += 1;
            }
        }
        Ok(Self {
            uploads,
            blobs,
            open: BTreeMap::new(),
            max_open,
            swept,
        })
    }

    /// How many leftover part files [`BlobStore::open`] removed.
    pub fn swept_on_open(&self) -> usize {
        self.swept
    }

    /// Uploads open right now.
    pub fn open_uploads(&self) -> usize {
        self.open.len()
    }

    fn part_path(&self, upload: &UploadId) -> PathBuf {
        self.uploads.join(format!("{upload}.part"))
    }

    fn blob_path(&self, sha256: &str) -> Option<PathBuf> {
        is_sha256_hex(sha256).then(|| self.blobs.join(&sha256[..2]).join(sha256))
    }

    /// Opens an upload of a file of `declared` bytes. `E_TOO_MANY_UPLOADS` when `max_open` are
    /// open already, `E_ALREADY_EXISTS` for an id that is open.
    pub fn begin(
        &mut self,
        upload: &UploadId,
        name: &str,
        declared: u64,
        media_type: Option<&str>,
    ) -> Result<(), PortError> {
        if self.open.contains_key(upload.as_str()) {
            return Err(err("E_ALREADY_EXISTS", "upload already open"));
        }
        if self.open.len() >= self.max_open {
            return Err(err("E_TOO_MANY_UPLOADS", "too many uploads"));
        }
        let part = self.part_path(upload);
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&part)
            .map_err(io)?;
        self.open.insert(
            upload.to_string(),
            OpenUpload {
                part,
                file,
                name: name.to_owned(),
                media_type: media_type.map(str::to_owned),
                declared,
                received: 0,
                hasher: Sha256::new(),
                last_activity: Instant::now(),
            },
        );
        Ok(())
    }

    /// The next bytes of an upload; returns how many it has now. `offset` must be exactly what it
    /// has (`E_INVALID_OFFSET`) and the total must not pass the declared size (`E_EXCEEDS_SIZE`);
    /// an upload that is not open is `E_INVALID_UPLOAD`. A refused chunk changes nothing.
    pub fn append(
        &mut self,
        upload: &UploadId,
        offset: u64,
        data: &[u8],
    ) -> Result<u64, PortError> {
        let open = self
            .open
            .get_mut(upload.as_str())
            .ok_or_else(|| err("E_INVALID_UPLOAD", "invalid upload"))?;
        if offset != open.received {
            return Err(err("E_INVALID_OFFSET", "invalid upload offset"));
        }
        let end = open
            .received
            .checked_add(data.len() as u64)
            .filter(|end| *end <= open.declared)
            .ok_or_else(|| err("E_EXCEEDS_SIZE", "upload exceeds its declared size"))?;
        if let Err(failure) = open.file.write_all(data) {
            // The part file is in an unknown state: the upload cannot go on.
            self.drop_upload(upload);
            return Err(io(failure));
        }
        open.hasher.update(data);
        open.received = end;
        open.last_activity = Instant::now();
        Ok(end)
    }

    /// Closes an upload: every declared byte must be there (`E_INCOMPLETE`) and hash to
    /// `sha256` (`E_CHECKSUM`; the upload is dropped with everything it received). The file is
    /// then flushed to disk and renamed into `blobs/` under the hash this crate computed.
    pub fn finish(&mut self, upload: &UploadId, sha256: &str) -> Result<FinishedBlob, PortError> {
        let open = self
            .open
            .get(upload.as_str())
            .ok_or_else(|| err("E_INVALID_UPLOAD", "invalid upload"))?;
        if open.received != open.declared {
            return Err(err("E_INCOMPLETE", "upload is incomplete"));
        }
        let actual = hex(&open.hasher.clone().finalize());
        if !is_sha256_hex(sha256) || actual != sha256 {
            self.drop_upload(upload);
            return Err(err("E_CHECKSUM", "attachment checksum mismatch"));
        }
        let Some(done) = self.open.remove(upload.as_str()) else {
            return Err(err("E_INVALID_UPLOAD", "invalid upload"));
        };
        let result = self.store(&done, &actual);
        if result.is_err() {
            let _ = fs::remove_file(&done.part);
        }
        result?;
        Ok(FinishedBlob {
            name: done.name,
            media_type: done.media_type,
            size: done.declared,
            sha256: actual,
        })
    }

    fn store(&self, done: &OpenUpload, sha256: &str) -> Result<(), PortError> {
        let target = self
            .blob_path(sha256)
            .ok_or_else(|| err("E_STORAGE", "attachment storage failed"))?;
        done.file.sync_all().map_err(io)?;
        if target.exists() {
            // The same content is already stored: one blob serves both.
            return fs::remove_file(&done.part).map_err(io);
        }
        if let Some(dir) = target.parent() {
            private_dir(dir)?;
        }
        fs::rename(&done.part, &target).map_err(io)?;
        // The directory entry is what survives a crash: flush it too (best effort).
        if let Some(dir) = target.parent()
            && let Ok(handle) = File::open(dir)
        {
            let _ = handle.sync_all();
        }
        Ok(())
    }

    fn drop_upload(&mut self, upload: &UploadId) {
        if let Some(open) = self.open.remove(upload.as_str()) {
            let _ = fs::remove_file(&open.part);
        }
    }

    /// Drops an open upload and what it received. An upload that is not open is fine (nothing to
    /// do): cancelling is idempotent.
    pub fn cancel(&mut self, upload: &UploadId) {
        self.drop_upload(upload);
    }

    /// Drops the uploads nothing has been appended to for `idle` (a client that vanished), and
    /// returns how many. Called by the daemon on each attachment command.
    pub fn sweep_idle(&mut self, idle: Duration) -> usize {
        let stale: Vec<String> = self
            .open
            .iter()
            .filter(|(_, open)| open.last_activity.elapsed() >= idle)
            .map(|(id, _)| id.clone())
            .collect();
        for id in &stale {
            if let Some(open) = self.open.remove(id) {
                let _ = fs::remove_file(&open.part);
            }
        }
        stale.len()
    }

    /// A reader of the stored files, to hand to whoever serves bytes (the provider host).
    pub fn reader(&self) -> BlobReader {
        BlobReader {
            blobs: self.blobs.clone(),
        }
    }

    /// See [`BlobReader::read`].
    pub fn read(
        &self,
        sha256: &str,
        size: u64,
        offset: u64,
        max: usize,
    ) -> Result<Vec<u8>, PortError> {
        self.reader().read(sha256, size, offset, max)
    }

    /// Whether `upload` is open.
    pub fn is_open(&self, upload: &UploadId) -> bool {
        self.open.contains_key(upload.as_str())
    }

    /// Whether the stored file `sha256` exists.
    pub fn exists(&self, sha256: &str) -> bool {
        self.blob_path(sha256).is_some_and(|path| path.is_file())
    }

    /// Removes the stored file `sha256`; the caller has checked that no attachment uses it. A file
    /// that is not there is fine.
    pub fn remove(&self, sha256: &str) {
        if let Some(path) = self.blob_path(sha256) {
            let _ = fs::remove_file(path);
        }
    }

    /// Removes every stored file for which `in_use` says no (blobs a crash left between the
    /// rename and the row, or a rolled-back schema left behind), and returns how many.
    pub fn sweep_unreferenced(&self, in_use: impl Fn(&str) -> bool) -> usize {
        let mut removed = 0;
        let Ok(dirs) = fs::read_dir(&self.blobs) else {
            return 0;
        };
        for dir in dirs.flatten() {
            let Ok(files) = fs::read_dir(dir.path()) else {
                continue;
            };
            for file in files.flatten() {
                let name = file.file_name();
                let Some(sha256) = name.to_str().filter(|n| is_sha256_hex(n)) else {
                    continue;
                };
                if !in_use(sha256) && fs::remove_file(file.path()).is_ok() {
                    removed += 1;
                }
            }
        }
        removed
    }
}
