//! Module codebase_intelligence::repomap::repomap_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapRouterUnit {
    config: RepomapRouterConfig,
    active: bool,
}

impl RepomapRouterUnit {
    #[must_use]
    pub const fn new(config: RepomapRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
