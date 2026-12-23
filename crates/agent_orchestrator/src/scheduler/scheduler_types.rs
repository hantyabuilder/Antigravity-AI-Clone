//! Module `agent_orchestrator::scheduler::scheduler_types`.
//!
//! Domain responsibility: task scheduling priority tiers, retry/backoff
//! strategies, queue tickets with deadline tracking, worker slot state, and
//! concurrency utilization metrics.

use serde::{Deserialize, Serialize};

use crate::dag::dag_engine::TaskId;
use crate::error::{AgentOrchestratorError, Result};

/// Dispatch priority ordering ready DAG nodes inside the scheduler queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Background = 0,
    #[default]
    Normal = 1,
    High = 2,
    Critical = 3,
}

/// Retry timing strategy applied after a transient sub-agent task failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetryStrategy {
    #[default]
    None,
    FixedDelayMs(u64),
    ExponentialBackoff {
        base_ms: u64,
        factor: u32,
        max_ms: u64,
    },
}

impl RetryStrategy {
    /// Computes wait duration in milliseconds before retry `attempt` (`0`-indexed).
    #[must_use]
    pub fn delay_for_attempt(self, attempt: u32) -> Option<u64> {
        match self {
            Self::None => None,
            Self::FixedDelayMs(ms) => Some(ms),
            Self::ExponentialBackoff {
                base_ms,
                factor,
                max_ms,
            } => {
                let mult = factor.max(1).saturating_pow(attempt) as u64;
                let raw = base_ms.saturating_mul(mult);
                Some(raw.min(max_ms))
            }
        }
    }
}

/// Validation policy governing queue bounds and retry behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerConstraints {
    pub max_parallel_tasks: usize,
    pub max_queue_depth: usize,
    pub default_retry: RetryStrategy,
    pub allow_preemption: bool,
}

impl Default for SchedulerConstraints {
    fn default() -> Self {
        Self {
            max_parallel_tasks: 4,
            max_queue_depth: 256,
            default_retry: RetryStrategy::ExponentialBackoff {
                base_ms: 250,
                factor: 2,
                max_ms: 10_000,
            },
            allow_preemption: false,
        }
    }
}

impl SchedulerConstraints {
    /// Validates concurrency, queue capacity, and backoff bounds.
    pub fn validate(&self) -> Result<()> {
        if self.max_parallel_tasks == 0 || self.max_queue_depth == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "scheduler concurrency and queue depth must be greater than zero".to_owned(),
            ));
        }
        if let RetryStrategy::ExponentialBackoff {
            base_ms,
            factor,
            max_ms,
        } = self.default_retry
        {
            if factor == 0 || max_ms < base_ms {
                return Err(AgentOrchestratorError::InvalidState(
                    "exponential backoff requires factor >= 1 and max_ms >= base_ms".to_owned(),
                ));
            }
        }
        Ok(())
    }
}

/// Enqueued or active execution ticket representing a scheduled DAG node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledTaskTicket {
    pub task_id: TaskId,
    pub priority: TaskPriority,
    pub attempt: u32,
    pub enqueued_at_ms: u64,
    pub deadline_ms: Option<u64>,
    pub assigned_worker: Option<usize>,
}

impl ScheduledTaskTicket {
    /// Returns `true` when an optional deadline has elapsed as of `now_ms`.
    #[must_use]
    pub fn is_expired(&self, now_ms: u64) -> bool {
        self.deadline_ms.is_some_and(|dl| now_ms >= dl)
    }
}

/// Runtime occupancy state of a single parallel worker slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerSlotState {
    pub worker_index: usize,
    pub busy: bool,
    pub active_task: Option<TaskId>,
    pub completed_count: u64,
    pub failed_count: u64,
}

/// Live telemetry metrics emitted by the DAG scheduler loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ScheduleHealthMetrics {
    pub queued_count: usize,
    pub running_count: usize,
    pub completed_count: usize,
    pub failed_count: usize,
    pub retried_count: usize,
    pub peak_concurrency: usize,
}

impl ScheduleHealthMetrics {
    /// Instantaneous worker utilization percentage (`0..=100`).
    #[must_use]
    pub fn utilization_pct(&self, max_parallel_tasks: usize) -> u8 {
        if max_parallel_tasks == 0 {
            return 0;
        }
        let active = self.running_count.min(max_parallel_tasks);
        u8::try_from((active.saturating_mul(100)) / max_parallel_tasks).unwrap_or(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_constraints_and_exponential_backoff_caps() -> Result<()> {
        let constraints = SchedulerConstraints::default();
        constraints.validate()?;

        assert_eq!(constraints.default_retry.delay_for_attempt(0), Some(250));
        assert_eq!(constraints.default_retry.delay_for_attempt(2), Some(1_000));
        assert_eq!(constraints.default_retry.delay_for_attempt(10), Some(10_000));

        assert!(TaskPriority::Critical > TaskPriority::High);
        assert!(TaskPriority::High > TaskPriority::Normal);
        assert!(TaskPriority::Normal > TaskPriority::Background);
        Ok(())
    }

    #[test]
    fn tracks_ticket_deadlines_and_worker_utilization() {
        let ticket = ScheduledTaskTicket {
            task_id: TaskId::new("compile-check"),
            priority: TaskPriority::High,
            attempt: 0,
            enqueued_at_ms: 1_000,
            deadline_ms: Some(5_000),
            assigned_worker: Some(1),
        };
        assert!(!ticket.is_expired(4_999));
        assert!(ticket.is_expired(5_000));

        let health = ScheduleHealthMetrics {
            running_count: 3,
            ..ScheduleHealthMetrics::default()
        };
        assert_eq!(health.utilization_pct(4), 75);
    }
}
