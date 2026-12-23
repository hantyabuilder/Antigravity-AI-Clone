//! Module browser_subagent::network::network_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NetworkCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkCacheUnit {
    config: NetworkCacheConfig,
    active: bool,
}

impl NetworkCacheUnit {
    #[must_use]
    pub const fn new(config: NetworkCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
