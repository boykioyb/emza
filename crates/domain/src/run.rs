//! Run lifecycle (`docs/ui/slice-1-screens.md` §4 "Máy trạng thái của một run").
//!
//! ```text
//! queued → starting → streaming ⇄ tool_running → completed
//!                       │  └→ interrupting → interrupted
//!                       └→ failed
//! any non-terminal → disconnected → (streaming | completed | lost)
//! ```

/// State of one run. Terminal states: `Completed`, `Interrupted`, `Failed`, `Lost`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunState {
    Queued,
    Starting,
    Streaming,
    ToolRunning,
    Interrupting,
    Interrupted,
    Completed,
    Failed,
    Disconnected,
    Lost,
}

/// Event that drives a run transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RunEvent {
    Start,
    FirstDelta,
    ToolStarted,
    ToolFinished,
    InterruptRequested,
    InterruptAcknowledged,
    Complete,
    Fail,
    ConnectionLost,
    ResyncedStreaming,
    ResyncedCompleted,
    ResyncFailed,
}

/// A transition that the state machine does not allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidTransition {
    pub from: RunState,
    pub event: RunEvent,
}

impl std::fmt::Display for InvalidTransition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "run cannot apply {:?} in state {:?}",
            self.event, self.from
        )
    }
}

impl std::error::Error for InvalidTransition {}

impl RunState {
    /// True for states that never change again.
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            RunState::Completed | RunState::Interrupted | RunState::Failed | RunState::Lost
        )
    }

    /// Applies `event`; returns the next state or the rejected transition.
    pub fn transition(self, event: RunEvent) -> Result<RunState, InvalidTransition> {
        use RunEvent as E;
        use RunState as S;
        let next = match (self, event) {
            (S::Queued, E::Start) => S::Starting,
            (S::Starting, E::FirstDelta) => S::Streaming,
            (S::Streaming, E::FirstDelta) => S::Streaming,
            (S::Streaming, E::ToolStarted) => S::ToolRunning,
            (S::ToolRunning, E::ToolFinished) => S::Streaming,
            (S::Starting | S::Streaming | S::ToolRunning, E::Complete) => S::Completed,
            (S::Queued | S::Starting | S::Streaming | S::ToolRunning, E::Fail) => S::Failed,
            (S::Queued | S::Starting | S::Streaming | S::ToolRunning, E::InterruptRequested) => {
                S::Interrupting
            }
            (S::Interrupting, E::InterruptAcknowledged) => S::Interrupted,
            // Late completion racing an interrupt: the provider finished first.
            (S::Interrupting, E::Complete) => S::Completed,
            (S::Interrupting, E::Fail) => S::Failed,
            (state, E::ConnectionLost) if !state.is_terminal() => S::Disconnected,
            (S::Disconnected, E::ResyncedStreaming) => S::Streaming,
            (S::Disconnected, E::ResyncedCompleted) => S::Completed,
            (S::Disconnected, E::ResyncFailed) => S::Lost,
            (from, event) => return Err(InvalidTransition { from, event }),
        };
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::RunEvent as E;
    use super::RunState as S;

    #[test]
    fn happy_path_streams_then_completes() {
        let s = S::Queued
            .transition(E::Start)
            .and_then(|s| s.transition(E::FirstDelta))
            .and_then(|s| s.transition(E::ToolStarted))
            .and_then(|s| s.transition(E::ToolFinished))
            .and_then(|s| s.transition(E::Complete));
        assert_eq!(s, Ok(S::Completed));
    }

    #[test]
    fn interrupt_only_settles_on_ack() {
        let s = S::Streaming.transition(E::InterruptRequested);
        assert_eq!(s, Ok(S::Interrupting));
        assert_eq!(
            S::Interrupting.transition(E::InterruptAcknowledged),
            Ok(S::Interrupted)
        );
        assert!(S::Interrupting.transition(E::FirstDelta).is_err());
    }

    #[test]
    fn terminal_states_reject_every_event() {
        for t in [S::Completed, S::Interrupted, S::Failed, S::Lost] {
            for e in [
                E::Start,
                E::FirstDelta,
                E::Complete,
                E::ConnectionLost,
                E::Fail,
            ] {
                assert!(t.transition(e).is_err(), "{t:?} accepted {e:?}");
            }
        }
    }

    #[test]
    fn disconnect_resyncs_or_becomes_lost_never_fake_completed() {
        assert_eq!(
            S::Streaming.transition(E::ConnectionLost),
            Ok(S::Disconnected)
        );
        assert_eq!(S::Disconnected.transition(E::ResyncFailed), Ok(S::Lost));
        assert!(S::Disconnected.transition(E::Complete).is_err());
    }
}
