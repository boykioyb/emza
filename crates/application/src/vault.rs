//! Vault vocabulary and ports (ADR-0020). Pure types and traits: no SQL, no FTS, no clock.
//!
//! `emza-vault` evaluates the ACL and runs the gateway use cases over these ports; `emza-storage`
//! implements [`VaultRepository`] in R2-32. The raw `MATCH` of a full-text index is issued by
//! storage only: this crate carries a validated [`SearchQuery`] (plain text), never an FTS
//! expression.

use crate::ports::PortError;
use emza_domain::ids::{PrincipalId, ProjectId, ThreadId, VaultDocId, VaultId};
use emza_domain::principal::PrincipalKind;
use std::fmt;

/// Longest document title, in bytes. PROVISIONAL.
pub const MAX_TITLE_BYTES: usize = 512;
/// Longest document body, in bytes. PROVISIONAL.
pub const MAX_BODY_BYTES: usize = 1024 * 1024;
/// Longest search query, in bytes. PROVISIONAL.
pub const MAX_QUERY_BYTES: usize = 256;
/// Largest page of a list or search, in items. PROVISIONAL. No call is unbounded.
pub const MAX_PAGE: usize = 100;
/// Page size when the caller does not ask for one.
pub const DEFAULT_PAGE: usize = 20;

/// Why a scope was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeError {
    /// A thread scope without a project. A thread belongs to a project (ADR-0022/0024).
    ThreadWithoutProject,
}

impl fmt::Display for ScopeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a thread scope needs a project")
    }
}

impl std::error::Error for ScopeError {}

/// Where a document lives or where a grant applies: vault, then optionally a project of it, then
/// optionally a thread of that project. `vault` is always present, so there is no unscoped query.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VaultScope {
    vault: VaultId,
    project: Option<ProjectId>,
    thread: Option<ThreadId>,
}

impl VaultScope {
    /// A scope; a thread is allowed only together with its project.
    pub fn new(
        vault: VaultId,
        project: Option<ProjectId>,
        thread: Option<ThreadId>,
    ) -> Result<Self, ScopeError> {
        if thread.is_some() && project.is_none() {
            return Err(ScopeError::ThreadWithoutProject);
        }
        Ok(Self {
            vault,
            project,
            thread,
        })
    }

    /// The whole vault.
    pub fn vault_wide(vault: VaultId) -> Self {
        Self {
            vault,
            project: None,
            thread: None,
        }
    }

    /// One project of a vault.
    pub fn project(vault: VaultId, project: ProjectId) -> Self {
        Self {
            vault,
            project: Some(project),
            thread: None,
        }
    }

    /// The vault.
    pub fn vault(&self) -> &VaultId {
        &self.vault
    }

    /// The project, when the scope is that narrow.
    pub fn project_id(&self) -> Option<&ProjectId> {
        self.project.as_ref()
    }

    /// The thread, when the scope is that narrow.
    pub fn thread_id(&self) -> Option<&ThreadId> {
        self.thread.as_ref()
    }

    /// True when `self` equals `other` or is wider and contains it: same vault, and each level
    /// `self` names is the same level `other` names. A vault-wide scope covers every scope of that
    /// vault; nothing covers a scope of another vault.
    pub fn covers(&self, other: &VaultScope) -> bool {
        if self.vault != other.vault {
            return false;
        }
        let project_ok = match &self.project {
            None => true,
            Some(p) => other.project.as_ref() == Some(p),
        };
        let thread_ok = match &self.thread {
            None => true,
            Some(t) => other.thread.as_ref() == Some(t),
        };
        project_ok && thread_ok
    }
}

/// What a principal asks to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    /// Read one document.
    Read,
    /// Full-text search.
    Search,
    /// List documents.
    List,
    /// Create a document.
    Create,
    /// Change a document.
    Update,
    /// Add or remove a grant.
    Grant,
}

impl Action {
    /// Stable lowercase name for audit rows.
    pub fn as_str(self) -> &'static str {
        match self {
            Action::Read => "read",
            Action::Search => "search",
            Action::List => "list",
            Action::Create => "create",
            Action::Update => "update",
            Action::Grant => "grant",
        }
    }
}

/// Allow or deny. A deny always wins over an allow for the same action on a covering scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Effect {
    /// Permit.
    Allow,
    /// Forbid.
    Deny,
}

