//! Module codebase_intelligence::bm25::bm25_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25PlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25PlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25PlannerUnit {
    config: Bm25PlannerConfig,
    active: bool,
}

impl Bm25PlannerUnit {
    #[must_use]
    pub const fn new(config: Bm25PlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
