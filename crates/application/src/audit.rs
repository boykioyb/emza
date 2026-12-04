//! Port of the append-only audit record (M2-R2-02, ADR-0018).
//!
//! One log for every capability (settings changes, vault decisions, package grants), so that the
//! question "who did what to which resource" has one answer. The adapter lives in
//! `emza-storage`; this crate only says what it must do. Nothing here is a security boundary on
//! its own: the table is append-only for every writer that uses the port, not against someone
//! who holds the database file.

use crate::ports::PortError;

/// Largest `before_json` or `after_json`, in bytes (PROVISIONAL, ADR-0018).
pub const AUDIT_MAX_PAYLOAD_BYTES: usize = 16 * 1024;
/// Largest `actor`, `scope`, `action`, `resource` or `correlation_id`, in bytes.
pub const AUDIT_MAX_FIELD_BYTES: usize = 256;
/// Largest page of [`AuditLog::list_page`] (PROVISIONAL).
pub const AUDIT_MAX_PAGE: u32 = 200;

/// How the audited action ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditResult {
    Allowed,
    Denied,
    Failed,
}

/// What a caller records. The caller has already redacted `before_json` and `after_json`: the
/// store refuses text that looks like a secret but does not know which fields are sensitive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAuditEvent {
    /// Who acted (a principal id, never a display name or a credential).
    pub actor: String,
    /// What the event belongs to, for example `global` or `project:<id>`. Every read is bound to
    /// one scope, so a scope never sees another's events.
    pub scope: String,
    pub action: String,
    pub resource: String,
    pub result: AuditResult,
    pub before_json: Option<String>,
    pub after_json: Option<String>,
    /// Ties the events of one request together; opaque to the store.
    pub correlation_id: Option<String>,
}

/// A stored event: [`NewAuditEvent`] plus what the store adds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEvent {
    /// Grows with every append and is never reused: the order of ids is the order of appends.
    pub id: u64,
    /// UTC epoch milliseconds, from the store's clock.
    pub at_ms: i64,
    pub actor: String,
    pub scope: String,
    pub action: String,
    pub resource: String,
    pub result: AuditResult,
    pub before_json: Option<String>,
    pub after_json: Option<String>,
    /// Schema version of the database that wrote the event.
    pub schema_version: u32,
    pub correlation_id: Option<String>,
}

/// A page of events, newest first. `more` says older events exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditPage {
    pub events: Vec<AuditEvent>,
    pub more: bool,
}

/// The audit record. There is no update and no delete.
pub trait AuditLog {
    /// Appends one event and returns its id. Over-long fields, an empty `actor`, `scope` or
    /// `action`, a payload over [`AUDIT_MAX_PAYLOAD_BYTES`] or text that looks like a secret is
    /// `E_INVALID_INPUT` and nothing is written.
    fn append(&mut self, event: &NewAuditEvent) -> Result<u64, PortError>;

    /// Events of `scope`, newest first. `before_id` is the `id` of the last event of the previous
    /// page: only older events are returned. `limit` is 1 to [`AUDIT_MAX_PAGE`]; an empty
    /// `scope` or a `limit` outside that range is `E_INVALID_INPUT`.
    fn list_page(
        &self,
        scope: &str,
        before_id: Option<u64>,
        limit: u32,
    ) -> Result<AuditPage, PortError>;
}
