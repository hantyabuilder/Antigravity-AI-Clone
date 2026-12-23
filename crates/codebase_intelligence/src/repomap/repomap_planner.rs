//! Module codebase_intelligence::repomap::repomap_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapPlannerUnit {
    config: RepomapPlannerConfig,
    active: bool,
}

impl RepomapPlannerUnit {
    #[must_use]
    pub const fn new(config: RepomapPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
