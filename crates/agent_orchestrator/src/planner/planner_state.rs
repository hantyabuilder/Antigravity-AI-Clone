//! Module `agent_orchestrator::planner::planner_state`.
//!
//! Domain responsibility: active planning phase tracking, replan round budgets,
//! pending verification step counters, and feasibility status for `PlannerEngine`.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{AgentOrchestratorError, Result};
use crate::planner::planner_config::{PlannerConfig, PlannerMode};

/// Lifecycle phase of an automated task-graph planning session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannerLifecyclePhase {
    #[default]
    Idle,
    AnalyzingWorkspace,
    DraftingPlan,
    AwaitingApproval,
    ExecutingPlan,
    Replanning,
    Completed,
    Aborted,
}

/// Mutable state tracking one orchestrated planning session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerState {
    pub session_id: String,
    pub mode: PlannerMode,
    pub phase: PlannerLifecyclePhase,
    pub replan_rounds_used: usize,
    pub max_replan_rounds: usize,
    pub total_steps_planned: usize,
    pub completed_steps: usize,
    pub last_revision_reason: Option<String>,
}

impl PlannerState {
    /// Initializes planning state bounded by `config`.
    pub fn new(session_id: impl Into<String>, config: &PlannerConfig) -> Result<Self> {
        let id = session_id.into();
        if id.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "planner session_id must not be empty".to_owned(),
            ));
        }

        Ok(Self {
            session_id: id,
            mode: config.mode,
            phase: PlannerLifecyclePhase::Idle,
            replan_rounds_used: 0,
            max_replan_rounds: config.max_replan_rounds,
            total_steps_planned: 0,
            completed_steps: 0,
            last_revision_reason: None,
        })
    }

    /// Transitions into `Replanning` if remaining replan budget allows.
    pub fn begin_replan(&mut self, reason: impl Into<String>) -> Result<usize> {
        if self.replan_rounds_used >= self.max_replan_rounds {
            return Err(AgentOrchestratorError::InvalidState(
                "planner exhausted maximum replan rounds".to_owned(),
            ));
        }
        self.replan_rounds_used = self.replan_rounds_used.saturating_add(1);
        self.phase = PlannerLifecyclePhase::Replanning;
        self.last_revision_reason = Some(reason.into());
        debug!(
            target: "agent_orchestrator",
            session_id = %self.session_id,
            round = self.replan_rounds_used,
            "planner entered replanning round"
        );
        Ok(self.replan_rounds_used)
    }

    /// Records progress of one completed plan step and marks completion when done.
    pub fn record_step_done(&mut self) {
        self.completed_steps = self
            .completed_steps
            .saturating_add(1)
            .min(self.total_steps_planned);
        if self.total_steps_planned > 0 && self.completed_steps == self.total_steps_planned {
            self.phase = PlannerLifecyclePhase::Completed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_replan_budget_and_tracks_step_completion() {
        let mut cfg = PlannerConfig::default();
        cfg.max_replan_rounds = 1;
        let mut st = PlannerState::new("sess-01", &cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            state.total_steps_planned = 2;
            state.phase = PlannerLifecyclePhase::ExecutingPlan;
            assert_eq!(state.begin_replan("test failure").ok(), Some(1));
            assert!(state.begin_replan("second failure").is_err());
            state.record_step_done();
            state.record_step_done();
            assert_eq!(state.phase, PlannerLifecyclePhase::Completed);
        }
    }
}
