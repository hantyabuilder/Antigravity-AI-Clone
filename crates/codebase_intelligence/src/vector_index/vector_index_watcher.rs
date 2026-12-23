//! Module codebase_intelligence::vector_index::vector_index_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexWatcherUnit {
    config: VectorIndexWatcherConfig,
    active: bool,
}

impl VectorIndexWatcherUnit {
    #[must_use]
    pub const fn new(config: VectorIndexWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
