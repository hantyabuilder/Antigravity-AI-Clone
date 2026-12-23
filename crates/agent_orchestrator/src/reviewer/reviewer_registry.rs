//! Module agent_orchestrator::reviewer::reviewer_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReviewerRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReviewerRegistryUnit {
    config: ReviewerRegistryConfig,
    active: bool,
}

impl ReviewerRegistryUnit {
    #[must_use]
    pub const fn new(config: ReviewerRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
