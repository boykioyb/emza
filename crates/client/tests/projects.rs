//! Contract 11, client side: the project calls and `project_id` on the group calls, and what a
//! daemon older than them looks like. Nothing is invented: an old daemon's answer becomes
//! `unsupported`, a refusal of content stays what it is.
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns
use emza_client::*;
use emza_protocol::{
    AckResult, ErrorBody, GroupSummary, ProjectSummary, Reply, ThreadCommand, error_code,
};
use std::collections::VecDeque;

#[derive(Debug, Default)]
struct Mock {
    sent: Vec<ThreadCommand>,
    replies: VecDeque<Reply>,
    drop_link: bool,
}

impl Transport for Mock {
    fn send(&mut self, _: emza_protocol::Command) -> Result<(), TransportError> {
        Ok(())
    }
    fn try_recv(&mut self) -> Result<Option<emza_protocol::EventEnvelope>, TransportError> {
        if std::mem::take(&mut self.drop_link) {
            return Err(TransportError);
        }
        Ok(None)
    }
    fn reconnect(&mut self) -> Result<(), TransportError> {
        Ok(())
    }
    fn send_thread(&mut self, cmd: ThreadCommand) -> Result<(), TransportError> {
        self.sent.push(cmd);
        Ok(())
    }
    fn take_replies(&mut self) -> Vec<Reply> {
        self.replies.drain(..).collect()
    }
}

fn error_reply(rid: &str, code: &str, message: &str) -> Reply {
    Reply::Error {
        request_id: Some(rid.to_owned()),
        error: ErrorBody {
            code: code.to_owned(),
            message: message.to_owned(),
            retryable: false,
        },
    }
}

fn ack(rid: &str, result: AckResult) -> Reply {
    Reply::Ack {
        request_id: rid.to_owned(),
        result,
    }
}

fn deliver(c: &mut Client<Mock>, reply: Reply) -> Reply {
    c.transport_mut().replies.push_back(reply);
    c.poll(0);
    let mut taken = c.take_replies();
    assert_eq!(taken.len(), 1, "{taken:?}");
    taken.remove(0)
}

fn error_of(reply: &Reply) -> (&str, &str) {
    match reply {
        Reply::Error { error, .. } => (error.code.as_str(), error.message.as_str()),
        other => panic!("error expected, got {other:?}"),
    }
}

fn groups_of(project: Option<&str>) -> AckResult {
    AckResult {
        groups: Some(vec![GroupSummary {
            group_id: "g-1".into(),
            ..Default::default()
        }]),
        project_id: project.map(str::to_owned),
        ..AckResult::default()
    }
}

#[test]
fn the_calls_send_the_agreed_frames_and_the_default_forms_name_no_project() {
    let mut c = Client::new(Mock::default());
    c.list_projects(None, None).expect("projects");
    c.list_projects(Some("1:p-a"), Some(20)).expect("page");
    c.create_project("Dự án Emza").expect("create");
    c.list_groups_in("p-1", Some("2:g-a"), Some(5))
        .expect("groups in");
    c.create_group_in("p-1", "Nhóm B").expect("group in");
    c.list_groups(None, None).expect("default groups");
    c.create_group("Nhóm C").expect("default group");
    let sent = std::mem::take(&mut c.transport_mut().sent);
    assert_eq!(
        sent,
        vec![
            ThreadCommand::ProjectList {
                request_id: "req-1".into(),
                before: None,
                limit: None
            },
            ThreadCommand::ProjectList {
                request_id: "req-2".into(),
                before: Some("1:p-a".into()),
                limit: Some(20)
            },
            ThreadCommand::ProjectCreate {
                request_id: "req-3".into(),
                title: "Dự án Emza".into()
            },
            ThreadCommand::GroupList {
                request_id: "req-4".into(),
                before: Some("2:g-a".into()),
                limit: Some(5),
                project_id: Some("p-1".into())
            },
            ThreadCommand::GroupCreate {
                request_id: "req-5".into(),
                title: "Nhóm B".into(),
                project_id: Some("p-1".into())
            },
            ThreadCommand::GroupList {
                request_id: "req-6".into(),
                before: None,
                limit: None,
                project_id: None
            },
            ThreadCommand::GroupCreate {
                request_id: "req-7".into(),
                title: "Nhóm C".into(),
                project_id: None
            },
        ]
    );
}

