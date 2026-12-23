//! Module codebase_intelligence::vector_index::vector_index_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexRegistryUnit {
    config: VectorIndexRegistryConfig,
    active: bool,
}

impl VectorIndexRegistryUnit {
    #[must_use]
    pub const fn new(config: VectorIndexRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
