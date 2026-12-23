//! Module `agent_orchestrator::scheduler::scheduler_state`.
//!
//! Domain responsibility: runtime worker utilization state, queue backpressure
//! classification, paused/draining gates, and rolling throughput metrics.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};
use crate::scheduler::scheduler_types::ScheduleHealthMetrics;

/// Backpressure status reported by the bounded DAG task scheduler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueBackpressure {
    #[default]
    Nominal,
    Elevated,
    Saturated,
    Draining,
}

/// Runtime state snapshot for [`crate::scheduler::scheduler_engine::SchedulerEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerState {
    pub worker_capacity: usize,
    pub busy_workers: usize,
    pub queued_tickets: usize,
    pub max_queue_depth: usize,
    pub paused: bool,
    pub draining: bool,
    pub backpressure: QueueBackpressure,
    pub metrics: ScheduleHealthMetrics,
}

impl SchedulerState {
    /// Creates a healthy initial scheduler runtime state.
    pub fn new(worker_capacity: usize, max_queue_depth: usize) -> Result<Self> {
        if worker_capacity == 0 || max_queue_depth == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "scheduler worker_capacity and max_queue_depth must be >= 1".to_owned(),
            ));
        }

        Ok(Self {
            worker_capacity,
            busy_workers: 0,
            queued_tickets: 0,
            max_queue_depth,
            paused: false,
            draining: false,
            backpressure: QueueBackpressure::Nominal,
            metrics: ScheduleHealthMetrics::default(),
        })
    }

    /// Refreshes occupancy counts and recalculates [`QueueBackpressure`].
    pub fn sync_occupancy(&mut self, busy_workers: usize, queued_tickets: usize) {
        self.busy_workers = busy_workers.min(self.worker_capacity);
        self.queued_tickets = queued_tickets;
        self.backpressure = if self.draining {
            QueueBackpressure::Draining
        } else if self.queued_tickets >= self.max_queue_depth {
            QueueBackpressure::Saturated
        } else if self.busy_workers == self.worker_capacity && self.queued_tickets > 0 {
            QueueBackpressure::Elevated
        } else {
            QueueBackpressure::Nominal
        };
    }

    /// Returns `true` when at least one worker slot is free and scheduling is active.
    #[must_use]
    pub const fn can_dispatch_now(&self) -> bool {
        !self.paused && !self.draining && self.busy_workers < self.worker_capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn occupancy_updates_backpressure_and_dispatch_eligibility() {
        let mut st = SchedulerState::new(4, 16).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(state.can_dispatch_now());
            state.sync_occupancy(4, 3);
            assert_eq!(state.backpressure, QueueBackpressure::Elevated);
            assert!(!state.can_dispatch_now());
            state.sync_occupancy(4, 16);
            assert_eq!(state.backpressure, QueueBackpressure::Saturated);
        }
    }
}
