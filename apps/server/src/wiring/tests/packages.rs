//! Contract 15 and the choice of the provider at the daemon (R2-44, ADR-0021): over real SQLite, a real package
//! area, and the real mock binary.

use super::*;
use crate::wiring::packages::PROVIDER_PACKAGE;
use crate::wiring::worker::startup_exit_code;
use emza_plugin_host::package::Channel;
use emza_protocol::{
    ErrorBody, PackageCommand, PackageResult, PackageState, SettingScope, SettingsCommand,
    package_error, setting_error, sha256_hex,
};
use std::os::unix::fs::PermissionsExt;

const MOCK_ID: &str = "emza/mock-provider";

fn config(channel: &'static str, extra: &[(&'static str, &'static str)]) -> ProviderConfig {
    let mut pairs = vec![
        ("EMZA_CHANNEL", channel),
        ("EMZA_MOCK_BIN", mock_binary().to_str().expect("utf-8 path")),
    ];
    pairs.extend_from_slice(extra);
    ProviderConfig::from_lookup(lookup(&pairs)).expect("config")
}

fn open(db: &TestDb, config: ProviderConfig) -> Result<Wiring, ErrorBody> {
    Wiring::open(&db.0.join("daemon.sqlite"), config, NonZeroUsize::MIN)
}

fn rid() -> String {
    "t".to_owned()
}

fn list(wiring: &mut Wiring, limit: Option<u32>, after: Option<&str>) -> (Vec<String>, bool) {
    let command = PackageCommand::List {
        request_id: rid(),
        after: after.map(str::to_owned),
        limit,
    };
    match wiring.package("uid:1", &command).expect("list") {
        PackageResult::Page { items, more } => (items.into_iter().map(|p| p.id).collect(), more),
        other => panic!("page expected, got {other:?}"),
    }
}

fn one(result: Result<PackageResult, ErrorBody>) -> emza_protocol::PackageSummary {
    match result.expect("package command") {
        PackageResult::One(summary) => *summary,
        other => panic!("one package expected, got {other:?}"),
    }
}

fn code(result: Result<PackageResult, ErrorBody>) -> String {
    result.expect_err("a refusal").code
}

/// A source directory of a provider package `id` with one setting, `bin` listed with its real hash.
fn source(root: &Path, id: &str, extra: &str) -> PathBuf {
    let dir = root.join(format!("src-{}", id.replace('/', "-")));
    fs::create_dir_all(&dir).expect("source dir");
    let binary = b"#!/bin/sh\nexit 0\n";
    let bin = dir.join("bin");
    fs::write(&bin, binary).expect("bin");
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).expect("mode");
    let manifest = format!(
        r#"manifest_version = 1
id = "{id}"
version = "0.1.0"
sdk = "^1"
type = "provider"
provider_name = "reader"
channels = ["dev", "test"]
entrypoint = "bin"
capabilities = ["provider.run"]
{extra}

[[settings]]
key = "verbosity"
kind = "integer"
min = 0
max = 5
default = 1
apply_mode = "next_run"

[[files]]
path = "bin"
sha256 = "{}"
"#,
        sha256_hex(binary)
    );
    fs::write(dir.join("emza.toml"), manifest).expect("manifest");
    dir
}

fn install(wiring: &mut Wiring, dir: &Path) -> Result<PackageResult, ErrorBody> {
    wiring.package(
        "uid:1",
        &PackageCommand::Install {
            request_id: rid(),
            path: dir.to_str().expect("utf-8").to_owned(),
        },
    )
}

fn enable(wiring: &mut Wiring, id: &str) -> Result<PackageResult, ErrorBody> {
    wiring.package(
        "uid:1",
        &PackageCommand::Enable {
            request_id: rid(),
            package_id: id.to_owned(),
            grant: vec!["provider.run".to_owned()],
        },
    )
}

fn user() -> SettingScope {
    SettingScope {
        scope: "user".to_owned(),
        id: "local".to_owned(),
    }
}

fn effective(wiring: &mut Wiring, key: &str) -> Result<emza_protocol::SettingResult, ErrorBody> {
    wiring.settings(
        "uid:1",
        &SettingsCommand::GetEffective {
            request_id: rid(),
            key: key.to_owned(),
            chain: vec![user()],
        },
    )
}

