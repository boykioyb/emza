//! `settings.*` in the daemon (R2-22, ADR-0011): the core declarations, and the join of the wire DTOs of
//! `emza-protocol` with the service of `emza-settings` over the store the daemon already holds.
//!
//! `emza-settings` knows nothing of the wire or of storage, `emza-protocol` nothing of declarations: this is the
//! only place that holds both. No key is wired to a behaviour of the runtime here.

use emza_application::settings::{ScopeKind, ScopeRef};
use emza_protocol::{
    ApplyState, ErrorBody, LayerOutcome as WireOutcome, SETTING_CHAIN_MAX, SETTING_VALUE_MAX_BYTES,
    SettingLayer, SettingLock, SettingReason, SettingReset, SettingResult, SettingScope,
    SettingSource, SettingsCommand, SourceKind, setting_error,
};
use emza_settings::{
    ApplyMode, ApplyStatus, Caller, Change, Denial, Effective, EffectiveSource, LayerOutcome,
    Merge, PackageId, Reason, Registry, Scope, Sensitivity, ServiceError, SettingDecl, SettingKey,
    SettingType, SettingValue, SettingsService, Sync as SyncMode, value_to_json,
};

use super::{Wiring, failure};

/// The key of the interface language. Declared in the core, not in a package, so that M3 (localization,
/// ADR-0033) has a key to read and write before any package can declare one (R2-44).
pub const LOCALE_KEY: &str = "emza.core.locale";

/// The declarations the daemon itself owns: **one**, `emza.core.locale`.
///
/// It lives here, in one place, because the composition root is the only code that may declare on behalf of
/// `emza/core`; packages declare their own keys through their manifest. A choice of `vi | ja | en`, kept per user,
/// `en` until the user picks another, applied at once, an ordinary preference: nothing to approve, nothing to
/// lock.
pub fn core_registry() -> Registry {
    let mut registry = Registry::new();
    if let Some(decl) = locale_decl() {
        // The declaration is a constant of this build. If it ever stops validating, the daemon runs without the
        // key (every `settings.*` call on it answers `setting_unknown`) rather than refusing to start.
        let _ = registry.register(decl);
    }
    registry
}

fn locale_decl() -> Option<SettingDecl> {
    Some(SettingDecl {
        key: SettingKey::parse(LOCALE_KEY).ok()?,
        ty: SettingType::Choice {
            variants: ["vi", "ja", "en"].map(str::to_owned).to_vec(),
        },
        default: Some(SettingValue::Choice("en".to_owned())),
        scopes: vec![Scope::User],
        owner: PackageId::parse("emza/core").ok()?,
        apply_mode: ApplyMode::Instant,
        sync: SyncMode::DeviceOnly,
        sensitivity: Sensitivity::Normal,
        merge: Merge::Override,
        lockable: false,
    })
}

fn refusal(code: &str, message: &str, retryable: bool) -> ErrorBody {
    failure(code, message, retryable)
}

fn invalid_chain() -> ErrorBody {
    refusal(setting_error::INVALID_CHAIN, "invalid scope chain", false)
}

fn scope_ref(scope: &SettingScope) -> Result<ScopeRef, ErrorBody> {
    let kind = ScopeKind::parse(&scope.scope).ok_or_else(invalid_chain)?;
    ScopeRef::new(kind, &scope.id).map_err(|_| invalid_chain())
}

fn chain_refs(chain: &[SettingScope]) -> Result<Vec<ScopeRef>, ErrorBody> {
    if chain.len() > SETTING_CHAIN_MAX {
        return Err(invalid_chain());
    }
    chain.iter().map(scope_ref).collect()
}

/// The error a service failure becomes on the wire: fixed sentences, never a value.
fn wire_error(error: &ServiceError) -> ErrorBody {
    match error {
        ServiceError::UnknownKey => refusal(setting_error::UNKNOWN, "unknown setting", false),
        ServiceError::ScopeNotAllowed(_) => refusal(
            setting_error::SCOPE_NOT_ALLOWED,
            "scope not allowed for this setting",
            false,
        ),
        ServiceError::InvalidChain => invalid_chain(),
        ServiceError::Value(_) => {
            refusal(setting_error::INVALID_VALUE, "invalid setting value", false)
        }
        ServiceError::Denied(Denial::Widens) => refusal(
            setting_error::WIDENING_DENIED,
            "change would widen what is allowed and cannot be approved yet",
            false,
        ),
        ServiceError::Denied(Denial::Locked) => {
            refusal(setting_error::LOCKED, "setting is locked", false)
        }
        ServiceError::Conflict => refusal(
            setting_error::CONFLICT,
            "setting changed meanwhile, read it again",
            true,
        ),
        // The store refused the input (a value over its limit): the caller's value, not a daemon fault.
        ServiceError::Port(port) if port.code == "E_INVALID_INPUT" => {
            refusal(setting_error::INVALID_VALUE, "invalid setting value", false)
        }
        ServiceError::Corrupt | ServiceError::Port(_) => {
            refusal(setting_error::INTERNAL, "settings are unavailable", false)
        }
    }
}

