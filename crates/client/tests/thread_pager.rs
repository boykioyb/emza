//! Contract 9, client side: following `thread.list` pages, and never looping.
#![allow(clippy::expect_used, clippy::panic)] // test helpers outside #[test] fns
use emza_client::*;
use emza_protocol::{AckResult, ErrorBody, Reply, ThreadCommand, ThreadSummary, error_code};
use std::collections::VecDeque;

fn thread(id: &str) -> ThreadSummary {
    ThreadSummary {
        thread_id: id.to_owned(),
        group_id: "g-1".to_owned(),
        title: id.to_owned(),
        ..ThreadSummary::default()
    }
}

fn page(ids: &[&str], next: Option<&str>) -> AckResult {
    AckResult {
        threads: Some(ids.iter().map(|id| thread(id)).collect()),
        next_before: next.map(str::to_owned),
        ..AckResult::default()
    }
}

fn ids(p: ThreadPager) -> Vec<String> {
    p.into_threads().into_iter().map(|t| t.thread_id).collect()
}

#[test]
fn pages_are_collected_in_order_until_there_is_no_cursor() {
    let mut p = ThreadPager::new();
    assert_eq!(
        p.accept(&page(&["a", "b"], Some("c1"))),
        Ok(PagerStep::More {
            before: "c1".into()
        })
    );
    assert_eq!(
        p.accept(&page(&["c"], Some("c2"))),
        Ok(PagerStep::More {
            before: "c2".into()
        })
    );
    assert_eq!(p.accept(&page(&["d"], None)), Ok(PagerStep::Done));
    assert_eq!(p.pages(), 3);
    assert_eq!(ids(p), ["a", "b", "c", "d"]);
}

#[test]
fn a_list_without_a_cursor_is_one_page_as_an_old_daemon_answers() {
    // Written before paging existed: no `next_before` anywhere, so there is nothing to follow.
    let mut p = ThreadPager::new();
    assert_eq!(p.accept(&page(&["a", "b", "c"], None)), Ok(PagerStep::Done));
    assert_eq!(p.pages(), 1);
    assert_eq!(ids(p), ["a", "b", "c"]);
}

#[test]
fn an_empty_list_is_done_and_an_ack_without_threads_is_an_empty_page() {
    let mut p = ThreadPager::new();
    assert_eq!(p.accept(&AckResult::default()), Ok(PagerStep::Done));
    assert!(p.threads().is_empty());
}

#[test]
fn a_cursor_with_nothing_new_stops_instead_of_looping() {
    // An empty page that still claims more.
    let mut p = ThreadPager::new();
    assert_eq!(
        p.accept(&page(&[], Some("c1"))),
        Err(PagerError::NoProgress)
    );
    // The same cursor twice: a daemon that never advances.
    let mut p = ThreadPager::new();
    assert_eq!(
        p.accept(&page(&["a"], Some("c1"))),
        Ok(PagerStep::More {
            before: "c1".into()
        })
    );
    assert_eq!(
        p.accept(&page(&["b"], Some("c1"))),
        Err(PagerError::NoProgress)
    );
    assert_eq!(ids(p), ["a", "b"], "what arrived is kept");
}

#[test]
fn a_daemon_that_never_finishes_is_cut_at_the_page_bound() {
    let mut p = ThreadPager::new();
    let mut last = None;
    for n in 0..MAX_LIST_PAGES + 5 {
        let next = format!("c{n}");
        match p.accept(&page(&["x"], Some(&next))) {
            Ok(PagerStep::More { .. }) => {}
            other => {
                last = Some((n, other));
                break;
            }
        }
    }
    assert_eq!(
        last,
        Some((MAX_LIST_PAGES - 1, Err(PagerError::TooManyPages)))
    );
}

// ---- through a Client -------------------------------------------------------------------

#[derive(Debug, Default)]
struct Mock {
    threads: Vec<ThreadCommand>,
    replies: VecDeque<Reply>,
}

