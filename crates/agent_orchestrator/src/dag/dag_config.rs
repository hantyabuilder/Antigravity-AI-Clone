//! Module `agent_orchestrator::dag::dag_config`.
//!
//! Domain responsibility: DAG scheduler concurrency limits, deadlock/cycle-check
//! thresholds, failure-propagation policies, and timeout configuration.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{AgentOrchestratorError, Result};
use crate::dag::dag_types::TaskPriority;

/// Policy invoked when an upstream DAG node enters [`crate::dag::dag_types::NodeState::Failed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DagFailurePolicy {
    /// Immediately cancel pending/ready downstream nodes depending strictly on the failed node.
    #[default]
    FailFastDownstream,
    /// Stop scheduling any new ready nodes across the entire graph.
    HaltEntireGraph,
    /// Continue independent branches while skipping strict dependents.
    ContinueIndependent,
}

/// Configuration controlling DAG execution limits and retry boundaries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagExecutionConfig {
    pub max_parallel_nodes: usize,
    pub max_graph_nodes: usize,
    pub default_node_timeout_ms: u64,
    pub default_max_retries: u8,
    pub failure_policy: DagFailurePolicy,
    pub default_priority: TaskPriority,
    pub enforce_acyclic_before_run: bool,
}

impl Default for DagExecutionConfig {
    fn default() -> Self {
        Self {
            max_parallel_nodes: 4,
            max_graph_nodes: 256,
            default_node_timeout_ms: 120_000,
            default_max_retries: 2,
            failure_policy: DagFailurePolicy::FailFastDownstream,
            default_priority: TaskPriority::Normal,
            enforce_acyclic_before_run: true,
        }
    }
}

impl DagExecutionConfig {
    /// Validates concurrency limits, node capacity, and timeout bounds.
    pub fn validate(&self) -> Result<()> {
        if self.max_parallel_nodes == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "DAG max_parallel_nodes must be greater than zero".to_owned(),
            ));
        }
        if self.max_graph_nodes < self.max_parallel_nodes {
            return Err(AgentOrchestratorError::InvalidState(
                "DAG max_graph_nodes cannot be smaller than max_parallel_nodes".to_owned(),
            ));
        }
        if self.default_node_timeout_ms < 500 {
            return Err(AgentOrchestratorError::InvalidState(
                "DAG default_node_timeout_ms must be at least 500ms".to_owned(),
            ));
        }
        debug!(
            target: "agent_orchestrator",
            max_parallel = self.max_parallel_nodes,
            max_nodes = self.max_graph_nodes,
            "validated DagExecutionConfig"
        );
        Ok(())
    }

    /// Computes effective worker slots given `ready_count` runnable tasks.
    #[must_use]
    pub fn dispatch_budget(&self, ready_count: usize, active_count: usize) -> usize {
        self.max_parallel_nodes
            .saturating_sub(active_count)
            .min(ready_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_dag_config_and_computes_dispatch_budget() -> Result<()> {
        let cfg = DagExecutionConfig::default();
        cfg.validate()?;
        assert_eq!(cfg.dispatch_budget(10, 1), 3);
        assert_eq!(cfg.dispatch_budget(2, 4), 0);

        let mut bad = cfg;
        bad.default_node_timeout_ms = 100;
        assert!(bad.validate().is_err());
        Ok(())
    }
}