fn source_dto(source: &EffectiveSource) -> SettingSource {
    match source {
        EffectiveSource::Default => SettingSource {
            kind: SourceKind::Default,
            scopes: Vec::new(),
        },
        EffectiveSource::Scope(scope) => SettingSource {
            kind: SourceKind::Scope,
            scopes: vec![scope.as_str().to_owned()],
        },
        EffectiveSource::Combined(scopes) => SettingSource {
            kind: SourceKind::Combined,
            scopes: scopes.iter().map(|s| s.as_str().to_owned()).collect(),
        },
    }
}

fn reason_dto(reason: Reason) -> SettingReason {
    match reason {
        Reason::Default => SettingReason::Default,
        Reason::MostSpecific => SettingReason::MostSpecific,
        Reason::Intersection => SettingReason::Intersection,
        Reason::UnionOfDenials => SettingReason::UnionOfDenials,
    }
}

fn outcome_dto(outcome: LayerOutcome) -> WireOutcome {
    match outcome {
        LayerOutcome::Used => WireOutcome::Used,
        LayerOutcome::Overridden => WireOutcome::Overridden,
        LayerOutcome::BlockedByLock => WireOutcome::BlockedByLock,
    }
}

/// The reply for `effective`. A secret key never gets its value (or its reference) onto the wire.
fn result_dto(decl: &SettingDecl, effective: &Effective, change: Option<&Change>) -> SettingResult {
    let secret = decl.is_secret();
    SettingResult {
        key: decl.key.as_str().to_owned(),
        value: if secret {
            None
        } else {
            effective.value.as_ref().map(value_to_json)
        },
        redacted: secret,
        source: source_dto(&effective.source),
        reason: reason_dto(effective.reason),
        lock: effective.lock.as_ref().map(|lock| SettingLock {
            scope: lock.scope.as_str().to_owned(),
            reason: lock.reason.clone(),
        }),
        reset: SettingReset {
            unlock_at: effective.reset.unlock_at.map(|s| s.as_str().to_owned()),
            clear: effective
                .reset
                .clear
                .iter()
                .map(|s| s.as_str().to_owned())
                .collect(),
        },
        layers: effective
            .layers
            .iter()
            .map(|layer| SettingLayer {
                scope: layer.scope.as_str().to_owned(),
                outcome: outcome_dto(layer.outcome),
            })
            .collect(),
        version: change.and_then(|c| c.version),
        changed: change.map(|c| c.changed),
        apply: change.map(|c| match c.apply {
            ApplyStatus::Applied => ApplyState::Applied,
            ApplyStatus::NotApplied => ApplyState::NotApplied,
        }),
    }
}

/// The request id as the audit's correlation id, when it is plain enough for the audit log to take (the log
/// refuses a long field or one with a control character, and the whole change would fail with it).
pub(super) fn correlation(request_id: &str) -> Option<String> {
    (!request_id.is_empty() && request_id.len() <= 128 && !request_id.chars().any(char::is_control))
        .then(|| request_id.to_owned())
}

impl Wiring {
    /// Serves one `settings.*` command on the daemon's own store. `actor` comes from the connection.
    pub(super) fn settings(
        &mut self,
        actor: &str,
        command: &SettingsCommand,
    ) -> Result<SettingResult, ErrorBody> {
        let caller = Caller {
            actor: actor.to_owned(),
            correlation_id: correlation(command.request_id()),
        };
        let registry = &self.settings;
        let mut repo = self.repository_mut();
        let mut service = SettingsService::new(registry, &mut *repo);
        let (key, change) = match command {
            SettingsCommand::GetEffective { key, chain, .. } => {
                let chain = chain_refs(chain)?;
                let effective = service
                    .get_effective(key, &chain)
                    .map_err(|e| wire_error(&e))?;
                (key, (effective, None))
            }
            SettingsCommand::Set {
                key,
                scope,
                value,
                chain,
                ..
            } => {
                if value.to_string().len() > SETTING_VALUE_MAX_BYTES {
                    return Err(wire_error(&ServiceError::Value(
                        emza_settings::ValueError::TypeMismatch,
                    )));
                }
                let target = scope_ref(scope)?;
                let chain = chain_refs(chain)?;
                let change = service
                    .set(&caller, key, &target, value, &chain)
                    .map_err(|e| wire_error(&e))?;
                (key, (change.effective.clone(), Some(change)))
            }
            SettingsCommand::Reset {
                key, scope, chain, ..
            } => {
                let target = scope_ref(scope)?;
                let chain = chain_refs(chain)?;
                let change = service
                    .reset(&caller, key, &target, &chain)
                    .map_err(|e| wire_error(&e))?;
                (key, (change.effective.clone(), Some(change)))
            }
        };
        // The service found the declaration to answer; find it again to describe the value.
        let decl = SettingKey::parse(key)
            .ok()
            .and_then(|k| registry.get(&k))
            .ok_or_else(|| wire_error(&ServiceError::UnknownKey))?;
        Ok(result_dto(decl, &change.0, change.1.as_ref()))
    }
}
