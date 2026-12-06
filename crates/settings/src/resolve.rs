//! The pure resolver of ADR-0011 #6: layers in, effective value plus inspector data out.
//!
//! Rules:
//! - `Override`: the highest-precedence layer wins.
//! - `Intersect` / `UnionDeny`: every layer that is set is combined (ADR-0011 #3, #6), so an intersection is
//!   never wider than any scope that set a value. The default joins only when no layer is set (an empty
//!   allowlist default must not erase what a scope grants).
//! - A lock (ADR-0011 #4) only blocks `override`: layers with a higher precedence than the lowest lock are
//!   ignored and reported as [`LayerOutcome::BlockedByLock`]. For `intersect` / `union_deny` a higher layer can
//!   only narrow (or only add denials), so it cannot beat the lock: every layer stays `Used`, and
//!   [`Effective::lock`] still reports the lock for the inspector.
//! - A `device` key ignores the chain: its single `Device` layer, or the default.

use std::collections::BTreeSet;

use crate::decl::{Merge, SettingDecl};
use crate::error::{ResolveError, ValueError};
use crate::scope::Scope;
use crate::value::SettingValue;

/// One stored value at one scope kind (the caller picks the instance: this thread, this project, ...).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    /// Scope kind.
    pub scope: Scope,
    /// The value (validated by the resolver).
    pub value: SettingValue,
    /// Whether this scope locks the value against scopes of higher precedence.
    pub locked: bool,
    /// Why it is locked (shown in the inspector).
    pub lock_reason: Option<String>,
}

impl Layer {
    /// An unlocked layer.
    pub fn new(scope: Scope, value: SettingValue) -> Self {
        Self {
            scope,
            value,
            locked: false,
            lock_reason: None,
        }
    }

    /// A locked layer.
    pub fn locked(scope: Scope, value: SettingValue, reason: Option<String>) -> Self {
        Self {
            scope,
            value,
            locked: true,
            lock_reason: reason,
        }
    }
}

/// Where the effective value came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectiveSource {
    /// The declared default (or nothing, for a secret that is unset).
    Default,
    /// One scope.
    Scope(Scope),
    /// Several scopes combined by `intersect` or `union_deny`.
    Combined(Vec<Scope>),
}

/// Why the value is what it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// No layer set: the default.
    Default,
    /// The most specific layer won.
    MostSpecific,
    /// Intersection of the layers in effect.
    Intersection,
    /// Union of the denials of the layers in effect.
    UnionOfDenials,
}

/// A lock in effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lock {
    /// Scope that holds the lock.
    pub scope: Scope,
    /// Reason given by whoever locked.
    pub reason: Option<String>,
}

/// What happened to one layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerOutcome {
    /// Contributed to the value.
    Used,
    /// Beaten by a layer of higher precedence (`override` only).
    Overridden,
    /// Ignored because a lock sits below it.
    BlockedByLock,
}

/// Per-layer line of the inspector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerReport {
    /// Scope kind.
    pub scope: Scope,
    /// What became of it.
    pub outcome: LayerOutcome,
}

/// How to get back to the default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResetHint {
    /// The lock to lift first, if any (at this scope). Only `override` keys: a lock does not block the combining
    /// merges, so there is nothing to lift before clearing their layers.
    pub unlock_at: Option<Scope>,
    /// Scopes whose stored value to clear to fall back to the default (lowest first).
    pub clear: Vec<Scope>,
}

/// Inspector output: value, source, lock, reason and reset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effective {
    /// The value; `None` only for a `secret` key that no scope has set.
    pub value: Option<SettingValue>,
    /// Where it came from.
    pub source: EffectiveSource,
    /// The lock in effect, if any.
    pub lock: Option<Lock>,
    /// Why this value.
    pub reason: Reason,
    /// How to reset.
    pub reset: ResetHint,
    /// One line per layer, lowest precedence first.
    pub layers: Vec<LayerReport>,
}

