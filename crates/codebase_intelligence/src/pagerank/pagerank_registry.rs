//! Module codebase_intelligence::pagerank::pagerank_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagerankRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PagerankRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PagerankRegistryUnit {
    config: PagerankRegistryConfig,
    active: bool,
}

impl PagerankRegistryUnit {
    #[must_use]
    pub const fn new(config: PagerankRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
