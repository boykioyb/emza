//! Scopes of ADR-0011: one override chain plus the separate `Device` dimension.

use std::fmt;

/// Where a setting value lives. The chain, lowest to highest precedence:
/// `Default < User < Vault < Project < TeamInstance < Membership < Thread < TaskRun`.
/// `Device` is not in the chain: it applies only to keys declared `device` (font, window, local paths).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    /// The declared default (implicit, never a layer).
    Default,
    /// The local user.
    User,
    /// A vault.
    Vault,
    /// A project.
    Project,
    /// A team instance.
    TeamInstance,
    /// A bot's membership in a specific team (more specific than the team instance, so it wins).
    Membership,
    /// A thread.
    Thread,
    /// A task or run.
    TaskRun,
    /// This device only; outside the chain.
    Device,
}

impl Scope {
    /// The chain, lowest precedence first (`Device` excluded).
    pub const CHAIN: [Self; 8] = [
        Self::Default,
        Self::User,
        Self::Vault,
        Self::Project,
        Self::TeamInstance,
        Self::Membership,
        Self::Thread,
        Self::TaskRun,
    ];

    /// Stable wire/storage name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::User => "user",
            Self::Vault => "vault",
            Self::Project => "project",
            Self::TeamInstance => "team_instance",
            Self::Membership => "membership",
            Self::Thread => "thread",
            Self::TaskRun => "task_run",
            Self::Device => "device",
        }
    }

    /// Inverse of [`Scope::as_str`].
    pub fn parse(s: &str) -> Option<Self> {
        Self::CHAIN
            .iter()
            .copied()
            .chain([Self::Device])
            .find(|c| c.as_str() == s)
    }

    /// True for every scope except `Device`.
    pub const fn is_in_chain(self) -> bool {
        !matches!(self, Self::Device)
    }
}

impl fmt::Display for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