fn check_layers(decl: &SettingDecl, layers: &[Layer]) -> Result<Vec<Layer>, ResolveError> {
    let mut seen = BTreeSet::new();
    for l in layers {
        if l.scope == Scope::Default {
            return Err(ResolveError::DefaultLayer);
        }
        if !decl.scopes.contains(&l.scope) {
            return Err(ResolveError::ScopeNotAllowed(l.scope));
        }
        if !seen.insert(l.scope) {
            return Err(ResolveError::DuplicateScope(l.scope));
        }
        if l.locked && !decl.lockable {
            return Err(ResolveError::NotLockable(l.scope));
        }
        decl.validate_value(&l.value)
            .map_err(|error| ResolveError::Value {
                scope: l.scope,
                error,
            })?;
    }
    let mut sorted = layers.to_vec();
    sorted.sort_by_key(|l| l.scope);
    Ok(sorted)
}

fn combine(merge: Merge, a: &SettingValue, b: &SettingValue) -> Option<SettingValue> {
    use SettingValue::{Bool, Int, Set};
    match (merge, a, b) {
        (Merge::Intersect, Bool(x), Bool(y)) => Some(Bool(*x && *y)),
        (Merge::Intersect, Int(x), Int(y)) => Some(Int(*x.min(y))),
        (Merge::Intersect, Set(x), Set(y)) => Some(Set(x.intersection(y).cloned().collect())),
        (Merge::UnionDeny, Bool(x), Bool(y)) => Some(Bool(*x || *y)),
        (Merge::UnionDeny, Set(x), Set(y)) => Some(Set(x.union(y).cloned().collect())),
        _ => None,
    }
}

/// Resolve one key from the stored layers. Layers may come in any order; at most one per scope kind.
///
/// # Errors
/// [`ResolveError`] for an invalid declaration, a scope the key does not allow, a duplicate scope, a lock on a
/// key that is not lockable, or an invalid value.
pub fn resolve(decl: &SettingDecl, layers: &[Layer]) -> Result<Effective, ResolveError> {
    decl.validate().map_err(ResolveError::Decl)?;
    let sorted = check_layers(decl, layers)?;

    let lock_layer = sorted.iter().find(|l| l.locked);
    let lock = lock_layer.map(|l| Lock {
        scope: l.scope,
        reason: l.lock_reason.clone(),
    });
    // A lock blocks only `override`; combining merges let every set layer take part.
    let lock_blocks = decl.merge == Merge::Override;
    let in_effect: Vec<&Layer> = sorted
        .iter()
        .filter(|l| !lock_blocks || lock_layer.is_none_or(|k| l.scope <= k.scope))
        .collect();

    let mut reports: Vec<LayerReport> = sorted
        .iter()
        .map(|l| LayerReport {
            scope: l.scope,
            outcome: if in_effect.iter().any(|e| e.scope == l.scope) {
                LayerOutcome::Used
            } else {
                LayerOutcome::BlockedByLock
            },
        })
        .collect();

    let reset = ResetHint {
        unlock_at: lock.as_ref().filter(|_| lock_blocks).map(|k| k.scope),
        clear: sorted.iter().map(|l| l.scope).collect(),
    };

    let Some(top) = in_effect.last() else {
        return Ok(Effective {
            value: decl.default.clone(),
            source: EffectiveSource::Default,
            lock,
            reason: Reason::Default,
            reset,
            layers: reports,
        });
    };

    if decl.merge == Merge::Override || decl.is_device() {
        for r in &mut reports {
            if r.outcome == LayerOutcome::Used && r.scope != top.scope {
                r.outcome = LayerOutcome::Overridden;
            }
        }
        return Ok(Effective {
            value: Some(top.value.clone()),
            source: EffectiveSource::Scope(top.scope),
            lock,
            reason: Reason::MostSpecific,
            reset,
            layers: reports,
        });
    }

    let mut acc = top.value.clone();
    for l in in_effect.iter().rev().skip(1) {
        acc = combine(decl.merge, &acc, &l.value).ok_or(ResolveError::Value {
            scope: l.scope,
            error: ValueError::TypeMismatch,
        })?;
    }
    let scopes: Vec<Scope> = in_effect.iter().map(|l| l.scope).collect();
    let source = match scopes.as_slice() {
        [one] => EffectiveSource::Scope(*one),
        _ => EffectiveSource::Combined(scopes),
    };
    let reason = if decl.merge == Merge::Intersect {
        Reason::Intersection
    } else {
        Reason::UnionOfDenials
    };
    Ok(Effective {
        value: Some(acc),
        source,
        lock,
        reason,
        reset,
        layers: reports,
    })
}

