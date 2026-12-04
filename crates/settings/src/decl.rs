//! `SettingDecl`: what a setting is (plan 5.2, ADR-0011 #1).

use crate::error::DeclError;
use crate::key::{PackageId, SettingKey};
use crate::scope::Scope;
use crate::value::{SettingType, SettingValue, validate_value};

/// How values of different scopes combine (ADR-0011 #1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Merge {
    /// The most specific scope wins.
    Override,
    /// The strictest value wins: AND for bool, minimum for int, set intersection. For permissions,
    /// capabilities, allowlists, spend and quota.
    Intersect,
    /// Deny lists add up: OR for bool, set union.
    UnionDeny,
}

/// What kind of risk a key carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sensitivity {
    /// An ordinary preference.
    Normal,
    /// Permission, capability or allowlist: cannot use `merge = override`.
    Security,
    /// Spend or quota: cannot use `merge = override`.
    Spend,
    /// Holds a reference to a secret, never a value.
    Secret,
}

/// When a changed value takes effect. Only the first three are enforced in M2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApplyMode {
    /// Immediately.
    Instant,
    /// For the next request.
    NextRequest,
    /// For the next run.
    NextRun,
    /// After the session restarts (declared and stored, not enforced yet).
    SessionRestart,
    /// After the app restarts (declared and stored, not enforced yet).
    AppRestart,
    /// After a human approves (declared and stored, not enforced yet).
    Approval,
}

impl ApplyMode {
    /// True when the M2 runtime can really apply this mode; the others are stored and reported `not_applied`.
    pub const fn is_enforced_in_m2(self) -> bool {
        matches!(self, Self::Instant | Self::NextRequest | Self::NextRun)
    }
}

/// Whether values leave the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sync {
    /// Stays on this device.
    DeviceOnly,
    /// May be synced between the user's devices.
    Synced,
}

/// A setting declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingDecl {
    /// Namespaced key.
    pub key: SettingKey,
    /// Type and constraints.
    pub ty: SettingType,
    /// Fallback when no scope sets a value. `None` only for `Sensitivity::Secret`.
    pub default: Option<SettingValue>,
    /// Scopes that may hold a value (`Default` is implicit). Either chain scopes only, or exactly `[Device]`.
    pub scopes: Vec<Scope>,
    /// Package that owns the key.
    pub owner: PackageId,
    /// When a change takes effect.
    pub apply_mode: ApplyMode,
    /// Whether values leave the device.
    pub sync: Sync,
    /// Risk class.
    pub sensitivity: Sensitivity,
    /// How scopes combine.
    pub merge: Merge,
    /// Whether a higher scope may lock the value against lower scopes.
    pub lockable: bool,
}

impl SettingDecl {
    /// True when the key lives in the `Device` dimension.
    pub fn is_device(&self) -> bool {
        self.scopes == [Scope::Device]
    }

    /// True when the key holds a secret reference.
    pub fn is_secret(&self) -> bool {
        self.sensitivity == Sensitivity::Secret
    }

    /// Validate a value for this key (secret keys take references only).
    ///
    /// # Errors
    /// The [`ValueError`](crate::ValueError) of the first broken constraint.
    pub fn validate_value(&self, v: &SettingValue) -> Result<(), crate::ValueError> {
        validate_value(&self.ty, self.is_secret(), v)
    }

    /// Check the whole declaration.
    ///
    /// # Errors
    /// The first [`DeclError`] found: namespace/owner, scopes, type constraints, merge/type pairing,
    /// sensitivity rules, default.
    pub fn validate(&self) -> Result<(), DeclError> {
        if self.key.namespace() != self.owner.as_str() {
            return Err(DeclError::OwnerMismatch);
        }
        self.validate_scopes()?;
        self.ty.validate()?;
        self.validate_merge()?;
        match (&self.default, self.is_secret()) {
            (Some(_), true) => Err(DeclError::SecretDefault),
            (None, false) => Err(DeclError::MissingDefault),
            (None, true) => Ok(()),
            (Some(d), false) => self.validate_value(d).map_err(DeclError::InvalidDefault),
        }
    }

    fn validate_scopes(&self) -> Result<(), DeclError> {
        if self.scopes.is_empty() {
            return Err(DeclError::EmptyScopes);
        }
        if self.scopes.contains(&Scope::Default) {
            return Err(DeclError::DefaultScopeListed);
        }
        if self.scopes.contains(&Scope::Device) {
            if self.scopes.len() != 1 {
                return Err(DeclError::DeviceMixedWithChain);
            }
            if self.sync != Sync::DeviceOnly {
                return Err(DeclError::DeviceMustNotSync);
            }
        }
        Ok(())
    }

    fn validate_merge(&self) -> Result<(), DeclError> {
        if self.is_secret() {
            return if self.merge == Merge::Override && matches!(self.ty, SettingType::Text { .. }) {
                Ok(())
            } else {
                Err(DeclError::SecretShape)
            };
        }
        if matches!(self.sensitivity, Sensitivity::Security | Sensitivity::Spend)
            && self.merge == Merge::Override
        {
            return Err(DeclError::SensitiveOverride);
        }
        let ok = match self.merge {
            Merge::Override => true,
            Merge::Intersect => matches!(
                self.ty,
                SettingType::Bool | SettingType::Int { .. } | SettingType::Set { .. }
            ),
            Merge::UnionDeny => matches!(self.ty, SettingType::Bool | SettingType::Set { .. }),
        };
        if ok {
            Ok(())
        } else {
            Err(DeclError::MergeTypeMismatch)
        }
    }
}
