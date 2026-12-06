//! `SettingsService`: reads and changes stored settings under the rules of ADR-0011.
//!
//! The service is a short-lived view: it borrows the registry and the store (which also keeps the audit log) for
//! one call, so the composition root keeps a single write connection and decides who owns it. It never opens
//! anything itself.
//!
//! Rules of a change (`set`, `reset`):
//! - the key is declared, the scope is one the declaration allows, the value passes `validate_value`;
//! - a layer above a lock is refused for `merge = override` only (a lock does not block the combining merges);
//! - **any change that widens permission or spend, at any scope, is refused** (ADR-0011 #5: `apply_mode =
//!   approval` is not executed yet, so there is nobody to approve it), and the refusal is appended to the audit log
//!   as `Denied`. Clearing a layer counts: dropping a restriction widens;
//! - a `secret` key takes a reference only; the value is never written to an audit row, an error or a log.
//!
//! The actor is whatever the caller took from the connection; it is audited, never trusted from a request.

use emza_application::audit::{AuditLog, AuditResult, NewAuditEvent};
use emza_application::ports::PortError;
use emza_application::settings::{
    SETTING_MAX_LAYERS, ScopeKind, ScopeRef, SetSetting, SettingAudit, SettingsRepository,
    StoredSetting,
};
use serde_json::Value;

use crate::decl::{Merge, SettingDecl};
use crate::error::ValueError;
use crate::json::{redacted_json, value_from_json, value_to_json};
use crate::key::SettingKey;
use crate::registry::Registry;
use crate::resolve::{Effective, Layer, resolve, would_widen};
use crate::scope::Scope;
use crate::value::SettingValue;

/// Who is acting and under which request. `actor` comes from the connection, never from the request body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    /// A principal id (for example `uid:501`), never a display name.
    pub actor: String,
    /// Ties the audit rows of one request together.
    pub correlation_id: Option<String>,
}

/// Why a change was refused on policy grounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denial {
    /// It would allow more or spend more (ADR-0011 #5).
    Widens,
    /// A lock sits below the layer (an `override` key), or the layer itself is locked.
    Locked,
}

/// Why a call failed. Messages and codes never carry a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    /// The key is not declared.
    UnknownKey,
    /// The key does not allow this scope.
    ScopeNotAllowed(Scope),
    /// The chain is too long or names a scope kind twice.
    InvalidChain,
    /// The value does not fit the declaration.
    Value(ValueError),
    /// Refused by policy and audited.
    Denied(Denial),
    /// Someone changed the value in between; read again and retry.
    Conflict,
    /// What is stored does not decode or resolve (a bug or a foreign write).
    Corrupt,
    /// The store failed.
    Port(PortError),
}

impl ServiceError {
    /// Stable machine code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownKey => "setting_unknown",
            Self::ScopeNotAllowed(_) => "setting_scope_not_allowed",
            Self::InvalidChain => "setting_invalid_chain",
            Self::Value(_) => "setting_invalid_value",
            Self::Denied(Denial::Widens) => "setting_widening_denied",
            Self::Denied(Denial::Locked) => "setting_locked",
            Self::Conflict => "setting_conflict",
            Self::Corrupt | Self::Port(_) => "setting_internal",
        }
    }
}

impl From<PortError> for ServiceError {
    fn from(e: PortError) -> Self {
        if e.code == "E_STALE_VERSION" {
            Self::Conflict
        } else {
            Self::Port(e)
        }
    }
}

/// Whether the daemon can really apply the change now (ADR-0011: only `instant`, `next_request` and `next_run` are
/// enforced in M2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyStatus {
    /// The mode is enforced.
    Applied,
    /// Stored, but this mode is not enforced yet.
    NotApplied,
}

/// What `set` and `reset` report.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// The effective value after the call.
    pub effective: Effective,
    /// Version of the stored value at the target scope; `None` when there is none now.
    pub version: Option<u64>,
    /// False when nothing was written (a `reset` of a value that was not set).
    pub changed: bool,
    /// Whether the key's apply mode is enforced.
    pub apply: ApplyStatus,
}

/// The service, borrowing the registry and the store for one call.
#[derive(Debug)]
pub struct SettingsService<'a, R: SettingsRepository + AuditLog> {
    registry: &'a Registry,
    repo: &'a mut R,
}

