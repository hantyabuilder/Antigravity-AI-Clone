//! Module codebase_intelligence::vector_index::vector_index_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexPlannerUnit {
    config: VectorIndexPlannerConfig,
    active: bool,
}

impl VectorIndexPlannerUnit {
    #[must_use]
    pub const fn new(config: VectorIndexPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
