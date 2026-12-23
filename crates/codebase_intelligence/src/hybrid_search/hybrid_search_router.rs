//! Module codebase_intelligence::hybrid_search::hybrid_search_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchRouterUnit {
    config: HybridSearchRouterConfig,
    active: bool,
}

impl HybridSearchRouterUnit {
    #[must_use]
    pub const fn new(config: HybridSearchRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