fn scope_of(kind: ScopeKind) -> Scope {
    match kind {
        ScopeKind::User => Scope::User,
        ScopeKind::Vault => Scope::Vault,
        ScopeKind::Project => Scope::Project,
        ScopeKind::TeamInstance => Scope::TeamInstance,
        ScopeKind::Membership => Scope::Membership,
        ScopeKind::Thread => Scope::Thread,
        ScopeKind::TaskRun => Scope::TaskRun,
        ScopeKind::Device => Scope::Device,
    }
}

/// The audit scope string, the same shape storage uses for the changes it records.
fn audit_scope(scope: &ScopeRef) -> String {
    format!("settings:{}:{}", scope.kind().as_str(), scope.id())
}

/// What a refusal records.
struct Refusal<'v> {
    action: &'static str,
    before: Option<&'v SettingValue>,
    after: Option<&'v SettingValue>,
    why: Denial,
}

/// The chain with `target` in it (a caller that forgot it is not an error: the target is always a layer).
fn chain_with(chain: &[ScopeRef], target: &ScopeRef) -> Vec<ScopeRef> {
    let mut all: Vec<ScopeRef> = chain
        .iter()
        .filter(|s| s.kind() != target.kind())
        .cloned()
        .collect();
    all.push(target.clone());
    all
}

fn check_chain(decl: &SettingDecl, chain: &[ScopeRef]) -> Result<(), ServiceError> {
    if chain.len() > SETTING_MAX_LAYERS {
        return Err(ServiceError::InvalidChain);
    }
    let mut seen = Vec::new();
    for s in chain {
        let scope = scope_of(s.kind());
        if !decl.scopes.contains(&scope) {
            return Err(ServiceError::ScopeNotAllowed(scope));
        }
        if seen.contains(&scope) {
            return Err(ServiceError::InvalidChain);
        }
        seen.push(scope);
    }
    Ok(())
}

fn to_layers(decl: &SettingDecl, stored: &[StoredSetting]) -> Result<Vec<Layer>, ServiceError> {
    stored
        .iter()
        .map(|s| {
            let json: Value =
                serde_json::from_str(&s.value_json).map_err(|_| ServiceError::Corrupt)?;
            let value = value_from_json(decl, &json).map_err(|_| ServiceError::Corrupt)?;
            Ok(Layer {
                scope: scope_of(s.scope.kind()),
                value,
                locked: s.locked,
                lock_reason: s.lock_reason.clone(),
            })
        })
        .collect()
}

fn resolved(decl: &SettingDecl, layers: &[Layer]) -> Result<Effective, ServiceError> {
    resolve(decl, layers).map_err(|_| ServiceError::Corrupt)
}

fn apply_status(decl: &SettingDecl) -> ApplyStatus {
    if decl.apply_mode.is_enforced_in_m2() {
        ApplyStatus::Applied
    } else {
        ApplyStatus::NotApplied
    }
}

/// The scope of the lowest lock among `layers`, when the key is one a lock blocks.
fn blocking_lock(decl: &SettingDecl, layers: &[Layer]) -> Option<Scope> {
    if decl.merge != Merge::Override {
        return None;
    }
    layers.iter().filter(|l| l.locked).map(|l| l.scope).min()
}

impl<'a, R: SettingsRepository + AuditLog> SettingsService<'a, R> {
    /// A view over `registry` and `repo`.
    pub fn new(registry: &'a Registry, repo: &'a mut R) -> Self {
        Self { registry, repo }
    }

