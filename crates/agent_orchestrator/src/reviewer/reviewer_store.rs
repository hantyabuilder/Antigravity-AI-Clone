//! Module agent_orchestrator::reviewer::reviewer_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReviewerStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReviewerStoreUnit {
    config: ReviewerStoreConfig,
    active: bool,
}

impl ReviewerStoreUnit {
    #[must_use]
    pub const fn new(config: ReviewerStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
