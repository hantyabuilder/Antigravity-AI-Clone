//! Module agent_orchestrator::planner::planner_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerCacheUnit {
    config: PlannerCacheConfig,
    active: bool,
}

impl PlannerCacheUnit {
    #[must_use]
    pub const fn new(config: PlannerCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
