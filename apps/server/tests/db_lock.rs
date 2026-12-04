//! Real `emza-server` processes against one database file.
//!
//! M2-T16c: two daemons on two sockets but one database. The second must refuse to start (exit 75)
//! and the first must keep serving, untouched.
//!
//! Contract 11 (schema v4 is one way): a daemon started on a database written by a newer version
//! of Emza must say so in one clear sentence, exit 78 and leave the file as it was.
#![allow(clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn mock_binary() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // A separate target dir so the test cannot wait on its own cargo build lock.
    let target = root.join("target/server-wiring-mock-test");
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--quiet",
            "--locked",
            "--offline",
            "-p",
            "emza-providers-mock",
        ])
        .arg("--target-dir")
        .arg(&target)
        .current_dir(root)
        .status()
        .expect("build the mock");
    assert!(status.success());
    target.join("debug/emza-providers-mock")
}

fn daemon(dir: &Path, name: &str, db: &Path, mock: &Path) -> Child {
    Command::new(env!("CARGO_BIN_EXE_emza-server"))
        .arg("--socket")
        .arg(dir.join(format!("{name}.sock")))
        .env("EMZA_DB", db)
        .env("EMZA_CHANNEL", "test")
        .env("EMZA_MOCK_BIN", mock)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn emza-server")
}

#[test]
fn a_second_daemon_on_the_same_database_exits_75_and_the_first_keeps_running() {
    use std::os::unix::fs::PermissionsExt;
    let dir = PathBuf::from(format!("/tmp/emza-lock-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).expect("chmod");
    let db = dir.join("shared.sqlite");
    let mock = mock_binary();

    let mut first = daemon(&dir, "a", &db, &mock);
    let sock = dir.join("a.sock");
    let deadline = Instant::now() + Duration::from_secs(20);
    while !sock.exists() {
        assert!(Instant::now() < deadline, "first daemon never listened");
        assert!(
            first.try_wait().expect("wait").is_none(),
            "first daemon exited early"
        );
        std::thread::sleep(Duration::from_millis(50));
    }

    let mut second = daemon(&dir, "b", &db, &mock);
    let end = Instant::now() + Duration::from_secs(20);
    let status = loop {
        if let Some(status) = second.try_wait().expect("wait") {
            break status;
        }
        assert!(Instant::now() < end, "second daemon did not exit");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(status.code(), Some(75), "exit status {status:?}");
    assert!(
        first.try_wait().expect("wait").is_none(),
        "the first daemon must keep running"
    );
    assert!(
        !dir.join("b.sock").exists(),
        "the refused daemon must not bind a socket"
    );

    let _ = first.kill();
    let _ = first.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the user is shown when this daemon meets a database from a newer version of Emza. Fixed on
/// purpose: it names the cause and the way out, and it carries no path, code name or SQL.
const SCHEMA_NEWER_SENTENCE: &str = "this database was written by a newer version of Emza; run that version, or restore a copy of the database made before it. The database was left untouched.";

#[test]
fn a_database_from_a_newer_version_is_refused_with_one_clear_sentence_and_left_untouched() {
    use std::os::unix::fs::PermissionsExt;
    let dir = PathBuf::from(format!("/tmp/emza-newer-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).expect("chmod");
    let db = dir.join("newer.sqlite");
    // A real database of this build, then `PRAGMA user_version` (4 bytes, big endian, at offset 60
    // of the file header) set to a version no build knows yet.
    drop(emza_storage::SqliteStore::open(&db).expect("create"));
    let mut bytes = std::fs::read(&db).expect("read");
    bytes[60..64].copy_from_slice(&(emza_storage::SCHEMA_VERSION + 95).to_be_bytes());
    std::fs::write(&db, &bytes).expect("write");
    let refused = emza_storage::SqliteStore::open(&db).err().map(|e| e.code);
    assert_eq!(refused, Some("E_SCHEMA_NEWER"), "the file is read as newer");
    let before = std::fs::read(&db).expect("before");

    let mock = mock_binary();
    let sock = dir.join("n.sock");
    let output = Command::new(env!("CARGO_BIN_EXE_emza-server"))
        .arg("--socket")
        .arg(&sock)
        .env("EMZA_DB", &db)
        .env("EMZA_CHANNEL", "test")
        .env("EMZA_MOCK_BIN", &mock)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run emza-server");

    assert_eq!(output.status.code(), Some(78), "{:?}", output.status);
    let whole = String::from_utf8(output.stderr).expect("utf8");
    // ADR-0019 binds the socket before the database is opened, so the log line `listening` (with
    // the socket path) now comes first. What the person is shown is still one fixed sentence: the
    // last line, and nothing else follows it.
    let stderr = whole
        .lines()
        .last()
        .map(|l| format!("{l}\n"))
        .unwrap_or_default();
    assert_eq!(
        stderr,
        format!("{SCHEMA_NEWER_SENTENCE}\n"),
        "stderr: {whole:?}"
    );
    assert!(
        whole
            .lines()
            .rev()
            .skip(1)
            .all(|line| line.starts_with(|c: char| c.is_ascii_digit())),
        "every line before the sentence is a log line: {whole:?}"
    );
    assert!(output.stdout.is_empty(), "nothing on stdout");
    // Clear means: the cause, the way out, no insider words, no path.
    for must in [
        "newer version of Emza",
        "run that version",
        "restore a copy",
    ] {
        assert!(stderr.contains(must), "{must:?} missing from {stderr:?}");
    }
    for never in [
        "E_SCHEMA_NEWER",
        "internal",
        "sqlite",
        "SQL",
        "schema",
        dir.to_str().expect("path"),
    ] {
        assert!(!stderr.contains(never), "{never:?} leaked into {stderr:?}");
    }
    assert!(!sock.exists(), "the refused daemon must not bind a socket");
    assert_eq!(
        std::fs::read(&db).expect("after"),
        before,
        "the database file must not change"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_attachment_limit_that_is_not_a_number_in_range_stops_the_start_in_one_sentence() {
    use std::os::unix::fs::PermissionsExt;
    let dir = PathBuf::from(format!("/tmp/emza-attlimit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).expect("chmod");
    let mock = mock_binary();
    for (name, bad) in [
        ("EMZA_ATTACH_MAX_BYTES", "20MB"),
        ("EMZA_ATTACH_MAX_BYTES", "0"),
        ("EMZA_ATTACH_MAX_FILES", "1000"),
        ("EMZA_ATTACH_TTL_SECONDS", "5"),
    ] {
        let sock = dir.join("s.sock");
        let output = Command::new(env!("CARGO_BIN_EXE_emza-server"))
            .arg("--socket")
            .arg(&sock)
            .env("EMZA_DB", dir.join("d.sqlite"))
            .env("EMZA_CHANNEL", "test")
            .env("EMZA_MOCK_BIN", &mock)
            .env(name, bad)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .expect("run emza-server");
        assert_eq!(
            output.status.code(),
            Some(78),
            "{name}={bad}: {:?}",
            output.status
        );
        let stderr = String::from_utf8(output.stderr).expect("utf8");
        assert!(
            stderr.starts_with(&format!("{name} must be a whole number from ")),
            "{name}={bad}: {stderr:?}"
        );
        assert_eq!(stderr.lines().count(), 1, "one sentence: {stderr:?}");
        assert!(!sock.exists(), "nothing was bound");
        assert!(
            !dir.join("d.sqlite").exists(),
            "the database was not even created: the limit is read first"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