impl Transport for Mock {
    fn send(&mut self, _: emza_protocol::Command) -> Result<(), TransportError> {
        Ok(())
    }
    fn try_recv(&mut self) -> Result<Option<emza_protocol::EventEnvelope>, TransportError> {
        Ok(None)
    }
    fn reconnect(&mut self) -> Result<(), TransportError> {
        Ok(())
    }
    fn send_thread(&mut self, cmd: ThreadCommand) -> Result<(), TransportError> {
        self.threads.push(cmd);
        Ok(())
    }
    fn take_replies(&mut self) -> Vec<Reply> {
        self.replies.drain(..).collect()
    }
}

fn request_of(c: &mut Client<Mock>) -> (String, Option<String>, Option<u32>) {
    match c
        .transport_mut()
        .threads
        .pop()
        .expect("a thread command was sent")
    {
        ThreadCommand::List {
            request_id,
            before,
            limit,
            ..
        } => (request_id, before, limit),
        other => panic!("thread.list expected, got {other:?}"),
    }
}

fn answer(c: &mut Client<Mock>, rid: &str, result: AckResult) -> AckResult {
    c.transport_mut().replies.push_back(Reply::Ack {
        request_id: rid.to_owned(),
        result,
    });
    c.poll(0);
    match c.take_replies().pop().expect("the ack reaches the UI") {
        Reply::Ack { result, .. } => result,
        other => panic!("ack expected, got {other:?}"),
    }
}

#[test]
fn a_client_follows_every_page_with_the_cursor_it_was_given() {
    let mut c = Client::new(Mock::default());
    let mut pager = ThreadPager::new();
    let mut rid = c
        .list_threads_page(Some("g-1"), None, Some(2))
        .expect("page 1");
    let script = [
        page(&["a", "b"], Some("cur-b")),
        page(&["c", "d"], Some("cur-d")),
        page(&["e"], None),
    ];
    let mut asked = Vec::new();
    for result in script {
        let (sent_rid, before, limit) = request_of(&mut c);
        assert_eq!(sent_rid, rid);
        assert_eq!(limit, Some(2));
        asked.push(before);
        let result = answer(&mut c, &rid, result);
        match pager.accept(&result).expect("progress") {
            PagerStep::More { before } => {
                rid = c
                    .list_threads_page(Some("g-1"), Some(&before), Some(2))
                    .expect("next page");
            }
            PagerStep::Done => break,
        }
    }
    assert_eq!(
        asked,
        [None, Some("cur-b".to_owned()), Some("cur-d".to_owned())]
    );
    assert_eq!(ids(pager), ["a", "b", "c", "d", "e"]);
}

#[test]
fn an_old_daemons_refusal_is_an_error_reply_and_nothing_is_retried() {
    // Daemon from before paging, more than 256 threads: it answers `invalid_request` and the
    // client must show that, not ask again with a cursor it does not understand.
    let mut c = Client::new(Mock::default());
    let rid = c.list_threads(None).expect("list");
    let _ = request_of(&mut c);
    c.transport_mut().replies.push_back(Reply::Error {
        request_id: Some(rid.clone()),
        error: ErrorBody {
            code: error_code::INVALID_REQUEST.to_owned(),
            message: "select a group with fewer threads".to_owned(),
            retryable: false,
        },
    });
    c.poll(0);
    let replies = c.take_replies();
    assert!(
        matches!(&replies[..], [Reply::Error { request_id: Some(r), error }]
            if *r == rid && error.code == error_code::INVALID_REQUEST),
        "{replies:?}"
    );
    assert!(
        c.transport_mut().threads.is_empty(),
        "the client sent nothing more"
    );
}

// ---- groups (contract 10) --------------------------------------------------------------------

fn group_page(ids: &[&str], next: Option<&str>) -> AckResult {
    AckResult {
        groups: Some(
            ids.iter()
                .map(|id| emza_protocol::GroupSummary {
                    group_id: (*id).to_owned(),
                    title: (*id).to_owned(),
                    ..Default::default()
                })
                .collect(),
        ),
        next_before: next.map(str::to_owned),
        ..AckResult::default()
    }
}

