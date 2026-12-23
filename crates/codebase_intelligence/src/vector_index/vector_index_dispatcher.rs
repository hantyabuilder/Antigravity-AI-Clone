//! Module codebase_intelligence::vector_index::vector_index_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexDispatcherUnit {
    config: VectorIndexDispatcherConfig,
    active: bool,
}

impl VectorIndexDispatcherUnit {
    #[must_use]
    pub const fn new(config: VectorIndexDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
