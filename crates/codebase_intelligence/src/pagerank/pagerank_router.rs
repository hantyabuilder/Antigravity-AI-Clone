//! Module codebase_intelligence::pagerank::pagerank_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagerankRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PagerankRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PagerankRouterUnit {
    config: PagerankRouterConfig,
    active: bool,
}

impl PagerankRouterUnit {
    #[must_use]
    pub const fn new(config: PagerankRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
