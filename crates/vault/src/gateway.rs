//! The vault gateway: the only in-process way to reach vault documents (no wire in M2).
//!
//! Every call: reads the principal's grants fresh, evaluates the ACL, appends an audit event for the
//! decision (allow and deny alike, identifiers and codes only), then acts. Fail closed: when the
//! grants cannot be read, or an *allow* cannot be audited, nothing is done.
//!
//! What the caller learns on a refusal:
//! - by document id (`read`, `update`): `NotFound`, the same for "absent", "in another vault" and
//!   "not allowed to see";
//! - by scope (`list`, `search`, `create`, `grant`, `revoke`): `Denied`, decided on the scope alone,
//!   before any lookup, so it does not depend on whether the scope exists.

use crate::acl::{evaluate, scope_filter, widens_access};
use emza_application::ports::PortError;
use emza_application::vault::{
    AclLayer, Action, DEFAULT_PAGE, Decision, DecisionReason, DocError, DocPatch, DocSummary,
    Effect, Grant, LayerGrants, MAX_PAGE, NewDoc, Page, PageRequest, QueryError, ScopeFilter,
    SearchHit, SearchQuery, VaultAudit, VaultAuditEvent, VaultDoc, VaultRepository, VaultScope,
    VaultStoreError,
};
use emza_domain::ids::{VaultDocId, VaultId};
use emza_domain::principal::Principal;
use std::fmt;
use unicode_normalization::{UnicodeNormalization, is_nfc};

/// `text` in Unicode NFC (cheap when it already is). Text reaches the index and queries are made
/// in one form, so a precomposed and a decomposed spelling of the same Vietnamese word match.
fn nfc(text: &str) -> String {
    if is_nfc(text) {
        text.to_owned()
    } else {
        text.nfc().collect()
    }
}

fn doc_invalid(e: DocError) -> VaultError {
    VaultError::Invalid(match e {
        DocError::Title => "invalid title",
        DocError::Body => "invalid body",
        DocError::EmptyPatch => "empty patch",
    })
}

