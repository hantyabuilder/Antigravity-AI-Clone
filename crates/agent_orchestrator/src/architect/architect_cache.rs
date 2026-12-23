//! Module agent_orchestrator::architect::architect_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArchitectCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArchitectCacheUnit {
    config: ArchitectCacheConfig,
    active: bool,
}

impl ArchitectCacheUnit {
    #[must_use]
    pub const fn new(config: ArchitectCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