#[test]
fn a_daemon_that_does_not_know_project_commands_is_reported_unsupported() {
    let mut c = Client::new(Mock::default());
    for rid in [
        c.list_projects(None, None).expect("list"),
        c.create_project("x").expect("create"),
    ] {
        let got = deliver(
            &mut c,
            error_reply(&rid, error_code::INVALID_REQUEST, "unknown command type"),
        );
        assert_eq!(
            error_of(&got),
            (
                error_code::UNSUPPORTED,
                "the daemon does not support projects"
            )
        );
    }
}

#[test]
fn a_new_daemon_refusing_content_stays_an_invalid_request() {
    let mut c = Client::new(Mock::default());
    let rid = c.create_project("").expect("create");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "invalid project title"),
    );
    assert_eq!(
        error_of(&got),
        (error_code::INVALID_REQUEST, "invalid project title")
    );
    let rid = c.create_group_in("p-ghost", "x").expect("group in");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "invalid project"),
    );
    assert_eq!(
        error_of(&got),
        (error_code::INVALID_REQUEST, "invalid project")
    );
    let rid = c.list_groups_in("p-ghost", None, None).expect("list in");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "invalid list request"),
    );
    assert_eq!(error_of(&got).1, "invalid list request");
}

#[test]
fn project_acks_pass_through_untouched() {
    let mut c = Client::new(Mock::default());
    let rid = c.list_projects(None, None).expect("list");
    let result = AckResult {
        projects: Some(vec![ProjectSummary::default()]),
        ..AckResult::default()
    };
    assert_eq!(
        deliver(&mut c, ack(&rid, result.clone())),
        ack(&rid, result)
    );
}

#[test]
fn a_group_list_in_a_project_needs_the_echo_of_that_project() {
    let mut c = Client::new(Mock::default());
    let rid = c.list_groups_in("p-1", None, None).expect("list in");
    let good = groups_of(Some("p-1"));
    assert_eq!(deliver(&mut c, ack(&rid, good.clone())), ack(&rid, good));
    // A daemon that knows groups but not projects lists every group and says no project.
    // An empty list too; and the wrong project is no better.
    for result in [
        groups_of(None),
        AckResult {
            groups: Some(Vec::new()),
            ..AckResult::default()
        },
        groups_of(Some("p-2")),
    ] {
        let rid = c.list_groups_in("p-1", None, None).expect("list in");
        let got = deliver(&mut c, ack(&rid, result));
        assert_eq!(
            error_of(&got),
            (
                error_code::UNSUPPORTED,
                "the daemon does not support projects"
            )
        );
    }
}

#[test]
fn a_group_create_in_a_project_needs_the_echo_of_that_project() {
    let mut c = Client::new(Mock::default());
    let rid = c.create_group_in("p-1", "x").expect("create in");
    let good = AckResult {
        group: Some(GroupSummary::default()),
        project_id: Some("p-1".into()),
        ..AckResult::default()
    };
    assert_eq!(deliver(&mut c, ack(&rid, good.clone())), ack(&rid, good));
    let rid = c.create_group_in("p-1", "x").expect("create in");
    let old = AckResult {
        group: Some(GroupSummary::default()),
        ..AckResult::default()
    };
    let got = deliver(&mut c, ack(&rid, old));
    assert_eq!(error_of(&got).0, error_code::UNSUPPORTED);
}

