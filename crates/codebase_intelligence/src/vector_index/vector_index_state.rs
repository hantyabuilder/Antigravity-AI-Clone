//! Module codebase_intelligence::vector_index::vector_index_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexStateUnit {
    config: VectorIndexStateConfig,
    active: bool,
}

impl VectorIndexStateUnit {
    #[must_use]
    pub const fn new(config: VectorIndexStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
