//! Module agent_orchestrator::reviewer::reviewer_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReviewerBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReviewerBuilderUnit {
    config: ReviewerBuilderConfig,
    active: bool,
}

impl ReviewerBuilderUnit {
    #[must_use]
    pub const fn new(config: ReviewerBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
