//! Module `agent_orchestrator::scheduler::scheduler_engine`.
//!
//! Domain responsibility: priority-ordered bounded DAG task scheduler managing
//! worker slot allocation, exponential retry backoff timing, deadline expiry
//! pruning, and real-time schedule health telemetry.

use std::collections::BTreeMap;

use tracing::debug;

use crate::dag::dag_engine::TaskId;
use crate::error::{AgentOrchestratorError, Result};

use super::scheduler_types::{
    ScheduleHealthMetrics, ScheduledTaskTicket, SchedulerConstraints, TaskPriority, WorkerSlotState,
};

/// Bounded multi-worker priority scheduler dispatching ready DAG nodes.
#[derive(Debug, Clone)]
pub struct SchedulerEngine {
    constraints: SchedulerConstraints,
    queue: Vec<ScheduledTaskTicket>,
    workers: Vec<WorkerSlotState>,
    active_assignments: BTreeMap<TaskId, usize>,
    metrics: ScheduleHealthMetrics,
}

impl SchedulerEngine {
    /// Initializes a scheduler with `constraints.max_parallel_tasks` idle worker slots.
    pub fn new(constraints: SchedulerConstraints) -> Result<Self> {
        constraints.validate()?;
        let mut workers = Vec::with_capacity(constraints.max_parallel_tasks);
        for idx in 0..constraints.max_parallel_tasks {
            workers.push(WorkerSlotState {
                worker_index: idx,
                busy: false,
                active_task: None,
                completed_count: 0,
                failed_count: 0,
            });
        }
        Ok(Self {
            constraints,
            queue: Vec::new(),
            workers,
            active_assignments: BTreeMap::new(),
            metrics: ScheduleHealthMetrics::default(),
        })
    }

    /// Returns the immutable scheduler constraint policy.
    #[must_use]
    pub const fn constraints(&self) -> SchedulerConstraints {
        self.constraints
    }

    /// Returns live scheduler telemetry metrics.
    #[must_use]
    pub const fn metrics(&self) -> ScheduleHealthMetrics {
        self.metrics
    }