impl Effect {
    /// Stable lowercase name for audit rows.
    pub fn as_str(self) -> &'static str {
        match self {
            Effect::Allow => "allow",
            Effect::Deny => "deny",
        }
    }
}

/// One rule: `principal` is `effect`ed for `action` on `scope` and everything under it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Grant {
    /// Who it is about.
    pub principal: PrincipalId,
    /// Where it applies, with everything narrower than it.
    pub scope: VaultScope,
    /// What it is about.
    pub action: Action,
    /// Allow or deny.
    pub effect: Effect,
}

/// Which layer of rules a set of grants belongs to. The effective right is the intersection of
/// every layer present; a layer whose rules are not implemented yet makes the answer deny, so a
/// layer added later can only narrow, never open (plan 5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AclLayer {
    /// Grants to a principal over the vault, project and thread tree. The only layer in M2.
    Principal,
    /// Per-bot limits. Not implemented (M4): fails closed.
    Bot,
    /// Per-node limits. Not implemented (M5): fails closed.
    Node,
    /// Per-tool limits. Not implemented (M4): fails closed.
    Tool,
}

/// The grants of one layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerGrants {
    /// The layer.
    pub layer: AclLayer,
    /// Its grants, already limited to the principal and vault asked about.
    pub grants: Vec<Grant>,
}

/// Why an action was allowed or refused. Stable codes go to the audit event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DecisionReason {
    /// An allow grant covers the target and no deny does.
    Allowed,
    /// No grant covers the target.
    DefaultDeny,
    /// A deny grant covers the target (or, for a list or search, the whole requested scope).
    ExplicitDeny,
    /// A layer is present that this build cannot evaluate, or no layer was supplied.
    UnknownLayer,
    /// The document or target could not be found (reads and updates by id, never revealed to the caller).
    NotFound,
}

impl DecisionReason {
    /// Stable lowercase code for audit rows.
    pub fn as_str(self) -> &'static str {
        match self {
            DecisionReason::Allowed => "allowed",
            DecisionReason::DefaultDeny => "default_deny",
            DecisionReason::ExplicitDeny => "explicit_deny",
            DecisionReason::UnknownLayer => "unknown_layer",
            DecisionReason::NotFound => "not_found",
        }
    }
}

/// The outcome of one ACL evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    /// Allow or deny.
    pub effect: Effect,
    /// Why.
    pub reason: DecisionReason,
}

impl Decision {
    /// True for [`Effect::Allow`].
    pub fn is_allowed(&self) -> bool {
        self.effect == Effect::Allow
    }
}

/// The part of a vault a list or search may touch: documents whose scope is covered by some
/// `include` scope and by no `exclude` scope. Storage turns it into a filter applied **before**
/// ranking and before building a snippet, so excluded text never influences either.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeFilter {
    vault: VaultId,
    include: Vec<VaultScope>,
    exclude: Vec<VaultScope>,
}

impl ScopeFilter {
    /// Builds a filter. Returns `None` when `include` is empty (nothing is allowed) or any scope
    /// belongs to another vault, so a filter can never reach beyond its vault.
    pub fn new(vault: VaultId, include: Vec<VaultScope>, exclude: Vec<VaultScope>) -> Option<Self> {
        if include.is_empty() {
            return None;
        }
        if include
            .iter()
            .chain(exclude.iter())
            .any(|s| s.vault() != &vault)
        {
            return None;
        }
        Some(Self {
            vault,
            include,
            exclude,
        })
    }

    /// The vault every document must belong to.
    pub fn vault(&self) -> &VaultId {
        &self.vault
    }

    /// Scopes that admit documents.
    pub fn include(&self) -> &[VaultScope] {
        &self.include
    }

    /// Scopes that remove documents even when an include scope admits them.
    pub fn exclude(&self) -> &[VaultScope] {
        &self.exclude
    }

    /// True when a document of `doc_scope` may be listed or searched through this filter. The
    /// reference semantics for every repository.
    pub fn admits(&self, doc_scope: &VaultScope) -> bool {
        doc_scope.vault() == &self.vault
            && self.include.iter().any(|s| s.covers(doc_scope))
            && !self.exclude.iter().any(|s| s.covers(doc_scope))
    }
}

