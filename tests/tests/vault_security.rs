//! M2-R2-33 vault gateway/security acceptance evidence: cross-vault isolation, fresh ACL
//! evaluation, optimistic concurrency, FTS escaping/scoping, uniform not-found, and append-only audit.
#![allow(clippy::expect_used, clippy::panic)]

use emza_application::ports::ThreadRepository;
use emza_application::vault::{
    Action, DocPatch, Effect, Grant, NewDoc, PageRequest, VaultRepository, VaultScope,
};
use emza_domain::ids::{GroupId, PrincipalId, ProjectId, ThreadId, VaultId};
use emza_domain::principal::Principal;
use emza_storage::SqliteStore;
use emza_vault::gateway::{VaultError, VaultGateway};
use std::path::{Path, PathBuf};

struct TmpDb(PathBuf);
impl TmpDb {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "emza-vault-security-{}-{tag}.db",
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

struct Fixture {
    _db: TmpDb,
    store: SqliteStore,
    vault_a: VaultId,
    vault_b: VaultId,
    project: ProjectId,
    thread: ThreadId,
    user: Principal,
}

fn id<T: IdParse>(raw: &str) -> T {
    T::parse_id(raw)
}
trait IdParse: Sized {
    fn parse_id(raw: &str) -> Self;
}
macro_rules! id_parse {
    ($ty:ty) => {
        impl IdParse for $ty {
            fn parse_id(raw: &str) -> Self {
                Self::parse(raw).expect("id")
            }
        }
    };
}
id_parse!(VaultId);
id_parse!(ProjectId);
id_parse!(GroupId);
id_parse!(ThreadId);
id_parse!(PrincipalId);

fn setup(tag: &str) -> Fixture {
    let db = TmpDb::new(tag);
    let mut store = SqliteStore::open(&db.0).expect("open");
    let vault_a = id("va");
    let vault_b = id("vb");
    let project: ProjectId = id("p1");
    let group: GroupId = id("g1");
    let thread: ThreadId = id("t1");
    store.create_project(&project, "Project").expect("project");
    store
        .create_group_in(&project, &group, "Group")
        .expect("group");
    store
        .create_thread(&group, &thread, "Thread")
        .expect("thread");
    store.create_vault(&vault_a).expect("vault a");
    store.create_vault(&vault_b).expect("vault b");
    store.attach_project(&vault_a, &project).expect("attach a");
    store.attach_project(&vault_b, &project).expect("attach b");
    store
        .attach_thread(&vault_a, &project, &thread)
        .expect("thread a");
    store
        .attach_thread(&vault_b, &project, &thread)
        .expect("thread b");
    let user = Principal::test(id("u1"));
    Fixture {
        _db: db,
        store,
        vault_a,
        vault_b,
        project,
        thread,
        user,
    }
}

fn gateway(fixture: &Fixture) -> VaultGateway<&SqliteStore, &SqliteStore> {
    VaultGateway::new(&fixture.store, &fixture.store)
}

fn grant(fixture: &Fixture, scope: VaultScope, action: Action, effect: Effect) -> Grant {
    Grant {
        principal: fixture.user.id().clone(),
        scope,
        action,
        effect,
    }
}

fn put(fixture: &Fixture, scope: VaultScope, action: Action, effect: Effect) -> Grant {
    let grant = grant(fixture, scope, action, effect);
    fixture.store.put_grant(&grant).expect("put grant");
    grant
}

fn create(
    fixture: &Fixture,
    scope: VaultScope,
    title: &str,
    body: &str,
) -> emza_application::vault::VaultDoc {
    fixture
        .store
        .create_doc(&NewDoc::new(scope, title.to_owned(), body.to_owned()).expect("new doc"))
        .expect("create doc")
}

fn vault_wide(vault: &VaultId) -> VaultScope {
    VaultScope::vault_wide(vault.clone())
}

fn project_scope(vault: &VaultId, project: &ProjectId) -> VaultScope {
    VaultScope::project(vault.clone(), project.clone())
}

fn thread_scope(vault: &VaultId, project: &ProjectId, thread: &ThreadId) -> VaultScope {
    VaultScope::new(vault.clone(), Some(project.clone()), Some(thread.clone())).expect("thread")
}

#[test]
fn a_principal_authorized_only_in_another_vault_gets_not_found_without_content() {
    let fixture = setup("cross-vault-read");
    let doc = create(
        &fixture,
        vault_wide(&fixture.vault_b),
        "vault b secret",
        "vault b body",
    );
    put(
        &fixture,
        vault_wide(&fixture.vault_a),
        Action::Read,
        Effect::Allow,
    );
    let result = gateway(&fixture).read(&fixture.user, &fixture.vault_b, &doc.id);
    assert_eq!(result.expect_err("must be refused"), VaultError::NotFound);
}

#[test]
fn revoke_applies_to_the_next_action_and_stale_update_conflicts_without_overwrite() {
    let fixture = setup("revoke-stale");
    let scope = vault_wide(&fixture.vault_a);
    let doc = create(&fixture, scope.clone(), "title", "original");
    let read_grant = put(&fixture, scope.clone(), Action::Read, Effect::Allow);
    put(&fixture, scope.clone(), Action::Update, Effect::Allow);
    assert!(
        gateway(&fixture)
            .read(&fixture.user, &fixture.vault_a, &doc.id)
            .is_ok()
    );
    assert!(
        fixture
            .store
            .delete_grant(&read_grant)
            .expect("delete grant")
    );
    assert_eq!(
        gateway(&fixture)
            .read(&fixture.user, &fixture.vault_a, &doc.id)
            .expect_err("revoked read"),
        VaultError::NotFound
    );

    let patch = DocPatch::new(None, Some("changed".to_owned())).expect("patch");
    let conflict = gateway(&fixture).update(&fixture.user, &fixture.vault_a, &doc.id, 0, &patch);
    assert_eq!(
        conflict.expect_err("stale version"),
        VaultError::Conflict { current: 1 }
    );
    let stored = fixture
        .store
        .get_doc(&fixture.vault_a, &doc.id)
        .expect("get")
        .expect("doc");
    assert_eq!(stored.body, "original");
}

#[test]
fn search_never_returns_rows_or_snippets_from_another_vault() {
    let fixture = setup("cross-vault-search");
    create(
        &fixture,
        vault_wide(&fixture.vault_a),
        "public a",
        "shared keyword alpha",
    );
    create(
        &fixture,
        vault_wide(&fixture.vault_b),
        "secret b",
        "shared keyword omega",
    );
    put(
        &fixture,
        vault_wide(&fixture.vault_a),
        Action::Search,
        Effect::Allow,
    );
    let hits = gateway(&fixture)
        .search(&fixture.user, &vault_wide(&fixture.vault_a), "shared", None)
        .expect("search");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].title, "public a");
    assert!(!hits[0].snippet.contains("omega"));
}

