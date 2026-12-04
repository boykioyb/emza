use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use emza_p13_plugin::{Capability, DENIED, Decision, Error, Event, Gateway, Plugin, Request};
use rusqlite::Connection;
use wasmi::TrapCode;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}

fn capability(tool: i32, resource: i32, scope: &str) -> Capability {
    Capability {
        tool,
        resource,
        scope: scope.to_owned(),
    }
}

fn assert_audit(request: &Request<'_>, id: u64, actor: &str, scope: &str, expected: Event) {
    let (actual_id, actual_actor, actual_scope, records) = request.audit();
    assert_eq!((actual_id, actual_actor, actual_scope), (id, actor, scope));
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].event, expected);
    println!("request={actual_id} plugin={actual_actor} scope={actual_scope} audit={records:?}");
}

fn assert_tool(request: &mut Request<'_>, id: u64, scope: &str, target: (i32, i32), value: i32) {
    assert_eq!(request.invoke("lookup", target).unwrap(), value);
    assert_audit(
        request,
        id,
        "org.fixture.reader",
        scope,
        Event::Tool {
            tool: target.0,
            resource: target.1,
            decision: if value == DENIED {
                Decision::Deny
            } else {
                Decision::Allow
            },
        },
    );
}

#[test]
fn installs_declared_resource_and_tool_and_audits_scope_denials() {
    let plugin = Plugin::install(&fixture("reader")).unwrap();
    let declared = capability(7, 11, "vault-a");
    let other_resource = capability(7, 22, "vault-a");
    let other_tool = capability(8, 11, "vault-a");
    let other_vault = capability(7, 11, "vault-b");
    assert_eq!(plugin.id(), "org.fixture.reader");
    assert_eq!(plugin.registered_tools(), std::slice::from_ref(&declared));
    println!(
        "installed={} registered={:?}",
        plugin.id(),
        plugin.registered_tools()
    );

    let gateway = Gateway::new(BTreeMap::from([
        (declared.clone(), 101),
        (other_resource.clone(), 202),
        (other_tool.clone(), 303),
        (other_vault.clone(), 404),
    ]));
    let mut request = plugin.open_request(1, "vault-a", &gateway).unwrap();

    // Without a host grant, even the declared resource is denied.
    assert_tool(&mut request, 1, "vault-a", (7, 11), DENIED);
    plugin.grant(declared.clone());
    assert_tool(&mut request, 1, "vault-a", (7, 11), 101);

    let independent_install = Plugin::install(&fixture("reader")).unwrap();
    let mut independent_request = independent_install
        .open_request(9, "vault-a", &gateway)
        .unwrap();
    assert_tool(&mut independent_request, 9, "vault-a", (7, 11), DENIED);

    // Host grants alone must not expand the package declaration.
    for permission in [other_resource, other_tool, other_vault] {
        plugin.grant(permission);
    }
    assert_tool(&mut request, 1, "vault-a", (7, 22), DENIED);
    assert_tool(&mut request, 1, "vault-a", (8, 11), DENIED);
    let mut wrong_scope = plugin.open_request(2, "vault-b", &gateway).unwrap();
    assert_tool(&mut wrong_scope, 2, "vault-b", (7, 11), DENIED);

    plugin.revoke(&declared);
    assert_tool(&mut request, 1, "vault-a", (7, 11), DENIED);
}

#[test]
fn applies_settings_by_manifest_mode_without_reinstall() {
    let plugin = Plugin::install(&fixture("reader")).unwrap();
    let gateway = Gateway::default();
    let mut active = plugin.open_request(1, "vault-a", &gateway).unwrap();

    assert_eq!(active.invoke("setting", (4, 0)).unwrap(), 10);
    assert_eq!(active.invoke("setting", (9, 0)).unwrap(), 20);
    plugin.set("page-size", 15).unwrap();
    plugin.set("max-items", 35).unwrap();
    assert!(matches!(
        plugin.set("page-size", 41),
        Err(Error::InvalidSetting)
    ));
    assert!(matches!(
        plugin.set("missing", 0),
        Err(Error::InvalidSetting)
    ));

    assert_eq!(active.invoke("setting", (4, 0)).unwrap(), 15);
    assert_eq!(active.invoke("setting", (9, 0)).unwrap(), 20);
    assert_eq!(active.invoke("setting", (99, 0)).unwrap(), DENIED);
    let mut next = plugin.open_request(2, "vault-a", &gateway).unwrap();
    assert_eq!(next.invoke("setting", (4, 0)).unwrap(), 15);
    assert_eq!(next.invoke("setting", (9, 0)).unwrap(), 35);
    println!("settings defaults=(10,20) active_after_update=(15,20) next_request=(15,35)");
}