#[test]
fn dev_and_test_start_the_provider_from_the_registry() {
    let db = TestDb::new();
    let mut wiring = open(&db, config("test", &[])).expect("open");
    let (ids, more) = list(&mut wiring, None, None);
    assert_eq!(
        (ids.as_slice(), more),
        ([MOCK_ID.to_owned()].as_slice(), false)
    );
    let page = match wiring
        .package(
            "uid:1",
            &PackageCommand::List {
                request_id: rid(),
                after: None,
                limit: None,
            },
        )
        .expect("list")
    {
        PackageResult::Page { items, .. } => items,
        other => panic!("{other:?}"),
    };
    assert_eq!(page[0].state, PackageState::Enabled);
    assert_eq!(page[0].granted, ["provider.run"]);
    assert_eq!(page[0].package_type.as_deref(), Some("provider"));
    assert_eq!(page[0].provider_name.as_deref(), Some("mock"));
    assert_eq!(page[0].needs_account, Some(false));
    // The provider that runs is the one the manifest names: a run works end to end.
    let run = start(&mut wiring);
    let mut events = Vec::new();
    drive_until(&mut wiring, &run, &mut events, terminal);
    assert_completed(&events);
}

#[test]
fn a_restart_with_the_same_binary_seeds_nothing_new() {
    let db = TestDb::new();
    drop(open(&db, config("test", &[])).expect("first start"));
    let area = db.0.join("daemon.sqlite.packages/packages");
    let first: Vec<_> = fs::read_dir(&area).expect("area").flatten().collect();
    drop(open(&db, config("test", &[])).expect("second start"));
    let second: Vec<_> = fs::read_dir(&area).expect("area").flatten().collect();
    assert_eq!((first.len(), second.len()), (1, 1));
    assert!(
        !fs::read_dir(db.0.join("daemon.sqlite.packages"))
            .expect("area")
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("seed-")),
        "the seed directory is removed"
    );
}

#[test]
fn a_package_that_is_not_installed_or_not_enabled_exits_78_with_a_fixed_sentence() {
    let db = TestDb::new();
    let error =
        open(&db, config("test", &[("EMZA_PROVIDER", "acme/none")])).expect_err("not installed");
    assert_eq!(error.code, PROVIDER_PACKAGE);
    assert_eq!(error.message, "provider package is not installed");
    assert_eq!(startup_exit_code(&error), 78);

    // Installed through the wire and not enabled: the daemon that is asked to run it does not start it.
    let mut wiring = open(&db, config("test", &[])).expect("open");
    one(install(&mut wiring, &source(&db.0, "acme/reader", "")));
    drop(wiring);
    let error =
        open(&db, config("test", &[("EMZA_PROVIDER", "acme/reader")])).expect_err("not enabled");
    assert_eq!(error.code, PROVIDER_PACKAGE);
    assert_eq!(error.message, "provider package is not enabled");
    assert_eq!(startup_exit_code(&error), 78);
}

#[test]
fn a_built_in_that_was_disabled_is_enabled_again_by_the_next_start() {
    let db = TestDb::new();
    let mut wiring = open(&db, config("test", &[])).expect("open");
    let disabled = one(wiring.package(
        "uid:1",
        &PackageCommand::Disable {
            request_id: rid(),
            package_id: MOCK_ID.to_owned(),
        },
    ));
    assert_eq!(disabled.state, PackageState::Disabled);
    drop(wiring);
    let mut wiring =
        open(&db, config("test", &[])).expect("the provider is back, no database to delete");
    let page = match wiring
        .package(
            "uid:1",
            &PackageCommand::List {
                request_id: rid(),
                after: None,
                limit: None,
            },
        )
        .expect("list")
    {
        PackageResult::Page { items, .. } => items,
        other => panic!("{other:?}"),
    };
    assert_eq!(page[0].state, PackageState::Enabled);
}

#[test]
fn stable_keeps_the_environment_path_and_refuses_the_dev_test_provider() {
    for (name, program) in [("mock", "/bin/x"), (MOCK_ID, "/bin/x")] {
        let error = ProviderConfig::from_lookup(lookup(&[
            ("EMZA_PROVIDER", name),
            ("EMZA_PROVIDER_PROGRAM", program),
        ]))
        .expect_err("stable refuses it");
        assert_eq!(error.code, "provider_disabled", "{name}");
    }
    // Another provider on stable: the environment names the program, the registry is not asked.
    let config = ProviderConfig::from_lookup(lookup(&[
        ("EMZA_PROVIDER", "claude-code"),
        ("EMZA_PROVIDER_PROGRAM", "/bin/echo"),
    ]))
    .expect("stable config");
    assert!(matches!(
        config.selection,
        crate::wiring::Selection::Direct { .. }
    ));
    // dev and test: a package id, and no second way to say what to run.
    for pairs in [
        &[("EMZA_CHANNEL", "dev"), ("EMZA_PROVIDER", "codex")][..],
        &[
            ("EMZA_CHANNEL", "test"),
            ("EMZA_PROVIDER_PROGRAM", "/bin/echo"),
        ][..],
        &[("EMZA_CHANNEL", "dev"), ("EMZA_PROVIDER_ARGS", "[]")][..],
    ] {
        let error = ProviderConfig::from_lookup(lookup(pairs)).expect_err("refused");
        assert_eq!(error.code, "invalid_request", "{pairs:?}");
    }
}

