//! Module `agent_orchestrator::dag::dag_types`.
//!
//! Domain responsibility: canonical task DAG domain types including legal
//! lifecycle transitions, edge semantics, priority ordering, and retry backoff
//! calculation.

use crate::error::{AgentOrchestratorError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Strongly typed identifier for a node in the execution DAG.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub String);

impl NodeId {
    /// Creates a validated non-empty node identifier.
    pub fn new(raw: impl Into<String>) -> Result<Self> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "DAG node id must not be empty".to_owned(),
            ));
        }
        Ok(Self(value))
    }

    /// Returns the underlying string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Execution lifecycle state for a single DAG node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeState {
    Pending,
    Ready,
    Running,
    Succeeded,
    Failed,
    Skipped,
    Cancelled,
}

impl NodeState {
    /// Returns true if the node has reached an immutable terminal outcome.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::Failed | Self::Skipped | Self::Cancelled
        )
    }

    /// Validates whether transitioning from `self` to `next` is legal.
    #[must_use]
    pub fn can_transition_to(self, next: Self) -> bool {
        match (self, next) {
            (Self::Pending, Self::Ready | Self::Skipped | Self::Cancelled) => true,
            (Self::Ready, Self::Running | Self::Skipped | Self::Cancelled) => true,
            (Self::Running, Self::Succeeded | Self::Failed | Self::Ready | Self::Cancelled) => true,
            _ => false,
        }
    }

    /// Applies a validated state transition, returning an error on illegal moves.
    pub fn transition(self, next: Self) -> Result<Self> {
        if self.can_transition_to(next) {
            Ok(next)
        } else {
            Err(AgentOrchestratorError::InvalidState(format!(
                "illegal DAG state transition: {self:?} -> {next:?}"
            )))
        }
    }
}

/// Dependency edge relationship between two DAG nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DagEdgeKind {
    /// Target requires source to succeed strictly.
    Hard,
    /// Target waits for source to finish regardless of outcome.
    Soft,
    /// Target consumes structured artifact output emitted by source.
    DataFlow,
}

/// Scheduling priority class for ready DAG tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TaskPriority {
    Low,
    Normal,
    High,
    Critical,
}

/// Retry and exponential backoff configuration for a DAG task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            base_delay_ms: 250,
            max_delay_ms: 10_000,
        }
    }
}

impl RetryPolicy {
    /// Computes backoff delay in milliseconds before retry `attempt` (1-indexed),
    /// or `None` once retry attempts are exhausted.
    #[must_use]
    pub fn next_delay_ms(&self, attempts_completed: u32) -> Option<u64> {
        if attempts_completed >= self.max_attempts {
            return None;
        }
        let exp = attempts_completed.saturating_sub(1).min(10);
        let mult = 1u64.checked_shl(exp).unwrap_or(1024);
        Some(self.base_delay_ms.saturating_mul(mult).min(self.max_delay_ms))
    }
}

/// Timing and execution telemetry captured per DAG node.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NodeMetrics {
    pub queued_at_ms: Option<u64>,
    pub started_at_ms: Option<u64>,
    pub finished_at_ms: Option<u64>,
    pub attempts: u32,
    pub metadata: BTreeMap<String, String>,
}

impl NodeMetrics {
    /// Execution duration in milliseconds once both start and finish timestamps exist.
    #[must_use]
    pub fn duration_ms(&self) -> Option<u64> {
        let start = self.started_at_ms?;
        let end = self.finished_at_ms?;
        Some(end.saturating_sub(start))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_legal_state_transitions() -> Result<()> {
        let s = NodeState::Pending
            .transition(NodeState::Ready)?
            .transition(NodeState::Running)?
            .transition(NodeState::Succeeded)?;
        assert!(s.is_terminal());
        assert!(s.transition(NodeState::Running).is_err());
        Ok(())
    }

    #[test]
    fn calculates_capped_exponential_backoff() {
        let policy = RetryPolicy {
            max_attempts: 4,
            base_delay_ms: 100,
            max_delay_ms: 250,
        };
        assert_eq!(policy.next_delay_ms(1), Some(100));
        assert_eq!(policy.next_delay_ms(2), Some(200));
        assert_eq!(policy.next_delay_ms(3), Some(250));
        assert_eq!(policy.next_delay_ms(4), None);
    }
}
