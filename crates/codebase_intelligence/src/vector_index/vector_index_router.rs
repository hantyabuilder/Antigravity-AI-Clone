//! Module codebase_intelligence::vector_index::vector_index_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VectorIndexRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VectorIndexRouterUnit {
    config: VectorIndexRouterConfig,
    active: bool,
}

impl VectorIndexRouterUnit {
    #[must_use]
    pub const fn new(config: VectorIndexRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
