//! Module codebase_intelligence::cache::cache_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachePlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CachePlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CachePlannerUnit {
    config: CachePlannerConfig,
    active: bool,
}

impl CachePlannerUnit {
    #[must_use]
    pub const fn new(config: CachePlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
