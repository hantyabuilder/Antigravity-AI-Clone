//! Module codebase_intelligence::vector_index::vector_index_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexBuilderUnit {
    config: VectorIndexBuilderConfig,
    active: bool,
}

impl VectorIndexBuilderUnit {
    #[must_use]
    pub const fn new(config: VectorIndexBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
