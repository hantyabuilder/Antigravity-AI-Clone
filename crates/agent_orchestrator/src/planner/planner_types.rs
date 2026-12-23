//! Module `agent_orchestrator::planner::planner_types`.
//!
//! Domain responsibility: structured planning goals, safety constraints,
//! execution budget envelopes, and plan feasibility validation types.

use crate::error::{AgentOrchestratorError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Operational constraint enforced during automated planning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanConstraint {
    ReadOnlyAnalysis,
    RequireApprovalForShell,
    RequireTestsBeforeFinish,
    AllowedCratesOnly(Vec<String>),
    MaxChangedFiles(usize),
}

/// Resource limits capping an orchestrated multi-step plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanBudget {
    pub max_steps: usize,
    pub max_parallel_tasks: usize,
    pub max_llm_tokens: u64,
    pub max_cost_micros: u64,
    pub max_wall_secs: u64,
}

impl Default for PlanBudget {
    fn default() -> Self {
        Self {
            max_steps: 24,
            max_parallel_tasks: 4,
            max_llm_tokens: 250_000,
            max_cost_micros: 2_000_000,
            max_wall_secs: 600,
        }
    }
}

impl PlanBudget {
    /// Validates that all budget bounds are strictly positive.
    pub fn validate(&self) -> Result<()> {
        if self.max_steps == 0 || self.max_parallel_tasks == 0 || self.max_wall_secs == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "plan budget steps, concurrency, and wall time must be positive".to_owned(),
            ));
        }
        Ok(())
    }
}

/// High-level goal brief passed into the planner engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalSpec {
    pub goal_id: String,
    pub user_prompt: String,
    pub workspace_root: String,
    pub constraints: Vec<PlanConstraint>,
    pub budget: PlanBudget,
}

impl GoalSpec {
    /// Validates required goal fields and embedded budget limits.
    pub fn validate(&self) -> Result<()> {
        if self.goal_id.trim().is_empty() || self.user_prompt.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "goal_id and user_prompt must not be empty".to_owned(),
            ));
        }
        if self.workspace_root.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "workspace_root must not be empty".to_owned(),
            ));
        }
        self.budget.validate()?;
        Ok(())
    }
}

/// Proposed plan task node prior to DAG compilation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposedTask {
    pub id: String,
    pub title: String,
    pub agent_role: String,
    pub estimated_tokens: u64,
    pub estimated_cost_micros: u64,
    pub mutates_files: bool,
    pub target_crates: Vec<String>,
    pub depends_on: Vec<String>,
}

/// Aggregate feasibility report evaluating proposed tasks against a [`GoalSpec`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeasibilityReport {
    pub feasible: bool,
    pub total_estimated_tokens: u64,
    pub total_estimated_cost_micros: u64,
    pub violations: Vec<String>,
}

/// Evaluates whether a list of [`ProposedTask`] entries complies with `goal` constraints and budget.
#[must_use]
pub fn evaluate_feasibility(goal: &GoalSpec, tasks: &[ProposedTask]) -> FeasibilityReport {
    let mut violations = Vec::new();
    let mut total_tokens = 0u64;
    let mut total_cost = 0u64;

    if tasks.is_empty() {
        violations.push("proposed plan contains zero tasks".to_owned());
    }
    if tasks.len() > goal.budget.max_steps {
        violations.push(format!(
            "task count {} exceeds budget max_steps {}",
            tasks.len(),
            goal.budget.max_steps
        ));
    }

    let read_only = goal
        .constraints
        .iter()
        .any(|c| matches!(c, PlanConstraint::ReadOnlyAnalysis));

    let mut allowed_crates: Option<BTreeSet<&str>> = None;
    for c in &goal.constraints {
        if let PlanConstraint::AllowedCratesOnly(list) = c {
            allowed_crates = Some(list.iter().map(String::as_str).collect());
        }
    }

    for task in tasks {
        total_tokens = total_tokens.saturating_add(task.estimated_tokens);
        total_cost = total_cost.saturating_add(task.estimated_cost_micros);

        if read_only && task.mutates_files {
            violations.push(format!(
                "task '{}' mutates files under ReadOnlyAnalysis constraint",
                task.id
            ));
        }
        if let Some(ref allow) = allowed_crates {
            for crate_name in &task.target_crates {
                if !allow.contains(crate_name.as_str()) {
                    violations.push(format!(
                        "task '{}' references disallowed crate '{}'",
                        task.id, crate_name
                    ));
                }
            }
        }
    }

    if total_tokens > goal.budget.max_llm_tokens {
        violations.push(format!(
            "estimated tokens {total_tokens} exceed budget {}",
            goal.budget.max_llm_tokens
        ));
    }
    if total_cost > goal.budget.max_cost_micros {
        violations.push(format!(
            "estimated cost {total_cost} exceeds budget {}",
            goal.budget.max_cost_micros
        ));
    }

    FeasibilityReport {
        feasible: violations.is_empty(),
        total_estimated_tokens: total_tokens,
        total_estimated_cost_micros: total_cost,
        violations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_goal_constraints_and_budget_feasibility() -> Result<()> {
        let goal = GoalSpec {
            goal_id: "g1".to_owned(),
            user_prompt: "Analyze editor_core only".to_owned(),
            workspace_root: "/repo".to_owned(),
            constraints: vec![
                PlanConstraint::ReadOnlyAnalysis,
                PlanConstraint::AllowedCratesOnly(vec!["editor_core".to_owned()]),
            ],
            budget: PlanBudget::default(),
        };
        goal.validate()?;

        let ok_task = ProposedTask {
            id: "t1".to_owned(),
            title: "Inspect rope".to_owned(),
            agent_role: "reviewer".to_owned(),
            estimated_tokens: 1_000,
            estimated_cost_micros: 5_000,
            mutates_files: false,
            target_crates: vec!["editor_core".to_owned()],
            depends_on: Vec::new(),
        };
        assert!(evaluate_feasibility(&goal, &[ok_task]).feasible);

        let bad_task = ProposedTask {
            id: "t2".to_owned(),
            title: "Modify router".to_owned(),
            agent_role: "coder".to_owned(),
            estimated_tokens: 1_000,
            estimated_cost_micros: 5_000,
            mutates_files: true,
            target_crates: vec!["llm_router".to_owned()],
            depends_on: Vec::new(),
        };
        let rep = evaluate_feasibility(&goal, &[bad_task]);
        assert!(!rep.feasible);
        assert_eq!(rep.violations.len(), 2);
        Ok(())
    }
}