/// Would replacing `current` with `new` widen what is allowed (more privilege, more spend, fewer denials)?
/// Always `false` for `override` keys. A mismatched pair counts as widening (the conservative answer). The `set`
/// path of R2-22 uses it to refuse expansion at any scope (ADR-0011 #5, `approval` is not executed yet).
pub fn would_widen(decl: &SettingDecl, current: &SettingValue, new: &SettingValue) -> bool {
    use SettingValue::{Bool, Int, Set};
    match (decl.merge, current, new) {
        (Merge::Override, ..) => false,
        (Merge::Intersect, Bool(c), Bool(n)) => *n && !*c,
        (Merge::Intersect, Int(c), Int(n)) => n > c,
        (Merge::Intersect, Set(c), Set(n)) => !n.is_subset(c),
        (Merge::UnionDeny, Bool(c), Bool(n)) => *c && !*n,
        (Merge::UnionDeny, Set(c), Set(n)) => !n.is_superset(c),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decl::{ApplyMode, Sensitivity, Sync};
    use crate::error::{DeclError, ValueError};
    use crate::key::{PackageId, SettingKey};
    use crate::value::SettingType;

    fn set(items: &[&str]) -> SettingValue {
        SettingValue::Set(items.iter().map(|s| (*s).to_owned()).collect())
    }

    fn decl(
        ty: SettingType,
        default: Option<SettingValue>,
        scopes: Vec<Scope>,
        sensitivity: Sensitivity,
        merge: Merge,
    ) -> SettingDecl {
        SettingDecl {
            key: SettingKey::parse("emza.core.test").expect("key"),
            ty,
            default,
            scopes,
            owner: PackageId::parse("emza/core").expect("owner"),
            apply_mode: ApplyMode::Instant,
            sync: Sync::Synced,
            sensitivity,
            merge,
            lockable: true,
        }
    }

    fn chain_scopes() -> Vec<Scope> {
        Scope::CHAIN[1..].to_vec()
    }

    #[test]
    fn override_order_matches_adr_0011() {
        // Conceptually there are eight layers counting the implicit default. Bit 0 varies the
        // default; bits 1..=7 vary the storable chain scopes, so every 2^8 presence combination is
        // exercised even though Default itself cannot be passed as a stored layer.
        for mask in 0..256u16 {
            let default = i64::from(mask & 1 == 1);
            let mut decl = decl(
                SettingType::Int { min: 0, max: 10 },
                Some(SettingValue::Int(default)),
                chain_scopes(),
                Sensitivity::Normal,
                Merge::Override,
            );
            decl.lockable = false;
            let mut layers = Vec::new();
            let mut expected = (default, EffectiveSource::Default);
            for bit in 1..=7u16 {
                if mask & (1 << bit) == 0 {
                    continue;
                }
                let scope = Scope::CHAIN[bit as usize];
                let value = i64::from(bit) + 2;
                layers.push(Layer::new(scope, SettingValue::Int(value)));
                expected = (value, EffectiveSource::Scope(scope));
            }
            let eff = resolve(&decl, &layers).expect("resolve");
            assert_eq!(
                eff.value,
                Some(SettingValue::Int(expected.0)),
                "mask {mask:08b}"
            );
            assert_eq!(eff.source, expected.1, "mask {mask:08b}");
        }
    }

    #[test]
    fn membership_wins_over_team_instance() {
        let mut decl = decl(
            SettingType::Int { min: 0, max: 10 },
            Some(SettingValue::Int(0)),
            chain_scopes(),
            Sensitivity::Normal,
            Merge::Override,
        );
        decl.lockable = false;
        let eff = resolve(
            &decl,
            &[
                Layer::new(Scope::TeamInstance, SettingValue::Int(3)),
                Layer::new(Scope::Membership, SettingValue::Int(4)),
            ],
        )
        .expect("resolve");
        assert_eq!(eff.value, Some(SettingValue::Int(4)));
        assert_eq!(eff.source, EffectiveSource::Scope(Scope::Membership));
    }

    #[test]
    fn intersect_is_never_wider_than_any_scope() {
        let decl = decl(
            SettingType::Set {
                max_items: 8,
                max_item_chars: 8,
            },
            Some(set(&[])),
            vec![Scope::User, Scope::Project, Scope::Thread],
            Sensitivity::Security,
            Merge::Intersect,
        );
        let user = set(&["a", "b", "c"]);
        let project = set(&["b", "c", "d"]);
        let thread = set(&["c", "d", "e"]);
        let eff = resolve(
            &decl,
            &[
                Layer::new(Scope::User, user.clone()),
                Layer::new(Scope::Project, project.clone()),
                Layer::new(Scope::Thread, thread.clone()),
            ],
        )
        .expect("resolve");
        let Some(SettingValue::Set(actual)) = eff.value.clone() else {
            panic!("set expected");
        };
        for layer in [&user, &project, &thread] {
            let SettingValue::Set(wide) = layer else {
                panic!("set expected");
            };
            assert!(actual.is_subset(wide), "{actual:?} wider than {wide:?}");
        }
        assert_eq!(SettingValue::Set(actual), set(&["c"]));
    }

    #[test]
    fn union_deny_is_the_union_of_the_deny_lists() {
        let decl = decl(
            SettingType::Set {
                max_items: 8,
                max_item_chars: 8,
            },
            Some(set(&[])),
            vec![Scope::User, Scope::Thread],
            Sensitivity::Security,
            Merge::UnionDeny,
        );
        let eff = resolve(
            &decl,
            &[
                Layer::new(Scope::User, set(&["a", "b"])),
                Layer::new(Scope::Thread, set(&["b", "c"])),
            ],
        )
        .expect("resolve");
        assert_eq!(eff.value, Some(set(&["a", "b", "c"])));
        assert_eq!(eff.reason, Reason::UnionOfDenials);
    }

    #[test]
    fn lock_always_wins_and_the_inspector_says_how_to_reset() {
        let decl = decl(
            SettingType::Int { min: 0, max: 10 },
            Some(SettingValue::Int(0)),
            chain_scopes(),
            Sensitivity::Normal,
            Merge::Override,
        );
        let eff = resolve(
            &decl,
            &[
                Layer::new(Scope::User, SettingValue::Int(1)),
                Layer::locked(
                    Scope::Project,
                    SettingValue::Int(3),
                    Some("project policy".to_owned()),
                ),
                Layer::new(Scope::Thread, SettingValue::Int(6)),
                Layer::new(Scope::TaskRun, SettingValue::Int(7)),
            ],
        )
        .expect("resolve");
        assert_eq!(eff.value, Some(SettingValue::Int(3)));
        assert_eq!(eff.source, EffectiveSource::Scope(Scope::Project));
        assert_eq!(eff.reason, Reason::MostSpecific);
        assert_eq!(
            eff.lock,
            Some(Lock {
                scope: Scope::Project,
                reason: Some("project policy".to_owned())
            })
        );
        assert_eq!(eff.reset.unlock_at, Some(Scope::Project));
        assert_eq!(
            eff.reset.clear,
            vec![Scope::User, Scope::Project, Scope::Thread, Scope::TaskRun]
        );
        assert_eq!(
            eff.layers,
            vec![
                LayerReport {
                    scope: Scope::User,
                    outcome: LayerOutcome::Overridden
                },
                LayerReport {
                    scope: Scope::Project,
                    outcome: LayerOutcome::Used
                },
                LayerReport {
                    scope: Scope::Thread,
                    outcome: LayerOutcome::BlockedByLock
                },
                LayerReport {
                    scope: Scope::TaskRun,
                    outcome: LayerOutcome::BlockedByLock
                },
            ]
        );
    }

    #[test]
    fn security_and_spend_keys_reject_merge_override() {
        for sensitivity in [Sensitivity::Security, Sensitivity::Spend] {
            let decl = decl(
                SettingType::Bool,
                Some(SettingValue::Bool(true)),
                vec![Scope::User],
                sensitivity,
                Merge::Override,
            );
            assert_eq!(decl.validate(), Err(DeclError::SensitiveOverride));
        }
    }

    #[test]
    fn secret_key_rejects_values_and_accepts_only_references() {
        let decl = decl(
            SettingType::Text {
                min_chars: 0,
                max_chars: 128,
            },
            None,
            vec![Scope::User],
            Sensitivity::Secret,
            Merge::Override,
        );
        assert_eq!(decl.validate(), Ok(()));
        assert_eq!(
            decl.validate_value(&SettingValue::Text("secret".to_owned())),
            Err(ValueError::SecretValueRejected)
        );
        assert_eq!(
            decl.validate_value(&SettingValue::SecretRef("vault/prod/token".to_owned())),
            Ok(())
        );
        assert_eq!(
            decl.validate_value(&SettingValue::SecretRef("BAD REF".to_owned())),
            Err(ValueError::SecretRefInvalid)
        );
    }

    #[test]
    fn wrong_namespace_type_range_or_length_is_rejected() {
        let mut wrong_owner = decl(
            SettingType::Int { min: 1, max: 5 },
            Some(SettingValue::Int(1)),
            vec![Scope::User],
            Sensitivity::Normal,
            Merge::Override,
        );
        wrong_owner.owner = PackageId::parse("other/core").expect("owner");
        assert_eq!(wrong_owner.validate(), Err(DeclError::OwnerMismatch));

        let int_decl = decl(
            SettingType::Int { min: 1, max: 5 },
            Some(SettingValue::Int(1)),
            vec![Scope::User],
            Sensitivity::Normal,
            Merge::Override,
        );
        assert_eq!(
            int_decl.validate_value(&SettingValue::Bool(true)),
            Err(ValueError::TypeMismatch)
        );
        assert_eq!(
            int_decl.validate_value(&SettingValue::Int(6)),
            Err(ValueError::OutOfRange { min: 1, max: 5 })
        );

        let text = decl(
            SettingType::Text {
                min_chars: 1,
                max_chars: 3,
            },
            Some(SettingValue::Text("a".to_owned())),
            vec![Scope::User],
            Sensitivity::Normal,
            Merge::Override,
        );
        assert_eq!(
            text.validate_value(&SettingValue::Text("too long".to_owned())),
            Err(ValueError::TextLength { min: 1, max: 3 })
        );
    }

    #[test]
    fn device_dimension_is_separate_from_the_precedence_chain() {
        let mut decl = decl(
            SettingType::Int { min: 0, max: 10 },
            Some(SettingValue::Int(0)),
            vec![Scope::Device],
            Sensitivity::Normal,
            Merge::Override,
        );
        decl.sync = Sync::DeviceOnly;
        assert_eq!(
            resolve(&decl, &[Layer::new(Scope::User, SettingValue::Int(2))]),
            Err(ResolveError::ScopeNotAllowed(Scope::User))
        );
        let eff = resolve(&decl, &[Layer::new(Scope::Device, SettingValue::Int(2))])
            .expect("device resolve");
        assert_eq!(eff.value, Some(SettingValue::Int(2)));
        assert_eq!(eff.source, EffectiveSource::Scope(Scope::Device));
    }

    #[test]
    fn lock_does_not_widen_intersect_above_it() {
        let decl = decl(
            SettingType::Set {
                max_items: 8,
                max_item_chars: 8,
            },
            Some(set(&[])),
            vec![Scope::Project, Scope::Thread],
            Sensitivity::Security,
            Merge::Intersect,
        );
        let layers = [
            Layer::locked(Scope::Project, set(&["a", "b"]), None),
            Layer::new(Scope::Thread, set(&["a"])),
        ];
        let eff = resolve(&decl, &layers).expect("resolve");
        assert_eq!(eff.value, Some(set(&["a"])));
        assert!(eff.layers.iter().all(|l| l.outcome == LayerOutcome::Used));
        assert_eq!(eff.lock.map(|l| l.scope), Some(Scope::Project));
    }
}
