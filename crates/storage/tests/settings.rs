//! M2-R2-21/R2-33 storage acceptance: scoped settings rows, compare-and-swap, audit atomicity,
//! rollback from the audit payload, and pagination bounds.
#![allow(clippy::expect_used, clippy::panic)]

use emza_application::audit::AuditLog;
use emza_application::ports::PortError;
use emza_application::settings::{
    ScopeKind, ScopeRef, SetSetting, SettingAudit, SettingsRepository,
};
use emza_storage::SqliteStore;
use std::path::{Path, PathBuf};

struct TmpDb(PathBuf);
impl TmpDb {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "emza-settings-store-{}-{tag}.db",
            std::process::id()
        ));
        Self::wipe(&p);
        Self(p)
    }
    fn wipe(p: &Path) {
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", p.display()));
        }
    }
}
impl Drop for TmpDb {
    fn drop(&mut self) {
        Self::wipe(&self.0);
    }
}

fn scope(kind: ScopeKind, id: &str) -> ScopeRef {
    ScopeRef::new(kind, id).expect("scope")
}

fn audit(before: Option<&str>, after: Option<&str>) -> SettingAudit {
    SettingAudit {
        actor: "user-1".to_owned(),
        correlation_id: Some("corr-1".to_owned()),
        before_json: before.map(str::to_owned),
        after_json: after.map(str::to_owned),
    }
}

fn write(
    scope: ScopeRef,
    key: &str,
    value: &str,
    expected_version: u64,
    audit: SettingAudit,
) -> SetSetting {
    SetSetting {
        scope,
        key: key.to_owned(),
        value_json: value.to_owned(),
        expected_version,
        locked: false,
        lock_reason: None,
        audit,
    }
}

fn code<T: std::fmt::Debug>(result: Result<T, PortError>) -> &'static str {
    result.expect_err("expected error").code
}

fn open(db: &TmpDb) -> SqliteStore {
    SqliteStore::open(&db.0).expect("open")
}

#[test]
fn set_with_stale_expected_version_is_rejected_and_the_value_is_unchanged() {
    let db = TmpDb::new("stale");
    let mut store = open(&db);
    let user = scope(ScopeKind::User, "u1");
    let first = store
        .set(&write(
            user.clone(),
            "emza.core.test",
            "1",
            0,
            audit(None, Some("1")),
        ))
        .expect("first set");
    assert_eq!(first.version, 1);

    let stale = store.set(&write(
        user.clone(),
        "emza.core.test",
        "2",
        0,
        audit(Some("1"), Some("2")),
    ));
    assert_eq!(code(stale), "E_STALE_VERSION");
    let stored = store
        .get(&user, "emza.core.test")
        .expect("get")
        .expect("stored");
    assert_eq!(stored.value_json, "1");
    assert_eq!(stored.version, 1);
}

#[test]
fn scopes_with_the_same_key_cannot_see_each_others_data() {
    let db = TmpDb::new("scopes");
    let mut store = open(&db);
    let user1 = scope(ScopeKind::User, "u1");
    let user2 = scope(ScopeKind::User, "u2");
    let project = scope(ScopeKind::Project, "p1");
    for (scope, value) in [
        (&user1, "user-one"),
        (&user2, "user-two"),
        (&project, "project"),
    ] {
        store
            .set(&write(
                scope.clone(),
                "emza.core.test",
                value,
                0,
                audit(None, Some(value)),
            ))
            .expect("set");
    }

    assert_eq!(
        store
            .get(&user1, "emza.core.test")
            .expect("get u1")
            .expect("u1")
            .value_json,
        "user-one"
    );
    assert_eq!(
        store
            .get(&user2, "emza.core.test")
            .expect("get u2")
            .expect("u2")
            .value_json,
        "user-two"
    );
    let layers = store
        .layers(
            "emza.core.test",
            &[user1.clone(), project.clone(), user2.clone()],
        )
        .expect("layers");
    assert_eq!(
        layers
            .iter()
            .map(|s| s.value_json.as_str())
            .collect::<Vec<_>>(),
        ["user-one", "project", "user-two"]
    );
    assert!(ScopeRef::new(ScopeKind::User, "").is_err());
}

