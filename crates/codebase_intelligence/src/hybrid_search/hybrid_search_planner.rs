//! Module codebase_intelligence::hybrid_search::hybrid_search_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchPlannerUnit {
    config: HybridSearchPlannerConfig,
    active: bool,
}

impl HybridSearchPlannerUnit {
    #[must_use]
    pub const fn new(config: HybridSearchPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