#[test]
fn the_default_forms_are_not_vetted_for_a_project() {
    // The default project needs no echo: a contract 10 daemon answers it as it always did.
    let mut c = Client::new(Mock::default());
    let rid = c.list_groups(None, None).expect("list");
    let result = groups_of(None);
    assert_eq!(
        deliver(&mut c, ack(&rid, result.clone())),
        ack(&rid, result)
    );
    let rid = c.create_group("x").expect("create");
    let result = AckResult {
        group: Some(GroupSummary::default()),
        ..AckResult::default()
    };
    assert_eq!(
        deliver(&mut c, ack(&rid, result.clone())),
        ack(&rid, result)
    );
}

#[test]
fn a_daemon_older_than_groups_is_told_as_such_for_a_project_request_too() {
    let mut c = Client::new(Mock::default());
    let rid = c.list_groups_in("p-1", None, None).expect("list in");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "unknown command type"),
    );
    assert_eq!(
        error_of(&got),
        (
            error_code::UNSUPPORTED,
            "the daemon does not support groups"
        )
    );
    // And what was kept for it is gone: the same id again is an ordinary reply.
    let result = groups_of(None);
    assert_eq!(
        deliver(&mut c, ack(&rid, result.clone())),
        ack(&rid, result)
    );
}

#[test]
fn what_was_in_flight_when_the_link_dropped_is_not_vetted_afterwards() {
    let mut c = Client::new(Mock::default());
    let rid = c.list_groups_in("p-1", None, None).expect("list in");
    c.transport_mut().drop_link = true;
    c.poll(0);
    c.poll(1_000_000);
    assert_eq!(c.state(), ConnectionState::Connected);
    let result = groups_of(None);
    assert_eq!(
        deliver(&mut c, ack(&rid, result.clone())),
        ack(&rid, result),
        "an answer of the dead connection is not reinterpreted"
    );
}

#[test]
fn rename_sends_the_project_and_the_title_as_given() {
    let mut c = Client::new(Mock::default());
    c.rename_project("p-default", "Emza Desktop")
        .expect("rename");
    assert_eq!(
        std::mem::take(&mut c.transport_mut().sent),
        vec![ThreadCommand::ProjectRename {
            request_id: "req-1".into(),
            project_id: "p-default".into(),
            title: "Emza Desktop".into()
        }]
    );
}

#[test]
fn a_daemon_that_has_projects_but_not_rename_is_reported_unsupported_for_rename_only() {
    let mut c = Client::new(Mock::default());
    // The daemon answers project.list fine and project.rename "unknown command type".
    let list = c.list_projects(None, None).expect("list");
    let result = AckResult {
        projects: Some(vec![ProjectSummary::default()]),
        ..AckResult::default()
    };
    assert_eq!(
        deliver(&mut c, ack(&list, result.clone())),
        ack(&list, result)
    );
    let rid = c.rename_project("p-default", "x").expect("rename");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "unknown command type"),
    );
    assert_eq!(
        error_of(&got),
        (error_code::UNSUPPORTED, "the daemon cannot rename projects")
    );
}

#[test]
fn a_rename_the_daemon_refuses_keeps_the_daemons_sentence_and_its_ack_passes_through() {
    let mut c = Client::new(Mock::default());
    let rid = c.rename_project("p-default", " ").expect("rename");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "invalid project title"),
    );
    assert_eq!(
        error_of(&got),
        (error_code::INVALID_REQUEST, "invalid project title")
    );
    let rid = c.rename_project("p-ghost", "x").expect("rename");
    let got = deliver(
        &mut c,
        error_reply(&rid, error_code::INVALID_REQUEST, "invalid project"),
    );
    assert_eq!(
        error_of(&got),
        (error_code::INVALID_REQUEST, "invalid project")
    );
    let rid = c
        .rename_project("p-default", "Emza Desktop")
        .expect("rename");
    let result = AckResult {
        project: Some(ProjectSummary {
            project_id: "p-default".into(),
            title: "Emza Desktop".into(),
            ..Default::default()
        }),
        ..AckResult::default()
    };
    assert_eq!(
        deliver(&mut c, ack(&rid, result.clone())),
        ack(&rid, result)
    );
}
