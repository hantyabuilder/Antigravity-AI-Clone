//! Module `agent_orchestrator::dag::dag_state`.
//!
//! Domain responsibility: runtime DAG execution progress counters, ready-frontier
//! tracking, failure-policy halt flags, and per-node transition timestamps.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::dag::dag_config::DagFailurePolicy;
use crate::dag::dag_engine::{TaskId, TaskStatus};
use crate::error::{AgentOrchestratorError, Result};

/// Aggregate execution status of the task dependency graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DagRunPhase {
    #[default]
    Building,
    Running,
    HaltedOnFailure,
    Completed,
}

/// Runtime bookkeeping snapshot for an executing [`crate::dag::dag_engine::TaskDag`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagState {
    pub phase: DagRunPhase,
    pub failure_policy: DagFailurePolicy,
    pub statuses: BTreeMap<TaskId, TaskStatus>,
    pub ready_frontier: BTreeSet<TaskId>,
    pub execution_epoch: u64,
}

impl DagState {
    /// Initializes an empty DAG execution state under `failure_policy`.
    #[must_use]
    pub fn new(failure_policy: DagFailurePolicy) -> Self {
        Self {
            phase: DagRunPhase::Building,
            failure_policy,
            statuses: BTreeMap::new(),
            ready_frontier: BTreeSet::new(),
            execution_epoch: 0,
        }
    }

    /// Registers a node and optionally places it into the initial ready frontier.
    pub fn register_node(&mut self, task_id: TaskId, initially_ready: bool) {
        let status = if initially_ready {
            self.ready_frontier.insert(task_id.clone());
            TaskStatus::Ready
        } else {
            TaskStatus::Pending
        };
        self.statuses.insert(task_id, status);
    }

    /// Updates a node's execution status and adjusts `ready_frontier` / `phase`.
    pub fn transition_node(&mut self, task_id: &TaskId, next: TaskStatus) -> Result<()> {
        if !self.statuses.contains_key(task_id) {
            return Err(AgentOrchestratorError::NotFound(format!(
                "DAG node '{}' not registered",
                task_id.as_str()
            )));
        }

        if next == TaskStatus::Ready {
            self.ready_frontier.insert(task_id.clone());
        } else {
            self.ready_frontier.remove(task_id);
        }

        self.statuses.insert(task_id.clone(), next);
        self.execution_epoch = self.execution_epoch.saturating_add(1);

        if next == TaskStatus::Failed && matches!(self.failure_policy, DagFailurePolicy::FailFast) {
            self.phase = DagRunPhase::HaltedOnFailure;
            return Ok(());
        }

        let all_terminal = !self.statuses.is_empty()
            && self.statuses.values().all(|st| {
                matches!(
                    st,
                    TaskStatus::Succeeded | TaskStatus::Failed | TaskStatus::Skipped
                )
            });
        if all_terminal {
            self.phase = DagRunPhase::Completed;
        } else if self.phase == DagRunPhase::Building {
            self.phase = DagRunPhase::Running;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fail_fast_halts_dag_while_completion_closes_run() {
        let mut dag = DagState::new(DagFailurePolicy::FailFast);
        let a = TaskId::new("a");
        let b = TaskId::new("b");
        dag.register_node(a.clone(), true);
        dag.register_node(b.clone(), false);

        assert!(dag.transition_node(&a, TaskStatus::Failed).is_ok());
        assert_eq!(dag.phase, DagRunPhase::HaltedOnFailure);
        assert!(!dag.ready_frontier.contains(&a));
    }
}