#[test]
fn package_install_is_for_dev_and_test_and_never_for_publisher_emza() {
    let db = TestDb::new();
    let mut wiring = open(&db, config("test", &[])).expect("open");
    let dir = source(&db.0, "acme/reader", "");
    // The reserved publisher is refused through the wire, as is a path that is not absolute.
    let reserved = source(&db.0, "emza/other", "");
    assert_eq!(
        code(install(&mut wiring, &reserved)),
        package_error::RESERVED_PUBLISHER
    );
    let relative = wiring.package(
        "uid:1",
        &PackageCommand::Install {
            request_id: rid(),
            path: "relative/dir".to_owned(),
        },
    );
    assert_eq!(code(relative), "invalid_request");
    // A message never carries the path it was given.
    let missing = install(&mut wiring, &db.0.join("not-there")).expect_err("missing");
    assert!(
        !missing.message.contains(db.0.to_str().expect("utf-8")),
        "{}",
        missing.message
    );
    let installed = one(install(&mut wiring, &dir));
    assert_eq!(installed.state, PackageState::Installed);
    assert!(installed.granted.is_empty());
    assert_eq!(
        code(install(&mut wiring, &dir)),
        package_error::ALREADY_INSTALLED
    );

    // Stable: refused before the path is looked at.
    wiring.packages.force_channel(Channel::Stable);
    assert_eq!(
        code(install(&mut wiring, &dir)),
        package_error::INSTALL_DISABLED
    );
}

#[test]
fn list_is_capped_and_pages_by_id() {
    let db = TestDb::new();
    let mut wiring = open(&db, config("test", &[])).expect("open");
    for name in ["acme/a", "acme/b"] {
        one(install(&mut wiring, &source(&db.0, name, "")));
    }
    let (first, more) = list(&mut wiring, Some(2), None);
    assert_eq!(
        (first.as_slice(), more),
        (["acme/a".to_owned(), "acme/b".to_owned()].as_slice(), true)
    );
    let (rest, more) = list(&mut wiring, Some(2), Some("acme/b"));
    assert_eq!(
        (rest.as_slice(), more),
        ([MOCK_ID.to_owned()].as_slice(), false)
    );
    // 0 and absurd limits are clamped, a bad cursor is refused.
    assert_eq!(list(&mut wiring, Some(0), None).0.len(), 1);
    assert_eq!(list(&mut wiring, Some(u32::MAX), None).0.len(), 3);
    let bad = wiring.package(
        "uid:1",
        &PackageCommand::List {
            request_id: rid(),
            after: Some("not an id".to_owned()),
            limit: None,
        },
    );
    assert_eq!(code(bad), package_error::INVALID_ID);
}

#[test]
fn package_settings_registered_at_composition_root() {
    let db = TestDb::new();
    let mut wiring = open(&db, config("test", &[])).expect("open");
    let key = "acme.reader.verbosity";
    // Installed is not enabled: nothing is declared yet.
    one(install(&mut wiring, &source(&db.0, "acme/reader", "")));
    assert_eq!(
        effective(&mut wiring, key).expect_err("not declared").code,
        setting_error::UNKNOWN
    );
    // Enabled: the declaration is in the registry, with the default of the manifest.
    one(enable(&mut wiring, "acme/reader"));
    let read = effective(&mut wiring, key).expect("declared");
    assert_eq!(read.value, Some(serde_json::json!(1)));
    // The core key is still there, and the namespace of a package is its own.
    assert!(effective(&mut wiring, "emza.core.locale").is_ok());
    assert_eq!(
        effective(&mut wiring, "emza.mock-provider.verbosity")
            .expect_err("not the package's key")
            .code,
        setting_error::UNKNOWN
    );
    // A restart registers what is enabled again.
    drop(wiring);
    let mut wiring = open(&db, config("test", &[])).expect("reopen");
    assert!(effective(&mut wiring, key).is_ok());
}

