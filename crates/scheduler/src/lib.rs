//! Deterministic scheduler contracts for M4.
//!
//! The scheduler is not an LLM actor. Leaders may propose work, but state transitions, lease
//! fencing and readiness decisions are deterministic Rust control-plane behavior.

/// Lifecycle of a task (docs/architecture/execution.md). Serialization and storage mappings are
/// added with the migration task; this enum is the shared invariant boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TaskState {
    Pending,
    Ready,
    Leased,
    Running,
    Submitted,
    Verifying,
    Accepted,
    Blocked,
    Paused,
    Failed,
    Cancelled,
}

impl TaskState {
    /// Terminal states never accept further worker writes.
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Accepted | Self::Failed | Self::Cancelled)
    }

    /// Whether `from -> to` is an allowed forward lifecycle transition. Explicit alternate states
    /// are handled by separate policy methods so a storage implementation cannot improvise them.
    pub const fn can_advance(self, to: Self) -> bool {
        use TaskState as T;
        matches!(
            (self, to),
            (T::Pending, T::Ready)
                | (T::Ready, T::Leased)
                | (T::Leased, T::Running)
                | (T::Running, T::Submitted)
                | (T::Submitted, T::Verifying)
                | (T::Verifying, T::Accepted)
        )
    }

    /// Whether the state may move to `Blocked` or `Paused` without pretending that progress was made.
    pub const fn can_hold(self) -> bool {
        matches!(
            self,
            Self::Pending | Self::Ready | Self::Leased | Self::Running | Self::Verifying
        )
    }
}

/// Lifecycle of one worker attempt. Attempts are never recycled: a replacement is a new attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorkerState {
    Created,
    Leased,
    Running,
    Submitted,
    Lost,
    Cancelled,
    Failed,
}

impl WorkerState {
    /// A worker in a terminal/lost state must not mutate the task or result even if it still has
    /// an old lease token.
    pub const fn accepts_writes(self) -> bool {
        matches!(self, Self::Leased | Self::Running)
    }
}

/// Opaque lease fencing token. The storage layer assigns monotonically increasing epochs; the
/// scheduler only compares them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LeaseEpoch(pub u64);

impl LeaseEpoch {
    /// `other` may write only when it is exactly the current epoch. A stale lease is never equal.
    pub const fn fences(self, other: Self) -> bool {
        self.0 == other.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_lifecycle_moves_forward_and_terminal_states_do_not_continue() {
        assert!(TaskState::Pending.can_advance(TaskState::Ready));
        assert!(TaskState::Running.can_advance(TaskState::Submitted));
        assert!(TaskState::Verifying.can_advance(TaskState::Accepted));
        assert!(!TaskState::Ready.can_advance(TaskState::Running));
        assert!(!TaskState::Accepted.can_advance(TaskState::Ready));
        assert!(TaskState::Accepted.is_terminal());
        assert!(TaskState::Running.can_hold());
        assert!(!TaskState::Accepted.can_hold());
    }

    #[test]
    fn only_live_worker_leases_accept_writes_and_epochs_must_match() {
        assert!(WorkerState::Running.accepts_writes());
        assert!(WorkerState::Leased.accepts_writes());
        assert!(!WorkerState::Lost.accepts_writes());
        assert!(!WorkerState::Submitted.accepts_writes());
        assert!(LeaseEpoch(7).fences(LeaseEpoch(7)));
        assert!(!LeaseEpoch(8).fences(LeaseEpoch(7)));
    }
}
