//! Module codebase_intelligence::vector_index::vector_index_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexHandlerUnit {
    config: VectorIndexHandlerConfig,
    active: bool,
}

impl VectorIndexHandlerUnit {
    #[must_use]
    pub const fn new(config: VectorIndexHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
