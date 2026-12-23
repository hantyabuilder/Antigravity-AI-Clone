//! Module codebase_intelligence::hybrid_search::hybrid_search_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchSchedulerUnit {
    config: HybridSearchSchedulerConfig,
    active: bool,
}

impl HybridSearchSchedulerUnit {
    #[must_use]
    pub const fn new(config: HybridSearchSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
