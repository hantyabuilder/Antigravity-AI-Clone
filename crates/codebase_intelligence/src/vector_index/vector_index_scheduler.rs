//! Module codebase_intelligence::vector_index::vector_index_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexSchedulerUnit {
    config: VectorIndexSchedulerConfig,
    active: bool,
}

impl VectorIndexSchedulerUnit {
    #[must_use]
    pub const fn new(config: VectorIndexSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
