//! Frames on the socket. Client → server: a [`emza_protocol::Command`] or a [`ThreadCommand`]
//! (flat JSON, dotted `type`). Server → client: an `EventEnvelope` (has `event_id`), or an
//! `ack` / `error` frame carrying the `request_id` of the command it answers.

use emza_protocol::{
    AckResult, Command, ErrorBody, Reply, ServerFrame, UNKNOWN_COMMAND_TYPE, error_code,
};
use serde_json::Value;

pub use emza_protocol::{
    AccountCommand, LeaderCommand, PackageCommand, SettingsCommand, SystemCommand, ThreadCommand,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Run(Command),
    Thread(ThreadCommand),
    System(SystemCommand),
    Settings(SettingsCommand),
    Package(PackageCommand),
    Account(AccountCommand),
    Leader(LeaderCommand),
}

impl Request {
    pub fn request_id(&self) -> &str {
        match self {
            Request::Run(Command::RunStart { request_id, .. })
            | Request::Run(Command::RunInterrupt { request_id, .. })
            | Request::Run(Command::RunSubscribe { request_id, .. })
            | Request::Thread(ThreadCommand::List { request_id, .. })
            | Request::Thread(ThreadCommand::Create { request_id, .. })
            | Request::Thread(ThreadCommand::History { request_id, .. })
            | Request::Thread(ThreadCommand::GroupList { request_id, .. })
            | Request::Thread(ThreadCommand::GroupCreate { request_id, .. })
            | Request::Thread(ThreadCommand::ProjectList { request_id, .. })
            | Request::Thread(ThreadCommand::ProjectCreate { request_id, .. })
            | Request::Thread(ThreadCommand::ProjectRename { request_id, .. })
            | Request::Thread(ThreadCommand::AttachmentLimits { request_id })
            | Request::Thread(ThreadCommand::AttachmentBegin { request_id, .. })
            | Request::Thread(ThreadCommand::AttachmentChunk { request_id, .. })
            | Request::Thread(ThreadCommand::AttachmentFinish { request_id, .. })
            | Request::Thread(ThreadCommand::AttachmentCancel { request_id, .. })
            | Request::System(SystemCommand::Health { request_id }) => request_id,
            Request::Settings(command) => command.request_id(),
            Request::Package(command) => command.request_id(),
            Request::Account(command) => command.request_id(),
            Request::Leader(command) => command.request_id(),
        }
    }

    /// Command name for logs (never the payload).
    pub fn kind(&self) -> &'static str {
        match self {
            Request::Run(Command::RunStart { .. }) => "run.start",
            Request::Run(Command::RunInterrupt { .. }) => "run.interrupt",
            Request::Run(Command::RunSubscribe { .. }) => "run.subscribe",
            Request::Thread(ThreadCommand::List { .. }) => "thread.list",
            Request::Thread(ThreadCommand::Create { .. }) => "thread.create",
            Request::Thread(ThreadCommand::History { .. }) => "thread.history",
            Request::Thread(ThreadCommand::GroupList { .. }) => "group.list",
            Request::Thread(ThreadCommand::GroupCreate { .. }) => "group.create",
            Request::Thread(ThreadCommand::ProjectList { .. }) => "project.list",
            Request::Thread(ThreadCommand::ProjectCreate { .. }) => "project.create",
            Request::Thread(ThreadCommand::ProjectRename { .. }) => "project.rename",
            Request::Thread(ThreadCommand::AttachmentLimits { .. }) => "attachment.limits",
            Request::Thread(ThreadCommand::AttachmentBegin { .. }) => "attachment.begin",
            Request::Thread(ThreadCommand::AttachmentChunk { .. }) => "attachment.chunk",
            Request::Thread(ThreadCommand::AttachmentFinish { .. }) => "attachment.finish",
            Request::Thread(ThreadCommand::AttachmentCancel { .. }) => "attachment.cancel",
            Request::System(SystemCommand::Health { .. }) => "system.health",
            Request::Settings(command) => command.kind(),
            Request::Package(command) => command.kind(),
            Request::Account(command) => command.kind(),
            Request::Leader(command) => command.kind(),
        }
    }
}

