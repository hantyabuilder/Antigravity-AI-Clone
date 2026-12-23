//! Module codebase_intelligence::hybrid_search::hybrid_search_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchDispatcherUnit {
    config: HybridSearchDispatcherConfig,
    active: bool,
}

impl HybridSearchDispatcherUnit {
    #[must_use]
    pub const fn new(config: HybridSearchDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
