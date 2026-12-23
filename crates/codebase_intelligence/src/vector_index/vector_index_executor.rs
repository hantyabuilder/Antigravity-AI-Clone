//! Module codebase_intelligence::vector_index::vector_index_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexExecutorUnit {
    config: VectorIndexExecutorConfig,
    active: bool,
}

impl VectorIndexExecutorUnit {
    #[must_use]
    pub const fn new(config: VectorIndexExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
