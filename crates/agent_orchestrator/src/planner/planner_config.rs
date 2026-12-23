//! Module `agent_orchestrator::planner::planner_config`.
//!
//! Domain responsibility: declarative planning policy profiles, reasoning depth caps,
//! approval gates, and validation helpers for [`crate::planner`].

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{AgentOrchestratorError, Result};
use crate::planner::planner_types::{PlanBudget, PlanConstraint};

/// Strategy profile governing how aggressively the planner decomposes tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PlannerMode {
    /// Produces minimal sequential plans for quick edits.
    FastSinglePass,
    /// Balances parallel DAG fanout with verification gates.
    #[default]
    BalancedDag,
    /// Enforces strict verification, test runs, and checkpoint creation per step.
    HighAssurance,
}

/// Top-level configuration governing automated task graph synthesis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerConfig {
    pub mode: PlannerMode,
    pub max_replan_rounds: usize,
    pub require_verification_node: bool,
    pub allow_parallel_file_mutations: bool,
    pub default_budget: PlanBudget,
    pub baseline_constraints: Vec<PlanConstraint>,
}

impl Default for PlannerConfig {
    fn default() -> Self {
        Self {
            mode: PlannerMode::BalancedDag,
            max_replan_rounds: 3,
            require_verification_node: true,
            allow_parallel_file_mutations: false,
            default_budget: PlanBudget::default(),
            baseline_constraints: vec![PlanConstraint::RequireTestsBeforeFinish],
        }
    }
}

impl PlannerConfig {
    /// Builds a conservative profile requiring shell approvals and strict test checks.
    #[must_use]
    pub fn high_assurance() -> Self {
        Self {
            mode: PlannerMode::HighAssurance,
            max_replan_rounds: 5,
            require_verification_node: true,
            allow_parallel_file_mutations: false,
            default_budget: PlanBudget {
                max_steps: 32,
                max_parallel_tasks: 2,
                ..PlanBudget::default()
            },
            baseline_constraints: vec![
                PlanConstraint::RequireApprovalForShell,
                PlanConstraint::RequireTestsBeforeFinish,
            ],
        }
    }

    /// Validates mode invariants, replan bounds, and embedded budget settings.
    pub fn validate(&self) -> Result<()> {
        if self.max_replan_rounds == 0 || self.max_replan_rounds > 16 {
            return Err(AgentOrchestratorError::InvalidState(
                "max_replan_rounds must be within 1..=16".to_owned(),
            ));
        }
        if self.mode == PlannerMode::HighAssurance && !self.require_verification_node {
            return Err(AgentOrchestratorError::InvalidState(
                "HighAssurance planner mode requires verification nodes".to_owned(),
            ));
        }
        self.default_budget.validate()?;
        for constraint in &self.baseline_constraints {
            if let PlanConstraint::AllowedCratesOnly(crates) = constraint {
                if crates.is_empty() {
                    return Err(AgentOrchestratorError::InvalidState(
                        "AllowedCratesOnly baseline constraint cannot be empty".to_owned(),
                    ));
                }
            }
        }
        debug!(
            target: "agent_orchestrator",
            mode = ?self.mode,
            max_replan_rounds = self.max_replan_rounds,
            "validated PlannerConfig"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_default_and_high_assurance_configs() -> Result<()> {
        PlannerConfig::default().validate()?;
        PlannerConfig::high_assurance().validate()?;

        let mut bad = PlannerConfig::high_assurance();
        bad.require_verification_node = false;
        assert!(bad.validate().is_err());
        Ok(())
    }
}