/// Why a search query was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryError {
    /// Empty or only white space.
    Empty,
    /// Longer than [`MAX_QUERY_BYTES`].
    TooLong,
    /// Contains a NUL byte.
    InvalidChar,
}

/// A search query as plain text. It is **not** an FTS expression: storage must quote and escape it
/// and issue the `MATCH` itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchQuery(String);

impl SearchQuery {
    /// Validates length and characters.
    pub fn parse(raw: &str) -> Result<Self, QueryError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(QueryError::Empty);
        }
        if trimmed.len() > MAX_QUERY_BYTES {
            return Err(QueryError::TooLong);
        }
        if trimmed.contains('\0') {
            return Err(QueryError::InvalidChar);
        }
        Ok(Self(trimmed.to_owned()))
    }

    /// The plain text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Why a document field was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocError {
    /// The title is empty or longer than [`MAX_TITLE_BYTES`].
    Title,
    /// The body is longer than [`MAX_BODY_BYTES`].
    Body,
    /// A patch that changes nothing.
    EmptyPatch,
}

fn check_title(title: &str) -> Result<(), DocError> {
    if title.trim().is_empty() || title.len() > MAX_TITLE_BYTES || title.contains('\0') {
        return Err(DocError::Title);
    }
    Ok(())
}

fn check_body(body: &str) -> Result<(), DocError> {
    if body.len() > MAX_BODY_BYTES || body.contains('\0') {
        return Err(DocError::Body);
    }
    Ok(())
}

/// A document to create.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewDoc {
    scope: VaultScope,
    title: String,
    body: String,
}

impl NewDoc {
    /// Validates the fields.
    pub fn new(scope: VaultScope, title: String, body: String) -> Result<Self, DocError> {
        check_title(&title)?;
        check_body(&body)?;
        Ok(Self { scope, title, body })
    }

    /// Where it will live.
    pub fn scope(&self) -> &VaultScope {
        &self.scope
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The body.
    pub fn body(&self) -> &str {
        &self.body
    }
}

/// A change to a document. The scope of a document never changes (moving is create + delete, M7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocPatch {
    title: Option<String>,
    body: Option<String>,
}

impl DocPatch {
    /// Validates the fields; at least one must be present.
    pub fn new(title: Option<String>, body: Option<String>) -> Result<Self, DocError> {
        if title.is_none() && body.is_none() {
            return Err(DocError::EmptyPatch);
        }
        if let Some(t) = &title {
            check_title(t)?;
        }
        if let Some(b) = &body {
            check_body(b)?;
        }
        Ok(Self { title, body })
    }

    /// The new title, when it changes.
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// The new body, when it changes.
    pub fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }
}

/// A stored document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultDoc {
    /// Identifier.
    pub id: VaultDocId,
    /// Where it lives.
    pub scope: VaultScope,
    /// Title.
    pub title: String,
    /// Body.
    pub body: String,
    /// Optimistic-concurrency version; starts at 1, grows by 1 with every update.
    pub version: u64,
    /// UTC epoch milliseconds of creation.
    pub created_ms: i64,
    /// UTC epoch milliseconds of the last change.
    pub updated_ms: i64,
}

/// A document without its body, for lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocSummary {
    /// Identifier.
    pub id: VaultDocId,
    /// Where it lives.
    pub scope: VaultScope,
    /// Title.
    pub title: String,
    /// Current version.
    pub version: u64,
    /// UTC epoch milliseconds of creation.
    pub created_ms: i64,
}

/// A search result. Only documents the filter admitted can appear, and `snippet` is cut from such a
/// document only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    /// The document.
    pub id: VaultDocId,
    /// Where it lives.
    pub scope: VaultScope,
    /// Title.
    pub title: String,
    /// A short excerpt of the body.
    pub snippet: String,
}

/// Position after which a list continues: the `(created_ms, id)` of the last item seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocCursor {
    /// `created_ms` of the last item.
    pub created_ms: i64,
    /// `id` of the last item.
    pub id: VaultDocId,
}

/// A bounded page request. [`PageRequest::new`] clamps to `1..=MAX_PAGE`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageRequest {
    limit: usize,
    after: Option<DocCursor>,
}

