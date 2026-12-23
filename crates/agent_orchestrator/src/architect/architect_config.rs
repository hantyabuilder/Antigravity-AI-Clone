//! Module `agent_orchestrator::architect::architect_config`.
//!
//! Domain responsibility: planning depth limits, ADR generation toggles,
//! RepoMap token budgets, and boundary-enforcement settings for the Architect agent.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};

/// Configuration governing Architect specialist blueprint generation and validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectConfig {
    pub max_modules_per_blueprint: usize,
    pub max_invariants: usize,
    pub repomap_budget_tokens: usize,
    pub require_adr_for_cross_crate_changes: bool,
    pub forbid_dependency_cycles: bool,
}

impl Default for ArchitectConfig {
    fn default() -> Self {
        Self {
            max_modules_per_blueprint: 32,
            max_invariants: 16,
            repomap_budget_tokens: 2_048,
            require_adr_for_cross_crate_changes: true,
            forbid_dependency_cycles: true,
        }
    }
}

impl ArchitectConfig {
    /// Validates positive blueprint module, invariant, and context token budgets.
    pub fn validate(&self) -> Result<()> {
        if self.max_modules_per_blueprint == 0
            || self.max_invariants == 0
            || self.repomap_budget_tokens == 0
        {
            return Err(AgentOrchestratorError::InvalidState(
                "architect blueprint caps and repomap_budget_tokens must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_architect_config_bounds() -> Result<()> {
        ArchitectConfig::default().validate()?;
        let bad = ArchitectConfig {
            repomap_budget_tokens: 0,
            ..ArchitectConfig::default()
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
