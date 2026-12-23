//! Module agent_orchestrator::reviewer::reviewer_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReviewerExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReviewerExecutorUnit {
    config: ReviewerExecutorConfig,
    active: bool,
}

impl ReviewerExecutorUnit {
    #[must_use]
    pub const fn new(config: ReviewerExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
