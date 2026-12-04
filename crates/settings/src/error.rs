//! Typed errors with stable codes. Messages never carry a value of a `secret` key.

use std::fmt;

use crate::scope::Scope;

/// A value does not fit its declared type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueError {
    /// The kind of value (bool, int, ...) differs from the declared type.
    TypeMismatch,
    /// Integer outside `min..=max`.
    OutOfRange { min: i64, max: i64 },
    /// Text shorter or longer than allowed (counted in `char`s).
    TextLength { min: usize, max: usize },
    /// Text holds a control character.
    ControlCharacter,
    /// Choice is not one of the declared variants.
    NotAVariant,
    /// Set has more items than allowed.
    TooManyItems { max: usize },
    /// Set item is empty, too long or holds a control character.
    BadItem { max_len: usize },
    /// A `secret` key takes a reference, never a value.
    SecretValueRejected,
    /// A secret reference is empty, too long or has characters outside `[a-z0-9._:/-]`.
    SecretRefInvalid,
    /// A reference was given to a key that is not `secret`.
    SecretRefNotAllowed,
}

impl ValueError {
    /// Stable machine code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::TypeMismatch => "value_type_mismatch",
            Self::OutOfRange { .. } => "value_out_of_range",
            Self::TextLength { .. } => "value_text_length",
            Self::ControlCharacter => "value_control_character",
            Self::NotAVariant => "value_not_a_variant",
            Self::TooManyItems { .. } => "value_too_many_items",
            Self::BadItem { .. } => "value_bad_item",
            Self::SecretValueRejected => "secret_value_rejected",
            Self::SecretRefInvalid => "secret_ref_invalid",
            Self::SecretRefNotAllowed => "secret_ref_not_allowed",
        }
    }
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TypeMismatch => f.write_str("value kind does not match the declared type"),
            Self::OutOfRange { min, max } => write!(f, "integer outside {min}..={max}"),
            Self::TextLength { min, max } => {
                write!(f, "text length outside {min}..={max} characters")
            }
            Self::ControlCharacter => f.write_str("text holds a control character"),
            Self::NotAVariant => f.write_str("choice is not a declared variant"),
            Self::TooManyItems { max } => write!(f, "set has more than {max} items"),
            Self::BadItem { max_len } => {
                write!(
                    f,
                    "set item is empty, longer than {max_len} or holds a control character"
                )
            }
            Self::SecretValueRejected => {
                f.write_str("a secret setting takes a reference, not a value")
            }
            Self::SecretRefInvalid => f.write_str("secret reference is malformed"),
            Self::SecretRefNotAllowed => {
                f.write_str("a secret reference is only valid for a secret setting")
            }
        }
    }
}

impl std::error::Error for ValueError {}

/// A declaration is not acceptable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclError {
    /// Key is not `<publisher>.<name>.<key>` in the allowed alphabet.
    InvalidKey,
    /// Owner is not `<publisher>/<name>`.
    InvalidOwner,
    /// Owner and the first two key segments name different packages.
    OwnerMismatch,
    /// No scope allowed.
    EmptyScopes,
    /// `Default` is implicit and cannot be listed.
    DefaultScopeListed,
    /// `Device` is a separate dimension: it cannot be mixed with chain scopes.
    DeviceMixedWithChain,
    /// A device key must be `sync = device_only`.
    DeviceMustNotSync,
    /// `sensitivity = security|spend` with `merge = override` (ADR-0011 consequences).
    SensitiveOverride,
    /// The merge mode does not exist for this type (for example `intersect` on text).
    MergeTypeMismatch,
    /// Constraints of the type are empty, inverted or beyond the crate caps.
    BadConstraint,
    /// Non-secret key without a default.
    MissingDefault,
    /// The default breaks the declared type.
    InvalidDefault(ValueError),
    /// A secret key has a default (a secret is never stored as a value).
    SecretDefault,
    /// A secret key must use `merge = override` and a text type for its reference.
    SecretShape,
}

