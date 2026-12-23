//! Module agent_orchestrator::reviewer::reviewer_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReviewerValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReviewerValidatorUnit {
    config: ReviewerValidatorConfig,
    active: bool,
}

impl ReviewerValidatorUnit {
    #[must_use]
    pub const fn new(config: ReviewerValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
