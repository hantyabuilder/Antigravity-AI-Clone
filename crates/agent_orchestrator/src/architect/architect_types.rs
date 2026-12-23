//! Module `agent_orchestrator::architect::architect_types`.
//!
//! Domain responsibility: system-design blueprint schemas, crate/module boundary
//! contracts, dependency edges, invariant assertions, and architecture decision
//! records (ADRs) produced by the Architect specialist agent.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};

/// Target subsystem layer inside the standalone Rust workspace architecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchitecturalLayer {
    CoreDomain,
    AdapterTransport,
    SecurityBoundary,
    Orchestration,
    PresentationShell,
}

/// Proposed module unit inside an Architect implementation blueprint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleBlueprint {
    pub crate_name: String,
    pub module_path: String,
    pub layer: ArchitecturalLayer,
    pub responsibility: String,
    pub public_symbols: Vec<String>,
    pub depends_on_modules: Vec<String>,
}

impl ModuleBlueprint {
    /// Validates non-empty crate name, Rust module path, and responsibility summary.
    pub fn validate(&self) -> Result<()> {
        if self.crate_name.trim().is_empty()
            || self.module_path.trim().is_empty()
            || self.responsibility.trim().is_empty()
        {
            return Err(AgentOrchestratorError::InvalidState(
                "module blueprint crate_name, module_path, and responsibility cannot be empty"
                    .to_owned(),
            ));
        }
        Ok(())
    }
}

/// Verification invariant attached to an architectural change plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesignInvariant {
    pub id: String,
    pub description: String,
    pub verification_command: String,
    pub blocking: bool,
}

/// Compact Architecture Decision Record embedded inside generated plans.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectureDecisionRecord {
    pub adr_id: String,
    pub title: String,
    pub context: String,
    pub chosen_option: String,
    pub rejected_alternatives: Vec<String>,
    pub consequences: Vec<String>,
}

/// Complete architectural blueprint handed off from Architect to Planner/Coder.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ArchitectBlueprint {
    pub feature_slug: String,
    pub goal_summary: String,
    pub modules: Vec<ModuleBlueprint>,
    pub invariants: Vec<DesignInvariant>,
    pub adrs: Vec<ArchitectureDecisionRecord>,
}

impl ArchitectBlueprint {
    /// Validates non-empty blueprint identifiers, modules, and self-dependency rules.
    pub fn validate(&self) -> Result<()> {
        if self.feature_slug.trim().is_empty() || self.goal_summary.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "architect blueprint feature_slug and goal_summary cannot be empty".to_owned(),
            ));
        }
        for module in &self.modules {
            module.validate()?;
            if module
                .depends_on_modules
                .iter()
                .any(|dep| dep == &module.module_path)
            {
                return Err(AgentOrchestratorError::InvalidState(format!(
                    "module '{}' cannot depend on itself",
                    module.module_path
                )));
            }
        }
        Ok(())
    }

    /// Returns count of distinct crates touched by this architectural plan.
    #[must_use]
    pub fn touched_crate_count(&self) -> usize {
        let mut crates: Vec<&str> = self.modules.iter().map(|m| m.crate_name.as_str()).collect();
        crates.sort_unstable();
        crates.dedup();
        crates.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_architect_blueprint_and_rejects_self_cycles() -> Result<()> {
        let blueprint = ArchitectBlueprint {
            feature_slug: "scheduler-v2".to_owned(),
            goal_summary: "Add priority scheduling with backoff".to_owned(),
            modules: vec![ModuleBlueprint {
                crate_name: "agent_orchestrator".to_owned(),
                module_path: "scheduler::scheduler_engine".to_owned(),
                layer: ArchitecturalLayer::Orchestration,
                responsibility: "Priority dispatch and retries".to_owned(),
                public_symbols: vec!["SchedulerEngine".to_owned()],
                depends_on_modules: vec!["scheduler::scheduler_types".to_owned()],
            }],
            invariants: vec![DesignInvariant {
                id: "inv-1".to_owned(),
                description: "No unwrap/expect in crate".to_owned(),
                verification_command: "cargo clippy -p agent_orchestrator".to_owned(),
                blocking: true,
            }],
            adrs: Vec::new(),
        };
        blueprint.validate()?;
        assert_eq!(blueprint.touched_crate_count(), 1);

        let cyclic = ArchitectBlueprint {
            modules: vec![ModuleBlueprint {
                depends_on_modules: vec!["scheduler::scheduler_engine".to_owned()],
                ..blueprint.modules[0].clone()
            }],
            ..blueprint
        };
        assert!(cyclic.validate().is_err());
        Ok(())
    }
}
