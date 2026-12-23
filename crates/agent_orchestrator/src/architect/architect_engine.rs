//! Module `agent_orchestrator::architect::architect_engine`.
//!
//! Domain responsibility: Architect specialist engine that synthesizes validated,
//! acyclic implementation plans with crate-boundary checks, risk ratings,
//! verification commands, Markdown rendering, and JSON DAG handoff.

use crate::error::{AgentOrchestratorError, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use tracing::debug;

/// Risk classification assigned to an architecture step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

/// Specialist role targeted for executing a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpecialistKind {
    Architect,
    Coder,
    Reviewer,
    Tester,
}

/// Single ordered change unit within an [`ArchitecturePlan`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectureStep {
    pub id: String,
    pub title: String,
    pub owner: SpecialistKind,
    pub target_crate: String,
    pub target_files: Vec<String>,
    pub depends_on: Vec<String>,
    pub verification_cmd: String,
    pub risk: RiskLevel,
}

/// Validated architectural blueprint ready for DAG scheduling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitecturePlan {
    pub plan_id: String,
    pub objective: String,
    pub rationale: String,
    pub impacted_crates: Vec<String>,
    pub steps: Vec<ArchitectureStep>,
    pub rollback_strategy: String,
    pub max_risk: RiskLevel,
}

/// Request payload supplied to [`ArchitectEngine::build_plan`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectureBrief {
    pub plan_id: String,
    pub objective: String,
    pub rationale: String,
    pub allowed_crates: BTreeSet<String>,
    pub proposed_steps: Vec<ArchitectureStep>,
    pub rollback_strategy: String,
}

/// Validates and compiles structured architecture plans before execution.
#[derive(Debug, Clone, Default)]
pub struct ArchitectEngine {
    max_steps: usize,
    enforce_crate_allowlist: bool,
}

impl ArchitectEngine {
    /// Constructs a new Architect engine with explicit guardrails.
    pub fn new(max_steps: usize, enforce_crate_allowlist: bool) -> Result<Self> {
        if max_steps == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "architect max_steps must be greater than zero".to_owned(),
            ));
        }
        debug!(
            target: "agent_orchestrator",
            max_steps,
            enforce_crate_allowlist,
            "initialized ArchitectEngine"
        );
        Ok(Self {
            max_steps,
            enforce_crate_allowlist,
        })
    }

    /// Validates dependencies, crate boundaries, and topological order, producing
    /// an executable [`ArchitecturePlan`].
    pub fn build_plan(&self, brief: ArchitectureBrief) -> Result<ArchitecturePlan> {
        if brief.plan_id.trim().is_empty() || brief.objective.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "plan_id and objective must not be empty".to_owned(),
            ));
        }
        if brief.proposed_steps.is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "architecture plan must contain at least one step".to_owned(),
            ));
        }
        if brief.proposed_steps.len() > self.max_steps {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "step count {} exceeds configured limit {}",
                brief.proposed_steps.len(),
                self.max_steps
            )));
        }

        let mut by_id: BTreeMap<String, ArchitectureStep> = BTreeMap::new();
        for step in brief.proposed_steps {
            if step.id.trim().is_empty() || step.title.trim().is_empty() {
                return Err(AgentOrchestratorError::InvalidState(
                    "every step requires a non-empty id and title".to_owned(),
                ));
            }
            if self.enforce_crate_allowlist
                && !brief.allowed_crates.is_empty()
                && !brief.allowed_crates.contains(&step.target_crate)
            {
                return Err(AgentOrchestratorError::InvalidState(format!(
                    "step '{}' targets disallowed crate '{}'",
                    step.id, step.target_crate
                )));
            }
            if by_id.contains_key(&step.id) {
                return Err(AgentOrchestratorError::DuplicateTask(step.id));
            }
            by_id.insert(step.id.clone(), step);
        }

        let ordered_ids = topological_order(&by_id)?;
        let mut steps = Vec::with_capacity(ordered_ids.len());
        let mut impacted = BTreeSet::new();
        let mut max_risk = RiskLevel::Low;

        for id in ordered_ids {
            if let Some(step) = by_id.remove(&id) {
                impacted.insert(step.target_crate.clone());
                if step.risk > max_risk {
                    max_risk = step.risk;
                }
                steps.push(step);
            }
        }

        Ok(ArchitecturePlan {
            plan_id: brief.plan_id,
            objective: brief.objective,
            rationale: brief.rationale,
            impacted_crates: impacted.into_iter().collect(),
            steps,
            rollback_strategy: brief.rollback_strategy,
            max_risk,
        })
    }

    /// Renders an [`ArchitecturePlan`] as concise Markdown for human review artifacts.
    #[must_use]
    pub fn render_markdown(&self, plan: &ArchitecturePlan) -> String {
        let mut out = String::new();
        out.push_str(&format!("# Architecture Plan: {}\n\n", plan.plan_id));
        out.push_str(&format!("**Objective:** {}\n\n", plan.objective));
        if !plan.rationale.trim().is_empty() {
            out.push_str(&format!("**Rationale:** {}\n\n", plan.rationale));
        }
        out.push_str(&format!(
            "**Impacted crates:** {} | **Max risk:** {:?}\n\n",
            plan.impacted_crates.join(", "),
            plan.max_risk
        ));
        out.push_str("## Ordered Steps\n");
        for (idx, step) in plan.steps.iter().enumerate() {
            let deps = if step.depends_on.is_empty() {
                "none".to_owned()
            } else {
                step.depends_on.join(", ")
            };
            out.push_str(&format!(
                "{}. **{}** (`{}`) — {:?} on `{}` (depends: {}; risk: {:?})\n",
                idx + 1,
                step.title,
                step.id,
                step.owner,
                step.target_crate,
                deps,
                step.risk
            ));
            if !step.verification_cmd.trim().is_empty() {
                out.push_str(&format!("   - Verify: `{}`\n", step.verification_cmd));
            }
        }
        if !plan.rollback_strategy.trim().is_empty() {
            out.push_str(&format!("\n## Rollback\n{}\n", plan.rollback_strategy));
        }
        out
    }

    /// Serializes a validated plan into JSON for downstream DAG/planner handoff.
    pub fn export_json(&self, plan: &ArchitecturePlan) -> Result<String> {
        Ok(serde_json::to_string_pretty(plan)?)
    }
}

