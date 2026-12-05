//! Deterministic scheduler contracts for M4.
//!
//! The scheduler is not an LLM actor. Leaders may propose work, but state transitions, lease
//! fencing and readiness decisions are deterministic Rust control-plane behavior.

use std::collections::{BTreeMap, BTreeSet};

/// Deterministic task dependency DAG. Keys are task ids; values are tasks that must be accepted
/// before the key can become ready. Storage migrations map durable rows into this pure form.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TaskDag {
    dependencies: BTreeMap<String, BTreeSet<String>>,
}

/// Validation failure for scheduler input. No display text here is a user-facing localized string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DagError {
    MissingDependency { task: String, dependency: String },
    Cycle { path: Vec<String> },
}

impl TaskDag {
    /// Builds a DAG, adding explicit nodes for edge endpoints. `edges` is `(dependent, dependency)`.
    pub fn new(
        nodes: impl IntoIterator<Item = String>,
        edges: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, DagError> {
        let mut dependencies: BTreeMap<String, BTreeSet<String>> = nodes
            .into_iter()
            .map(|node| (node, BTreeSet::new()))
            .collect();
        for (dependent, dependency) in edges {
            dependencies
                .entry(dependent.clone())
                .or_default()
                .insert(dependency.clone());
            dependencies.entry(dependency).or_default();
        }
        let dag = Self { dependencies };
        dag.validate()?;
        Ok(dag)
    }

    /// Returns `Pending` tasks whose dependencies are all `Accepted`, in lexicographic order.
    /// Tasks already leased/running/blocked are not re-admitted here.
    pub fn ready_candidates(&self, states: &BTreeMap<String, TaskState>) -> Vec<String> {
        self.dependencies
            .iter()
            .filter(|(task, deps)| {
                states.get(*task) == Some(&TaskState::Pending)
                    && deps
                        .iter()
                        .all(|dep| states.get(dep) == Some(&TaskState::Accepted))
            })
            .map(|(task, _)| task.clone())
            .collect()
    }

    fn validate(&self) -> Result<(), DagError> {
        for (task, deps) in &self.dependencies {
            for dependency in deps {
                if !self.dependencies.contains_key(dependency) {
                    return Err(DagError::MissingDependency {
                        task: task.clone(),
                        dependency: dependency.clone(),
                    });
                }
            }
        }
        let mut visiting = BTreeSet::new();
        let mut visited = BTreeSet::new();
        let mut stack = Vec::new();
        for node in self.dependencies.keys() {
            self.visit(node, &mut visiting, &mut visited, &mut stack)?;
        }
        Ok(())
    }

    fn visit(
        &self,
        node: &str,
        visiting: &mut BTreeSet<String>,
        visited: &mut BTreeSet<String>,
        stack: &mut Vec<String>,
    ) -> Result<(), DagError> {
        if visited.contains(node) {
            return Ok(());
        }
        if visiting.contains(node) {
            let start = stack.iter().position(|item| item == node).unwrap_or(0);
            let mut path = stack[start..].to_vec();
            path.push(node.to_owned());
            return Err(DagError::Cycle { path });
        }
        visiting.insert(node.to_owned());
        stack.push(node.to_owned());
        if let Some(deps) = self.dependencies.get(node) {
            for dep in deps {
                self.visit(dep, visiting, visited, stack)?;
            }
        }
        stack.pop();
        visiting.remove(node);
        visited.insert(node.to_owned());
        Ok(())
    }
}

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
    fn dag_rejects_cycles_and_reports_only_unblocked_pending_tasks() {
        let cyclic = TaskDag::new(
            vec!["a".to_owned(), "b".to_owned()],
            vec![
                ("a".to_owned(), "b".to_owned()),
                ("b".to_owned(), "a".to_owned()),
            ],
        );
        assert!(matches!(cyclic, Err(DagError::Cycle { .. })));

        let dag = TaskDag::new(
            vec![
                "root".to_owned(),
                "left".to_owned(),
                "right".to_owned(),
                "join".to_owned(),
            ],
            vec![
                ("left".to_owned(), "root".to_owned()),
                ("right".to_owned(), "root".to_owned()),
                ("join".to_owned(), "left".to_owned()),
                ("join".to_owned(), "right".to_owned()),
            ],
        )
        .expect("valid dag");
        let states = BTreeMap::from([
            ("root".to_owned(), TaskState::Accepted),
            ("left".to_owned(), TaskState::Pending),
            ("right".to_owned(), TaskState::Pending),
            ("join".to_owned(), TaskState::Pending),
        ]);
        assert_eq!(dag.ready_candidates(&states), vec!["left", "right"]);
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
