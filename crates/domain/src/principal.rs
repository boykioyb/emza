//! The actor of an authorized action.
//!
//! A [`Principal`] says who is asking. It is **not** proof of who is asking: this crate has no
//! serde and no wire type, so a `Principal` cannot be decoded from a request, but the type system
//! cannot stop a caller from building one with [`Principal::local_user`]. The rule is therefore a
//! convention: **only a composition root (an `apps/*` binary or a test harness) builds a
//! `Principal`**, from something it authenticated itself (the local OS user today; the peer of a
//! connection when a command reaches the wire, M6-04). Library crates receive one, never make one.

use crate::ids::PrincipalId;

/// What kind of actor a principal is. M2 knows the local user and test principals only; bots,
/// members and nodes arrive in M4 and must fail closed until their rules exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrincipalKind {
    /// The person who owns this machine, authenticated by being the local OS user.
    LocalUser,
    /// A technical principal for tests and fixtures. Never built outside a test harness.
    Test,
}

impl PrincipalKind {
    /// Stable lowercase name for audit rows and logs.
    pub fn as_str(self) -> &'static str {
        match self {
            PrincipalKind::LocalUser => "local_user",
            PrincipalKind::Test => "test",
        }
    }
}

/// An authenticated actor. Equality is by id and kind together, so a test principal never equals
/// a local user that happens to share the id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Principal {
    id: PrincipalId,
    kind: PrincipalKind,
}

impl Principal {
    /// The local user. Composition root only.
    pub fn local_user(id: PrincipalId) -> Self {
        Self {
            id,
            kind: PrincipalKind::LocalUser,
        }
    }

    /// A test principal. Composition root or test harness only.
    pub fn test(id: PrincipalId) -> Self {
        Self {
            id,
            kind: PrincipalKind::Test,
        }
    }

    /// The identity grants are matched against.
    pub fn id(&self) -> &PrincipalId {
        &self.id
    }

    /// The kind of actor.
    pub fn kind(&self) -> PrincipalKind {
        self.kind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_is_part_of_equality() {
        let id = PrincipalId::parse("u1").expect("valid id");
        assert_ne!(Principal::local_user(id.clone()), Principal::test(id));
    }
}