#[test]
fn uninstall_keeps_user_settings() {
    let db = TestDb::new();
    let mut wiring = open(&db, config("test", &[])).expect("open");
    let key = "acme.reader.verbosity";
    let dir = source(&db.0, "acme/reader", "");
    one(install(&mut wiring, &dir));
    one(enable(&mut wiring, "acme/reader"));
    let set = wiring
        .settings(
            "uid:1",
            &SettingsCommand::Set {
                request_id: rid(),
                key: key.to_owned(),
                scope: user(),
                value: serde_json::json!(4),
                chain: vec![user()],
            },
        )
        .expect("set");
    assert_eq!(set.value, Some(serde_json::json!(4)));
    // Disabled: the key is not declared (orphan), the value is kept.
    one(wiring.package(
        "uid:1",
        &PackageCommand::Disable {
            request_id: rid(),
            package_id: "acme/reader".to_owned(),
        },
    ));
    assert_eq!(
        effective(&mut wiring, key).expect_err("orphan").code,
        setting_error::UNKNOWN
    );
    // Uninstalled: the same, and the package is gone.
    let removed = wiring
        .package(
            "uid:1",
            &PackageCommand::Uninstall {
                request_id: rid(),
                package_id: "acme/reader".to_owned(),
            },
        )
        .expect("uninstall");
    assert_eq!(removed, PackageResult::Removed("acme/reader".to_owned()));
    assert!(
        !list(&mut wiring, None, None)
            .0
            .contains(&"acme/reader".to_owned())
    );
    assert_eq!(
        effective(&mut wiring, key).expect_err("orphan").code,
        setting_error::UNKNOWN
    );
    // Installed and enabled again: the user's value is still there.
    one(install(&mut wiring, &dir));
    one(enable(&mut wiring, "acme/reader"));
    assert_eq!(
        effective(&mut wiring, key).expect("back").value,
        Some(serde_json::json!(4))
    );
}

#[test]
fn a_grant_that_does_not_cover_the_package_is_refused() {
    let db = TestDb::new();
    let mut wiring = open(&db, config("test", &[])).expect("open");
    one(install(&mut wiring, &source(&db.0, "acme/reader", "")));
    let refused = wiring.package(
        "uid:1",
        &PackageCommand::Enable {
            request_id: rid(),
            package_id: "acme/reader".to_owned(),
            grant: vec![],
        },
    );
    assert_eq!(code(refused), package_error::GRANT_REQUIRED);
    assert_eq!(
        code(enable(&mut wiring, "acme/none")),
        package_error::UNKNOWN
    );
}

/// G10: what the daemon runs is chosen from the registry, never from a name written in the code. The scan reads
/// the source of every crate and app except tests and examples, and looks for the shapes a provider choice takes:
/// a comparison with the name, or a default scenario spelled out.
#[test]
fn no_provider_name_or_scenario_is_hardcoded_in_a_choice() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut scanned = 0usize;
    let mut hits = Vec::new();
    for group in ["crates", "apps"] {
        for entry in fs::read_dir(root.join(group)).expect("group").flatten() {
            scan(&entry.path().join("src"), &mut scanned, &mut hits);
        }
    }
    assert!(scanned > 50, "the scan read only {scanned} files");
    assert!(hits.is_empty(), "hardcoded provider choice: {hits:#?}");
    // The scenario knob is for dev/test only: it is not in the production allowlist.
    assert!(!emza_plugin_host::env::ALLOWED_ENV.contains(&"EMZA_MOCK_SCENARIO"));
}

fn scan(dir: &Path, scanned: &mut usize, hits: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "tests" {
                scan(&path, scanned, hits);
            }
            continue;
        }
        if !name.ends_with(".rs") || name == "tests.rs" || name.starts_with("tests_") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read source");
        *scanned += 1;
        // Production code only: up to the first inline test module (`#[cfg(test)]` on a `mod`), not the first
        // `#[cfg(test)]` of the file (a test-only function in the middle of the daemon must not hide the rest).
        let production = text
            .lines()
            .scan(false, |after_cfg_test, line| {
                let t = line.trim_start();
                if *after_cfg_test && t.starts_with("mod ") {
                    return None;
                }
                *after_cfg_test = t.starts_with("#[cfg(test)]");
                Some(line)
            })
            .collect::<Vec<_>>()
            .join("\n");
        for (number, line) in production.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") {
                continue;
            }
            const SHAPES: &[&str] = &[
                "== \"mock\"",
                "!= \"mock\"",
                "\"mock\" =>",
                "\"mock\" |",
                "\"mock\".to_owned()",
                "OsString::from(\"usage\")",
                "\"usage\".to_owned()",
                "unwrap_or(\"usage\")",
            ];
            if SHAPES.iter().any(|shape| code.contains(shape)) {
                hits.push(format!("{}:{}", path.display(), number + 1));
            }
        }
    }
}