fn err(code: &str, message: &str) -> ErrorBody {
    ErrorBody {
        code: code.to_owned(),
        message: message.to_owned(),
        retryable: false,
    }
}

/// Parses one frame. On failure returns the request id when it could be read, plus the error.
pub fn parse_request(line: &[u8]) -> Result<Request, (Option<String>, ErrorBody)> {
    let v: Value = serde_json::from_slice(line).map_err(|_| {
        (
            None,
            err(error_code::INVALID_REQUEST, "frame is not valid JSON"),
        )
    })?;
    let rid = v
        .get("request_id")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let ty = v.get("type").and_then(Value::as_str).unwrap_or("");
    let bad = |m: &str| (rid.clone(), err(error_code::INVALID_REQUEST, m));
    if ty.starts_with("thread.") {
        serde_json::from_value(v.clone())
            .map(Request::Thread)
            .map_err(|_| bad("malformed thread command"))
    } else if ty.starts_with("group.")
        || ty.starts_with("project.")
        || ty.starts_with("attachment.")
    {
        // Same enum as `thread.*`. A `group.`, `project.` or `attachment.` type it does not know is as unknown as
        // any other (what the client reads as "this daemon is too old" is exactly that sentence),
        // but a known one with a bad body is malformed, not unknown.
        serde_json::from_value(v.clone())
            .map(Request::Thread)
            .map_err(|_| match ty {
                "group.list" | "group.create" => bad("malformed group command"),
                "project.list" | "project.create" | "project.rename" => {
                    bad("malformed project command")
                }
                "attachment.limits" | "attachment.begin" | "attachment.chunk"
                | "attachment.finish" | "attachment.cancel" => bad("malformed attachment command"),
                _ => bad(UNKNOWN_COMMAND_TYPE),
            })
    } else if ty.starts_with("system.") {
        serde_json::from_value(v.clone())
            .map(Request::System)
            .map_err(|_| match ty {
                "system.health" => bad("malformed system command"),
                _ => bad(UNKNOWN_COMMAND_TYPE),
            })
    } else if ty.starts_with("settings.") {
        serde_json::from_value(v.clone())
            .map(Request::Settings)
            .map_err(|_| match ty {
                "settings.get_effective" | "settings.set" | "settings.reset" => {
                    bad("malformed settings command")
                }
                _ => bad(UNKNOWN_COMMAND_TYPE),
            })
    } else if ty.starts_with("package.") {
        serde_json::from_value(v.clone())
            .map(Request::Package)
            .map_err(|_| match ty {
                "package.list" | "package.install" | "package.enable" | "package.disable"
                | "package.uninstall" => bad("malformed package command"),
                _ => bad(UNKNOWN_COMMAND_TYPE),
            })
    } else if ty.starts_with("account.") {
        serde_json::from_value(v.clone())
            .map(Request::Account)
            .map_err(|_| match ty {
                "account.list" | "account.create" | "account.check" | "account.remove"
                | "account.models" => bad("malformed account command"),
                _ => bad(UNKNOWN_COMMAND_TYPE),
            })
    } else if ty.starts_with("leader.") {
        serde_json::from_value(v.clone())
            .map(Request::Leader)
            .map_err(|_| match ty {
                "leader.get" | "leader.set" => bad("malformed leader command"),
                _ => bad(UNKNOWN_COMMAND_TYPE),
            })
    } else if ty.starts_with("run.") {
        serde_json::from_value(v.clone())
            .map(Request::Run)
            .map_err(|_| bad("malformed run command"))
    } else {
        Err(bad(UNKNOWN_COMMAND_TYPE))
    }
}

pub fn ack(request_id: &str, result: AckResult) -> ServerFrame {
    ServerFrame::Reply(Reply::Ack {
        request_id: request_id.to_owned(),
        result,
    })
}

pub fn error_frame(request_id: Option<&str>, e: &ErrorBody) -> ServerFrame {
    ServerFrame::Reply(Reply::Error {
        request_id: request_id.map(str::to_owned),
        error: e.clone(),
    })
}

pub fn frame_too_large(max: usize) -> ErrorBody {
    err(
        error_code::INVALID_REQUEST,
        &format!("frame exceeds {max} bytes; closing connection"),
    )
}
