//! Module codebase_intelligence::hybrid_search::hybrid_search_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchBuilderUnit {
    config: HybridSearchBuilderConfig,
    active: bool,
}

impl HybridSearchBuilderUnit {
    #[must_use]
    pub const fn new(config: HybridSearchBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