#[test]
fn audit_rows_are_written_with_the_change_and_secret_looking_payloads_abort_atomically() {
    let db = TmpDb::new("audit");
    let mut store = open(&db);
    let user = scope(ScopeKind::User, "u1");
    store
        .set(&write(
            user.clone(),
            "emza.core.test",
            "1",
            0,
            audit(None, Some("\"[redacted]\"")),
        ))
        .expect("set");
    let page = AuditLog::list_page(&store, "settings:user:u1", None, 10).expect("audit page");
    assert_eq!(page.events.len(), 1);
    let event = &page.events[0];
    assert_eq!(event.action, "settings.set");
    assert_eq!(event.resource, "emza.core.test");
    assert_eq!(event.before_json, None);
    assert_eq!(event.after_json.as_deref(), Some("\"[redacted]\""));
    assert!(
        !event
            .after_json
            .as_deref()
            .unwrap_or_default()
            .contains("sk-")
    );

    let secret = format!("sk-{}", "a".repeat(32));
    let rejected = store.set(&write(
        user.clone(),
        "emza.core.test",
        "2",
        1,
        audit(Some("\"[redacted]\""), Some(&secret)),
    ));
    assert_eq!(code(rejected), "E_INVALID_INPUT");
    let stored = store
        .get(&user, "emza.core.test")
        .expect("get")
        .expect("stored");
    assert_eq!(stored.value_json, "1");
    assert_eq!(stored.version, 1);
    let page = AuditLog::list_page(&store, "settings:user:u1", None, 10).expect("audit page");
    assert_eq!(page.events.len(), 1, "failed set must not append audit");
}

#[test]
fn rollback_writes_the_before_value_increments_version_and_adds_an_audit_row() {
    let db = TmpDb::new("rollback");
    let mut store = open(&db);
    let user = scope(ScopeKind::User, "u1");
    store
        .set(&write(
            user.clone(),
            "emza.core.test",
            "old",
            0,
            audit(None, Some("old")),
        ))
        .expect("set old");
    store
        .set(&write(
            user.clone(),
            "emza.core.test",
            "new",
            1,
            audit(Some("old"), Some("new")),
        ))
        .expect("set new");

    let page = AuditLog::list_page(&store, "settings:user:u1", None, 1).expect("audit page");
    let before = page.events[0]
        .before_json
        .clone()
        .expect("before value in audit");
    let rolled_back = store
        .set(&write(
            user.clone(),
            "emza.core.test",
            &before,
            2,
            audit(Some("new"), Some(&before)),
        ))
        .expect("rollback set");
    assert_eq!(rolled_back.value_json, "old");
    assert_eq!(rolled_back.version, 3);
    let page = AuditLog::list_page(&store, "settings:user:u1", None, 10).expect("audit page");
    assert_eq!(page.events.len(), 3);
    assert_eq!(page.events[0].after_json.as_deref(), Some("old"));
}

#[test]
fn clear_is_compare_and_swap_and_listing_is_bounded_and_ordered() {
    let db = TmpDb::new("clear-list");
    let mut store = open(&db);
    let user = scope(ScopeKind::User, "u1");
    for key in ["emza.core.a", "emza.core.b", "emza.core.c"] {
        store
            .set(&write(user.clone(), key, "1", 0, audit(None, Some("1"))))
            .expect("set");
    }
    let page = SettingsRepository::list_page(&store, &user, None, 2).expect("first page");
    assert_eq!(
        page.items
            .iter()
            .map(|s| s.key.as_str())
            .collect::<Vec<_>>(),
        ["emza.core.a", "emza.core.b"]
    );
    let next = page.next_after_key.expect("next key");
    let page = SettingsRepository::list_page(&store, &user, Some(&next), 2).expect("second page");
    assert_eq!(page.items[0].key, "emza.core.c");
    assert_eq!(page.next_after_key, None);
    assert!(SettingsRepository::list_page(&store, &user, None, 0).is_err());

    assert_eq!(
        code(store.clear(&user, "emza.core.a", 0, &audit(Some("1"), None))),
        "E_STALE_VERSION"
    );
    store
        .clear(&user, "emza.core.a", 1, &audit(Some("1"), None))
        .expect("clear");
    assert!(store.get(&user, "emza.core.a").expect("get").is_none());
    assert_eq!(
        code(store.clear(&user, "emza.core.a", 1, &audit(Some("1"), None))),
        "E_NOT_FOUND"
    );
}
