//! Namespaced keys: `<publisher>.<name>.<key>`, owned by package `<publisher>/<name>` (ADR-0015 #2).

use std::fmt;

use crate::error::DeclError;

const MAX_SEGMENT: usize = 64;
const MAX_KEY: usize = 192;

fn valid_segment(s: &str) -> bool {
    let Some(first) = s.chars().next() else {
        return false;
    };
    s.len() <= MAX_SEGMENT
        && first.is_ascii_lowercase()
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        && !s.ends_with(['-', '_'])
}

/// A package identity `<publisher>/<name>` (kebab-case segments).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackageId(String);

impl PackageId {
    /// Parse `<publisher>/<name>`.
    ///
    /// # Errors
    /// [`DeclError::InvalidOwner`] when the shape or alphabet is wrong.
    pub fn parse(s: &str) -> Result<Self, DeclError> {
        match s.split_once('/') {
            Some((p, n)) if valid_segment(p) && valid_segment(n) => Ok(Self(s.to_owned())),
            _ => Err(DeclError::InvalidOwner),
        }
    }

    /// `<publisher>/<name>`.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The key namespace prefix `<publisher>.<name>.` of this package.
    pub fn key_prefix(&self) -> String {
        format!("{}.", self.0.replace('/', "."))
    }
}

impl fmt::Display for PackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A validated setting key: at least three dot-separated segments; the first two name the owning package, the
/// rest is the key inside it (it may be nested, `a.b.c.d`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SettingKey(String);

impl SettingKey {
    /// Parse and validate.
    ///
    /// # Errors
    /// [`DeclError::InvalidKey`] when there are fewer than three segments, a segment is empty, starts with a
    /// non-letter, ends with `-`/`_`, holds characters outside `[a-z0-9_-]`, or the key is over 192 bytes.
    pub fn parse(s: &str) -> Result<Self, DeclError> {
        if s.len() > MAX_KEY || s.split('.').count() < 3 || !s.split('.').all(valid_segment) {
            return Err(DeclError::InvalidKey);
        }
        Ok(Self(s.to_owned()))
    }

    /// The key text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The package this key's namespace names (`<publisher>/<name>`).
    pub fn namespace(&self) -> String {
        let mut it = self.0.splitn(3, '.');
        let publisher = it.next().unwrap_or_default();
        let name = it.next().unwrap_or_default();
        format!("{publisher}/{name}")
    }
}

impl fmt::Display for SettingKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
