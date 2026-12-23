//! Hierarchical goal decomposition producing validated [`TaskDag`] execution plans.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::dag::dag_engine::{TaskDag, TaskId, TaskNode};
use crate::error::{AgentOrchestratorError, Result};

/// Specialist sub-agent role assigned to execute a plan step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpecialistRole {
    Architect,
    Coder,
    Reviewer,
    Tester,
    BrowserQa,
}

impl SpecialistRole {
    /// Returns a concise identifier used in prompts and tracing spans.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Architect => "architect",
            Self::Coder => "coder",
            Self::Reviewer => "reviewer",
            Self::Tester => "tester",
            Self::BrowserQa => "browser_qa",
        }
    }
}

/// Single actionable step emitted inside an [`ExecutionPlan`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanStep {
    pub id: TaskId,
    pub title: String,
    pub role: SpecialistRole,
    pub prompt: String,
    pub depends_on: Vec<TaskId>,
    pub target_paths: Vec<String>,
    pub estimated_tokens: u64,
}

/// Complete hierarchical execution plan generated for a user goal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionPlan {
    pub goal: String,
    pub steps: Vec<PlanStep>,
    pub total_estimated_tokens: u64,
}

impl ExecutionPlan {
    /// Compiles and validates the plan into an executable [`TaskDag`].
    pub fn into_dag(self) -> Result<TaskDag> {
        if self.steps.is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "execution plan must contain at least one step".to_owned(),
            ));
        }

        let mut dag = TaskDag::new();
        for step in &self.steps {
            dag.add_task(TaskNode::new(
                step.id.clone(),
                step.title.clone(),
                step.role,
                step.prompt.clone(),
                step.target_paths.clone(),
                step.estimated_tokens,
            ))?;
        }

        for step in &self.steps {
            for dep in &step.depends_on {
                dag.add_dependency(dep, &step.id)?;
            }
        }

        dag.validate_acyclic()?;
        Ok(dag)
    }
}

/// Planner configuration governing token caps and QA stages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerConfig {
    pub max_steps: usize,
    pub include_browser_qa: bool,
    pub include_review_stage: bool,
    pub token_budget_cap: u64,
}

impl Default for PlannerConfig {
    fn default() -> Self {
        Self {
            max_steps: 24,
            include_browser_qa: false,
            include_review_stage: true,
            token_budget_cap: 120_000,
        }
    }
}

/// Deterministic hierarchical planner converting goals into specialist DAG steps.
#[derive(Debug, Clone)]
pub struct PlannerEngine {
    config: PlannerConfig,
}

