//! Module `agent_orchestrator::scheduler::scheduler_config`.
//!
//! Domain responsibility: DAG scheduler concurrency bounds, per-task retry
//! budgets, worker heartbeat ticks, and priority starvation-prevention rules.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};
use crate::scheduler::scheduler_types::SchedulerConstraints;

/// Complete configuration initializing [`crate::scheduler::scheduler_engine::SchedulerEngine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerConfig {
    pub constraints: SchedulerConstraints,
    pub max_retries_per_task: u32,
    pub poll_tick_ms: u64,
    pub priority_aging_ms: u64,
    pub prune_expired_on_dispatch: bool,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            constraints: SchedulerConstraints::default(),
            max_retries_per_task: 3,
            poll_tick_ms: 25,
            priority_aging_ms: 15_000,
            prune_expired_on_dispatch: true,
        }
    }
}

impl SchedulerConfig {
    /// Validates nested scheduler constraints and positive polling intervals.
    pub fn validate(&self) -> Result<()> {
        self.constraints.validate()?;
        if self.poll_tick_ms == 0 || self.priority_aging_ms == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "scheduler poll_tick_ms and priority_aging_ms must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_scheduler_config_and_nested_constraints() -> Result<()> {
        SchedulerConfig::default().validate()?;
        let zero_tick = SchedulerConfig {
            poll_tick_ms: 0,
            ..SchedulerConfig::default()
        };
        assert!(zero_tick.validate().is_err());
        Ok(())
    }
}