impl PageRequest {
    /// Clamps `limit` (default [`DEFAULT_PAGE`] when `None`).
    pub fn new(limit: Option<usize>, after: Option<DocCursor>) -> Self {
        Self {
            limit: limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE),
            after,
        }
    }

    /// The bounded page size.
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// Where to continue.
    pub fn after(&self) -> Option<&DocCursor> {
        self.after.as_ref()
    }
}

/// One page of results.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    /// The items, at most the requested limit.
    pub items: Vec<T>,
    /// Where the next page starts; `None` at the end.
    pub next: Option<DocCursor>,
}

/// Failure of a [`VaultRepository`] call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultStoreError {
    /// No such document (or vault, project, thread). Same for "absent" and "in another vault".
    NotFound,
    /// The expected version is not the stored one; the update changed nothing.
    VersionConflict {
        /// The version currently stored.
        current: u64,
    },
    /// Any other storage failure.
    Port(PortError),
}

impl fmt::Display for VaultStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VaultStoreError::NotFound => f.write_str("E_NOT_FOUND: not found"),
            VaultStoreError::VersionConflict { current } => {
                write!(f, "E_STALE_VERSION: stored version is {current}")
            }
            VaultStoreError::Port(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for VaultStoreError {}

impl From<PortError> for VaultStoreError {
    fn from(e: PortError) -> Self {
        VaultStoreError::Port(e)
    }
}

/// Storage of vault documents and grants. Every method names a vault (directly or through its
/// scope or filter): there is no call that spans vaults.
///
/// Implementations: take the single authoritative writer (ADR-0018); issue `MATCH` only inside
/// `search_docs`, from the quoted text of the [`SearchQuery`]; apply the [`ScopeFilter`] by joining
/// on the document row **before** ranking and before building snippets; never return more than the
/// page limit.
pub trait VaultRepository {
    /// Grants of `principal` in `vault`, read fresh on every call (a revoke applies to the next
    /// action; the gateway keeps no cache).
    fn grants_for(
        &self,
        principal: &PrincipalId,
        vault: &VaultId,
    ) -> Result<Vec<Grant>, VaultStoreError>;

    /// One document of `vault`, or `None` when absent there (a document of another vault is absent).
    fn get_doc(
        &self,
        vault: &VaultId,
        doc: &VaultDocId,
    ) -> Result<Option<VaultDoc>, VaultStoreError>;

    /// Documents admitted by `filter`, oldest first by `(created_ms, id)`, after `page.after()`.
    fn list_docs(
        &self,
        filter: &ScopeFilter,
        page: &PageRequest,
    ) -> Result<Page<DocSummary>, VaultStoreError>;

    /// Ranked hits among documents admitted by `filter`, at most `limit` (already clamped).
    fn search_docs(
        &self,
        filter: &ScopeFilter,
        query: &SearchQuery,
        limit: usize,
    ) -> Result<Vec<SearchHit>, VaultStoreError>;

    /// Stores a new document at version 1. `NotFound` when its vault, project or thread is unknown.
    fn create_doc(&self, doc: &NewDoc) -> Result<VaultDoc, VaultStoreError>;

    /// Applies `patch` when the stored version equals `expected_version`, else `VersionConflict`.
    fn update_doc(
        &self,
        vault: &VaultId,
        doc: &VaultDocId,
        expected_version: u64,
        patch: &DocPatch,
    ) -> Result<VaultDoc, VaultStoreError>;

    /// Stores a grant (idempotent for an identical one).
    fn put_grant(&self, grant: &Grant) -> Result<(), VaultStoreError>;

    /// Removes a grant; `Ok(false)` when it was not there.
    fn delete_grant(&self, grant: &Grant) -> Result<bool, VaultStoreError>;
}

impl<T: VaultRepository + ?Sized> VaultRepository for &T {
    fn grants_for(
        &self,
        principal: &PrincipalId,
        vault: &VaultId,
    ) -> Result<Vec<Grant>, VaultStoreError> {
        (**self).grants_for(principal, vault)
    }

    fn get_doc(
        &self,
        vault: &VaultId,
        doc: &VaultDocId,
    ) -> Result<Option<VaultDoc>, VaultStoreError> {
        (**self).get_doc(vault, doc)
    }

    fn list_docs(
        &self,
        filter: &ScopeFilter,
        page: &PageRequest,
    ) -> Result<Page<DocSummary>, VaultStoreError> {
        (**self).list_docs(filter, page)
    }

    fn search_docs(
        &self,
        filter: &ScopeFilter,
        query: &SearchQuery,
        limit: usize,
    ) -> Result<Vec<SearchHit>, VaultStoreError> {
        (**self).search_docs(filter, query, limit)
    }

    fn create_doc(&self, doc: &NewDoc) -> Result<VaultDoc, VaultStoreError> {
        (**self).create_doc(doc)
    }

    fn update_doc(
        &self,
        vault: &VaultId,
        doc: &VaultDocId,
        expected_version: u64,
        patch: &DocPatch,
    ) -> Result<VaultDoc, VaultStoreError> {
        (**self).update_doc(vault, doc, expected_version, patch)
    }

    fn put_grant(&self, grant: &Grant) -> Result<(), VaultStoreError> {
        (**self).put_grant(grant)
    }

    fn delete_grant(&self, grant: &Grant) -> Result<bool, VaultStoreError> {
        (**self).delete_grant(grant)
    }
}

/// What the audit trail records for one decision. It carries identifiers and codes only: never a
/// title, body, snippet or search text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultAuditEvent {
    /// Who acted.
    pub principal: PrincipalId,
    /// What kind of actor.
    pub principal_kind: PrincipalKind,
    /// What was asked.
    pub action: Action,
    /// Where (the scope asked about, or the scope of the document asked about when it was found).
    pub scope: VaultScope,
    /// The document, for reads and updates by id.
    pub doc: Option<VaultDocId>,
    /// Allow or deny.
    pub effect: Effect,
    /// Why.
    pub reason: DecisionReason,
}

