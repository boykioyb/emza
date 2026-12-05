//! Contract 13: `system.health` (R2-10, ADR-0019). A new command and a new optional field of the
//! ack, so every frame from before decodes and re-encodes unchanged. Fixtures are shared with the
//! client and the supervisor.
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns

use emza_protocol::{
    AckResult, HEALTH_MAX_BYTES, Health, HealthPhase, ProviderHealth, ProviderSessionHealth, Reply,
    ServerFrame, SystemCommand, UNKNOWN_COMMAND_TYPE,
};
use std::path::PathBuf;

fn text(name: &str) -> String {
    std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name),
    )
    .expect("read fixture")
}

fn health(name: &str) -> Health {
    match serde_json::from_str(&text(name)).expect("decode") {
        ServerFrame::Reply(Reply::Ack {
            result:
                AckResult {
                    health: Some(health),
                    ..
                },
            ..
        }) => health,
        other => panic!("ack with health expected, got {other:?}"),
    }
}

#[test]
fn the_request_round_trips_to_the_same_json() {
    let raw = text("system-health-request.json");
    let cmd: SystemCommand = serde_json::from_str(&raw).expect("decode");
    assert_eq!(
        cmd,
        SystemCommand::Health {
            request_id: "h-1".into()
        }
    );
    let again = serde_json::to_value(&cmd).expect("encode");
    let original: serde_json::Value = serde_json::from_str(&raw).expect("json");
    assert_eq!(again, original);
}

#[test]
fn acks_round_trip_and_unknown_is_absent_not_zero() {
    for name in [
        "system-health-ack.json",
        "system-health-starting-ack.json",
        "system-health-draining-ack.json",
    ] {
        let frame: ServerFrame = serde_json::from_str(&text(name)).expect("decode");
        let again = serde_json::to_value(&frame).expect("encode");
        let original: serde_json::Value = serde_json::from_str(&text(name)).expect("json");
        assert_eq!(again, original, "{name}");
    }
    let ready = health("system-health-ack.json");
    assert_eq!(
        (ready.phase, ready.provider, ready.admitting),
        (HealthPhase::Ready, ProviderHealth::Up, true)
    );
    assert_eq!(ready.schema_version, Some(5));
    let starting = health("system-health-starting-ack.json");
    assert_eq!(starting.phase, HealthPhase::Starting);
    assert_eq!(starting.provider, ProviderHealth::Unknown);
    assert_eq!(
        (
            starting.schema_version,
            starting.queue_depth,
            starting.queue_capacity,
            starting.last_tick_age_ms
        ),
        (None, None, None, None)
    );
    assert_eq!(
        health("system-health-draining-ack.json").provider,
        ProviderHealth::Down
    );
}

#[test]
fn a_newer_daemon_still_decodes_with_unknown_values_and_extra_fields_ignored() {
    let future = health("system-health-future-ack.json");
    assert_eq!(future.phase, HealthPhase::Unknown);
    assert_eq!(future.provider, ProviderHealth::Unknown);
    assert_eq!(future.queue_capacity, Some(64));
}

#[test]
fn an_old_daemon_answers_with_the_unknown_command_sentence() {
    match serde_json::from_str(&text("system-health-old-daemon-unknown-type.json")).expect("decode")
    {
        ServerFrame::Reply(Reply::Error { error, .. }) => {
            assert_eq!(
                (error.code.as_str(), error.message.as_str()),
                ("invalid_request", UNKNOWN_COMMAND_TYPE)
            );
        }
        other => panic!("error expected, got {other:?}"),
    }
}

#[test]
fn the_reply_stays_below_its_limit_with_every_number_at_its_largest() {
    let worst = Health {
        protocol: "emza.v1".into(),
        daemon_version: "9".repeat(200),
        schema_version: Some(u32::MAX),
        phase: HealthPhase::Draining,
        admitting: false,
        provider: ProviderHealth::Down,
        queue_depth: Some(u32::MAX),
        queue_capacity: Some(u32::MAX),
        last_tick_age_ms: Some(u64::MAX),
        provider_sessions: vec![
            ProviderSessionHealth {
                id: "s-4".to_owned(),
                status: Some(ProviderHealth::Down),
                alive: true,
                active_runs: 1,
                queued_runs: u32::MAX,
            };
            4
        ],
        provider_sessions_omitted: 0,
        uptime_ms: u64::MAX,
    };
    let body = serde_json::to_vec(&worst).expect("encode");
    assert!(body.len() <= HEALTH_MAX_BYTES, "{} bytes", body.len());
    let frame = serde_json::to_vec(&ServerFrame::Reply(Reply::Ack {
        request_id: "q".repeat(64),
        result: AckResult {
            health: Some(worst),
            ..AckResult::default()
        },
    }))
    .expect("encode");
    assert!(
        frame.len() <= HEALTH_MAX_BYTES + 200,
        "{} bytes",
        frame.len()
    );
}
