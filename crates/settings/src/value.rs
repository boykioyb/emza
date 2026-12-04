//! Value types, constraints and validation. Intentionally serde-free: the wire/storage mapping belongs to
//! R2-21/R2-22.

use std::collections::BTreeSet;

use crate::error::{DeclError, ValueError};

/// Cap on text length a declaration may ask for (chars).
pub const MAX_TEXT_CHARS: usize = 4096;
/// Cap on items in a set.
pub const MAX_SET_ITEMS: usize = 1024;
/// Cap on the length of one set item (chars).
pub const MAX_ITEM_CHARS: usize = 256;
/// Cap on declared enum variants.
pub const MAX_VARIANTS: usize = 64;
/// Cap on the length of a secret reference.
pub const MAX_SECRET_REF: usize = 128;

/// A declared type with its constraints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingType {
    /// `true` / `false`.
    Bool,
    /// Integer within `min..=max`.
    Int { min: i64, max: i64 },
    /// Text of `min_chars..=max_chars` characters, no control characters.
    Text { min_chars: usize, max_chars: usize },
    /// One of the listed variants.
    Choice { variants: Vec<String> },
    /// A set of short strings (allowlists, deny lists), at most `max_items`.
    Set {
        max_items: usize,
        max_item_chars: usize,
    },
}

impl SettingType {
    /// Check the constraints themselves.
    ///
    /// # Errors
    /// [`DeclError::BadConstraint`] when empty, inverted or beyond the caps.
    pub fn validate(&self) -> Result<(), DeclError> {
        let ok = match self {
            Self::Bool => true,
            Self::Int { min, max } => min <= max,
            Self::Text {
                min_chars,
                max_chars,
            } => min_chars <= max_chars && *max_chars <= MAX_TEXT_CHARS && *max_chars > 0,
            Self::Choice { variants } => {
                let distinct: BTreeSet<&String> = variants.iter().collect();
                !variants.is_empty()
                    && variants.len() <= MAX_VARIANTS
                    && distinct.len() == variants.len()
                    && variants.iter().all(|v| item_ok(v, MAX_ITEM_CHARS))
            }
            Self::Set {
                max_items,
                max_item_chars,
            } => {
                *max_items <= MAX_SET_ITEMS
                    && *max_item_chars > 0
                    && *max_item_chars <= MAX_ITEM_CHARS
            }
        };
        if ok {
            Ok(())
        } else {
            Err(DeclError::BadConstraint)
        }
    }
}

/// A concrete value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingValue {
    /// Boolean.
    Bool(bool),
    /// Integer.
    Int(i64),
    /// Text.
    Text(String),
    /// A declared variant.
    Choice(String),
    /// A set of strings.
    Set(BTreeSet<String>),
    /// A reference to a secret (never the secret). Valid only for `sensitivity = secret` keys.
    SecretRef(String),
}

fn item_ok(s: &str, max: usize) -> bool {
    !s.is_empty() && s.chars().count() <= max && !s.chars().any(char::is_control)
}

fn secret_ref_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_SECRET_REF
        && s.chars().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | ':' | '/' | '-')
        })
}

/// Validate a value against a type. For a `secret` key (`secret = true`) only a well-formed reference passes;
/// every other value is refused without echoing it.
///
/// # Errors
/// A [`ValueError`] naming the first broken constraint.
pub fn validate_value(ty: &SettingType, secret: bool, v: &SettingValue) -> Result<(), ValueError> {
    if secret {
        return match v {
            SettingValue::SecretRef(r) if secret_ref_ok(r) => Ok(()),
            SettingValue::SecretRef(_) => Err(ValueError::SecretRefInvalid),
            _ => Err(ValueError::SecretValueRejected),
        };
    }
    match (ty, v) {
        (SettingType::Bool, SettingValue::Bool(_)) => Ok(()),
        (SettingType::Int { min, max }, SettingValue::Int(n)) => {
            if (*min..=*max).contains(n) {
                Ok(())
            } else {
                Err(ValueError::OutOfRange {
                    min: *min,
                    max: *max,
                })
            }
        }
        (
            SettingType::Text {
                min_chars,
                max_chars,
            },
            SettingValue::Text(s),
        ) => {
            if s.chars().any(char::is_control) {
                return Err(ValueError::ControlCharacter);
            }
            let n = s.chars().count();
            if (*min_chars..=*max_chars).contains(&n) {
                Ok(())
            } else {
                Err(ValueError::TextLength {
                    min: *min_chars,
                    max: *max_chars,
                })
            }
        }
        (SettingType::Choice { variants }, SettingValue::Choice(c)) => {
            if variants.contains(c) {
                Ok(())
            } else {
                Err(ValueError::NotAVariant)
            }
        }
        (
            SettingType::Set {
                max_items,
                max_item_chars,
            },
            SettingValue::Set(items),
        ) => {
            if items.len() > *max_items {
                return Err(ValueError::TooManyItems { max: *max_items });
            }
            if items.iter().all(|i| item_ok(i, *max_item_chars)) {
                Ok(())
            } else {
                Err(ValueError::BadItem {
                    max_len: *max_item_chars,
                })
            }
        }
        (_, SettingValue::SecretRef(_)) => Err(ValueError::SecretRefNotAllowed),
        _ => Err(ValueError::TypeMismatch),
    }
}