/// Append-only sink for [`VaultAuditEvent`]. The implementation stamps the time and owns the table
/// (`audit_event`, another chain); the gateway can only append.
pub trait VaultAudit {
    /// Appends one event.
    fn record(&self, event: &VaultAuditEvent) -> Result<(), PortError>;
}

impl<T: VaultAudit + ?Sized> VaultAudit for &T {
    fn record(&self, event: &VaultAuditEvent) -> Result<(), PortError> {
        (**self).record(event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> VaultId {
        VaultId::parse(s).expect("valid id")
    }
    fn p(s: &str) -> ProjectId {
        ProjectId::parse(s).expect("valid id")
    }
    fn t(s: &str) -> ThreadId {
        ThreadId::parse(s).expect("valid id")
    }

    #[test]
    fn thread_needs_project() {
        assert_eq!(
            VaultScope::new(v("a"), None, Some(t("t"))),
            Err(ScopeError::ThreadWithoutProject)
        );
    }

    #[test]
    fn covers_goes_down_the_tree_only() {
        let vault = VaultScope::vault_wide(v("a"));
        let proj = VaultScope::project(v("a"), p("p"));
        let thread = VaultScope::new(v("a"), Some(p("p")), Some(t("t"))).expect("scope");
        assert!(vault.covers(&proj) && vault.covers(&thread) && proj.covers(&thread));
        assert!(!proj.covers(&vault) && !thread.covers(&proj));
        assert!(!VaultScope::vault_wide(v("b")).covers(&proj));
        assert!(!VaultScope::project(v("a"), p("q")).covers(&thread));
    }

    #[test]
    fn filter_refuses_empty_include_and_foreign_vault() {
        let a = VaultScope::vault_wide(v("a"));
        let b = VaultScope::vault_wide(v("b"));
        assert!(ScopeFilter::new(v("a"), vec![], vec![]).is_none());
        assert!(ScopeFilter::new(v("a"), vec![a.clone()], vec![b]).is_none());
        let f = ScopeFilter::new(v("a"), vec![a], vec![VaultScope::project(v("a"), p("p"))])
            .expect("filter");
        assert!(f.admits(&VaultScope::vault_wide(v("a"))));
        assert!(!f.admits(&VaultScope::project(v("a"), p("p"))));
    }

    #[test]
    fn page_is_always_bounded() {
        assert_eq!(PageRequest::new(None, None).limit(), DEFAULT_PAGE);
        assert_eq!(PageRequest::new(Some(0), None).limit(), 1);
        assert_eq!(PageRequest::new(Some(usize::MAX), None).limit(), MAX_PAGE);
    }
}
