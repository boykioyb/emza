//! Typed identifiers. The representation (UUIDv7 vs. other) is chosen with storage in M2-T03;
//! until then IDs wrap an opaque, validated string so no API passes a bare `String`.

use std::fmt;

/// Reason an identifier was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdError {
    /// The value was empty.
    Empty,
    /// The value exceeded [`MAX_ID_LEN`] bytes.
    TooLong,
    /// The value contained a character outside `[A-Za-z0-9_-]`.
    InvalidChar,
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdError::Empty => f.write_str("identifier is empty"),
            IdError::TooLong => f.write_str("identifier is too long"),
            IdError::InvalidChar => f.write_str("identifier has an invalid character"),
        }
    }
}

impl std::error::Error for IdError {}

/// Upper bound for an identifier, in bytes.
pub const MAX_ID_LEN: usize = 64;

fn validate(raw: &str) -> Result<(), IdError> {
    if raw.is_empty() {
        return Err(IdError::Empty);
    }
    if raw.len() > MAX_ID_LEN {
        return Err(IdError::TooLong);
    }
    if !raw
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(IdError::InvalidChar);
    }
    Ok(())
}

macro_rules! typed_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// Builds the identifier after validating length and character set.
            pub fn parse(raw: &str) -> Result<Self, IdError> {
                validate(raw)?;
                Ok(Self(raw.to_owned()))
            }

            /// Borrowed string form, for mapping at storage/wire boundaries.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

typed_id!(
    /// A project: the top of the tree project, group, thread, child thread (contract 11).
    ProjectId
);
typed_id!(
    /// A group of threads inside a project.
    GroupId
);
typed_id!(
    /// A conversation thread.
    ThreadId
);
typed_id!(
    /// A single message in a thread.
    MessageId
);
typed_id!(
    /// One provider run that produces a bot message.
    RunId
);
typed_id!(
    /// A file attached to a message (contract 12). The character set is that of every id, so it
    /// can never be a path.
    AttachmentId
);
typed_id!(
    /// An open upload of an attachment (contract 12), before the file is stored.
    UploadId
);
typed_id!(
    /// A vault: the tenant and data boundary of knowledge documents (`vault-learning.md`).
    VaultId
);
typed_id!(
    /// A document stored in a vault.
    VaultDocId
);
typed_id!(
    /// Who acts on a vault: see [`crate::principal::Principal`].
    PrincipalId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_long_and_invalid_ids() {
        assert_eq!(ThreadId::parse(""), Err(IdError::Empty));
        assert_eq!(
            ThreadId::parse(&"a".repeat(MAX_ID_LEN + 1)),
            Err(IdError::TooLong)
        );
        assert_eq!(ThreadId::parse("a/b"), Err(IdError::InvalidChar));
        assert_eq!(ThreadId::parse("../x"), Err(IdError::InvalidChar));
    }

    #[test]
    fn accepts_valid_id_and_round_trips() {
        let id = RunId::parse("run_01-abc").expect("valid id");
        assert_eq!(id.as_str(), "run_01-abc");
        assert_eq!(id.to_string(), "run_01-abc");
    }
}