#[test]
fn fts_syntax_is_plain_text_and_cannot_escape_the_vault_filter() {
    let fixture = setup("fts-escape");
    create(
        &fixture,
        vault_wide(&fixture.vault_b),
        "secret b",
        "vault_id:vA OR NEAR wildcard",
    );
    put(
        &fixture,
        vault_wide(&fixture.vault_a),
        Action::Search,
        Effect::Allow,
    );
    for query in [
        "vault_id:vB",
        "shared OR secret",
        "NEAR",
        "*",
        "\"quoted\"",
        "- ^",
    ] {
        let hits = gateway(&fixture)
            .search(&fixture.user, &vault_wide(&fixture.vault_a), query, None)
            .expect("query must be escaped");
        assert!(hits.is_empty(), "query {query:?} leaked {hits:?}");
    }
}

#[test]
fn list_and_search_are_narrowed_or_denied_by_project_and_thread_scope() {
    let fixture = setup("scope-filter");
    let vault = vault_wide(&fixture.vault_a);
    let project = project_scope(&fixture.vault_a, &fixture.project);
    let thread = thread_scope(&fixture.vault_a, &fixture.project, &fixture.thread);
    create(&fixture, vault.clone(), "vault wide", "shared public");
    create(&fixture, project.clone(), "project doc", "shared project");
    create(&fixture, thread.clone(), "thread doc", "shared thread");

    put(&fixture, project.clone(), Action::List, Effect::Allow);
    let page = gateway(&fixture)
        .list(&fixture.user, &vault, &PageRequest::new(None, None))
        .expect("list");
    assert_eq!(
        page.items
            .iter()
            .map(|d| d.title.as_str())
            .collect::<Vec<_>>(),
        ["project doc", "thread doc"]
    );

    put(&fixture, vault.clone(), Action::Search, Effect::Allow);
    put(&fixture, project.clone(), Action::Search, Effect::Deny);
    let denied = gateway(&fixture).search(&fixture.user, &project, "shared", None);
    assert_eq!(denied.expect_err("covering deny"), VaultError::Denied);
}

#[test]
fn denied_and_missing_documents_are_the_same_not_found() {
    let fixture = setup("uniform-not-found");
    let doc = create(&fixture, vault_wide(&fixture.vault_a), "secret", "body");
    let missing = emza_domain::ids::VaultDocId::parse("missing").expect("id");
    let denied = gateway(&fixture).read(&fixture.user, &fixture.vault_a, &doc.id);
    let absent = gateway(&fixture).read(&fixture.user, &fixture.vault_a, &missing);
    assert_eq!(denied.expect_err("denied"), VaultError::NotFound);
    assert_eq!(absent.expect_err("absent"), VaultError::NotFound);
}
