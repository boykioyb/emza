//! Shared by the integration tests: the saved schema (0.173.0) and a fake `codex app-server`
//! that replays a fixture script against the real adapter in memory.
//!
//! Data kind of everything here: **PROVISIONAL-mock**. The fixtures are schema-valid
//! (`fixtures/validate.py` checks them against the full schema) but nobody ran a real CLI with an
//! account; the framing and the logged-out replies of five methods are the only things seen on
//! a real binary (P03 on 0.167.0, again on the pin 0.173.0).
#![allow(dead_code, clippy::expect_used, clippy::panic)]

use emza_providers_codex::adapter::{Action, Adapter};
use emza_sdk::{HostCommand, ProviderEvent};
use serde_json::Value;
use std::collections::VecDeque;
use std::path::PathBuf;

pub const SCHEMA_VERSION: &str = "0.173.0";

pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

pub fn schema_path(rel: &str) -> PathBuf {
    fixtures_dir().join("schema").join(SCHEMA_VERSION).join(rel)
}

pub fn read_json(path: &std::path::Path) -> Value {
    let text = std::fs::read_to_string(path).expect("read fixture");
    serde_json::from_str(&text).expect("fixture is JSON")
}

pub fn schema(rel: &str) -> Value {
    read_json(&schema_path(rel))
}

/// File of the params schema for each allowlisted request.
pub fn params_schema_file(method: &str) -> Option<&'static str> {
    Some(match method {
        "initialize" => "v1/InitializeParams.json",
        "account/read" => "v2/GetAccountParams.json",
        "account/rateLimits/read" => "v2/NullableGetAccountRateLimitsParams.json",
        "model/list" => "v2/ModelListParams.json",
        "modelProvider/capabilities/read" => "v2/ModelProviderCapabilitiesReadParams.json",
        "thread/start" => "v2/ThreadStartParams.json",
        "turn/start" => "v2/TurnStartParams.json",
        "turn/interrupt" => "v2/TurnInterruptParams.json",
        _ => return None,
    })
}

/// `(required, known property names, additional allowed)` of the params object of `method`.
pub fn params_shape(method: &str) -> (Vec<String>, Vec<String>, bool) {
    if method == "thread/resume" {
        // Too large to keep whole; `extract.json` has the top level of it.
        let extract = schema("extract.json");
        let p = &extract["ThreadResumeParams"];
        return (strings(&p["required"]), strings(&p["properties"]), false);
    }
    let file = params_schema_file(method).expect("a method with a saved params schema");
    let mut root = schema(file);
    if method == "account/rateLimits/read" {
        root = root["definitions"]["GetAccountRateLimitsParams"].clone();
    }
    let required = strings(&root["required"]);
    let props = root["properties"]
        .as_object()
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    let additional = root["additionalProperties"] == Value::Bool(true);
    (required, props, additional)
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// Top-level check of a request's params against the saved schema: an object, every required
/// member present, no member the schema does not know. (`fixtures/validate.py` does the full
/// JSON Schema check on the same lines.)
pub fn check_params(method: &str, params: &Value) {
    let (required, known, additional) = params_shape(method);
    let object = params
        .as_object()
        .unwrap_or_else(|| panic!("{method}: params is not an object"));
    for name in &required {
        assert!(
            object.contains_key(name),
            "{method}: missing required `{name}`"
        );
    }
    if !additional {
        for name in object.keys() {
            assert!(
                known.contains(name),
                "{method}: `{name}` is not in the schema"
            );
        }
    }
}

pub struct Fake {
    pub adapter: Adapter,
    steps: VecDeque<Value>,
    pub events: Vec<ProviderEvent>,
    /// Every line the adapter wrote to the CLI, parsed.
    pub sent: Vec<Value>,
    pub diags: Vec<&'static str>,
    pub now: u64,
    dumped: usize,
}

impl Fake {
    /// Loads `fixtures/replay/<name>.jsonl` and starts the adapter; the handshake steps run at
    /// once.
    pub fn new(name: &str) -> Self {
        let path = fixtures_dir().join("replay").join(format!("{name}.jsonl"));
        let text = std::fs::read_to_string(path).expect("replay fixture");
        let steps = text
            .lines()
            .map(|l| serde_json::from_str(l).expect("step is JSON"))
            .collect();
        let (adapter, first) = Adapter::start(0);
        let mut fake = Fake {
            adapter,
            steps,
            events: Vec::new(),
            sent: Vec::new(),
            diags: Vec::new(),
            now: 0,
            dumped: 0,
        };
        fake.process(first);
        fake
    }

    pub fn command(&mut self, command: HostCommand) {
        self.now += 10;
        let actions = self.adapter.on_command(command, self.now);
        self.process(actions);
    }

    pub fn line(&mut self, line: &str) {
        self.now += 10;
        let actions = self.adapter.on_line(line, self.now);
        self.process(actions);
    }

    pub fn take_events(&mut self) -> Vec<ProviderEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn finished(&self) -> bool {
        self.steps.is_empty()
    }

    fn process(&mut self, actions: Vec<Action>) {
        let mut work: VecDeque<Action> = actions.into();
        while let Some(action) = work.pop_front() {
            match action {
                Action::Emit(event) => self.events.push(event),
                Action::Diag(text) => self.diags.push(text),
                Action::CloseCodex => {}
                Action::Send(line) => {
                    let message: Value =
                        serde_json::from_str(line.as_str()).expect("sent line is JSON");
                    assert!(
                        message.get("jsonrpc").is_none(),
                        "the wire has no jsonrpc member"
                    );
                    self.sent.push(message.clone());
                    let Some(method) = message["method"].as_str() else {
                        // A reply to a request of the CLI: recorded, nothing to answer.
                        continue;
                    };
                    let step = self
                        .steps
                        .pop_front()
                        .unwrap_or_else(|| panic!("unexpected `{method}`: the script is over"));
                    assert_eq!(step["expect"], method, "the next step of the script");
                    if message.get("id").is_none() {
                        assert_eq!(method, "initialized");
                        continue;
                    }
                    check_params(method, &message["params"]);
                    let id = message["id"].clone();
                    let reply = if let Some(result) = step.get("result") {
                        serde_json::json!({"id": id, "result": result})
                    } else {
                        serde_json::json!({"id": id, "error": step["error"]})
                    };
                    let mut lines = vec![reply.to_string()];
                    for item in step["then"].as_array().into_iter().flatten() {
                        lines.push(match item {
                            Value::String(raw) => raw.clone(),
                            other => other.to_string(),
                        });
                    }
                    for l in lines {
                        self.now += 1;
                        work.extend(self.adapter.on_line(&l, self.now));
                    }
                }
            }
        }
        if let Ok(path) = std::env::var("EMZA_DUMP_SENT") {
            use std::io::Write;
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .expect("dump file");
            for message in &self.sent[self.dumped..] {
                let _ = file.write_all(format!("{message}\n").as_bytes());
            }
            self.dumped = self.sent.len();
        }
    }
}