fn topological_order(steps: &BTreeMap<String, ArchitectureStep>) -> Result<Vec<String>> {
    let mut in_degree: BTreeMap<String, usize> = BTreeMap::new();
    let mut dependents: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for id in steps.keys() {
        in_degree.insert(id.clone(), 0);
        dependents.entry(id.clone()).or_default();
    }

    for (id, step) in steps {
        let mut seen = BTreeSet::new();
        for dep in &step.depends_on {
            if dep == id {
                return Err(AgentOrchestratorError::CyclicDependency(id.clone()));
            }
            if !steps.contains_key(dep) {
                return Err(AgentOrchestratorError::NotFound(format!(
                    "dependency '{dep}' referenced by step '{id}'"
                )));
            }
            if seen.insert(dep.as_str()) {
                if let Some(deg) = in_degree.get_mut(id) {
                    *deg = deg.saturating_add(1);
                }
                dependents.entry(dep.clone()).or_default().push(id.clone());
            }
        }
    }

    let mut ready: VecDeque<String> = in_degree
        .iter()
        .filter(|(_, deg)| **deg == 0)
        .map(|(id, _)| id.clone())
        .collect();
    let mut order = Vec::with_capacity(steps.len());

    while let Some(id) = ready.pop_front() {
        order.push(id.clone());
        if let Some(next_ids) = dependents.get(&id) {
            for next in next_ids {
                if let Some(deg) = in_degree.get_mut(next) {
                    *deg = deg.saturating_sub(1);
                    if *deg == 0 {
                        ready.push_back(next.clone());
                    }
                }
            }
        }
    }

    if order.len() != steps.len() {
        let stuck = in_degree
            .into_iter()
            .find(|(_, deg)| *deg > 0)
            .map(|(id, _)| id)
            .unwrap_or_else(|| "unknown".to_owned());
        return Err(AgentOrchestratorError::CyclicDependency(stuck));
    }

    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(id: &str, crate_name: &str, deps: &[&str], risk: RiskLevel) -> ArchitectureStep {
        ArchitectureStep {
            id: id.to_owned(),
            title: format!("Step {id}"),
            owner: SpecialistKind::Coder,
            target_crate: crate_name.to_owned(),
            target_files: vec![format!("crates/{crate_name}/src/lib.rs")],
            depends_on: deps.iter().map(|d| (*d).to_owned()).collect(),
            verification_cmd: "cargo check --workspace".to_owned(),
            risk,
        }
    }

    #[test]
    fn orders_steps_topologically_and_renders_markdown() -> Result<()> {
        let engine = ArchitectEngine::new(32, true)?;
        let brief = ArchitectureBrief {
            plan_id: "slice-19".to_owned(),
            objective: "Ship BM25+ and terminal grid".to_owned(),
            rationale: "Keep crates isolated".to_owned(),
            allowed_crates: ["codebase_intelligence", "terminal_pty"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            proposed_steps: vec![
                step("test", "terminal_pty", &["core"], RiskLevel::Low),
                step("core", "codebase_intelligence", &[], RiskLevel::Medium),
            ],
            rollback_strategy: "Revert slice checkpoint".to_owned(),
        };
        let plan = engine.build_plan(brief)?;
        assert_eq!(plan.steps[0].id, "core");
        assert_eq!(plan.steps[1].id, "test");
        assert_eq!(plan.max_risk, RiskLevel::Medium);
        let md = engine.render_markdown(&plan);
        assert!(md.contains("Architecture Plan: slice-19"));
        Ok(())
    }

    #[test]
    fn rejects_cycle_and_disallowed_crate() -> Result<()> {
        let engine = ArchitectEngine::new(16, true)?;
        let cyclic = ArchitectureBrief {
            plan_id: "bad".to_owned(),
            objective: "Cycle test".to_owned(),
            rationale: String::new(),
            allowed_crates: BTreeSet::new(),
            proposed_steps: vec![
                step("a", "editor_core", &["b"], RiskLevel::Low),
                step("b", "editor_core", &["a"], RiskLevel::Low),
            ],
            rollback_strategy: String::new(),
        };
        assert!(matches!(
            engine.build_plan(cyclic),
            Err(AgentOrchestratorError::CyclicDependency(_))
        ));

        let disallowed = ArchitectureBrief {
            plan_id: "fence".to_owned(),
            objective: "Fence test".to_owned(),
            rationale: String::new(),
            allowed_crates: ["editor_core"].into_iter().map(str::to_owned).collect(),
            proposed_steps: vec![step("x", "llm_router", &[], RiskLevel::High)],
            rollback_strategy: String::new(),
        };
        assert!(engine.build_plan(disallowed).is_err());
        Ok(())
    }
}
