//! Module codebase_intelligence::hybrid_search::hybrid_search_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchRegistryUnit {
    config: HybridSearchRegistryConfig,
    active: bool,
}

impl HybridSearchRegistryUnit {
    #[must_use]
    pub const fn new(config: HybridSearchRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