    /// Enqueues a ready DAG task unless already active/queued or at queue capacity.
    pub fn enqueue(
        &mut self,
        task_id: TaskId,
        priority: TaskPriority,
        now_ms: u64,
        deadline_ms: Option<u64>,
    ) -> Result<()> {
        if self.active_assignments.contains_key(&task_id)
            || self.queue.iter().any(|t| t.task_id == task_id)
        {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "task '{}' is already queued or running",
                task_id.as_str()
            )));
        }
        if self.queue.len() >= self.constraints.max_queue_depth {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "scheduler queue capacity {} exhausted",
                self.constraints.max_queue_depth
            )));
        }
        self.queue.push(ScheduledTaskTicket {
            task_id,
            priority,
            attempt: 0,
            enqueued_at_ms: now_ms,
            deadline_ms,
            assigned_worker: None,
        });
        self.metrics.queued_count = self.queue.len();
        Ok(())
    }

    /// Drops queued tickets whose optional deadline has elapsed as of `now_ms`.
    pub fn prune_expired(&mut self, now_ms: u64) -> Vec<ScheduledTaskTicket> {
        let mut expired = Vec::new();
        let mut remaining = Vec::with_capacity(self.queue.len());
        for ticket in self.queue.drain(..) {
            if ticket.is_expired(now_ms) {
                expired.push(ticket);
            } else {
                remaining.push(ticket);
            }
        }
        self.queue = remaining;
        self.metrics.queued_count = self.queue.len();
        expired
    }

    /// Assigns the highest-priority queued ticket (FIFO tie-break) to an idle worker slot.
    pub fn dispatch_next(&mut self) -> Option<ScheduledTaskTicket> {
        if self.queue.is_empty() {
            return None;
        }
        let worker_idx = self.workers.iter().position(|w| !w.busy)?;
        let mut best_pos = 0usize;
        for idx in 1..self.queue.len() {
            let current = &self.queue[idx];
            let best = &self.queue[best_pos];
            let better_prio = current.priority > best.priority;
            let same_prio_older =
                current.priority == best.priority && current.enqueued_at_ms < best.enqueued_at_ms;
            if better_prio || same_prio_older {
                best_pos = idx;
            }
        }

        let mut ticket = self.queue.remove(best_pos);
        ticket.assigned_worker = Some(worker_idx);

        self.workers[worker_idx].busy = true;
        self.workers[worker_idx].active_task = Some(ticket.task_id.clone());
        self.active_assignments
            .insert(ticket.task_id.clone(), worker_idx);

        self.metrics.queued_count = self.queue.len();
        self.metrics.running_count = self.active_assignments.len();
        self.metrics.peak_concurrency = self
            .metrics
            .peak_concurrency
            .max(self.metrics.running_count);
        debug!(
            target: "agent_orchestrator",
            task_id = ticket.task_id.as_str(),
            worker = worker_idx,
            "dispatched scheduled DAG task"
        );
        Some(ticket)
    }

    /// Marks an active task as succeeded and releases its worker slot.
    pub fn complete_success(&mut self, task_id: &TaskId) -> Result<()> {
        let worker_idx = self.active_assignments.remove(task_id).ok_or_else(|| {
            AgentOrchestratorError::NotFound(format!(
                "task '{}' is not currently running",
                task_id.as_str()
            ))
        })?;
        self.release_worker(worker_idx, true);
        self.metrics.completed_count = self.metrics.completed_count.saturating_add(1);
        self.metrics.running_count = self.active_assignments.len();
        Ok(())
    }

    /// Handles a failed task attempt: returns computed backoff ms if re-queued, or `None` if exhausted.
    pub fn handle_failure(
        &mut self,
        task_id: &TaskId,
        current_attempt: u32,
        max_retries: u32,
        now_ms: u64,
    ) -> Result<Option<u64>> {
        let worker_idx = self.active_assignments.remove(task_id).ok_or_else(|| {
            AgentOrchestratorError::NotFound(format!(
                "task '{}' is not currently running",
                task_id.as_str()
            ))
        })?;
        self.release_worker(worker_idx, false);
        self.metrics.running_count = self.active_assignments.len();

        if current_attempt < max_retries {
            if let Some(delay_ms) = self
                .constraints
                .default_retry
                .delay_for_attempt(current_attempt)
            {
                if self.queue.len() < self.constraints.max_queue_depth {
                    self.queue.push(ScheduledTaskTicket {
                        task_id: task_id.clone(),
                        priority: TaskPriority::High,
                        attempt: current_attempt.saturating_add(1),
                        enqueued_at_ms: now_ms.saturating_add(delay_ms),
                        deadline_ms: None,
                        assigned_worker: None,
                    });
                    self.metrics.queued_count = self.queue.len();
                    self.metrics.retried_count = self.metrics.retried_count.saturating_add(1);
                    return Ok(Some(delay_ms));
                }
            }
        }

        self.metrics.failed_count = self.metrics.failed_count.saturating_add(1);
        Ok(None)
    }

    /// Borrows current worker slot occupancy states.
    #[must_use]
    pub fn workers(&self) -> &[WorkerSlotState] {
        &self.workers
    }

    fn release_worker(&mut self, worker_idx: usize, succeeded: bool) {
        if let Some(slot) = self.workers.get_mut(worker_idx) {
            slot.busy = false;
            slot.active_task = None;
            if succeeded {
                slot.completed_count = slot.completed_count.saturating_add(1);
            } else {
                slot.failed_count = slot.failed_count.saturating_add(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatches_by_priority_handles_retries_and_prunes_deadlines() -> Result<()> {
        let mut engine = SchedulerEngine::new(SchedulerConstraints {
            max_parallel_tasks: 2,
            ..SchedulerConstraints::default()
        })?;

        let low = TaskId::new("docs");
        let crit = TaskId::new("fix-compile");
        let expired = TaskId::new("stale-lint");

        engine.enqueue(low.clone(), TaskPriority::Background, 100, None)?;
        engine.enqueue(crit.clone(), TaskPriority::Critical, 110, None)?;
        engine.enqueue(expired.clone(), TaskPriority::Normal, 120, Some(200))?;

        let dropped = engine.prune_expired(200);
        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].task_id, expired);

        let first = engine.dispatch_next().ok_or_else(|| {
            AgentOrchestratorError::InvalidState("expected critical task".to_owned())
        })?;
        assert_eq!(first.task_id, crit);
        assert_eq!(first.assigned_worker, Some(0));

        let backoff = engine.handle_failure(&crit, 0, 2, 250)?;
        assert_eq!(backoff, Some(250));
        assert_eq!(engine.metrics().retried_count, 1);

        let second = engine.dispatch_next().ok_or_else(|| {
            AgentOrchestratorError::InvalidState("expected high-priority retry".to_owned())
        })?;
        assert_eq!(second.task_id, crit);
        engine.complete_success(&crit)?;
        assert_eq!(engine.metrics().completed_count, 1);
        Ok(())
    }
}