/// Failure of a gateway call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultError {
    /// The ACL refused a call made by scope.
    Denied,
    /// No such document, or not visible to the caller (indistinguishable on purpose).
    NotFound,
    /// The expected version is stale; nothing changed.
    Conflict {
        /// The version currently stored.
        current: u64,
    },
    /// The input was invalid (message is a fixed phrase, never echoes the input).
    Invalid(&'static str),
    /// Storage or audit failed; nothing was done on an allow that could not be recorded.
    Store(PortError),
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VaultError::Denied => f.write_str("E_DENIED: not allowed"),
            VaultError::NotFound => f.write_str("E_NOT_FOUND: not found"),
            VaultError::Conflict { current } => {
                write!(f, "E_STALE_VERSION: stored version is {current}")
            }
            VaultError::Invalid(m) => write!(f, "E_INVALID: {m}"),
            VaultError::Store(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for VaultError {}

impl From<VaultStoreError> for VaultError {
    fn from(e: VaultStoreError) -> Self {
        match e {
            VaultStoreError::NotFound => VaultError::NotFound,
            VaultStoreError::VersionConflict { current } => VaultError::Conflict { current },
            VaultStoreError::Port(p) => VaultError::Store(p),
        }
    }
}

/// The gateway over a repository and an audit sink.
#[derive(Debug)]
pub struct VaultGateway<R, A> {
    repo: R,
    audit: A,
}

impl<R: VaultRepository, A: VaultAudit> VaultGateway<R, A> {
    /// Builds the gateway. Composition root only.
    pub fn new(repo: R, audit: A) -> Self {
        Self { repo, audit }
    }

    /// Reads one document.
    pub fn read(
        &self,
        principal: &Principal,
        vault: &VaultId,
        doc: &VaultDocId,
    ) -> Result<VaultDoc, VaultError> {
        self.authorize_doc(principal, vault, doc, Action::Read)
    }

    /// Lists the documents of `scope` that the principal may list, oldest first.
    pub fn list(
        &self,
        principal: &Principal,
        scope: &VaultScope,
        page: &PageRequest,
    ) -> Result<Page<DocSummary>, VaultError> {
        let filter = self.filter_for(principal, Action::List, scope)?;
        Ok(self.repo.list_docs(&filter, page)?)
    }

    /// Searches the documents of `scope` that the principal may search. Only permitted documents
    /// take part in matching, ranking and snippets. At most `limit` hits (clamped to `1..=MAX_PAGE`,
    /// default `DEFAULT_PAGE`), no continuation.
    pub fn search(
        &self,
        principal: &Principal,
        scope: &VaultScope,
        query: &str,
        limit: Option<usize>,
    ) -> Result<Vec<SearchHit>, VaultError> {
        // Validate before any storage access; the message never echoes the query.
        let query = SearchQuery::parse(&nfc(query)).map_err(|e| {
            VaultError::Invalid(match e {
                QueryError::Empty => "empty query",
                QueryError::TooLong => "query too long",
                QueryError::InvalidChar => "invalid query",
            })
        })?;
        let filter = self.filter_for(principal, Action::Search, scope)?;
        let limit = limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE);
        Ok(self.repo.search_docs(&filter, &query, limit)?)
    }

    /// Creates a document in `doc.scope()`.
    pub fn create(&self, principal: &Principal, doc: &NewDoc) -> Result<VaultDoc, VaultError> {
        self.by_scope(principal, Action::Create, doc.scope())?;
        // NFC before the text is stored and indexed; the fields are validated again because
        // normalization can change their length.
        let doc = NewDoc::new(doc.scope().clone(), nfc(doc.title()), nfc(doc.body()))
            .map_err(doc_invalid)?;
        Ok(self.repo.create_doc(&doc)?)
    }

    /// Changes a document when `expected_version` is still the stored one. A stale version is a
    /// `Conflict` and changes nothing.
    ///
    /// The ACL check and the write are two steps, not one transaction: a revoke that lands between
    /// them takes effect on the next call (ADR-0020, accepted limit).
    pub fn update(
        &self,
        principal: &Principal,
        vault: &VaultId,
        doc: &VaultDocId,
        expected_version: u64,
        patch: &DocPatch,
    ) -> Result<VaultDoc, VaultError> {
        let found = self.authorize_doc(principal, vault, doc, Action::Update)?;
        let patch =
            DocPatch::new(patch.title().map(nfc), patch.body().map(nfc)).map_err(doc_invalid)?;
        let patch = &patch;
        Ok(self
            .repo
            .update_doc(vault, &found.id, expected_version, patch)?)
    }

    /// Adds a grant. Needs the `Grant` right on the grant's scope; adding an `Allow` also needs the
    /// caller to hold the granted right itself (nobody gives what they do not have). Each check is
    /// evaluated and audited on its own.
    pub fn grant(&self, principal: &Principal, grant: &Grant) -> Result<(), VaultError> {
        self.authorize_grant_change(principal, grant, false)?;
        Ok(self.repo.put_grant(grant)?)
    }

    /// Removes a grant; `Ok(false)` when it was not there. Needs the `Grant` right on its scope;
    /// removing a `Deny` also needs the granted right, like adding an `Allow`.
    pub fn revoke(&self, principal: &Principal, grant: &Grant) -> Result<bool, VaultError> {
        self.authorize_grant_change(principal, grant, true)?;
        Ok(self.repo.delete_grant(grant)?)
    }

    fn authorize_grant_change(
        &self,
        principal: &Principal,
        grant: &Grant,
        revoking: bool,
    ) -> Result<(), VaultError> {
        self.by_scope(principal, Action::Grant, &grant.scope)?;
        if widens_access(grant.effect, revoking) {
            self.by_scope(principal, grant.action, &grant.scope)?;
        }
        Ok(())
    }

    fn layers(
        &self,
        principal: &Principal,
        vault: &VaultId,
    ) -> Result<Vec<LayerGrants>, VaultError> {
        // Fresh on every call: no cache, so a revoke applies to the next action.
        let grants = self.repo.grants_for(principal.id(), vault)?;
        Ok(vec![LayerGrants {
            layer: AclLayer::Principal,
            grants,
        }])
    }

    fn emit(
        &self,
        principal: &Principal,
        action: Action,
        scope: &VaultScope,
        doc: Option<&VaultDocId>,
        decision: Decision,
    ) -> Result<(), PortError> {
        self.audit.record(&VaultAuditEvent {
            principal: principal.id().clone(),
            principal_kind: principal.kind(),
            action,
            scope: scope.clone(),
            doc: doc.cloned(),
            effect: decision.effect,
            reason: decision.reason,
        })
    }

    /// Audits `decision` and turns it into the call's gate: a deny is `denied` (its audit failure is
    /// ignored, the answer is already no); an allow that cannot be audited becomes a store error.
    fn settle(
        &self,
        principal: &Principal,
        action: Action,
        scope: &VaultScope,
        doc: Option<&VaultDocId>,
        decision: Decision,
        denied: VaultError,
    ) -> Result<(), VaultError> {
        let recorded = self.emit(principal, action, scope, doc, decision);
        if !decision.is_allowed() {
            return Err(denied);
        }
        recorded.map_err(VaultError::Store)
    }

    fn by_scope(
        &self,
        principal: &Principal,
        action: Action,
        scope: &VaultScope,
    ) -> Result<(), VaultError> {
        let layers = self.layers(principal, scope.vault())?;
        let decision = evaluate(principal.id(), action, scope, &layers);
        self.settle(principal, action, scope, None, decision, VaultError::Denied)
    }

    fn filter_for(
        &self,
        principal: &Principal,
        action: Action,
        scope: &VaultScope,
    ) -> Result<ScopeFilter, VaultError> {
        let layers = self.layers(principal, scope.vault())?;
        match scope_filter(principal.id(), action, scope, &layers) {
            Ok(filter) => {
                let allow = Decision {
                    effect: Effect::Allow,
                    reason: DecisionReason::Allowed,
                };
                self.settle(principal, action, scope, None, allow, VaultError::Denied)?;
                Ok(filter)
            }
            Err(decision) => {
                self.settle(principal, action, scope, None, decision, VaultError::Denied)?;
                Err(VaultError::Denied)
            }
        }
    }

    /// Finds the document, checks `action` on its own scope, audits, returns it. Every refusal,
    /// including a missing document, is `NotFound`.
    fn authorize_doc(
        &self,
        principal: &Principal,
        vault: &VaultId,
        doc: &VaultDocId,
        action: Action,
    ) -> Result<VaultDoc, VaultError> {
        let layers = self.layers(principal, vault)?;
        let vault_wide = VaultScope::vault_wide(vault.clone());
        let Some(found) = self.repo.get_doc(vault, doc)? else {
            let miss = Decision {
                effect: Effect::Deny,
                reason: DecisionReason::NotFound,
            };
            // Audited as a deny; the caller sees the same `NotFound` as for a document it may not see.
            self.settle(
                principal,
                action,
                &vault_wide,
                Some(doc),
                miss,
                VaultError::NotFound,
            )?;
            return Err(VaultError::NotFound);
        };
        let decision = evaluate(principal.id(), action, &found.scope, &layers);
        self.settle(
            principal,
            action,
            &found.scope,
            Some(&found.id),
            decision,
            VaultError::NotFound,
        )?;
        Ok(found)
    }
}
