//! Mapping between [`SettingValue`] and JSON (the form storage and the wire keep). The declared type decides how a
//! JSON value is read; nothing here echoes a value into an error.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::decl::SettingDecl;
use crate::error::ValueError;
use crate::value::{SettingType, SettingValue};

/// JSON form of a value: bool, integer, string, array of strings (a set); a secret reference is a string.
pub fn value_to_json(v: &SettingValue) -> Value {
    match v {
        SettingValue::Bool(b) => Value::Bool(*b),
        SettingValue::Int(i) => Value::from(*i),
        SettingValue::Text(s) | SettingValue::Choice(s) | SettingValue::SecretRef(s) => {
            Value::String(s.clone())
        }
        SettingValue::Set(items) => {
            Value::Array(items.iter().cloned().map(Value::String).collect())
        }
    }
}

/// Reads `json` as a value of the declared type. Only the shape is checked here (the kind of JSON); ranges,
/// lengths and variants are [`SettingDecl::validate_value`]'s job.
///
/// # Errors
/// [`ValueError::TypeMismatch`] when the JSON is not of the declared kind (a number with a fraction is not an
/// integer; a set holds strings only and no item twice).
pub fn value_from_json(decl: &SettingDecl, json: &Value) -> Result<SettingValue, ValueError> {
    if decl.is_secret() {
        return match json {
            Value::String(s) => Ok(SettingValue::SecretRef(s.clone())),
            _ => Err(ValueError::TypeMismatch),
        };
    }
    match (&decl.ty, json) {
        (SettingType::Bool, Value::Bool(b)) => Ok(SettingValue::Bool(*b)),
        (SettingType::Int { .. }, Value::Number(n)) => n
            .as_i64()
            .map(SettingValue::Int)
            .ok_or(ValueError::TypeMismatch),
        (SettingType::Text { .. }, Value::String(s)) => Ok(SettingValue::Text(s.clone())),
        (SettingType::Choice { .. }, Value::String(s)) => Ok(SettingValue::Choice(s.clone())),
        (SettingType::Set { .. }, Value::Array(items)) => {
            let mut set = BTreeSet::new();
            for item in items {
                let Value::String(s) = item else {
                    return Err(ValueError::TypeMismatch);
                };
                if !set.insert(s.clone()) {
                    return Err(ValueError::TypeMismatch);
                }
            }
            Ok(SettingValue::Set(set))
        }
        _ => Err(ValueError::TypeMismatch),
    }
}

/// What an audit row or a log may hold of a value: the value itself, or a fixed placeholder for a `secret` key.
pub fn redacted_json(decl: &SettingDecl, v: &SettingValue) -> String {
    if decl.is_secret() {
        "\"[redacted]\"".to_owned()
    } else {
        value_to_json(v).to_string()
    }
}
