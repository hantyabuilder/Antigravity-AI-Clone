//! Module codebase_intelligence::hybrid_search::hybrid_search_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchExecutorUnit {
    config: HybridSearchExecutorConfig,
    active: bool,
}

impl HybridSearchExecutorUnit {
    #[must_use]
    pub const fn new(config: HybridSearchExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
