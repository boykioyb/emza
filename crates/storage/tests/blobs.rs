//! Contract 12, the files: uploads in progress and stored blobs. Real directories, real files.
#![allow(clippy::expect_used, clippy::panic)]

use emza_domain::ids::UploadId;
use emza_storage::BlobStore;
use sha2::{Digest, Sha256};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

struct Root(PathBuf);
impl Root {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("emza-blobs-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        Self(p)
    }
}
impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn u(id: &str) -> UploadId {
    UploadId::parse(id).expect("upload id")
}

fn sha(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).expect("metadata").permissions().mode() & 0o777
}

/// Every file and directory under `root`, as paths relative to it.
fn tree(root: &Path) -> Vec<String> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
        for entry in fs::read_dir(dir).expect("read dir") {
            let entry = entry.expect("entry");
            out.push(
                entry
                    .path()
                    .strip_prefix(root)
                    .expect("prefix")
                    .display()
                    .to_string(),
            );
            if entry.path().is_dir() {
                walk(&entry.path(), root, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

fn upload(store: &mut BlobStore, id: &str, name: &str, bytes: &[u8]) -> emza_storage::FinishedBlob {
    store
        .begin(&u(id), name, bytes.len() as u64, None)
        .expect("begin");
    let mut offset = 0;
    for chunk in bytes.chunks(32 * 1024) {
        offset = store.append(&u(id), offset, chunk).expect("append");
    }
    store.finish(&u(id), &sha(bytes)).expect("finish")
}

#[test]
fn a_file_goes_from_chunks_to_a_blob_under_its_hash_and_is_read_back_in_ranges() {
    let root = Root::new("happy");
    let mut store = BlobStore::open(&root.0, 4).expect("open");
    let bytes: Vec<u8> = (0..100_000u32).map(|n| (n % 251) as u8).collect();
    let done = upload(&mut store, "u1", "báo cáo.bin", &bytes);
    assert_eq!(done.sha256, sha(&bytes));
    assert_eq!(
        (done.name.as_str(), done.size, done.media_type),
        ("báo cáo.bin", 100_000, None)
    );
    // Where it is, and who may see it.
    let blob = root
        .0
        .join("blobs")
        .join(&done.sha256[..2])
        .join(&done.sha256);
    assert_eq!(fs::read(&blob).expect("blob"), bytes);
    assert_eq!(mode(&blob), 0o600);
    for dir in [
        &root.0,
        &root.0.join("uploads"),
        &root.0.join("blobs"),
        blob.parent().expect("dir"),
    ] {
        assert_eq!(mode(dir), 0o700, "{}", dir.display());
    }
    assert!(store.exists(&done.sha256));
    assert_eq!(store.open_uploads(), 0);
    assert!(
        tree(&root.0.join("uploads")).is_empty(),
        "no part file is left"
    );
    // Ranges: the whole file in pieces, the end, past the end, a bound.
    assert_eq!(
        store.read(&done.sha256, 100_000, 0, 32_768).expect("read")[..],
        bytes[..32_768]
    );
    assert_eq!(
        store
            .read(&done.sha256, 100_000, 99_990, 32_768)
            .expect("tail")[..],
        bytes[99_990..]
    );
    assert!(
        store
            .read(&done.sha256, 100_000, 100_000, 10)
            .expect("end")
            .is_empty()
    );
    assert!(
        store
            .read(&done.sha256, 100_000, 1_000_000, 10)
            .expect("past")
            .is_empty()
    );
    assert_eq!(
        store.read(&done.sha256, 100_000, 5, 7).expect("bounded"),
        bytes[5..12]
    );
}

#[test]
fn a_name_is_never_part_of_a_path() {
    let root = Root::new("names");
    let mut store = BlobStore::open(&root.0, 4).expect("open");
    let outside = root
        .0
        .parent()
        .expect("parent")
        .join(format!("emza-blobs-{}-escape", std::process::id()));
    let _ = fs::remove_file(&outside);
    for (n, name) in ["../../escape", "/etc/passwd", "a/b/c", "..", "con\u{0}trol"]
        .iter()
        .enumerate()
    {
        let bytes = format!("file {n}").into_bytes();
        let done = upload(&mut store, &format!("u{n}"), name, &bytes);
        assert_eq!(&done.name, name, "the name travels as data");
    }
    assert!(!outside.exists());
    // Everything on disk is under blobs/<aa>/<64 hex>, nothing else.
    for path in tree(&root.0) {
        let parts: Vec<&str> = path.split('/').collect();
        let ok = matches!(parts.as_slice(), ["uploads"] | ["blobs"])
            || (parts.len() == 2 && parts[0] == "blobs" && parts[1].len() == 2)
            || (parts.len() == 3
                && parts[0] == "blobs"
                && parts[2].len() == 64
                && parts[2].bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(ok, "unexpected path {path}");
    }
}

#[test]
fn every_way_a_chunk_can_be_wrong_is_one_code_and_changes_nothing() {
    let root = Root::new("chunks");
    let mut store = BlobStore::open(&root.0, 4).expect("open");
    store.begin(&u("u1"), "f", 10, None).expect("begin");
    let code = |e: emza_application::ports::PortError| e.code;
    assert_eq!(
        code(store.append(&u("ghost"), 0, b"x").expect_err("none")),
        "E_INVALID_UPLOAD"
    );
    assert_eq!(store.append(&u("u1"), 0, b"abc").expect("a good one"), 3);
    assert_eq!(
        code(store.append(&u("u1"), 0, b"abc").expect_err("behind")),
        "E_INVALID_OFFSET"
    );
    assert_eq!(
        code(store.append(&u("u1"), 5, b"abc").expect_err("ahead")),
        "E_INVALID_OFFSET"
    );
    assert_eq!(
        code(
            store
                .append(&u("u1"), 3, b"12345678")
                .expect_err("too long")
        ),
        "E_EXCEEDS_SIZE"
    );
    // The refused ones took nothing: the next good chunk continues at 3, and the file is intact.
    assert_eq!(store.append(&u("u1"), 3, b"defghij").expect("rest"), 10);
    assert_eq!(
        code(store.append(&u("u1"), 10, b"k").expect_err("full")),
        "E_EXCEEDS_SIZE"
    );
    let done = store.finish(&u("u1"), &sha(b"abcdefghij")).expect("finish");
    assert_eq!(done.size, 10);
    assert_eq!(
        store.read(&done.sha256, 10, 0, 100).expect("read"),
        b"abcdefghij"
    );
}

#[test]
fn a_finish_needs_every_byte_and_the_right_hash_and_a_wrong_one_keeps_nothing() {
    let root = Root::new("finish");
    let mut store = BlobStore::open(&root.0, 4).expect("open");
    let code = |e: emza_application::ports::PortError| e.code;
    store.begin(&u("u1"), "f", 5, None).expect("begin");
    store.append(&u("u1"), 0, b"hel").expect("part");
    assert_eq!(
        code(store.finish(&u("u1"), &sha(b"hello")).expect_err("short")),
        "E_INCOMPLETE"
    );
    assert_eq!(
        store.open_uploads(),
        1,
        "an incomplete finish leaves the upload open"
    );
    store.append(&u("u1"), 3, b"lo").expect("rest");
    // A hash that is not the file's: the upload and its part file are gone.
    assert_eq!(
        code(store.finish(&u("u1"), &sha(b"other")).expect_err("wrong")),
        "E_CHECKSUM"
    );
    assert_eq!(store.open_uploads(), 0);
    assert!(tree(&root.0.join("uploads")).is_empty());
    assert!(tree(&root.0.join("blobs")).is_empty(), "nothing was stored");
    assert_eq!(
        code(store.finish(&u("u1"), &sha(b"hello")).expect_err("gone")),
        "E_INVALID_UPLOAD"
    );
    // Not a hash at all, in every shape: the same code, nothing stored.
    for (n, bad) in [
        "",
        "nope",
        &sha(b"hello").to_uppercase(),
        &sha(b"hello")[1..],
    ]
    .iter()
    .enumerate()
    {
        let id = format!("v{n}");
        store.begin(&u(&id), "f", 5, None).expect("begin");
        store.append(&u(&id), 0, b"hello").expect("bytes");
        assert_eq!(
            code(store.finish(&u(&id), bad).expect_err("bad hash")),
            "E_CHECKSUM",
            "{bad:?}"
        );
    }
    assert!(tree(&root.0.join("blobs")).is_empty());
}

#[test]
fn the_same_content_is_one_blob_and_uploads_are_limited_and_cancel_is_idempotent() {
    let root = Root::new("dedupe");
    let mut store = BlobStore::open(&root.0, 2).expect("open");
    let first = upload(&mut store, "u1", "một", b"same bytes");
    let second = upload(&mut store, "u2", "hai", b"same bytes");
    assert_eq!(first.sha256, second.sha256);
    let blobs: Vec<String> = tree(&root.0.join("blobs"))
        .into_iter()
        .filter(|p| p.matches('/').count() == 1) // `<aa>/<sha>`: paths are relative to blobs/
        .collect();
    assert_eq!(blobs.len(), 1, "one file for the same content: {blobs:?}");
    assert!(tree(&root.0.join("uploads")).is_empty());
    // At most two open at once.
    let code = |e: emza_application::ports::PortError| e.code;
    store.begin(&u("a"), "f", 1, None).expect("a");
    store.begin(&u("b"), "f", 1, None).expect("b");
    assert_eq!(
        code(store.begin(&u("c"), "f", 1, None).expect_err("full")),
        "E_TOO_MANY_UPLOADS"
    );
    assert_eq!(
        code(store.begin(&u("a"), "f", 1, None).expect_err("open")),
        "E_ALREADY_EXISTS"
    );
    // Cancel frees a place and the part file; a second cancel, and one of nothing, are fine.
    store.cancel(&u("a"));
    store.cancel(&u("a"));
    store.cancel(&u("ghost"));
    assert_eq!(store.open_uploads(), 1);
    store.begin(&u("c"), "f", 1, None).expect("room again");
    assert_eq!(tree(&root.0.join("uploads")).len(), 2, "b and c");
}

#[test]
fn what_a_dead_daemon_left_open_is_removed_when_the_next_one_starts() {
    let root = Root::new("restart");
    {
        let mut store = BlobStore::open(&root.0, 4).expect("open");
        store.begin(&u("u1"), "f", 100, None).expect("begin");
        store.append(&u("u1"), 0, b"half").expect("half");
        store.begin(&u("u2"), "g", 100, None).expect("begin");
        assert_eq!(tree(&root.0.join("uploads")).len(), 2);
        let done = upload(&mut store, "u3", "kept", b"finished");
        assert!(store.exists(&done.sha256));
        // The daemon dies here: no cancel, no finish.
    }
    let store = BlobStore::open(&root.0, 4).expect("reopen");
    assert_eq!(store.swept_on_open(), 2);
    assert!(tree(&root.0.join("uploads")).is_empty());
    assert_eq!(store.open_uploads(), 0);
    assert!(
        store.exists(&sha(b"finished")),
        "a stored file is not an open upload"
    );
}

#[test]
fn an_upload_nobody_touches_is_dropped_when_it_has_been_idle_long_enough() {
    let root = Root::new("idle");
    let mut store = BlobStore::open(&root.0, 4).expect("open");
    store.begin(&u("u1"), "f", 10, None).expect("begin");
    assert_eq!(
        store.sweep_idle(Duration::from_secs(3_600)),
        0,
        "not idle yet"
    );
    assert_eq!(store.open_uploads(), 1);
    assert_eq!(store.sweep_idle(Duration::ZERO), 1);
    assert_eq!(store.open_uploads(), 0);
    assert!(tree(&root.0.join("uploads")).is_empty());
}

#[test]
fn blobs_nobody_points_at_are_swept_and_the_others_are_not() {
    let root = Root::new("sweep");
    let mut store = BlobStore::open(&root.0, 4).expect("open");
    let keep = upload(&mut store, "u1", "f", b"keep me");
    let drop_me = upload(&mut store, "u2", "g", b"drop me");
    // A stray file that is not a blob name is left alone.
    fs::write(root.0.join("blobs").join("README"), b"x").expect("stray");
    let removed = store.sweep_unreferenced(|hash| hash == keep.sha256);
    assert_eq!(removed, 1);
    assert!(store.exists(&keep.sha256) && !store.exists(&drop_me.sha256));
    assert!(root.0.join("blobs").join("README").exists());
    // `remove` of a file that is not there is fine.
    store.remove(&drop_me.sha256);
    store.remove("not a hash");
    store.remove(&keep.sha256);
    assert!(!store.exists(&keep.sha256));
}

#[test]
fn reading_never_follows_text_that_is_not_a_hash_and_notices_a_file_that_changed() {
    let root = Root::new("read");
    let mut store = BlobStore::open(&root.0, 4).expect("open");
    let done = upload(&mut store, "u1", "f", b"0123456789");
    let code = |e: emza_application::ports::PortError| e.code;
    for bad in [
        "../x",
        "..",
        "",
        &done.sha256.to_uppercase(),
        &done.sha256[1..],
    ] {
        assert_eq!(
            code(store.read(bad, 10, 0, 10).expect_err("bad")),
            "E_NOT_FOUND",
            "{bad:?}"
        );
        assert!(!store.exists(bad));
    }
    // The size on record is not the size on disk: not found, however it came about.
    assert_eq!(
        code(store.read(&done.sha256, 11, 0, 10).expect_err("size")),
        "E_NOT_FOUND"
    );
    let path = root
        .0
        .join("blobs")
        .join(&done.sha256[..2])
        .join(&done.sha256);
    fs::write(&path, b"short").expect("truncate");
    assert_eq!(
        code(store.read(&done.sha256, 10, 0, 10).expect_err("changed")),
        "E_NOT_FOUND"
    );
    fs::remove_file(&path).expect("remove");
    assert_eq!(
        code(store.read(&done.sha256, 10, 0, 10).expect_err("gone")),
        "E_NOT_FOUND"
    );
}

#[test]
fn the_largest_file_is_streamed_without_being_held_and_hashes_like_the_whole() {
    let root = Root::new("large");
    let mut store = BlobStore::open(&root.0, 4).expect("open");
    let size: u64 = 20 * 1024 * 1024;
    store
        .begin(&u("u1"), "lớn", size, Some("application/octet-stream"))
        .expect("begin");
    let chunk: Vec<u8> = (0..32 * 1024u32).map(|n| (n % 241) as u8).collect();
    let mut hasher = Sha256::new();
    let mut offset = 0u64;
    while offset < size {
        let take = chunk.len().min((size - offset) as usize);
        hasher.update(&chunk[..take]);
        offset = store
            .append(&u("u1"), offset, &chunk[..take])
            .expect("append");
    }
    let expected: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let done = store.finish(&u("u1"), &expected).expect("finish");
    assert_eq!(
        (done.size, done.media_type.as_deref()),
        (size, Some("application/octet-stream"))
    );
    let on_disk = root
        .0
        .join("blobs")
        .join(&done.sha256[..2])
        .join(&done.sha256);
    assert_eq!(fs::metadata(on_disk).expect("blob").len(), size);
}
