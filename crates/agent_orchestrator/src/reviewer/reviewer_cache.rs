//! Module agent_orchestrator::reviewer::reviewer_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReviewerCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReviewerCacheUnit {
    config: ReviewerCacheConfig,
    active: bool,
}

impl ReviewerCacheUnit {
    #[must_use]
    pub const fn new(config: ReviewerCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
