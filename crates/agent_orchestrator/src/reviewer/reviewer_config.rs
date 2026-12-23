//! Module `agent_orchestrator::reviewer::reviewer_config`.
//!
//! Domain responsibility: automated Reviewer policy rules, blocker threshold
//! enforcement, MSRV/clippy checks, and maximum finding caps per review pass.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};
use crate::reviewer::reviewer_types::ReviewCategory;

/// Policy settings governing automated code-review passes by the Reviewer agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerConfig {
    pub max_findings_per_report: usize,
    pub block_on_missing_tests: bool,
    pub enforce_msrv_185: bool,
    pub required_categories: Vec<ReviewCategory>,
    pub allow_auto_approve_clean: bool,
}

impl Default for ReviewerConfig {
    fn default() -> Self {
        Self {
            max_findings_per_report: 64,
            block_on_missing_tests: true,
            enforce_msrv_185: true,
            required_categories: vec![
                ReviewCategory::Correctness,
                ReviewCategory::Security,
                ReviewCategory::ErrorHandling,
                ReviewCategory::MsrvCompatibility,
            ],
            allow_auto_approve_clean: true,
        }
    }
}

impl ReviewerConfig {
    /// Validates positive finding cap and non-empty required check categories.
    pub fn validate(&self) -> Result<()> {
        if self.max_findings_per_report == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "reviewer max_findings_per_report must be > 0".to_owned(),
            ));
        }
        if self.required_categories.is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "reviewer must require at least one inspection category".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_reviewer_policy_defaults() -> Result<()> {
        ReviewerConfig::default().validate()?;
        let empty = ReviewerConfig {
            required_categories: Vec::new(),
            ..ReviewerConfig::default()
        };
        assert!(empty.validate().is_err());
        Ok(())
    }
}