#[test]
fn group_pages_are_collected_in_order_and_follow_the_same_rules_as_thread_pages() {
    let mut p = GroupPager::new();
    assert_eq!(
        p.accept(&group_page(&["a", "b"], Some("c1"))),
        Ok(PagerStep::More {
            before: "c1".into()
        })
    );
    assert_eq!(p.accept(&group_page(&["c"], None)), Ok(PagerStep::Done));
    assert_eq!(p.pages(), 2);
    let ids: Vec<String> = p.into_groups().into_iter().map(|g| g.group_id).collect();
    assert_eq!(ids, ["a", "b", "c"]);
    // An empty page that claims more, and a repeated cursor, stop it.
    let mut p = GroupPager::new();
    assert_eq!(
        p.accept(&group_page(&[], Some("c1"))),
        Err(PagerError::NoProgress)
    );
    let mut p = GroupPager::new();
    p.accept(&group_page(&["a"], Some("c1"))).expect("first");
    assert_eq!(
        p.accept(&group_page(&["b"], Some("c1"))),
        Err(PagerError::NoProgress)
    );
    assert_eq!(p.groups().len(), 2, "what arrived is kept");
}

#[test]
fn a_group_pager_is_cut_at_the_page_bound_too() {
    let mut p = GroupPager::new();
    let mut last = None;
    for n in 0..MAX_LIST_PAGES + 5 {
        match p.accept(&group_page(&["x"], Some(&format!("c{n}")))) {
            Ok(PagerStep::More { .. }) => {}
            other => {
                last = Some((n, other));
                break;
            }
        }
    }
    assert_eq!(
        last,
        Some((MAX_LIST_PAGES - 1, Err(PagerError::TooManyPages)))
    );
}

// ---- projects (contract 11) ------------------------------------------------------------------

fn project_page(ids: &[&str], next: Option<&str>) -> AckResult {
    AckResult {
        projects: Some(
            ids.iter()
                .map(|id| emza_protocol::ProjectSummary {
                    project_id: (*id).to_owned(),
                    title: (*id).to_owned(),
                    ..Default::default()
                })
                .collect(),
        ),
        next_before: next.map(str::to_owned),
        ..AckResult::default()
    }
}

#[test]
fn project_pages_follow_the_same_rules_as_thread_pages() {
    let mut p = ProjectPager::new();
    assert_eq!(
        p.accept(&project_page(&["a", "b"], Some("c1"))),
        Ok(PagerStep::More {
            before: "c1".into()
        })
    );
    assert_eq!(p.accept(&project_page(&["c"], None)), Ok(PagerStep::Done));
    assert_eq!(p.pages(), 2);
    let ids: Vec<String> = p
        .into_projects()
        .into_iter()
        .map(|x| x.project_id)
        .collect();
    assert_eq!(ids, ["a", "b", "c"]);
    let mut p = ProjectPager::new();
    assert_eq!(
        p.accept(&project_page(&[], Some("c1"))),
        Err(PagerError::NoProgress)
    );
    let mut p = ProjectPager::new();
    p.accept(&project_page(&["a"], Some("c1"))).expect("first");
    assert_eq!(
        p.accept(&project_page(&["b"], Some("c1"))),
        Err(PagerError::NoProgress)
    );
    assert_eq!(p.projects().len(), 2, "what arrived is kept");
}

#[test]
fn a_project_pager_is_cut_at_the_page_bound_too() {
    let mut p = ProjectPager::new();
    let mut last = None;
    for n in 0..MAX_LIST_PAGES + 5 {
        match p.accept(&project_page(&["x"], Some(&format!("c{n}")))) {
            Ok(PagerStep::More { .. }) => {}
            other => {
                last = Some((n, other));
                break;
            }
        }
    }
    assert_eq!(
        last,
        Some((MAX_LIST_PAGES - 1, Err(PagerError::TooManyPages)))
    );
}
