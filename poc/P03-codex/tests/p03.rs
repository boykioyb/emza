use emza_p03_codex::{Error, Status, Stream, reply, resume, resumed};
use serde_json::{Value, json};

const RECORDED: &str = include_str!("../fixtures/recorded-no-account.jsonl");
const STREAM: &str = include_str!("../fixtures/mock-stream-interrupt.jsonl");
const RESUME: &str = include_str!("../fixtures/mock-resume.jsonl");

fn trace(fixture: &str) -> Vec<Value> {
    fixture
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn running_stream() -> Stream {
    let events = trace(STREAM);
    Stream::start(&events[0]["receive"].to_string()).unwrap()
}

#[test]
fn parses_recorded_initialize_and_logged_out_reply() {
    let lines: Vec<_> = RECORDED.lines().collect();
    let init = reply(1, lines[0]).unwrap();
    assert_eq!(init.as_object().unwrap().len(), 4);
    assert!(init.get("protocolVersion").is_none());
    assert!(init.get("capabilities").is_none());
    let account = reply(2, lines[1]).unwrap();
    assert_eq!(
        account,
        json!({"account": null, "requiresOpenaiAuth": true})
    );
    assert_eq!(reply(3, lines[2]), Err(Error::AuthRequired));
}

#[test]
fn reconstructs_deltas_and_waits_for_interrupt_completion() {
    let events = trace(STREAM);
    let mut stream = running_stream();
    for event in &events[1..=2] {
        stream.apply(&event["receive"].to_string()).unwrap();
    }
    assert_eq!(stream.text("item-fixture"), Some("Xin chào"));
    assert_eq!(stream.interrupt(10).unwrap(), events[3]["send"]);
    assert_eq!(
        reply(10, &events[4]["receive"].to_string()).unwrap(),
        json!({})
    );
    assert_eq!(stream.status(), Status::InProgress);

    stream.apply(&events[5]["receive"].to_string()).unwrap();
    assert_eq!(stream.status(), Status::Interrupted);
    assert_eq!(stream.interrupt(11), Err(Error::AlreadyFinished));
    assert_eq!(
        stream.apply(&events[2]["receive"].to_string()),
        Err(Error::AlreadyFinished)
    );
}

#[test]
fn resumes_with_same_thread_and_restored_turn() {
    let frames = trace(RESUME);
    assert_eq!(resume(20, "thread-fixture"), frames[0]["send"]);
    let response = frames[1]["receive"].to_string();
    let thread = resumed(20, "thread-fixture", &response).unwrap();
    assert_eq!(thread.id, "thread-fixture");
    assert_eq!(thread.turns.len(), 1);
    assert_eq!(thread.turns[0].id, "turn-fixture");
    assert_eq!(thread.turns[0].status, Status::Interrupted);
    assert!(matches!(
        resumed(20, "wrong-thread", &response),
        Err(Error::MismatchedReply)
    ));
    assert!(matches!(
        resumed(21, "thread-fixture", &response),
        Err(Error::MismatchedReply)
    ));
}

#[test]
fn rejects_cross_turn_and_nonterminal_notifications_without_mutating_state() {
    let mut stream = running_stream();
    let frames = trace(STREAM);
    for (field, value) in [("threadId", "other-thread"), ("turnId", "other-turn")] {
        let mut wrong = frames[1]["receive"].clone();
        wrong["params"][field] = json!(value);
        assert_eq!(stream.apply(&wrong.to_string()), Err(Error::MismatchedTurn));
        assert_eq!(stream.text("item-fixture"), None);
    }
    let mut incomplete = frames[5]["receive"].clone();
    incomplete["params"]["turn"]["status"] = json!("inProgress");
    assert_eq!(
        stream.apply(&incomplete.to_string()),
        Err(Error::InvalidStatus)
    );
    assert_eq!(stream.status(), Status::InProgress);
    stream
        .apply(r#"{"method":"future/event","params":{}}"#)
        .unwrap();
    assert_eq!(stream.status(), Status::InProgress);
}

#[test]
fn bounds_stream_bytes_and_item_count() {
    let mut stream = running_stream();
    let mut event = trace(STREAM)[1]["receive"].clone();
    event["params"]["delta"] = json!("x".repeat(700 * 1024));
    let delta = event.to_string();
    stream.apply(&delta).unwrap();
    assert_eq!(stream.apply(&delta), Err(Error::StreamLimit));
    assert_eq!(stream.text("item-fixture").unwrap().len(), 700 * 1024);

    let mut stream = running_stream();
    event["params"]["delta"] = json!("");
    for index in 0..128 {
        event["params"]["itemId"] = json!(format!("item-{index}"));
        stream.apply(&event.to_string()).unwrap();
    }
    event["params"]["itemId"] = json!("overflow");
    assert_eq!(stream.apply(&event.to_string()), Err(Error::StreamLimit));
}

#[test]
fn rejects_malformed_frames_and_drops_unknown_rpc_message_text() {
    let oversized = " ".repeat(1024 * 1024 + 1);
    assert_eq!(reply(1, &oversized), Err(Error::FrameTooLarge));
    assert_eq!(reply(1, "broken"), Err(Error::InvalidFrame));
    assert_eq!(reply(1, "[]"), Err(Error::InvalidFrame));
    assert_eq!(
        reply(1, r#"{"id":1,"result":{},"error":{}}"#),
        Err(Error::InvalidFrame)
    );
    assert_eq!(
        reply(
            1,
            r#"{"id":1,"error":{"code":-32600,"message":"different error"}}"#
        ),
        Err(Error::Rpc(-32600))
    );
}

#[test]
fn reads_recorded_provider_capabilities() {
    let result = emza_p03_codex::capabilities(5, RECORDED.lines().skip(3)).unwrap();
    assert!(result.image_generation);
    assert!(result.web_search);
}

#[test]
fn reads_capability_reply_after_interleaved_notification() {
    use emza_p03_codex::{ProviderCapabilities, capabilities, capabilities_request};

    let fixture = trace(include_str!("../fixtures/mock-capabilities.jsonl"));
    assert_eq!(capabilities_request(5), fixture[0]["send"]);

    let notification = fixture[1]["receive"].to_string();
    let response = fixture[2]["receive"].to_string();
    assert_eq!(
        capabilities(5, [notification.as_str()]),
        Err(Error::MissingReply)
    );
    assert_eq!(
        capabilities(5, [notification.as_str(), response.as_str()]).unwrap(),
        ProviderCapabilities {
            image_generation: false,
            web_search: true,
        }
    );
    assert_eq!(
        capabilities(6, [notification.as_str(), response.as_str()]),
        Err(Error::MismatchedReply)
    );
}
