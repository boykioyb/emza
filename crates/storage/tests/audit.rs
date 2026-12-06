//! Audit storage acceptance tests (M2-R2-02): append-only behavior, scope isolation,
//! bounded paging, and rejection of oversized or secret-looking payloads.
#![allow(clippy::expect_used, clippy::panic)]

use emza_application::audit::{AuditLog, AuditResult, NewAuditEvent};
use emza_storage::SqliteStore;
use rusqlite::Connection;
use std::path::{Path, PathBuf};

struct TmpDb(PathBuf);
impl TmpDb {
    fn new(tag: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "emza-audit-test-{}-{tag}.sqlite",
            std::process::id()
        ));
        Self::wipe(&path);
        Self(path)
    }
    fn wipe(path: &Path) {
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
        }
    }
}
impl Drop for TmpDb {
    fn drop(&mut self) {
        Self::wipe(&self.0);
    }
}

fn event(scope: &str, action: &str, payload: Option<String>) -> NewAuditEvent {
    NewAuditEvent {
        actor: "uid:test".to_owned(),
        scope: scope.to_owned(),
        action: action.to_owned(),
        resource: "resource".to_owned(),
        result: AuditResult::Allowed,
        before_json: payload.clone(),
        after_json: payload,
        correlation_id: Some("corr".to_owned()),
    }
}

fn code<T: std::fmt::Debug>(result: Result<T, emza_application::ports::PortError>) -> String {
    result.expect_err("must be refused").code.to_owned()
}

#[test]
fn append_then_list_page_is_newest_first_bounded_and_isolated_by_scope() {
    let db = TmpDb::new("ordering");
    let mut store = SqliteStore::open(&db.0).expect("open");
    let mut ids = Vec::new();
    for index in 0..7 {
        ids.push(
            store
                .append(&event("settings:user:u1", &format!("a{index}"), None))
                .expect("append"),
        );
    }
    store
        .append(&event("settings:user:u2", "other", None))
        .expect("other scope");

    let first = AuditLog::list_page(&store, "settings:user:u1", None, 3).expect("first page");
    assert_eq!(first.events.len(), 3);
    assert!(first.more);
    assert_eq!(
        first.events.iter().map(|e| e.id).collect::<Vec<_>>(),
        ids[4..7].iter().rev().copied().collect::<Vec<_>>()
    );
    assert!(first.events.windows(2).all(|w| w[0].id > w[1].id));
    assert_eq!(first.events[0].actor, "uid:test");
    assert_eq!(first.events[0].correlation_id.as_deref(), Some("corr"));

    let before = first.events.last().expect("last").id;
    let second =
        AuditLog::list_page(&store, "settings:user:u1", Some(before), 10).expect("second page");
    assert_eq!(second.events.len(), 4);
    assert!(!second.more);
    assert!(second.events.iter().all(|e| e.id < before));

    let other = AuditLog::list_page(&store, "settings:user:u2", None, 10).expect("other page");
    assert_eq!(other.events.len(), 1);
    assert!(other.events.iter().all(|e| e.action == "other"));
}

#[test]
fn audit_list_requires_scope_and_caps_page() {
    let db = TmpDb::new("page-rules");
    let store = SqliteStore::open(&db.0).expect("open");
    assert_eq!(
        code(AuditLog::list_page(&store, "", None, 1)),
        "E_INVALID_INPUT"
    );
    assert_eq!(
        code(AuditLog::list_page(&store, "scope", None, 0)),
        "E_INVALID_INPUT"
    );
    assert_eq!(
        code(AuditLog::list_page(
            &store,
            "scope",
            None,
            emza_application::audit::AUDIT_MAX_PAGE + 1,
        )),
        "E_INVALID_INPUT"
    );
}

#[test]
fn audit_rejects_update_and_delete() {
    let db = TmpDb::new("append-only");
    let mut store = SqliteStore::open(&db.0).expect("open");
    store
        .append(&event("scope", "write", None))
        .expect("append");
    let conn = Connection::open(&db.0).expect("raw connection");
    assert!(
        conn.execute("UPDATE audit_event SET actor = 'changed'", [])
            .is_err(),
        "UPDATE must hit the append-only trigger"
    );
    assert!(
        conn.execute("DELETE FROM audit_event", []).is_err(),
        "DELETE must hit the append-only trigger"
    );
    let page = AuditLog::list_page(&store, "scope", None, 10).expect("list");
    assert_eq!(page.events.len(), 1);
    assert_eq!(page.events[0].actor, "uid:test");
}

#[test]
fn audit_payload_over_limit_or_secret_looking_is_refused_without_write() {
    let db = TmpDb::new("payload-rules");
    let mut store = SqliteStore::open(&db.0).expect("open");
    let oversized = "x".repeat(emza_application::audit::AUDIT_MAX_PAYLOAD_BYTES + 1);
    assert_eq!(
        code(store.append(&event("scope", "large", Some(oversized)))),
        "E_INVALID_INPUT"
    );
    let canary = format!("sk-{}", "a".repeat(32));
    assert_eq!(
        code(store.append(&event("scope", "secret", Some(canary)))),
        "E_INVALID_INPUT"
    );
    let page = AuditLog::list_page(&store, "scope", None, 10).expect("list");
    assert!(page.events.is_empty());
}
