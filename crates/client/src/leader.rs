//! Calls of `leader.*` (M3-T20): read and edit the solo Leader of a project.

use crate::oneshot::{self, CallError};
use emza_protocol::{ErrorBody, LeaderAnswer, LeaderCommand};
use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

const REQUEST_ID: &str = "leader-call";

/// Why a leader call did not bring its answer back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaderError {
    /// Nobody accepts on the socket. Carries the I/O error kind, never a path.
    Unreachable(ErrorKind),
    /// The connection was made and nothing came back within the deadline.
    Timeout,
    /// The daemon closed the connection, sent an invalid frame, omitted `leader`, or echoed another project.
    Protocol,
    /// A daemon that predates `leader.*` ("unknown command type").
    Unsupported,
    /// The daemon answered with a typed error.
    Refused(ErrorBody),
}

fn map(error: CallError) -> LeaderError {
    match error {
        CallError::Unreachable(kind) => LeaderError::Unreachable(kind),
        CallError::Timeout => LeaderError::Timeout,
        CallError::Protocol => LeaderError::Protocol,
        CallError::Unsupported => LeaderError::Unsupported,
        CallError::Refused(body) => LeaderError::Refused(body),
    }
}

/// `leader.get`: the solo Leader of `project_id`, or explicit null inside the answer when there is none.
pub fn leader_get(
    socket: &Path,
    timeout: Duration,
    project_id: &str,
) -> Result<LeaderAnswer, LeaderError> {
    oneshot::call(
        socket,
        timeout,
        REQUEST_ID,
        serde_json::to_vec(&LeaderCommand::Get {
            request_id: REQUEST_ID.to_owned(),
            project_id: project_id.to_owned(),
        }),
        |ack| ack.leader.filter(|answer| answer.project_id == project_id),
    )
    .map_err(map)
}

/// Fields of `leader.set`, kept as one value so adding a field does not change every call site.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaderSet {
    pub name: String,
    pub provider: String,
    pub account_id: Option<String>,
    pub default_model: Option<String>,
    pub avatar_key: Option<String>,
    pub expected_bot_version: Option<u64>,
}

/// `leader.set`: creates or edits the solo Leader. The answer must echo `project_id`.
pub fn leader_set(
    socket: &Path,
    timeout: Duration,
    project_id: &str,
    set: &LeaderSet,
) -> Result<LeaderAnswer, LeaderError> {
    oneshot::call(
        socket,
        timeout,
        REQUEST_ID,
        serde_json::to_vec(&LeaderCommand::Set {
            request_id: REQUEST_ID.to_owned(),
            project_id: project_id.to_owned(),
            name: set.name.clone(),
            provider: set.provider.clone(),
            account_id: set.account_id.clone(),
            default_model: set.default_model.clone(),
            avatar_key: set.avatar_key.clone(),
            expected_bot_version: set.expected_bot_version,
        }),
        |ack| ack.leader.filter(|answer| answer.project_id == project_id),
    )
    .map_err(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oneshot::serve_once;

    #[test]
    fn explicit_null_leader_is_not_confused_with_an_old_daemon() {
        let socket = serve_once(
            r#"{"type":"ack","request_id":"leader-call","result":{"leader":{"project_id":"p-1","leader":null}}}"#,
        );
        let answer = leader_get(&socket, Duration::from_millis(500), "p-1").expect("answer");
        assert!(answer.leader.is_none());
        let _ = std::fs::remove_file(socket);
    }

    #[test]
    fn leader_set_requires_the_echo_of_the_same_project() {
        let socket = serve_once(
            r#"{"type":"ack","request_id":"leader-call","result":{"leader":{"project_id":"p-2","leader":null}}}"#,
        );
        let set = LeaderSet {
            name: "Leader".to_owned(),
            provider: "mock".to_owned(),
            ..LeaderSet::default()
        };
        assert_eq!(
            leader_set(&socket, Duration::from_millis(500), "p-1", &set),
            Err(LeaderError::Protocol)
        );
        let _ = std::fs::remove_file(socket);
    }
}
