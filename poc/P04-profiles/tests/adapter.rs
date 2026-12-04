#![cfg(target_os = "macos")]
//! Adapter tests: two fake profiles run in parallel, with direct cross-reads denied.
//! Fake secrets only; keychains live under /tmp and are never added to a search list.

use emza_p04_profiles::Profile;
use std::fs;
use std::io::Write;
use std::net::TcpListener;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const KC_PASS: &str = "emza-poc-keychain-pass";

struct Root(PathBuf);

impl Root {
    fn new(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = PathBuf::from(format!(
            "/tmp/emza-p04-test-{tag}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Root(path)
    }
    fn dir(&self, name: &str) -> PathBuf {
        let p = self.0.join(name);
        fs::create_dir_all(&p).unwrap();
        p
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        for entry in fs::read_dir(&self.0).into_iter().flatten().flatten() {
            let kc = entry.path().join("keychain.keychain-db");
            if kc.exists() {
                let _ = Command::new("/usr/bin/security")
                    .arg("delete-keychain")
                    .arg(&kc)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn security(args: &[&str], kc: &Path) {
    let status = Command::new("/usr/bin/security")
        .args(args)
        .arg(kc)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "security {args:?} failed");
}

/// Provision one profile; `provider`/`model` are written to its config, not hardcoded in the adapter.
fn provision(
    root: &Root,
    name: &str,
    marker: &str,
    provider: &str,
    model: &str,
    secret: Option<&str>,
) -> PathBuf {
    let dir = root.dir(name);
    fs::create_dir_all(dir.join("home")).unwrap();
    fs::create_dir_all(dir.join("config")).unwrap();
    fs::write(dir.join("home/marker"), format!("{marker}\n")).unwrap();
    fs::write(
        dir.join("config/profile.conf"),
        format!("provider={provider}\nmodel={model}\n"),
    )
    .unwrap();
    let kc = dir.join("keychain.keychain-db");
    let kc_s = kc.to_str().unwrap();
    let create = Command::new("/usr/bin/security")
        .args(["create-keychain", "-p", KC_PASS])
        .arg(&kc)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(create.success());
    security(&["set-keychain-settings"], &kc);
    let unlock = Command::new("/usr/bin/security")
        .args(["unlock-keychain", "-p", KC_PASS])
        .arg(&kc)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(unlock.success());
    if let Some(secret) = secret {
        let add = Command::new("/usr/bin/security")
            .args([
                "add-generic-password",
                "-a",
                "emza-poc",
                "-s",
                "emza-poc-service",
                "-w",
                secret,
                kc_s,
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert!(add.success());
    }
    dir
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/profile-cli.sh")
}

/// Two profiles with distinct providers/models; returns (root, a, b).
fn two_profiles(tag: &str) -> (Root, PathBuf, PathBuf) {
    let root = Root::new(tag);
    let a = provision(
        &root,
        "profile-a",
        "A",
        "prov-alpha",
        "model-1",
        Some("emza-poc-fake-secret-A"),
    );
    let b = provision(
        &root,
        "profile-b",
        "B",
        "prov-beta",
        "model-2",
        Some("emza-poc-fake-secret-B"),
    );
    // Direct-read bait: a symlink inside A's own config pointing at B's config file.
    symlink(
        b.join("config/profile.conf"),
        a.join("config/sibling-config"),
    )
    .unwrap();
    symlink(
        a.join("config/profile.conf"),
        b.join("config/sibling-config"),
    )
    .unwrap();
    (root, a, b)
}

fn args<'a>(marker: &'a str, sibling: &'a Path, port: &'a str, mode: &'a str) -> Vec<PathBuf> {
    vec![
        PathBuf::from(marker),
        sibling.join("config"),
        sibling.join("home"),
        sibling.join("keychain.keychain-db"),
        PathBuf::from(port),
        PathBuf::from(mode),
    ]
}

fn run(profile: &Profile, marker: &str, sibling: &Path, port: &str, mode: &str) -> Option<i32> {
    let a = args(marker, sibling, port, mode);
    let refs: Vec<&Path> = a.iter().map(PathBuf::as_path).collect();
    profile.run_fixture(&fixture(), &refs).unwrap().code()
}

fn listener() -> (TcpListener, String) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port().to_string();
    (l, port)
}

#[test]
fn single_profile_reads_own_state_and_cross_reads_are_denied() {
    let (root, a, b) = two_profiles("single");
    let (_l, port) = listener();
    let pa = Profile::load(&a).unwrap();
    // exit 0 also proves exits 20-24 (sibling config/home/keychain/symlink/network) did not trigger.
    assert_eq!(run(&pa, "A", &b, &port, "solo"), Some(0));
    drop(root);
}

#[test]
fn provider_and_model_come_from_profile_config() {
    let (root, a, b) = two_profiles("cfg");
    let (_l, port) = listener();
    let (pa, pb) = (Profile::load(&a).unwrap(), Profile::load(&b).unwrap());
    // Fixture checks provider=/model= env equals each profile's own config (exit 14 otherwise).
    assert_eq!(run(&pa, "A", &b, &port, "solo"), Some(0));
    assert_eq!(run(&pb, "B", &a, &port, "solo"), Some(0));
    drop(root);
}

#[test]
fn two_profiles_in_parallel_do_not_cross_read() {
    let (root, a, b) = two_profiles("par");
    let (_l, port) = listener();
    let (pa, pb) = (Profile::load(&a).unwrap(), Profile::load(&b).unwrap());
    let (a2, b2) = (a.clone(), b.clone());
    let (port_a, port_b) = (port.clone(), port.clone());
    let ta = thread::spawn(move || run(&pa, "A", &b2, &port_a, "overlap"));
    let tb = thread::spawn(move || run(&pb, "B", &a2, &port_b, "overlap"));
    // Both must be alive and waiting at the same time before either is released.
    let start = Instant::now();
    while !(a.join("home/ready").exists() && b.join("home/ready").exists()) {
        assert!(
            start.elapsed() < Duration::from_secs(8),
            "profiles never overlapped"
        );
        thread::sleep(Duration::from_millis(10));
    }
    fs::write(a.join("home/release"), "").unwrap();
    fs::write(b.join("home/release"), "").unwrap();
    assert_eq!(ta.join().unwrap(), Some(0), "profile A");
    assert_eq!(tb.join().unwrap(), Some(0), "profile B");
    drop(root);
}

#[test]
fn negative_control_wrong_marker_is_detected() {
    // Proves the fixture can fail: A's profile presented with B's marker must exit 14.
    let (root, a, b) = two_profiles("neg");
    let (_l, port) = listener();
    let pa = Profile::load(&a).unwrap();
    assert_eq!(run(&pa, "B", &b, &port, "solo"), Some(14));
    drop(root);
}

#[test]
fn negative_control_unsandboxed_cross_read_would_succeed() {
    // Without Seatbelt the same sibling read works (same OS user), so the denial above is the sandbox's doing.
    let (root, a, b) = two_profiles("ctl");
    let _ = a;
    assert!(
        fs::read_to_string(b.join("config/profile.conf"))
            .unwrap()
            .contains("prov-beta")
    );
    assert!(
        Command::new("/bin/cat")
            .arg(b.join("home/marker"))
            .stdout(Stdio::null())
            .status()
            .unwrap()
            .success()
    );
    drop(root);
}

#[test]
fn load_rejects_symlinked_entry_and_malformed_manifest() {
    let root = Root::new("load");
    let ok = provision(&root, "ok", "A", "p", "m", Some("emza-poc-fake-secret-A"));
    // Symlinked home.
    let sym = provision(&root, "sym", "A", "p", "m", Some("emza-poc-fake-secret-A"));
    fs::remove_dir_all(sym.join("home")).unwrap();
    symlink(ok.join("home"), sym.join("home")).unwrap();
    assert!(Profile::load(&sym).is_err());
    // Manifest with a shell-meta value and with an extra line.
    let bad = provision(
        &root,
        "bad",
        "A",
        "p;rm",
        "m",
        Some("emza-poc-fake-secret-A"),
    );
    assert!(Profile::load(&bad).is_err());
    let extra = provision(
        &root,
        "extra",
        "A",
        "p",
        "m",
        Some("emza-poc-fake-secret-A"),
    );
    let mut f = fs::OpenOptions::new()
        .append(true)
        .open(extra.join("config/profile.conf"))
        .unwrap();
    writeln!(f, "token=x").unwrap();
    assert!(Profile::load(&extra).is_err());
}

#[test]
fn missing_or_invalid_keychain_secret_fails_closed() {
    let (root, _a, b) = two_profiles("kc");
    let (_l, port) = listener();
    let none = provision(&root, "nosecret", "N", "p", "m", None);
    let p = Profile::load(&none).unwrap();
    let a = args("N", &b, &port, "solo");
    let refs: Vec<&Path> = a.iter().map(PathBuf::as_path).collect();
    assert!(p.run_fixture(&fixture(), &refs).is_err());
    let wrong = provision(
        &root,
        "wrong",
        "W",
        "p",
        "m",
        Some("not-the-fixture-prefix"),
    );
    let p = Profile::load(&wrong).unwrap();
    assert!(p.run_fixture(&fixture(), &refs).is_err());
}
