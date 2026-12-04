//! Contract 14: `settings.*` (R2-22, ADR-0011). A new command family and a new optional field of the ack, so every
//! frame from before decodes and re-encodes unchanged. Fixtures are shared with the client.
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns

use emza_protocol::{
    AckResult, ApplyState, LayerOutcome, Reply, ServerFrame, SettingReason, SettingResult,
    SettingsCommand, SourceKind, UNKNOWN_COMMAND_TYPE, setting_error,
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

fn setting(name: &str) -> SettingResult {
    match serde_json::from_str(&text(name)).expect("decode") {
        ServerFrame::Reply(Reply::Ack {
            result:
                AckResult {
                    setting: Some(setting),
                    ..
                },
            ..
        }) => setting,
        other => panic!("ack with setting expected, got {other:?}"),
    }
}

#[test]
fn requests_round_trip_to_the_same_json() {
    for name in [
        "settings-get-effective-request.json",
        "settings-reset-request.json",
    ] {
        let cmd: SettingsCommand = serde_json::from_str(&text(name)).expect("decode");
        let again = serde_json::to_value(&cmd).expect("encode");
        let original: Value = serde_json::from_str(&text(name)).expect("json");
        // `reset` without `chain` is read as an empty chain and written back with it: the default is explicit.
        let mut original = original;
        if let Some(o) = original.as_object_mut() {
            o.entry("chain").or_insert_with(|| Value::Array(vec![]));
        }
        assert_eq!(again, original, "{name}");
    }
}

#[test]
fn an_actor_in_a_request_is_ignored_and_never_written_back() {
    let raw = text("settings-set-request.json");
    let cmd: SettingsCommand = serde_json::from_str(&raw).expect("decode");
    let again = serde_json::to_value(&cmd).expect("encode");
    assert!(again.get("actor").is_none(), "{again}");
    let mut original: Value = serde_json::from_str(&raw).expect("json");
    if let Some(o) = original.as_object_mut() {
        o.remove("actor");
    }
    assert_eq!(again, original);
    assert!(matches!(
        cmd,
        SettingsCommand::Set { ref key, .. } if key == "emza.core.locale"
    ));
    assert_eq!(cmd.request_id(), "s-2");
    assert_eq!(cmd.kind(), "settings.set");
}

#[test]
fn acks_round_trip_and_absent_stays_absent() {
    for name in [
        "settings-get-effective-ack.json",
        "settings-set-ack.json",
        "settings-reset-ack.json",
        "settings-secret-ack.json",
    ] {
        let frame: ServerFrame = serde_json::from_str(&text(name)).expect("decode");
        let again = serde_json::to_value(&frame).expect("encode");
        let original: Value = serde_json::from_str(&text(name)).expect("json");
        assert_eq!(again, original, "{name}");
    }
    let read = setting("settings-get-effective-ack.json");
    assert_eq!(read.source.kind, SourceKind::Default);
    assert_eq!((read.version, read.changed, read.apply), (None, None, None));
    let set = setting("settings-set-ack.json");
    assert_eq!(
        (set.version, set.changed, set.apply),
        (Some(1), Some(true), Some(ApplyState::Applied))
    );
}

#[test]
fn a_secret_ack_carries_no_value() {
    let secret = setting("settings-secret-ack.json");
    assert!(secret.redacted);
    assert!(secret.value.is_none());
    assert_eq!(secret.apply, Some(ApplyState::NotApplied));
    assert!(!text("settings-secret-ack.json").contains("\"value\""));
}

#[test]
fn a_newer_daemon_decodes_to_unknown_variants() {
    let future = setting("settings-future-ack.json");
    assert_eq!(future.source.kind, SourceKind::Unknown);
    assert_eq!(future.reason, SettingReason::Unknown);
    assert_eq!(future.layers[0].outcome, LayerOutcome::Unknown);
    assert_eq!(future.apply, Some(ApplyState::Unknown));
}

#[test]
fn error_codes_are_the_published_ones_in_order() {
    let frames: Vec<ServerFrame> =
        serde_json::from_str(&text("settings-errors.json")).expect("decode");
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
            setting_error::UNKNOWN,
            setting_error::SCOPE_NOT_ALLOWED,
            setting_error::INVALID_CHAIN,
            setting_error::INVALID_VALUE,
            setting_error::WIDENING_DENIED,
            setting_error::LOCKED,
            setting_error::CONFLICT,
            setting_error::INTERNAL,
        ]
    );
}

#[test]
fn an_old_daemon_says_unknown_command_type() {
    match serde_json::from_str(&text("settings-old-daemon-unknown-type.json")).expect("decode") {
        ServerFrame::Reply(Reply::Error { error, .. }) => {
            assert_eq!(error.message, UNKNOWN_COMMAND_TYPE);
        }
        other => panic!("error expected, got {other:?}"),
    }
}

#[test]
fn an_integer_tag_does_not_decode_as_a_settings_command() {
    let r: Result<SettingsCommand, _> =
        serde_json::from_str(r#"{"type":1,"request_id":"x","key":"k"}"#);
    assert!(r.is_err());
}
