//! Module mcp_ecosystem::host::host_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HostCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HostCacheUnit {
    config: HostCacheConfig,
    active: bool,
}

impl HostCacheUnit {
    #[must_use]
    pub const fn new(config: HostCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
