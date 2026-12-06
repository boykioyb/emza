//! M3-T03: per-account environment and captured stderr. The provider here is a shell script that
//! prints its own environment on stderr and then says `hello`, so what the child really received
//! is what is read, not what the host meant to send. Values are obviously fake.
#![allow(clippy::expect_used, clippy::panic)]

use emza_plugin_host::{HostError, PluginHost, STDERR_CAP_BYTES, SpawnSpec, env::EnvError};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const HELLO: &str = r#"{"sdk":1,"provider":"t","capabilities":{"interrupt":"unsupported","steer":"unsupported","queue":"unsupported","resume":"unsupported","usage":"unknown"}}"#;

fn temp(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("emza-acct-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create dir");
    dir
}

fn profile(root: &Path, rel: &str) -> PathBuf {
    let dir = root.join(rel);
    std::fs::create_dir_all(&dir).expect("create profile");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).expect("chmod");
    dir
}

/// A provider that runs `before_hello` (shell), says hello, and waits.
fn script(root: &Path, before_hello: &str) -> PathBuf {
    let path = root.join("provider.sh");
    let body = format!("#!/bin/sh\n{before_hello}\nprintf '%s\\n' '{HELLO}'\nexec sleep 30\n");
    std::fs::write(&path, body).expect("write script");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    path
}

fn identity(text: &str) -> String {
    text.to_owned()
}