    fn decl(&self, key: &str) -> Result<&'a SettingDecl, ServiceError> {
        let key = SettingKey::parse(key).map_err(|_| ServiceError::UnknownKey)?;
        self.registry.get(&key).ok_or(ServiceError::UnknownKey)
    }

    fn stored_layers(
        &self,
        decl: &SettingDecl,
        chain: &[ScopeRef],
    ) -> Result<Vec<StoredSetting>, ServiceError> {
        Ok(self.repo.layers(decl.key.as_str(), chain)?)
    }

    fn deny(
        &mut self,
        caller: &Caller,
        decl: &SettingDecl,
        target: &ScopeRef,
        refusal: &Refusal<'_>,
    ) -> ServiceError {
        let event = NewAuditEvent {
            actor: caller.actor.clone(),
            scope: audit_scope(target),
            action: refusal.action.to_owned(),
            resource: decl.key.as_str().to_owned(),
            result: AuditResult::Denied,
            before_json: refusal.before.map(|v| redacted_json(decl, v)),
            after_json: refusal.after.map(|v| redacted_json(decl, v)),
            correlation_id: caller.correlation_id.clone(),
        };
        // The refusal stands even if the record of it cannot be written.
        let _ = self.repo.append(&event);
        ServiceError::Denied(refusal.why)
    }

    /// The effective value of `key` over `chain` (the scopes to read, at most one per kind).
    ///
    /// # Errors
    /// [`ServiceError`]: unknown key, a scope the key does not allow, a bad chain, a store failure.
    pub fn get_effective(&self, key: &str, chain: &[ScopeRef]) -> Result<Effective, ServiceError> {
        let decl = self.decl(key)?;
        check_chain(decl, chain)?;
        let stored = self.stored_layers(decl, chain)?;
        resolved(decl, &to_layers(decl, &stored)?)
    }

    /// Sets `key` at `target` to `value` (JSON, read by the declared type). `chain` is the rest of the scopes in
    /// play (locks and the value the change is judged against come from it).
    ///
    /// # Errors
    /// [`ServiceError`]; a [`ServiceError::Denied`] has been appended to the audit log.
    pub fn set(
        &mut self,
        caller: &Caller,
        key: &str,
        target: &ScopeRef,
        value: &Value,
        chain: &[ScopeRef],
    ) -> Result<Change, ServiceError> {
        let decl = self.decl(key)?;
        let all = chain_with(chain, target);
        check_chain(decl, &all)?;
        let new = value_from_json(decl, value).map_err(ServiceError::Value)?;
        decl.validate_value(&new).map_err(ServiceError::Value)?;

        let stored = self.stored_layers(decl, &all)?;
        let layers = to_layers(decl, &stored)?;
        let target_scope = scope_of(target.kind());
        let current = stored.iter().find(|s| s.scope == *target);
        let current_layer = layers.iter().find(|l| l.scope == target_scope);

        if blocking_lock(decl, &layers).is_some_and(|lock| lock < target_scope) {
            let refusal = Refusal {
                action: "settings.set",
                before: current_layer.map(|l| &l.value),
                after: Some(&new),
                why: Denial::Locked,
            };
            return Err(self.deny(caller, decl, target, &refusal));
        }
        // Judged against what the layer holds now, or, when it holds nothing, against what applies without it.
        let rest: Vec<Layer> = layers
            .iter()
            .filter(|l| l.scope != target_scope)
            .cloned()
            .collect();
        let baseline = match current_layer {
            Some(l) => Some(l.value.clone()),
            None => resolved(decl, &rest)?.value,
        };
        if baseline
            .as_ref()
            .is_some_and(|b| would_widen(decl, b, &new))
        {
            let refusal = Refusal {
                action: "settings.set",
                before: baseline.as_ref(),
                after: Some(&new),
                why: Denial::Widens,
            };
            return Err(self.deny(caller, decl, target, &refusal));
        }

        let written = self.repo.set(&SetSetting {
            scope: target.clone(),
            key: decl.key.as_str().to_owned(),
            value_json: value_to_json(&new).to_string(),
            expected_version: current.map_or(0, |c| c.version),
            // A write does not lift or add a lock: nothing on the wire locks yet.
            locked: current.is_some_and(|c| c.locked),
            lock_reason: current.and_then(|c| c.lock_reason.clone()),
            audit: SettingAudit {
                actor: caller.actor.clone(),
                correlation_id: caller.correlation_id.clone(),
                before_json: current_layer.map(|l| redacted_json(decl, &l.value)),
                after_json: Some(redacted_json(decl, &new)),
            },
        })?;

        let after = self.stored_layers(decl, &all)?;
        let effective = resolved(decl, &to_layers(decl, &after)?)?;
        Ok(Change {
            effective,
            version: Some(written.version),
            changed: true,
            apply: apply_status(decl),
        })
    }

    /// Clears the value of `key` at `target`, so the next scope (or the default) applies.
    ///
    /// # Errors
    /// As [`SettingsService::set`]. A value that was not set is not an error: nothing changes and `changed` is
    /// false.
    pub fn reset(
        &mut self,
        caller: &Caller,
        key: &str,
        target: &ScopeRef,
        chain: &[ScopeRef],
    ) -> Result<Change, ServiceError> {
        let decl = self.decl(key)?;
        let all = chain_with(chain, target);
        check_chain(decl, &all)?;

        let stored = self.stored_layers(decl, &all)?;
        let layers = to_layers(decl, &stored)?;
        let target_scope = scope_of(target.kind());
        let before = resolved(decl, &layers)?;
        let Some(current) = stored.iter().find(|s| s.scope == *target) else {
            return Ok(Change {
                effective: before,
                version: None,
                changed: false,
                apply: apply_status(decl),
            });
        };
        let current_layer = layers.iter().find(|l| l.scope == target_scope);

        let locked_below = blocking_lock(decl, &layers).is_some_and(|lock| lock < target_scope);
        if current.locked || locked_below {
            let refusal = Refusal {
                action: "settings.clear",
                before: current_layer.map(|l| &l.value),
                after: None,
                why: Denial::Locked,
            };
            return Err(self.deny(caller, decl, target, &refusal));
        }
        let rest: Vec<Layer> = layers
            .iter()
            .filter(|l| l.scope != target_scope)
            .cloned()
            .collect();
        let after = resolved(decl, &rest)?;
        let widens = match (&before.value, &after.value) {
            (Some(b), Some(a)) => would_widen(decl, b, a),
            _ => false,
        };
        if widens {
            let refusal = Refusal {
                action: "settings.clear",
                before: current_layer.map(|l| &l.value),
                after: None,
                why: Denial::Widens,
            };
            return Err(self.deny(caller, decl, target, &refusal));
        }

        self.repo.clear(
            target,
            decl.key.as_str(),
            current.version,
            &SettingAudit {
                actor: caller.actor.clone(),
                correlation_id: caller.correlation_id.clone(),
                before_json: current_layer.map(|l| redacted_json(decl, &l.value)),
                after_json: None,
            },
        )?;
        Ok(Change {
            effective: after,
            version: None,
            changed: true,
            apply: apply_status(decl),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decl::{ApplyMode, Merge, Sensitivity, Sync};
    use crate::key::PackageId;
    use crate::value::SettingType;
    use emza_application::audit::AuditPage;
    use emza_application::settings::SettingsPage;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct MemoryStore {
        rows: BTreeMap<(String, String), StoredSetting>,
        write_audits: Vec<SettingAudit>,
        denials: Vec<NewAuditEvent>,
    }

    impl MemoryStore {
        fn row_key(scope: &ScopeRef, key: &str) -> (String, String) {
            (
                format!("{}:{}", scope.kind().as_str(), scope.id()),
                key.to_owned(),
            )
        }

        fn seed(&mut self, scope: &ScopeRef, key: &str, value_json: &str, locked: bool) {
            self.rows.insert(
                Self::row_key(scope, key),
                StoredSetting {
                    scope: scope.clone(),
                    key: key.to_owned(),
                    value_json: value_json.to_owned(),
                    version: 1,
                    locked,
                    lock_reason: locked.then(|| "locked by test".to_owned()),
                    updated_ms: 1,
                },
            );
        }
    }

    impl SettingsRepository for MemoryStore {
        fn get(&self, scope: &ScopeRef, key: &str) -> Result<Option<StoredSetting>, PortError> {
            Ok(self.rows.get(&Self::row_key(scope, key)).cloned())
        }

        fn layers(&self, key: &str, scopes: &[ScopeRef]) -> Result<Vec<StoredSetting>, PortError> {
            Ok(scopes
                .iter()
                .filter_map(|scope| self.rows.get(&Self::row_key(scope, key)).cloned())
                .collect())
        }

        fn set(&mut self, write: &SetSetting) -> Result<StoredSetting, PortError> {
            let key = Self::row_key(&write.scope, &write.key);
            let version = self.rows.get(&key).map_or(0, |row| row.version);
            if version != write.expected_version {
                return Err(PortError {
                    code: "E_STALE_VERSION",
                    message: "stale".to_owned(),
                    retryable: false,
                });
            }
            let row = StoredSetting {
                scope: write.scope.clone(),
                key: write.key.clone(),
                value_json: write.value_json.clone(),
                version: version + 1,
                locked: write.locked,
                lock_reason: write.lock_reason.clone(),
                updated_ms: 2,
            };
            self.rows.insert(key, row.clone());
            self.write_audits.push(write.audit.clone());
            Ok(row)
        }

        fn clear(
            &mut self,
            scope: &ScopeRef,
            key: &str,
            expected_version: u64,
            audit: &SettingAudit,
        ) -> Result<(), PortError> {
            let row_key = Self::row_key(scope, key);
            let Some(row) = self.rows.get(&row_key) else {
                return Err(PortError {
                    code: "E_NOT_FOUND",
                    message: "absent".to_owned(),
                    retryable: false,
                });
            };
            if row.version != expected_version {
                return Err(PortError {
                    code: "E_STALE_VERSION",
                    message: "stale".to_owned(),
                    retryable: false,
                });
            }
            self.rows.remove(&row_key);
            self.write_audits.push(audit.clone());
            Ok(())
        }

        fn list_page(
            &self,
            _scope: &ScopeRef,
            _after_key: Option<&str>,
            _limit: u32,
        ) -> Result<SettingsPage, PortError> {
            Ok(SettingsPage {
                items: Vec::new(),
                next_after_key: None,
            })
        }
    }

    impl AuditLog for MemoryStore {
        fn append(&mut self, event: &NewAuditEvent) -> Result<u64, PortError> {
            self.denials.push(event.clone());
            Ok(self.denials.len() as u64)
        }

        fn list_page(
            &self,
            _scope: &str,
            _before_id: Option<u64>,
            _limit: u32,
        ) -> Result<AuditPage, PortError> {
            Ok(AuditPage {
                events: Vec::new(),
                more: false,
            })
        }
    }

    fn decl(
        key: &str,
        ty: SettingType,
        default: Option<SettingValue>,
        sensitivity: Sensitivity,
        merge: Merge,
        apply_mode: ApplyMode,
    ) -> SettingDecl {
        let decl = SettingDecl {
            key: SettingKey::parse(key).expect("key"),
            ty,
            default,
            scopes: vec![Scope::User, Scope::Project, Scope::Thread],
            owner: PackageId::parse("emza/core").expect("owner"),
            apply_mode,
            sync: Sync::Synced,
            sensitivity,
            merge,
            lockable: true,
        };
        decl.validate().expect("declaration");
        decl
    }

    fn registry(decl: SettingDecl) -> Registry {
        let mut registry = Registry::new();
        registry.register(decl).expect("register");
        registry
    }

    fn scope(kind: ScopeKind, id: &str) -> ScopeRef {
        ScopeRef::new(kind, id).expect("scope")
    }

    fn caller() -> Caller {
        Caller {
            actor: "uid:test".to_owned(),
            correlation_id: Some("corr".to_owned()),
        }
    }

    fn security_bool(key: &str, default: bool, apply_mode: ApplyMode) -> SettingDecl {
        decl(
            key,
            SettingType::Bool,
            Some(SettingValue::Bool(default)),
            Sensitivity::Security,
            Merge::Intersect,
            apply_mode,
        )
    }

    #[test]
    fn widening_a_security_setting_is_denied_audited_and_not_written() {
        let registry = registry(security_bool("emza.core.allow", false, ApplyMode::Instant));
        let mut store = MemoryStore::default();
        let user = scope(ScopeKind::User, "u1");
        let err = {
            let mut service = SettingsService::new(&registry, &mut store);
            service
                .set(&caller(), "emza.core.allow", &user, &Value::Bool(true), &[])
                .expect_err("widening must be refused")
        };
        assert_eq!(err, ServiceError::Denied(Denial::Widens));
        assert!(store.rows.is_empty());
        assert_eq!(store.denials.len(), 1);
        assert_eq!(store.denials[0].result, AuditResult::Denied);
        assert_eq!(store.denials[0].action, "settings.set");
        assert_eq!(store.denials[0].actor, "uid:test");
    }

    #[test]
    fn narrowing_a_security_setting_is_written_and_combined() {
        let registry = registry(security_bool("emza.core.allow", true, ApplyMode::NextRun));
        let mut store = MemoryStore::default();
        let user = scope(ScopeKind::User, "u1");
        let change = {
            let mut service = SettingsService::new(&registry, &mut store);
            service
                .set(
                    &caller(),
                    "emza.core.allow",
                    &user,
                    &Value::Bool(false),
                    &[],
                )
                .expect("narrowing")
        };
        assert_eq!(change.effective.value, Some(SettingValue::Bool(false)));
        assert_eq!(change.version, Some(1));
        assert_eq!(change.apply, ApplyStatus::Applied);
        assert_eq!(store.write_audits.len(), 1);
    }

    #[test]
    fn clearing_a_restriction_widens_access_and_is_denied() {
        let registry = registry(security_bool("emza.core.allow", true, ApplyMode::Instant));
        let mut store = MemoryStore::default();
        let user = scope(ScopeKind::User, "u1");
        store.seed(&user, "emza.core.allow", "false", false);
        let err = {
            let mut service = SettingsService::new(&registry, &mut store);
            service
                .reset(&caller(), "emza.core.allow", &user, &[])
                .expect_err("reset widens")
        };
        assert_eq!(err, ServiceError::Denied(Denial::Widens));
        assert!(
            store
                .rows
                .contains_key(&MemoryStore::row_key(&user, "emza.core.allow"))
        );
        assert_eq!(store.denials.len(), 1);
        assert_eq!(store.denials[0].action, "settings.clear");
    }

    #[test]
    fn a_lower_lock_blocks_an_override_write_above_it() {
        let registry = registry(decl(
            "emza.core.mode",
            SettingType::Bool,
            Some(SettingValue::Bool(false)),
            Sensitivity::Normal,
            Merge::Override,
            ApplyMode::Instant,
        ));
        let mut store = MemoryStore::default();
        let user = scope(ScopeKind::User, "u1");
        let project = scope(ScopeKind::Project, "p1");
        store.seed(&user, "emza.core.mode", "false", true);
        let err = {
            let mut service = SettingsService::new(&registry, &mut store);
            service
                .set(
                    &caller(),
                    "emza.core.mode",
                    &project,
                    &Value::Bool(true),
                    std::slice::from_ref(&user),
                )
                .expect_err("lock")
        };
        assert_eq!(err, ServiceError::Denied(Denial::Locked));
        assert_eq!(store.rows.len(), 1);
        assert_eq!(store.denials.len(), 1);
    }

    #[test]
    fn secret_references_are_redacted_from_write_audit_payloads() {
        let registry = registry(decl(
            "emza.core.token",
            SettingType::Text {
                min_chars: 0,
                max_chars: 128,
            },
            None,
            Sensitivity::Secret,
            Merge::Override,
            ApplyMode::Instant,
        ));
        let mut store = MemoryStore::default();
        let user = scope(ScopeKind::User, "u1");
        {
            let mut service = SettingsService::new(&registry, &mut store);
            service
                .set(
                    &caller(),
                    "emza.core.token",
                    &user,
                    &Value::String("keychain:emza/token".to_owned()),
                    &[],
                )
                .expect("secret reference");
        }
        assert_eq!(store.write_audits.len(), 1);
        let audit = &store.write_audits[0];
        assert_eq!(audit.after_json.as_deref(), Some("\"[redacted]\""));
        assert!(
            !audit
                .after_json
                .as_deref()
                .expect("json")
                .contains("keychain")
        );
        assert_eq!(
            store.rows[&MemoryStore::row_key(&user, "emza.core.token")].value_json,
            "\"keychain:emza/token\""
        );
    }

    #[test]
    fn unsupported_apply_modes_are_stored_but_reported_not_applied() {
        for mode in [
            ApplyMode::SessionRestart,
            ApplyMode::AppRestart,
            ApplyMode::Approval,
        ] {
            let registry = registry(security_bool("emza.core.allow", true, mode));
            let mut store = MemoryStore::default();
            let user = scope(ScopeKind::User, "u1");
            let change = {
                let mut service = SettingsService::new(&registry, &mut store);
                service
                    .set(
                        &caller(),
                        "emza.core.allow",
                        &user,
                        &Value::Bool(false),
                        &[],
                    )
                    .expect("set")
            };
            assert_eq!(change.apply, ApplyStatus::NotApplied, "{mode:?}");
        }
    }

    #[test]
    fn duplicate_chain_scopes_and_reset_of_an_absent_layer_are_handled() {
        let registry = registry(security_bool("emza.core.allow", true, ApplyMode::Instant));
        let mut store = MemoryStore::default();
        let user = scope(ScopeKind::User, "u1");
        let other_user = scope(ScopeKind::User, "u2");
        let project = scope(ScopeKind::Project, "p1");
        {
            let mut service = SettingsService::new(&registry, &mut store);
            assert_eq!(
                service
                    .set(
                        &caller(),
                        "emza.core.allow",
                        &project,
                        &Value::Bool(false),
                        &[user.clone(), other_user],
                    )
                    .expect_err("duplicate user scope"),
                ServiceError::InvalidChain
            );
            let unchanged = service
                .reset(&caller(), "emza.core.allow", &user, &[])
                .expect("absent reset is a no-op");
            assert!(!unchanged.changed);
            assert_eq!(unchanged.version, None);
        }
    }
}
