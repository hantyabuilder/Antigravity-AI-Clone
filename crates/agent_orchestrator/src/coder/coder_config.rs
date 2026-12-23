//! Module `agent_orchestrator::coder::coder_config`.
//!
//! Domain responsibility: code-generation patch budgets, surgical-diff safety
//! limits, auto-formatting hooks, and mandatory compiler/lint verification gates.

use serde::{Deserialize, Serialize};

use crate::coder::coder_types::CoderBudget;
use crate::error::{AgentOrchestratorError, Result};

/// Runtime settings controlling Coder specialist file mutations and verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderConfig {
    pub budget: CoderBudget,
    pub verify_command: String,
    pub format_on_edit: bool,
    pub require_clean_hash_match: bool,
    pub max_self_repair_rounds: u8,
}

impl Default for CoderConfig {
    fn default() -> Self {
        Self {
            budget: CoderBudget::default(),
            verify_command: "cargo check --workspace".to_owned(),
            format_on_edit: true,
            require_clean_hash_match: true,
            max_self_repair_rounds: 3,
        }
    }
}

impl CoderConfig {
    /// Validates non-zero Coder turn budgets and non-empty verification commands.
    pub fn validate(&self) -> Result<()> {
        if self.budget.max_files_per_turn == 0 || self.budget.max_lines_changed == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "coder budget file and line limits must be > 0".to_owned(),
            ));
        }
        if self.budget.require_compile_verify && self.verify_command.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "coder verify_command cannot be empty when compile verify is required".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_coder_config_budgets_and_verify_command() -> Result<()> {
        CoderConfig::default().validate()?;
        let bad = CoderConfig {
            verify_command: "  ".to_owned(),
            ..CoderConfig::default()
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
