//! Contract 16: `account.*` and `leader.*` (M3-T11, ADR-0031/0032). New command families and optional ack fields,
//! so every frame from before decodes and re-encodes unchanged. Fixtures are shared with the client.
#![allow(clippy::expect_used, clippy::panic)]

use emza_protocol::{
    AccountCommand, AccountMode, AccountStatus, LeaderCommand, Reply, ServerFrame,
    UNKNOWN_COMMAND_TYPE, account_error, leader_error,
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

fn json(name: &str) -> Value {
    serde_json::from_str(&text(name)).expect("json")
}

fn frame(name: &str) -> ServerFrame {
    serde_json::from_str(&text(name)).expect("decode frame")
}

fn round_trip_frame(name: &str) {
    let frame = frame(name);
    let again = serde_json::to_value(&frame).expect("encode");
    assert_eq!(again, json(name), "{name}");
}

#[test]
fn account_requests_round_trip_to_the_same_json() {
    for name in [
        "account-list-request.json",
        "account-check-request.json",
        "account-remove-request.json",
        "account-models-request.json",
    ] {
        let cmd: AccountCommand = serde_json::from_str(&text(name)).expect("decode");
        assert_eq!(
            serde_json::to_value(&cmd).expect("encode"),
            json(name),
            "{name}"
        );
    }
    let create: AccountCommand =
        serde_json::from_str(&text("account-create-request.json")).expect("decode create");
    let encoded = serde_json::to_value(&create).expect("encode create");
    assert!(encoded.get("actor").is_none(), "{encoded}");
    let mut original = json("account-create-request.json");
    original.as_object_mut().expect("object").remove("actor");
    assert_eq!(encoded, original);
    assert_eq!(create.request_id(), "a-2");
    assert_eq!(create.kind(), "account.create");
}

#[test]
fn leader_requests_round_trip_and_ignore_actor() {
    let get: LeaderCommand =
        serde_json::from_str(&text("leader-get-request.json")).expect("decode get");
    assert_eq!(
        serde_json::to_value(&get).expect("encode"),
        json("leader-get-request.json")
    );
    let set: LeaderCommand =
        serde_json::from_str(&text("leader-set-request.json")).expect("decode set");
    let encoded = serde_json::to_value(&set).expect("encode set");
    assert!(encoded.get("actor").is_none(), "{encoded}");
    let mut original = json("leader-set-request.json");
    original.as_object_mut().expect("object").remove("actor");
    assert_eq!(encoded, original);
    assert_eq!(set.request_id(), "l-2");
    assert_eq!(set.kind(), "leader.set");
}

#[test]
fn account_acks_round_trip_and_carry_no_paths_or_credentials() {
    for name in [
        "account-list-ack.json",
        "account-create-ack.json",
        "account-models-ack.json",
        "account-remove-ack.json",
    ] {
        round_trip_frame(name);
        let raw = text(name);
        for forbidden in ["profile_ref", "/Users/", "token", "api_key_secret"] {
            assert!(!raw.contains(forbidden), "{name} contains {forbidden}");
        }
    }
    let ServerFrame::Reply(Reply::Ack { result, .. }) = frame("account-list-ack.json") else {
        panic!("ack expected");
    };
    let page = result.accounts.expect("accounts");
    assert_eq!(page.items.len(), 2);
    assert_eq!(page.next_after.as_deref(), Some("acct-beta"));
    assert_eq!(page.items[0].status, AccountStatus::AuthRequired);
    assert_eq!(page.items[1].mode, AccountMode::Subscription);
    let ServerFrame::Reply(Reply::Ack { result, .. }) = frame("account-remove-ack.json") else {
        panic!("ack expected");
    };
    assert_eq!(result.account_removed.as_deref(), Some("acct-alpha"));
}

#[test]
fn leader_acks_round_trip_and_null_leader_is_distinct_from_missing_support() {
    for name in ["leader-get-empty-ack.json", "leader-set-ack.json"] {
        round_trip_frame(name);
    }
    let ServerFrame::Reply(Reply::Ack { result, .. }) = frame("leader-get-empty-ack.json") else {
        panic!("ack expected");
    };
    let answer = result.leader.expect("leader answer present");
    assert_eq!(answer.project_id, "p-1");
    assert!(answer.leader.is_none(), "explicit null inside the wrapper");

    let empty_ack: ServerFrame =
        serde_json::from_str(r#"{"type":"ack","request_id":"old"}"#).expect("old daemon ack");
    let ServerFrame::Reply(Reply::Ack { result, .. }) = empty_ack else {
        panic!("ack expected");
    };
    assert!(result.leader.is_none(), "old daemon has no wrapper at all");

    let ServerFrame::Reply(Reply::Ack { result, .. }) = frame("leader-set-ack.json") else {
        panic!("ack expected");
    };
    let leader = result.leader.and_then(|a| a.leader).expect("leader");
    assert_eq!(leader.bot.provider, "mock");
    assert_eq!(leader.bot.version, 1);
    assert!(leader.account_id.is_none());
}

#[test]
fn newer_account_values_decode_to_unknown() {
    let frame = frame("account-future-ack.json");
    let ServerFrame::Reply(Reply::Ack { result, .. }) = frame else {
        panic!("ack expected");
    };
    let account = result.account.expect("account");
    assert_eq!(account.mode, AccountMode::Unknown);
    assert_eq!(account.status, AccountStatus::Unknown);
}

#[test]
fn error_codes_are_the_published_ones_in_order() {
    let account_frames: Vec<ServerFrame> =
        serde_json::from_str(&text("account-errors.json")).expect("decode");
    let account_codes: Vec<String> = account_frames
        .into_iter()
        .map(|f| match f {
            ServerFrame::Reply(Reply::Error { error, .. }) => error.code,
            other => panic!("error expected, got {other:?}"),
        })
        .collect();
    assert_eq!(
        account_codes,
        [
            account_error::NOT_FOUND,
            account_error::INVALID,
            account_error::IN_USE,
            account_error::REQUIRED,
            account_error::CONFLICT,
            account_error::UNAVAILABLE,
        ]
    );

    let leader_frames: Vec<ServerFrame> =
        serde_json::from_str(&text("leader-errors.json")).expect("decode");
    let leader_codes: Vec<String> = leader_frames
        .into_iter()
        .map(|f| match f {
            ServerFrame::Reply(Reply::Error { error, .. }) => error.code,
            other => panic!("error expected, got {other:?}"),
        })
        .collect();
    assert_eq!(
        leader_codes,
        [
            leader_error::NOT_FOUND,
            leader_error::INVALID,
            leader_error::ACCOUNT_REQUIRED,
            leader_error::CONFLICT,
            leader_error::UNAVAILABLE,
            leader_error::NO_LEADER,
        ]
    );
}

#[test]
fn an_old_daemon_says_unknown_command_type() {
    for name in [
        "account-old-daemon-unknown-type.json",
        "leader-old-daemon-unknown-type.json",
    ] {
        match serde_json::from_str(&text(name)).expect("decode") {
            ServerFrame::Reply(Reply::Error { error, .. }) => {
                assert_eq!(error.message, UNKNOWN_COMMAND_TYPE);
            }
            other => panic!("error expected, got {other:?}"),
        }
    }
}

#[test]
fn integer_tags_do_not_decode_as_account_or_leader_commands() {
    assert!(serde_json::from_str::<AccountCommand>(r#"{"type":1,"request_id":"x"}"#).is_err());
    assert!(serde_json::from_str::<LeaderCommand>(r#"{"type":1,"request_id":"x"}"#).is_err());
}