impl DeclError {
    /// Stable machine code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidKey => "decl_invalid_key",
            Self::InvalidOwner => "decl_invalid_owner",
            Self::OwnerMismatch => "decl_owner_mismatch",
            Self::EmptyScopes => "decl_empty_scopes",
            Self::DefaultScopeListed => "decl_default_scope_listed",
            Self::DeviceMixedWithChain => "decl_device_mixed_with_chain",
            Self::DeviceMustNotSync => "decl_device_must_not_sync",
            Self::SensitiveOverride => "decl_sensitive_override",
            Self::MergeTypeMismatch => "decl_merge_type_mismatch",
            Self::BadConstraint => "decl_bad_constraint",
            Self::MissingDefault => "decl_missing_default",
            Self::InvalidDefault(_) => "decl_invalid_default",
            Self::SecretDefault => "decl_secret_default",
            Self::SecretShape => "decl_secret_shape",
        }
    }
}

impl fmt::Display for DeclError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidKey => f.write_str(
                "setting key must be <publisher>.<name>.<key> (lowercase, digits, '-' '_')",
            ),
            Self::InvalidOwner => f.write_str("owner must be <publisher>/<name>"),
            Self::OwnerMismatch => f.write_str("key namespace does not match the owner package"),
            Self::EmptyScopes => f.write_str("a setting must allow at least one scope"),
            Self::DefaultScopeListed => {
                f.write_str("the default scope is implicit and cannot be listed")
            }
            Self::DeviceMixedWithChain => {
                f.write_str("the device scope cannot be combined with other scopes")
            }
            Self::DeviceMustNotSync => f.write_str("a device setting cannot be synced"),
            Self::SensitiveOverride => {
                f.write_str("security and spend settings cannot use merge = override")
            }
            Self::MergeTypeMismatch => f.write_str("merge mode is not defined for this value type"),
            Self::BadConstraint => {
                f.write_str("type constraints are empty, inverted or over the cap")
            }
            Self::MissingDefault => f.write_str("a non-secret setting needs a default"),
            Self::InvalidDefault(e) => write!(f, "default is invalid: {e}"),
            Self::SecretDefault => f.write_str("a secret setting cannot have a default"),
            Self::SecretShape => {
                f.write_str("a secret setting must use merge = override and a text type")
            }
        }
    }
}

impl std::error::Error for DeclError {}

/// A resolution input is not acceptable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    /// The layer's scope is not in the declaration's `scopes`.
    ScopeNotAllowed(Scope),
    /// Two layers for the same scope kind (the caller picks one instance per kind).
    DuplicateScope(Scope),
    /// `Default` cannot be passed as a layer.
    DefaultLayer,
    /// A lock on a key that is not `lockable`.
    NotLockable(Scope),
    /// A layer's value is invalid.
    Value { scope: Scope, error: ValueError },
    /// The declaration itself is invalid (resolve checks it again, cheaply).
    Decl(DeclError),
}

impl ResolveError {
    /// Stable machine code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::ScopeNotAllowed(_) => "resolve_scope_not_allowed",
            Self::DuplicateScope(_) => "resolve_duplicate_scope",
            Self::DefaultLayer => "resolve_default_layer",
            Self::NotLockable(_) => "resolve_not_lockable",
            Self::Value { .. } => "resolve_invalid_value",
            Self::Decl(_) => "resolve_invalid_decl",
        }
    }
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ScopeNotAllowed(s) => write!(f, "scope {s} is not allowed for this setting"),
            Self::DuplicateScope(s) => write!(f, "more than one layer for scope {s}"),
            Self::DefaultLayer => {
                f.write_str("the default scope comes from the declaration, not from a layer")
            }
            Self::NotLockable(s) => write!(f, "setting is not lockable (lock at {s})"),
            Self::Value { scope, error } => write!(f, "invalid value at {scope}: {error}"),
            Self::Decl(e) => write!(f, "invalid declaration: {e}"),
        }
    }
}

impl std::error::Error for ResolveError {}

/// The registry refused a declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// Key already registered.
    DuplicateKey,
    /// The declaration is invalid.
    Decl(DeclError),
}

impl RegistryError {
    /// Stable machine code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::DuplicateKey => "registry_duplicate_key",
            Self::Decl(e) => e.code(),
        }
    }
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateKey => f.write_str("setting key already registered"),
            Self::Decl(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for RegistryError {}