/// What the child wrote to stderr, waiting until `until` says it is all there.
fn stderr_until(host: &PluginHost, until: impl Fn(&str) -> bool) -> String {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let text = host.stderr_tail().unwrap_or_default();
        if until(&text) || Instant::now() > deadline {
            return text;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn spawn_with(root: &Path, program: &Path, injections: &[(&str, &Path)]) -> PluginHost {
    let mut spec = SpawnSpec::new(program);
    spec.env = vec![("PATH".into(), "/usr/bin:/bin".into())];
    spec.data_root = Some(root.to_path_buf());
    spec.account_env = injections
        .iter()
        .map(|(n, p)| ((*n).to_owned(), (*p).to_path_buf()))
        .collect();
    spec.stderr_redactor = Some(identity);
    // The script was just written; Linux can briefly answer ETXTBSY for it on this test host.
    for attempt in 0..20 {
        match PluginHost::spawn(&spec) {
            Err(HostError::Spawn(error)) if error.raw_os_error() == Some(26) && attempt < 19 => {
                std::thread::sleep(Duration::from_millis(25));
            }
            result => return result.expect("spawn"),
        }
    }
    unreachable!()
}

fn assert_account_env(env: &str, expected: &str, other: &str) {
    assert!(
        env.lines().any(|line| line == expected),
        "missing own injection {expected}: {env}"
    );
    assert!(
        !env.contains(other),
        "cross-account path {other} leaked into {env}"
    );
}

#[test]
fn two_accounts_get_different_environments_and_nothing_else_leaks_in() {
    let root = temp("two");
    let a = profile(&root, "accounts/a/config");
    let b = profile(&root, "accounts/b/config");
    let program = script(&root, "/usr/bin/env >&2");
    let root_c = root.canonicalize().expect("canonical");

    let host_a = spawn_with(&root, &program, &[("CLAUDE_CONFIG_DIR", &a)]);
    let host_b = spawn_with(&root, &program, &[("CLAUDE_CONFIG_DIR", &b)]);
    let env_a = stderr_until(&host_a, |t| t.contains("CLAUDE_CONFIG_DIR="));
    let env_b = stderr_until(&host_b, |t| t.contains("CLAUDE_CONFIG_DIR="));

    let line_a = format!(
        "CLAUDE_CONFIG_DIR={}",
        root_c.join("accounts/a/config").display()
    );
    let line_b = format!(
        "CLAUDE_CONFIG_DIR={}",
        root_c.join("accounts/b/config").display()
    );
    assert_account_env(&env_a, &line_a, "accounts/b");
    assert_account_env(&env_b, &line_b, "accounts/a");
    for env in [&env_a, &env_b] {
        for never in ["API_KEY", "TOKEN", "PROXY", "HOME="] {
            assert!(!env.contains(never), "{never} in {env}");
        }
    }
    drop((host_a, host_b));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn pointing_account_a_at_profile_b_is_detected_by_the_isolation_scan() {
    let root = temp("cross-control");
    let a = profile(&root, "accounts/a/config");
    let b = profile(&root, "accounts/b/config");
    let program = script(&root, "/usr/bin/env >&2");
    let root_c = root.canonicalize().expect("canonical");

    // Negative control: this is deliberately the wrong mapping. If the scan above ever stops
    // detecting cross-contamination, this control stops failing and the positive test is vacuous.
    let wrong = spawn_with(&root, &program, &[("CLAUDE_CONFIG_DIR", &b)]);
    let env = stderr_until(&wrong, |t| t.contains("CLAUDE_CONFIG_DIR="));
    let expected_a = format!(
        "CLAUDE_CONFIG_DIR={}",
        root_c.join("accounts/a/config").display()
    );
    let detected = std::panic::catch_unwind(|| assert_account_env(&env, &expected_a, "accounts/b"));
    assert!(
        detected.is_err(),
        "wrongly using profile B for account A was not detected: {env}"
    );
    assert!(a.exists() && b.exists());
    drop(wrong);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_spawn_with_a_name_outside_the_list_or_a_bad_directory_never_starts_the_provider() {
    let root = temp("refuse");
    let good = profile(&root, "p");
    let marker = root.join("started");
    let program = script(&root, &format!("touch {}", marker.display()));
    let outside = temp("refuse-outside");
    let elsewhere = profile(&outside, "p");
    let loose = root.join("loose");
    std::fs::create_dir_all(&loose).expect("dir");
    std::fs::set_permissions(&loose, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let link = root.join("link");
    std::os::unix::fs::symlink(&elsewhere, &link).expect("symlink");

    let cases: Vec<(Vec<(String, PathBuf)>, EnvError)> = vec![
        (
            vec![("HOME".into(), good.clone())],
            EnvError::NameNotAllowed,
        ),
        (
            vec![("ANTHROPIC_API_KEY".into(), good.clone())],
            EnvError::ForbiddenName,
        ),
        (
            vec![("CODEX_HOME".into(), elsewhere)],
            EnvError::PathOutsideRoot,
        ),
        (vec![("CODEX_HOME".into(), loose)], EnvError::WrongMode),
        (vec![("CODEX_HOME".into(), link)], EnvError::PathSymlink),
    ];
    for (injections, why) in cases {
        let mut spec = SpawnSpec::new(&program);
        spec.data_root = Some(root.clone());
        spec.account_env = injections;
        match PluginHost::spawn(&spec) {
            Err(HostError::Env(got)) => assert_eq!(got, why),
            other => panic!("expected {why:?}, got {other:?}"),
        }
    }
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        !marker.exists(),
        "a refused spawn must not start the program"
    );
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&outside);
}

#[test]
fn a_secret_or_proxy_name_in_the_plain_env_is_refused_too() {
    let root = temp("plain");
    let program = script(&root, "true");
    for name in [
        "ANTHROPIC_API_KEY",
        "OPENAI_API_KEY",
        "GH_TOKEN",
        "HTTP_PROXY",
        "https_proxy",
    ] {
        let mut spec = SpawnSpec::new(&program);
        spec.env = vec![(name.into(), "fixture-not-a-secret".into())];
        assert!(
            matches!(
                PluginHost::spawn(&spec),
                Err(HostError::Env(EnvError::ForbiddenName))
            ),
            "{name}"
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn stderr_is_thrown_away_without_a_redactor_and_capped_and_redacted_with_one() {
    let root = temp("stderr");
    let noisy = script(
        &root,
        "i=0; while [ $i -lt 600 ]; do echo 'line-with-fixture-sentinel-0123456789-0123456789-0123456789' >&2; i=$((i+1)); done; echo END-MARK >&2",
    );
    // No redactor: nothing to read.
    let mut spec = SpawnSpec::new(&noisy);
    spec.env = vec![("PATH".into(), "/usr/bin:/bin".into())];
    let plain = PluginHost::spawn(&spec).expect("spawn");
    assert_eq!(plain.stderr_tail(), None);
    drop(plain);

    // A redactor: only the last bytes, and only what the redactor returns.
    fn mask(text: &str) -> String {
        text.replace("fixture-sentinel", "[masked]")
    }
    let mut spec = SpawnSpec::new(&noisy);
    spec.env = vec![("PATH".into(), "/usr/bin:/bin".into())];
    spec.stderr_redactor = Some(mask);
    let host = PluginHost::spawn(&spec).expect("spawn");
    let text = stderr_until(&host, |t| t.contains("END-MARK"));
    assert!(text.contains("END-MARK"), "the last output is kept");
    assert!(
        text.len() <= STDERR_CAP_BYTES + 64,
        "capped, got {}",
        text.len()
    );
    assert!(!text.contains("fixture-sentinel"), "the redactor ran on it");
    assert!(text.contains("[masked]"));

    // Negative control: the same scan must still see the sentinel when the redactor is the
    // identity function. Otherwise the zero-match check above would be vacuous.
    let control = spawn_with(&root, &noisy, &[]);
    let control_text = stderr_until(&control, |t| t.contains("END-MARK"));
    assert!(
        control_text.contains("fixture-sentinel"),
        "negative control did not detect the planted sentinel"
    );
    drop(control);
    let _ = std::fs::remove_dir_all(&root);
}