#[test]
fn rejects_imports_attempting_to_open_a_sqlite_file_or_handle() {
    let directory = tempfile::tempdir().unwrap();
    let db_file = directory.path().join("p13-fixture.sqlite");
    let connection = Connection::open(&db_file).unwrap();
    connection
        .execute_batch(
            "CREATE TABLE fixture (value INTEGER);
                              INSERT INTO fixture VALUES (73);",
        )
        .unwrap();
    let read_marker = || {
        connection
            .query_row("SELECT value FROM fixture", [], |row| row.get::<_, i32>(0))
            .unwrap()
    };
    assert_eq!(read_marker(), 73);

    for (case, import) in [
        ("db-file", "wasi_snapshot_preview1::path_open"),
        ("db-api", "emza_v1::sqlite_open"),
    ] {
        let source = fixture(case);
        for name in ["emza.toml", "guest.wat"] {
            fs::copy(source.join(name), directory.path().join(name)).unwrap();
        }
        let result = Plugin::install(directory.path());
        assert!(matches!(result, Err(Error::ForbiddenImport)));
        println!(
            "fixture={case} requested_import={import} boundary=install result=ForbiddenImport"
        );
    }
    assert_eq!(read_marker(), 73);
    println!("host_sqlite_control_before_after=73 guest_instances=0");
}

#[test]
fn traps_guest_and_keeps_another_plugin_running() {
    let plugin = Plugin::install(&fixture("trap")).unwrap();
    let healthy = Plugin::install(&fixture("reader")).unwrap();
    let capability = capability(7, 11, "vault-a");
    let gateway = Gateway::new(BTreeMap::from([(capability.clone(), 101)]));
    healthy.grant(capability);
    let mut request = plugin.open_request(3, "vault-a", &gateway).unwrap();
    let mut existing = plugin.open_request(4, "vault-a", &gateway).unwrap();
    let mut other = healthy.open_request(5, "vault-a", &gateway).unwrap();

    assert_tool(&mut other, 5, "vault-a", (7, 11), 101);
    assert!(matches!(
        request.invoke("run", (0, 0)),
        Err(Error::GuestFailed(Some(TrapCode::UnreachableCodeReached)))
    ));
    assert_audit(
        &request,
        3,
        "org.fixture.trap",
        "vault-a",
        Event::GuestFailure {
            trap: Some(TrapCode::UnreachableCodeReached),
        },
    );
    assert!(matches!(
        existing.invoke("run", (0, 0)),
        Err(Error::Quarantined)
    ));
    assert!(matches!(
        plugin.open_request(6, "vault-a", &gateway),
        Err(Error::Quarantined)
    ));
    assert_tool(&mut other, 5, "vault-a", (7, 11), 101);
    println!("post_trap same_package=Quarantined other_guest=101");
}

#[test]
fn exhausts_fuel_and_quarantines_a_spinning_guest() {
    let plugin = Plugin::install(&fixture("loop")).unwrap();
    let gateway = Gateway::default();
    let mut request = plugin.open_request(7, "vault-a", &gateway).unwrap();
    assert!(matches!(
        request.invoke("run", (0, 0)),
        Err(Error::GuestFailed(Some(TrapCode::OutOfFuel)))
    ));
    assert_audit(
        &request,
        7,
        "org.fixture.loop",
        "vault-a",
        Event::GuestFailure {
            trap: Some(TrapCode::OutOfFuel),
        },
    );
    assert!(matches!(
        plugin.open_request(8, "vault-a", &gateway),
        Err(Error::Quarantined)
    ));
}

#[test]
fn validates_manifest_and_rejects_wrong_import_type() {
    let directory = tempfile::tempdir().unwrap();
    let manifest_path = directory.path().join("emza.toml");
    let manifest = fs::read_to_string(fixture("reader").join("emza.toml")).unwrap();

    for invalid in [
        manifest.replace("guest.wat", "../guest.wat"),
        manifest.replace("default = 10", "default = 99"),
        manifest.replace("slot = 9", "slot = 4"),
    ] {
        fs::write(&manifest_path, invalid).unwrap();
        assert!(matches!(
            Plugin::install(directory.path()),
            Err(Error::InvalidManifest)
        ));
    }

    fs::write(&manifest_path, manifest.replace("sdk = 1", "sdk = 2")).unwrap();
    assert!(matches!(
        Plugin::install(directory.path()),
        Err(Error::UnsupportedSdk)
    ));

    fs::write(&manifest_path, manifest).unwrap();
    fs::write(
        directory.path().join("guest.wat"),
        r#"(module (import "emza_v1" "read_tool" (func)))"#,
    )
    .unwrap();
    assert!(matches!(
        Plugin::install(directory.path()),
        Err(Error::ForbiddenImport)
    ));
}
