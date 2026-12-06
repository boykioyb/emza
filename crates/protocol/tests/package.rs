//! Contract 15: `package.*` (R2-44, ADR-0021). A new command family and three new optional fields of the ack, so
//! every frame from before decodes and re-encodes unchanged. Fixtures are shared with the client.
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns

use emza_protocol::{
    AckResult, PACKAGE_LIST_MAX_LIMIT, PackageCommand, PackageState, PackageSummary, Reply,
    ServerFrame, UNKNOWN_COMMAND_TYPE, package_error,
};
use serde_json::Value;
use std::path::PathBuf;

fn text(name: &str) -> String {
    std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name),
    )
    .expect("read fixture")
}

fn ack(name: &str) -> AckResult {
    match serde_json::from_str(&text(name)).expect("decode") {
        ServerFrame::Reply(Reply::Ack { result, .. }) => result,
        other => panic!("ack expected, got {other:?}"),
    }
}

fn package(name: &str) -> PackageSummary {
    ack(name).package.expect("package")
}

#[test]
fn requests_round_trip_to_the_same_json() {
    for name in [
        "package-list-request.json",
        "package-enable-request.json",
        "package-disable-request.json",
        "package-uninstall-request.json",
    ] {
        let cmd: PackageCommand = serde_json::from_str(&text(name)).expect("decode");
        let again = serde_json::to_value(&cmd).expect("encode");
        let original: Value = serde_json::from_str(&text(name)).expect("json");
        assert_eq!(again, original, "{name}");
    }
}

#[test]
fn an_actor_in_a_request_is_ignored_and_never_written_back() {
    let raw = text("package-install-request.json");
    let cmd: PackageCommand = serde_json::from_str(&raw).expect("decode");
    let again = serde_json::to_value(&cmd).expect("encode");
    assert!(again.get("actor").is_none(), "{again}");
    let mut original: Value = serde_json::from_str(&raw).expect("json");
    if let Some(o) = original.as_object_mut() {
        o.remove("actor");
    }
    assert_eq!(again, original);
    assert!(matches!(
        cmd,
        PackageCommand::Install { ref path, .. } if path == "/Users/someone/dev/acme-reader"
    ));
    assert_eq!(cmd.request_id(), "p-2");
    assert_eq!(cmd.kind(), "package.install");
}

#[test]
fn an_enable_without_a_grant_keeps_the_grants_it_has() {
    let cmd: PackageCommand =
        serde_json::from_str(r#"{"type":"package.enable","request_id":"x","package_id":"a/b"}"#)
            .expect("decode");
    assert!(matches!(cmd, PackageCommand::Enable { ref grant, .. } if grant.is_empty()));
    let list: PackageCommand =
        serde_json::from_str(r#"{"type":"package.list","request_id":"x"}"#).expect("decode");
    assert!(matches!(
        list,
        PackageCommand::List {
            after: None,
            limit: None,
            ..
        }
    ));
}

#[test]
fn acks_round_trip_and_absent_stays_absent() {
    for name in [
        "package-list-ack.json",
        "package-list-last-ack.json",
        "package-install-ack.json",
        "package-enable-ack.json",
        "package-uninstall-ack.json",
    ] {
        let frame: ServerFrame = serde_json::from_str(&text(name)).expect("decode");
        let again = serde_json::to_value(&frame).expect("encode");
        let original: Value = serde_json::from_str(&text(name)).expect("json");
        assert_eq!(again, original, "{name}");
    }
    let page = ack("package-list-ack.json").packages.expect("page");
    assert_eq!(page.items.len(), 2);
    assert_eq!(page.next_after.as_deref(), Some("acme/beta"));
    assert_eq!(page.items[1].state, PackageState::PendingApproval);
    assert_eq!(page.items[1].pending_version.as_deref(), Some("0.4.0"));
    assert!(page.items[0].pending_version.is_none());
    assert_eq!(page.items[0].package_type.as_deref(), Some("provider"));
    assert_eq!(page.items[0].provider_name.as_deref(), Some("alpha"));
    assert_eq!(page.items[0].needs_account, Some(false));
    assert!(page.items[1].provider_name.is_none());
    assert!(
        ack("package-list-last-ack.json")
            .packages
            .expect("page")
            .next_after
            .is_none()
    );
    let removed = ack("package-uninstall-ack.json");
    assert_eq!(removed.package_removed.as_deref(), Some("acme/reader"));
    assert!(removed.package.is_none() && removed.packages.is_none());
}

#[test]
fn no_reply_names_a_path() {
    // The only path on this wire is the one the client sends; nothing the daemon answers carries one.
    for name in [
        "package-list-ack.json",
        "package-install-ack.json",
        "package-enable-ack.json",
        "package-errors.json",
    ] {
        assert!(!text(name).contains("/Users"), "{name}");
    }
}

#[test]
fn a_newer_daemon_decodes_to_an_unknown_state() {
    let future = package("package-future-ack.json");
    assert_eq!(future.state, PackageState::Unknown);
    assert_eq!(future.id, "acme/reader");
}

#[test]
fn error_codes_are_the_published_ones_in_order() {
    let frames: Vec<ServerFrame> =
        serde_json::from_str(&text("package-errors.json")).expect("decode");
    let codes: Vec<String> = frames
        .into_iter()
        .map(|f| match f {
            ServerFrame::Reply(Reply::Error { error, .. }) => error.code,
            other => panic!("error expected, got {other:?}"),
        })
        .collect();
    assert_eq!(
        codes,
        [
            package_error::UNKNOWN,
            package_error::INVALID_ID,
            package_error::INSTALL_DISABLED,
            package_error::CHANNEL_NOT_ALLOWED,
            package_error::RESERVED_PUBLISHER,
            package_error::ALREADY_INSTALLED,
            package_error::SOURCE_INVALID,
            package_error::MANIFEST_INVALID,
            package_error::HASH_MISMATCH,
            package_error::TOO_LARGE,
            package_error::INVALID_TRANSITION,
            package_error::GRANT_REQUIRED,
            package_error::CONFLICT,
            package_error::UNAVAILABLE,
        ]
    );
}

#[test]
fn an_old_daemon_says_unknown_command_type() {
    match serde_json::from_str(&text("package-old-daemon-unknown-type.json")).expect("decode") {
        ServerFrame::Reply(Reply::Error { error, .. }) => {
            assert_eq!(error.message, UNKNOWN_COMMAND_TYPE);
        }
        other => panic!("error expected, got {other:?}"),
    }
}

#[test]
fn an_integer_tag_does_not_decode_as_a_package_command() {
    let r: Result<PackageCommand, _> =
        serde_json::from_str(r#"{"type":1,"request_id":"x","package_id":"a/b"}"#);
    assert!(r.is_err());
}

#[test]
fn the_page_cap_is_the_published_one() {
    assert_eq!(PACKAGE_LIST_MAX_LIMIT, 50);
}