impl PlannerEngine {
    /// Constructs a new planner engine after checking budget constraints.
    pub fn new(config: PlannerConfig) -> Result<Self> {
        if config.max_steps == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "planner max_steps must be greater than zero".to_owned(),
            ));
        }
        if config.token_budget_cap == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "planner token_budget_cap must be greater than zero".to_owned(),
            ));
        }
        Ok(Self { config })
    }

    /// Produces a multi-stage parallelizable plan for the supplied goal and target files.
    pub fn build_plan(&self, goal: &str, target_files: &[String]) -> Result<ExecutionPlan> {
        let trimmed_goal = goal.trim();
        if trimmed_goal.is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "planning goal cannot be empty".to_owned(),
            ));
        }

        let mut steps = Vec::new();
        let arch_id = TaskId::new("architect-design");
        steps.push(PlanStep {
            id: arch_id.clone(),
            title: "Design module interfaces and invariants".to_owned(),
            role: SpecialistRole::Architect,
            prompt: format!("Produce interface contract and edge-case checklist for: {trimmed_goal}"),
            depends_on: Vec::new(),
            target_paths: target_files.to_vec(),
            estimated_tokens: 4_000,
        });

        let mut coder_ids = Vec::new();
        if target_files.is_empty() {
            let coder_id = TaskId::new("coder-core");
            steps.push(PlanStep {
                id: coder_id.clone(),
                title: "Implement core solution".to_owned(),
                role: SpecialistRole::Coder,
                prompt: format!("Implement complete production code for: {trimmed_goal}"),
                depends_on: vec![arch_id.clone()],
                target_paths: Vec::new(),
                estimated_tokens: 12_000,
            });
            coder_ids.push(coder_id);
        } else {
            for (idx, path) in target_files.iter().enumerate() {
                let coder_id = TaskId::new(format!("coder-{idx}"));
                steps.push(PlanStep {
                    id: coder_id.clone(),
                    title: format!("Implement changes in {path}"),
                    role: SpecialistRole::Coder,
                    prompt: format!("Implement requested changes in {path} for: {trimmed_goal}"),
                    depends_on: vec![arch_id.clone()],
                    target_paths: vec![path.clone()],
                    estimated_tokens: 6_000,
                });
                coder_ids.push(coder_id);
            }
        }

        let mut verification_deps = coder_ids.clone();
        if self.config.include_review_stage {
            let review_id = TaskId::new("reviewer-audit");
            steps.push(PlanStep {
                id: review_id.clone(),
                title: "Audit diff for safety and correctness".to_owned(),
                role: SpecialistRole::Reviewer,
                prompt: "Review generated edits for error handling, borrow safety, and edge cases.".to_owned(),
                depends_on: coder_ids,
                target_paths: target_files.to_vec(),
                estimated_tokens: 4_500,
            });
            verification_deps = vec![review_id];
        }

        let test_id = TaskId::new("tester-verify");
        steps.push(PlanStep {
            id: test_id.clone(),
            title: "Run unit and integration verification".to_owned(),
            role: SpecialistRole::Tester,
            prompt: "Execute workspace checks and tests; report any failures for repair.".to_owned(),
            depends_on: verification_deps,
            target_paths: target_files.to_vec(),
            estimated_tokens: 5_000,
        });

        if self.config.include_browser_qa {
            steps.push(PlanStep {
                id: TaskId::new("browser-qa"),
                title: "Run headless browser QA verification".to_owned(),
                role: SpecialistRole::BrowserQa,
                prompt: "Capture accessibility snapshot and verify rendered UI has no console errors.".to_owned(),
                depends_on: vec![test_id],
                target_paths: Vec::new(),
                estimated_tokens: 5_500,
            });
        }

        if steps.len() > self.config.max_steps {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "generated plan has {} steps, exceeding max_steps {}",
                steps.len(),
                self.config.max_steps
            )));
        }

        let total_estimated_tokens: u64 = steps.iter().map(|s| s.estimated_tokens).sum();
        if total_estimated_tokens > self.config.token_budget_cap {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "estimated tokens {total_estimated_tokens} exceed planner cap {}",
                self.config.token_budget_cap
            )));
        }

        debug!(
            target: "agent_orchestrator",
            steps = steps.len(),
            total_estimated_tokens,
            "built hierarchical execution plan"
        );

        Ok(ExecutionPlan {
            goal: trimmed_goal.to_owned(),
            steps,
            total_estimated_tokens,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_parallel_coder_plan_and_compiles_to_acyclic_dag() -> Result<()> {
        let planner = PlannerEngine::new(PlannerConfig {
            include_browser_qa: true,
            ..PlannerConfig::default()
        })?;
        let plan = planner.build_plan(
            "Add GBNF compiler and KV slot pool",
            &[
                "crates/llm_router/src/llamacpp/gbnf_compiler.rs".to_owned(),
                "crates/llm_router/src/llamacpp/kv_slot_pool.rs".to_owned(),
            ],
        )?;
        assert_eq!(plan.steps.len(), 6);
        let dag = plan.into_dag()?;
        assert_eq!(dag.task_count(), 6);
        assert_eq!(dag.ready_tasks().len(), 1);
        Ok(())
    }
}
